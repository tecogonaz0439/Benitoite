# R30.15 実装結果

## 基準と実装

実施日: 2026-11-18。ブランチは `m014/r30.15`、B_WORK と開始時の HEAD は `feaa9b1f1083da35cd7bb6da836636624ab9e890` である。作業場所は `<repo>`。開始時の作業ツリーに差分はなかった。git の書き込み操作は行っていない。

依頼文の写しと [detail.md 第5.0節](../detail.md#50-各単位の依頼に付ける共通の指示)、[units.md の冒頭・R30.15](../units.md#r3015-旧-checkpathcheckpathin-の絶対形だけの契約) に食い違いはなかった。検査は依頼文の補足を優先した。[signatures.md 第10節](../signatures.md#10-型検査r30111623再開1で所在を直した所見9)、`ScopeLegacyContracts.lean`、D57・DET-R13・J-R30-2、O166 の担当範囲を照合した。

旧 `checkPathIn` の添字を型制約から確定した直後に、`RangeExpr::Absolute` であることを検査する。起点付き・secrets は E0520（名前 `Scope.checkPathIn`、期待する種類 `absolute path`）で断る。Top は `Absolute(Top)` なので従来どおり受ける。添字を Top や絶対形に変換して受ける処理は加えていない。

変更したファイルは次のとおりである。パスは `<repo>` からの相対パスである。

| ファイル | 変更の理由 |
|---|---|
| `crates/benitoite/src/typeck/scoped_calls.rs` | 添字の確定後に絶対形を要求し、E0520 を返す。診断の構築は `#[cold]`・`#[inline(never)]` の補助関数へ分けた |
| `crates/benitoite/src/typeck/scoped_calls_tests.rs` | 起点付き添字の診断、従来の絶対形・Top の受理、相対リテラルの診断、空の効果を公開の型検査の入出力で確かめる |
| `crates/benitoite/tests/scoped_calls.rs` | 束縛済みの起点があっても、動的な相対形・home 形を両方の旧 API が `InvalidTarget` として返すことを、既存の実行補助を使って確かめる |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.15/results.md` | 本記録 |

`scope/accept.rs` の旧 API の pattern の解釈は既に絶対形に限られているため、変更は不要だった。旧 API の実行時の本体、固定署名、標準の組込みの表、Lean の定義は変更していない。読者の追随の許可を使った本番ファイルの追加変更はない。後の単位用の `#[cfg(test)]` 項目と誤りの構成子の追加もない。再帰する関数の局所・欄は増やしていない。

## 完了条件

以下の cargo コマンドは `rtk proxy` 経由で実行し、生の出力で結果を確認した。

### 起点付き・secrets の静的添字の拒否

済み。実行したコマンド:

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::legacy_check_path_in_rejects_based_bound
```

```text
test typeck::scoped_calls_tests::legacy_check_path_in_rejects_based_bound ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2071 filtered out; finished in 1.49s
```

表の全行は次のとおりである。各行を、`bind p: Scope.PathIn[...] <- try Scope.checkPathIn(...)` と関数の戻り型 `Result[Scope.PathIn[...], Scope.ScopeError]` の二つの経路で実行した（9行×2経路）。pattern は全行で絶対形 `"/data/**"`、対象は関数の String 引数である。受理する行では、型検査が出力する添字が絶対形または Top のままであることも確かめた。

| 行 | 成功型の添字 | 結果 | Lean の定義 |
|---|---|---|---|
| absolute | `"/data/**"` | 受理 | `ScopeLegacyContracts.checkPathIn (.absolute)` |
| top | 添字なし | 受理 | `ScopeLegacyContracts.checkPathIn (.absolute .top)` |
| implicit root | `"data/**"` | E0520 | `ScopeLegacyContracts.checkPathIn (.based .root)` |
| root | `"{root}/data/**"` | E0520 | `ScopeLegacyContracts.checkPathIn (.based .root)` |
| cwd | `"{cwd}/data/**"` | E0520 | `ScopeLegacyContracts.checkPathIn (.based .cwd)` |
| home | `"{home}/data/**"` | E0520 | `ScopeLegacyContracts.checkPathIn (.based .home)` |
| work | `"{work}/data/**"` | E0520 | `ScopeLegacyContracts.checkPathIn (.based .work)` |
| tmp | `"{tmp}/data/**"` | E0520 | `ScopeLegacyContracts.checkPathIn (.based .tmp)` |
| secrets | `"{secrets}"` | E0520 | `ScopeLegacyContracts.checkPathIn (.secrets)` |

修正前にも局所の型検査を実行した。試験をコンパイルできる状態にした後の出力は次のとおりであり、`implicit root` の `try` の経路が E0519（notCovered）を返して E0520 の期待に反した。本体の修正後に同じ試験が成功した。

```sh
cargo test -p benitoite --lib typeck::scoped_calls_tests
```

```text
test typeck::scoped_calls_tests::legacy_check_path_in_rejects_based_bound ... FAILED
  left: Some(E0519)
 right: Some(E0520)
test result: FAILED. 18 passed; 1 failed; 0 ignored; 0 measured; 2053 filtered out; finished in 1.42s
```

### 相対リテラルの既存診断

済み。実行したコマンド:

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::legacy_check_path_rejects_relative_literal
```

```text
test typeck::scoped_calls_tests::legacy_check_path_rejects_relative_literal ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2071 filtered out; finished in 1.00s
```

表の全行を `checkPath`・`checkPathIn` の双方で実行した（6行×2 API）。

| 行 | pattern | 対象 | 結果 | Lean の定義 |
|---|---|---|---|---|
| absolute | `/data/**` | `/data/a` | 受理 | `ScopeLegacyContracts.absolute_input` |
| relative pattern | `data/**` | `/data/a` | E0459 | `ScopeLegacyContracts.checkPath` / `checkPathIn`（絶対形の PathPattern） |
| home pattern | `~/data/**` | `/data/a` | E0459 | 同上 |
| relative target | `/data/**` | `data/a` | E0460 | `ScopeLegacyContracts.relative_rejected (.relativePath)` |
| dot target | `/data/**` | `./data/a` | E0460 | 同上 |
| home target | `/data/**` | `~/data/a` | E0460 | `ScopeLegacyContracts.relative_rejected (.homePath)` |

### 動的な相対入力の InvalidTarget

済み。実行したコマンド:

```sh
cargo test -p benitoite --test scoped_calls -- --exact legacy_relative_dynamic_input_is_invalid_target
```

```text
test legacy_relative_dynamic_input_is_invalid_target ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 51 filtered out; finished in 0.70s
```

表の全行を `checkPath`・`checkPathIn` の双方、`ExecMode::Direct`・`ExecMode::Request` の両方で実行した。pattern は `/project/data/**`。対象は関数の String 引数として渡し、定数引数の追加検査を避けた。root は `/project`、cwd・home は `/project/data`、secrets は `/project/data/**` に束縛した。旧入口がこれらを暗黙に使って相対形を受ける退行を検出する。失敗時には構成子だけでなく、保持された入力が渡した文字列と等しいことも確かめた。成功時の `checkPathIn` は保存した絶対パスを射影して確かめた。

| 対象の行 | 結果 | Lean の定義 |
|---|---|---|
| `/project/data/a` | 成功 | `ScopeLegacyContracts.absolute_input` |
| `a` | `ScopeError.InvalidTarget`、元の入力を保持 | `ScopeLegacyContracts.relative_rejected (.relativePath)` |
| `./a` | 同上 | 同上 |
| `.` | 同上 | 同上 |
| `~/a` | 同上 | `ScopeLegacyContracts.relative_rejected (.homePath)` |
| `~` | 同上 | 同上 |

### 純粋な効果

済み。実行したコマンド:

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::legacy_check_stays_pure
```

```text
test typeck::scoped_calls_tests::legacy_check_stays_pure ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2071 filtered out; finished in 0.10s
```

`uses` のない関数とラムダから両方の旧 API を呼び、動的な pattern の呼び出しと絶対形の狭い成功型を持つ呼び出しを受理することを確かめた。標準宣言の効果と、そのラムダの推論結果の潜在効果はいずれも `EffectSet::empty()` であった。Lean の `ScopeLegacyContracts` と `TargetTable.checkPathIn.kind` / `eff` に対応する。

## 局所の検査

| コマンド | 結果の出力 | 判定 |
|---|---|---|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.70s`` | 済み、終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.58s`` | 済み、警告なし、終了0 |
| `cargo fmt --all -- --check` | 出力なし | 済み、終了0。最初の実行で試験の整形差分を検出したため `cargo fmt --all` を実行してから再検査した |
| `cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack_` | `test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2062 filtered out; finished in 1.37s` | 途中の検査は済み。既存の長い5件は ignore のままである |
| `cargo test -p benitoite --lib` | `test result: FAILED. 2033 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 102.20s` | 最終実行は済み。終了101、sandbox の既知の失敗6件。詳細は次の一覧 |
| `cargo test -p benitoite --lib typeck::scoped_calls_tests` | `test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 2053 filtered out; finished in 4.77s` | 最後の局所試験は済み |
| `git diff --check` | 出力なし | 済み、終了0 |

lib 全件の失敗の完全名は次の6件だけである。全て `Operation not permitted (os error 1)` または `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` であり、依頼文で指定された **sandbox の既知の失敗** と一致する。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

通常実行の `pipeline::tests::stages_fit_the_measured_stack_*` の5件は、最後の lib 全件でも全て `ok` であった。失敗した試験の除外や ignore の追加は行っていない。

`check.sh --level work` は補足の指示に従い未実施（取りまとめが実行する）。長い ignored 試験・gc-stress 構成・golden の `network/` はこの単位では未実施。加えた試験に深い入れ子や長いリストはなく、各試験の完全名での実行時間は最大1.49秒であった。10秒を超える試験は追加していないため、長い試験への分類は不要である。20分を超えたコマンドはない。

## test-audit の作成時の関門

四つの問いは SKILL.md の文のまま掲げる。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   型検査の試験は、旧 API の絶対形だけの添字、E0520・E0459・E0460 の診断、絶対形・Top の受理、空の効果を守る。実行の試験は、束縛済みの環境でも動的な相対形・home 形を暗黙に解決せず、元の入力を持つ旧 `InvalidTarget` を返す契約を守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   起点付き添字の形を確かめず被覆判定へ渡すと E0519 になり、最初の試験が失敗する（修正前に再現済み）。Top に置き換える、絶対形も断る、旧 API に At 用の文字列の解釈や環境の参照を混入する、効果を加える、エラーの元の文字列を解決済みの絶対形へ変える退行も検出する。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の `legacy_dynamic_pattern_rule_is_unchanged` は、動的な条件と絶対形の狭い添字の E0519 を守るものであり、起点付きの成功型の E0520 を検査していない。At の試験は起点付き添字の受理が正しいため、旧入口の拒否を守れない。既存の `legacy_api_never_returns_at` は旧エラーの構成子の分類を守るが、束縛済み home を含む全行と元の入力の保持を観測しない。新しい実行の試験は、静的な診断では到達しない動的入力の実行結果を守る。型検査の試験では既存の `at_call_indices`、実行の試験では既存の `at_support::run` を共有し、非公開の判定だけを呼ぶ試験や差し込み口は加えていない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存のソースの読み込み・名前解決・型検査、および脱糖・IR 検査・コード生成・バイトコードの検証・VM 実行を使う。試験のための本番 API・公開範囲・フラグ・注入引数は増やしていない。

既存の試験は削除・無効化していない。試験の整形後の差分は、本番のコードが21行追加・0行削除、試験が217行追加・0行削除（lib が171行、統合が46行）である。

## 共通の指示9の grep

実行したコマンド:

```sh
git diff feaa9b1f1083da35cd7bb6da836636624ab9e890 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力の全8行:

```text
+                    .map(|text| RangeIndex::fixed(Range::Path(PathPattern::parse(text).unwrap())))
+                    errors.first().unwrap().code,
+                assert_eq!(errors.first().unwrap().kind, ReportKind::Check);
+                        .unwrap()
+        let binding = resolved.stdlib(&format!("Benitoite.Scope.{name}")).unwrap();
+            out.decl_types.get(binding).unwrap().effects,
+        .unwrap();
+    let Some(crate::syntax::ast::Stmt::Bind(bind)) = function.body.as_ref().unwrap().stmts.first()
```

全行が `#[cfg(test)]` で読む `typeck/scoped_calls_tests.rs` 内である。試験の失敗を示すための unwrap であり、本番のコードには該当行がない。数値の `as` と `expect` の追加もない。

## 計画からのずれと申し送り

実装の範囲と受理の規則に計画からのずれはない。`scope/accept.rs` は現状を維持して足りたため変更しなかった。文言の本検討と At への案内は J-R30-2 の予定どおり R60 に残る。

取りまとめは work の共通検査と受け入れを行う。sandbox の外での HTTP 6件の再確認も取りまとめへ申し送る。この単位の完了条件4件は全て成功し、その他の検査の未解決の失敗はない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。旧 `checkPathIn` は添字が確定した直後に絶対形を求め、起点付き・secrets は E0520（J-R30-2 の案 A）で断る。絶対形・Top の受理は試験の受理の行で保たれる。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base feaa9b1f1083da35cd7bb6da836636624ab9e890`）を走らせ、終了 0、外側 587 秒だった。
