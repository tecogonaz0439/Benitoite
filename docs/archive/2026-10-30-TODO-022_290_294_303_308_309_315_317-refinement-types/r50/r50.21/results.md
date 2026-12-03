# R50.21 の結果

基準は群 E の受け入れ `1a3622656c225127beddd9af36214acb37271208`、ブランチは `m014/r50.21` である。既定で無効の Cargo 機能 `formal-exchange` に `benitoite formal-check ENTRY [--lean-bin PATH]` を実装した。 `ENTRY` は通常の静的検査と同じファイル指定またはパッケージ指定である。比較結果は標準出力の JSON、Rust の診断は通常の `check` と同じ標準エラー出力に出す。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/{main.rs,lib.rs,cli/mod.rs,cli/formal_check.rs,cli/formal_check/cycle.rs}` | 機能付き CLI の入口、静的検査と一入力の材料、配布した Lean 実行ファイルの起動、照会・応答・再検査、報告と終了状態 |
| `crates/benitoite/tests/desugar_export/{program,exchange,atom_order,builders,builtins,catalog,catalog_identity,external,named_calls,scope}.rs` | 群 E の一入力の書き出しを CLI と共用。書き出しの失敗を `Result` で伝播し、数値・索引・文脈・必須欄を検査する |
| `crates/benitoite/tests/{desugar_export,coverage_export}.rs` と `crates/benitoite/tests/desugar_export/{at_entry,batch3,batch5,interval,interval/manifest,interval/vm,lib,named,range_budget,range_sources,refined,result_annotations,scope_tables}.rs` | 共用する関数の試験側の呼び出しで失敗を panic にする。 `CorpusStream` も共用関数で corpus・組込み・標準の欄を作る |
| 本記録、[check_distribution.py](check_distribution.py) | 変更・検査結果と二 OS の配布検査 |

## 共用する書き出し器の署名

基準で panic を使っていた試験側の補助関数について、取りまとめの了承を得て失敗を `Result` で返す署名に変えた。 `Option` が仕様上の不在を表す箇所は `Result<Option<_>, _>` で不在と失敗を区別する。 `in_refinement_env`、表層・核の主要なヘッダ、定義選択などは、それぞれ元の処理順で検査する。交換の版と欄の根拠は元の交換器を使う。試験だけが読む版・資料・補助関数は `cfg(test)` 内に置く。

`desugar_export` と `coverage_export` の呼び出しでは、書き出しの `Err` を `expect` またはエラー文字列を含む panic に接続した。既存の負例も同じ失敗を検査する。 `program.rs` の新しい `typed_input`、`catalog_parts`、`annotations`、`headers` を `CorpusStream` と機能付き CLI から使う。

### 署名を変えた関数

| 箇所 | 関数 |
|---|---|
| `atom_order.rs` | `Nat::mul`、`Nat::affine`、`pair`、`string`、`word`、`number`、`family`、`host`、`range`、`index`、`code`、`sort` |
| `builders.rs` | `Surface::builder_kind` |
| `builtins.rs` | `candidate_atoms`、`complete_stdlib`、`V19BuiltinKey::source`、`registered_primitive`、`standard_primitive_keys`、`remap_ty`、`qualified_data`、`data_requirements`、`export_data`、`collect_opaque_names`、`builtin_effect_members`、`builtin_effect_rows`、`refined_comparison_scheme`、`named_builtin_tables`、`catalog_builtin_tables`、`builtin_tables`、`export_prim` |
| `catalog.rs` | `owner_binding`、`declared_bindings`、`identity`、`list`、`name`、`opaque_applications`、`catalog_names`、`standard_data_names`、`export` |
| `catalog_identity.rs` | `manifest`、`identity` |
| `exchange.rs` | `range_arguments`、`opaque_exchange_name`、`constant`、`rename_type_values`、`json_params_dependent`、`outer_type`、`outer_params`、`package`、`binding_package`、`user_declaration`、`alias_declaration`、`record_declaration`、`attach_declarations`、`attach_metadata`、`refined_comparison`、`operator_exchange_name`、`definition`、`core_definition`、`getter_definition`、`constant_table_recorded`、`definitions`、`definitions_recorded`、`definition_row_key`、`selected_definitions`、`exchange_effect_name`、`check_erased_scheme`、`named_operation_tables`、`named_class_tables`、`checked_body_keys`、`standard_reference_row`、`standard_impl_body_keys`、`standard_binding_source`、`named_stdlib_declarations`、`stdlib_declarations` |
| `exchange.rs::ConstantTable` | `reasons` |
| `exchange.rs::Surface` | `range_index`、`call_ranges`、`ranged_header`、`call_range`、`eff`、`eff_mode`、`type_index`、`type_arg`、`dict_params`、`dict_ty`、`dictionary`、`ty_in`、`prepare_refinement_call`、`source_closing_argument`、`closing_argument`、`annotation_subtraction`、`refinement_value`、`ty`、`annotation_ty`、`signature_ty`、`refined_ty`、`telescope`、`lambda_annotation`、`ty_mode`、`expression_ty`、`node_ty`、`annotation`、`return_type_in_scope`、`op_ref`、`std_ctor`、`targs`、`args`、`header`、`signature_header`、`header_mode`、`declaration`、`reference`、`literal`、`pattern`、`name`、`dictionary_name`、`constructor_value`、`expr`、`located`、`located_type`、`list_spread_concat_type`、`expr_at`、`prepare_operator_type`、`prepare_interval_binding_type`、`collection_binding_type`、`expr_unlocated`、`with_binds`、`call`、`complete_result_constructor`、`complete_constructor_arguments`、`complete_generator_binding`、`complete_refinement_check`、`annotate_partial_call`、`pipe`、`if_expr`、`block`、`statements`、`statements_in` |
| `exchange.rs::Core` | `type_arguments`、`constructor_type_arguments`、`with_core_type_scope`、`move_to_core_scope`、`refinement_check_application`、`dictionary`、`constant`、`external_id`、`value`、`lambda`、`pattern`、`builder_kind`、`comp` |
| `exchange.rs::DefinitionSelection` | `function`、`implementation`、`finish` |
| `external.rs` | `type_spec`、`function_spec`、`declarations`、`function_uses`、`Uses::standard_type`、`Uses::with_step`、`Uses::fields`、`Uses::visit` |
| `named_calls.rs` | `call_fields`、`Surface::named_call` |
| `scope.rs` | `effect_name`、`index`、`table_data` |

## 完了条件と実行結果

| 完了条件 | コマンドと出力 |
|---|---|
| 通常の静的検査と同じ入口、設定、依存解決 | `benitoite check <入力>` と機能付き `benitoite formal-check <入力>` を通常のファイルとパッケージで確認。拒否例は両方で終了 2、`error[E0401]: mismatched types`、標準エラー出力は `diff -u` で一致した。Wasm を依存に持つ `crates/benitoite/testdata/packages/json-wasm-same` は比較で両者が受理した |
| 実入口の判定、理由、位置、照会、応答、比較用上限 | `benitoite formal-check crates/benitoite/testdata/packages/json-wasm-same` は終了 0、Rust `accepted`、Lean `accepted`、`stage=rechecked`、`result={"ok":true}`。照会・応答各 85、比較用上限超過 4、本番上限超過 20 を報告した。詳細は下記 |
| Rust の拒否、Lean の拒否、範囲外 | `check_distribution.py` の結果は `rust-rejected: exit=2 rust=rejected lean=notRun`、`lean-rejected: exit=1 rust=accepted lean=rejected`、`outside: exit=1 rust=accepted lean=outside`。Lean の拒否は変更した資料を同じ実入口に渡し、`path=[0,0,1]` と `type or certificate check failed` を得て CLI に渡した。範囲外の入力は `Task.await`・`TaskGroup.open`・`TaskGroup.spawn` を報告した |
| 準備失敗、不在、版不一致、失敗、打切り | 同じ台本で `broken-corpus: exit=1 … lean=preparationFailed`、`missing: exit=1 … lean=leanExecutableMissing`、`stale-corpus: exit=1 … lean=versionMismatch`、`changed-basis` と `no-report` は終了 1・`toolFailure`、`stopped: exit=1 … lean=stopped`。既存読者は `unsupported corpus exchange version: 18; regenerate with version 19` を返した。子の起動から 60 秒で打ち切る対照では、子を回収し `exceeded 60 seconds` を報告した |
| 既定機能で無効 | `benitoite --help` の `formal-check` は既定で 0 行、機能付きで 1 行。既定の `benitoite formal-check <入力>` では既存の暗黙のスクリプト起動として `formal-check` を開こうとして `error[E0101]: cannot read file` と終了 2 を返した |
| 群 E の書き出しとの一致 | 基準と変更後で `export_connection_examples`、`scope_tables::at_entry::exports_at_entry_comparison`、`named::export_named_calls_smoke` を実行。各 1 件。接続・At・名前付き呼び出しの Rust の交換資料と比較資料を `diff -rq` で照合し、199 ファイル一致、差分 0 行、終了 0 |
| F-LOCAL との照合 | 固定 `json-wasm-same` を `export_interval_manifest` の群 E の三文書から選び、`formal_plan.py` の `_single_input` と `_proof_cycle` を一入力だけに実行。記録済みの照会・応答・証明書の三つの SHA-256 と一致した。CLI と照会行・応答行・採否・上限超過・最終判定を全件照合した。 [群 E の測定値](../r50-e.flocal/proof-evidence.json) |
| macOS の配布先 | 下記のファイル配置で台本の実 CLI を実行し、ランタイムの動的依存と打切りを含む 10 例を確認。ツールチェーンがインストールされていない別の macOS 環境での確認は未実施 |
| Linux の配布先 | 未実施。下記のビルド・ELF 依存・実 CLI の手順を取りまとめへ渡す |

### F-LOCAL の一入力

CLI の入り口では `require_main=true` を使う。群 E の短い `connection-proof.bnt` は `main` を持たないため、通常の `check` では E0414 となる。F-LOCAL との照合には `main` があり、照会のある既存の固定入力 `json-wasm-same` を選んだ。

同一の型付き材料に対する照会は 1 回、85 件である。応答は `proved` 31、`unproved` 26、`unsupported` 24、`stopped` 4。Lean の再検査の証明書表は 30 件、採否の報告は使用 0、未使用 1、使用未確定 30 であった。 `rejectedCertificates=[]`、`nextRound=null`。本番上限は 100,000、比較用上限は 1,000,000。比較用上限に達した 4 件も応答と実入口の報告に残った。比較は照会・応答の各配列と Lean の観測・採否・証明書表の候補・上限超過を JSON の値として照合した。 `group`・入力名・文書ハッシュ・計時は起動ごとの値を持つ。

| F-LOCAL 入口で採取したファイル | バイト数 | SHA-256 |
|---|---:|---|
| 照会 | 267,234 | `30eb3f3f98f1fa2d62888b1d5a390f49f12b661d3e77d77b0d31723e539de953` |
| 応答 | 15,383,988 | `03ae81b0fbe8eac57877124c88e13ab94f2da7354ed8010a2a4989051531666a` |
| 証明書 | 17,268,194 | `8da2b18089e87ea4c2bb109851d69fff582efff6731f327bf6bfe30bd3731261` |

### macOS の配布検査

`python3 -B <R50.21>/check_distribution.py <配布用 benitoite> <配布用 surfaceCheck>` を実行した。台本は専用の一時ディレクトリで二つの実行ファイルを隣に置く。Rust 1.98.1・Cargo 1.98.1、対象 `aarch64-apple-darwin`。Lean 4.34.1、対象 `arm64-apple-darwin24.6.0`、コミット `5045d0056413266e57c625dcd7c365b10e377c52`。macOS 27.2.1 で実行した。子の環境は `PATH=/usr/bin:/bin:/usr/sbin:/sbin`、`TMPDIR` と `LC_ALL=C`。この PATH で `cargo`・`rustc`・`lake`・`lean`・`elan` は見つからず、照会のハッシュに使う `sha256sum` は見つかった。

`file` は Lean 実行ファイルを `Mach-O 64-bit executable arm64` と報告した。 `otool -L` の依存は `/usr/lib/libc++.dylib` と `/usr/lib/libSystem.B.dylib`。 `otool -l` に `LC_RPATH` はなく、`LC_BUILD_VERSION` の `minos` と `sdk` は 99.0 であった。配布先の下限 OS は未確認である。実行ファイルの実機検査は上記の OS で行った。

| 実行ファイル | バイト数 | SHA-256 |
|---|---:|---|
| `benitoite`（機能付き、dev） | 135,406,232 | `4937369bea2ed5be61fc77c61002657db8fd6ff8b131ee63bf28a278957d7c99` |
| `surfaceCheck` | 160,524,144 | `d70958a0b07404b8a2dca41c01be80cf412efe4ed9d40ddc9eaf08087c82e754` |

### 二 OS の配布先への引き渡し

1. 対象 OS・アーキテクチャごとに固定した版で `cargo build -p benitoite --features formal-exchange --bin benitoite` を実行する。別のビルド構成を配布する場合は、その構成で検査する。 `formal/` でロック用のラッパーを通して `lake build surfaceCheck` を行う。 `rustc --version --verbose`、`cargo --version`、`lean --version`、対象 OS と、二つの成果物のサイズ・SHA-256 を控える。
2. 受け入れる最古の macOS または Linux の環境へ二つの成果物をコピーし、`benitoite` と `surfaceCheck` の名前で隣に配置する。検査台本と範囲外の固定入力はリポジトリ内の相対位置を保つ。台本の実行には Python 3.9 以降と OS の検査用コマンドを使う。 Rust・Lean のツールチェーンを導入していない環境で `python3 -B <R50.21>/check_distribution.py <benitoite> <surfaceCheck>` を実行し、出力の全 10 例と二つのハッシュを確認する。
3. Linux では台本が出す `readelf -d`、`readelf -l`、`readelf --version-info` と `ldd` を確認する。 `NEEDED` が対象 OS の標準ライブラリだけを指し、`RPATH`・`RUNPATH` がなく、ELF インタプリタと各ライブラリが対象 OS のシステム領域へ解決されることを確認する。GLIBC・GLIBCXX 等の要求版を実行した最古の OS とともに記録する。Lean の動的ランタイムや対象 OS 外の依存があればリンクを直し、同じ検査を行う。
4. macOS では `otool -L` と `otool -l` を読み、動的依存の実体と `LC_RPATH` の有無、下限 OS を確認する。ツールチェーンを入れていない配布先での実 CLI は取りまとめの確認に残す。

## 局所検査

Cargo には `CARGO_TARGET_DIR=<共有のビルドの領域>`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` を指定した。

| コマンド | 終了と出力の行 |
|---|---|
| `cargo build -p benitoite --all-targets` | 0。 ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 43.51s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。 `cargo clippy: No issues found` |
| `cargo fmt --all -- --check` | 0。出力 0 バイト |
| `cargo build -p benitoite --all-targets --features formal-exchange` | 0。 ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 04s`` |
| `cargo clippy -p benitoite --all-targets --features formal-exchange -- -D warnings` | 0。 `cargo clippy: No issues found` |
| `cargo test -p benitoite --test cli_process` | 0。 `46 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --lib exchange_tests` | 0。 `15 passed; 0 failed; 1 ignored; 2158 filtered out` |
| `cargo test -p benitoite --features formal-exchange --test desugar_export -- --test-threads=1` | 0。 `95 passed; 0 failed; 3 ignored` |
| `cargo test -p benitoite --features formal-exchange --test desugar_export <完全名> -- --exact` | `export_connection_examples`、`scope_tables::at_entry::exports_at_entry_comparison`、`named::export_named_calls_smoke` はいずれも終了 0、`1 passed; 0 failed; 0 ignored; 97 filtered out`。書き出し先に専用の `BENITOITE_DESUGAR_DIFF_DIR` を指定した |
| `cargo test -p benitoite --features formal-exchange --test coverage_export` | 0。 `5 passed; 0 failed; 1 ignored` |
| `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 0。 `4 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --lib` | 101。 `2134 passed; 6 failed; 34 ignored`。失敗 6 件は下記の sandbox の既知の失敗 |

lib 全件の失敗はすべて `runtime::io::http::tests` のローカルソケットで `Operation not permitted (os error 1)` が出た。sandbox の既知の失敗は次の 6 件である。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

### 採取資料の照合値

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| 配布台本の出力 | 1,333 | `7f5ffa6d0965f31c8e58adaf2a1bd020432e7c10568c5b10c0eed0b86c34f683` |
| 固定入力の CLI 出力 | 28,527,181 | `954a0abd3e5201aea2149e977e5dbd91d040a38625b4453b6a1e9bb482703f2a` |
| F-LOCAL の照会・応答・判定の照合出力 | 1,285 | `ee4b443d630c42fd89eda7ad371648a6a122b680650ea1a3cd4ab96c68377d52` |
| 最終の書き出し差分 | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| 書き出しの局所試験 | 6,225 | `22a338ffdc84031645efbbaed87c2e77ab22bec8bac31235334caac0fb6cbe6a` |
| lib 全件 | 199,251 | `c697faed0b9729cfc15ebaf5dedde74d1c47d93ef029ebc942a86c45bd3e514a` |

書き出し 199 ファイルの一覧も、UTF-8 の相対パスのバイト列、NUL、ファイルの SHA-256 の 32 バイトをパス順に連結して照合した。基準・変更後とも一覧の SHA-256 は `2b8dc763f7591e4ab9d02d1dac7123a1b9ef1ab1b5f504b4c49e5e48631389c0` であった。

`python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` は未実施。生成元の表層の推論・検査に差分はない。全件の書き出し、`scripts/check.sh --level work`、F-CONN、別機での実行と承認の照合は未実施であり、取りまとめの割り当てである。

## test-audit の作成時の関門

| 対象 | 観察する振る舞い | 捕まえる退行 | 既存の検査との関係 | 本番の差し込み口 |
|---|---|---|---|---|
| `check_distribution.py` の受理、Rust の拒否、範囲外、実行ファイル不在 | 機能付き実 CLI の終了、通常の Rust 診断、Lean 判定、範囲外の組込み名 | 配布先の隣の実行ファイルを見失う、Rust が拒否した後に Lean を実行する、範囲外を受理とする | 群 E は試験の書き出しから Lean を起動する。配布された CLI が行う探索と用意を通らない | なし。利用者向けの CLI を実行する |
| 同台本の版不一致、破損、基準の改変、Lean の拒否 | 実読者の版・構文・型の拒否と CLI の分類、文書ハッシュを照合 | 旧版や報告対象の食い違いを受理する、実入口の拒否位置を失う | 読者の負例は Rust CLI からの終了・報告の伝播を検査しない | なし。既定の同梱物と明示する `--lean-bin` を使う。拒否伝播の対照だけはテスト側で元資料のハッシュを付け、変更した資料を拒否した実入口の段・位置・理由を渡す |
| 同台本の報告欠落と打切り | 終了 0 だけの子を失敗とし、応答しない子を打ち切る | 報告なしを受理する、応答のない実行を拒否に数える | 群 E の停止の検査は Python の実行器が持つ上限を通る | なし。外部の子実行ファイルだけを置き換える |
| 既存の書き出し試験での `Result` の取り出し | 各交換と期待値、および否定例の panic | 試験の失敗が正常値として通る、JSON に `Result` 自体を直列化する | 元の試験が守る欄・負例をそのまま使い、接続・At・名前付き呼び出しの成果物も基準と照合する | なし。元の各書き出しを呼ぶ |

## 計画との差と申し送り

共用する書き出し器の署名変更は、初回停止後に取りまとめの了承を得た。局所試験の途中で `Result` を直接 JSON に出した構築器の型と、試験での閉じた型・効果の読み出しを修正した。 `desugar_export` の並列起動では共有出力先の `x.wasm` が衝突し、`exports_deep_external_paths` が E1012・E1006 で失敗した。新しい出力先の直列起動では成功した。これは群 D の記録にある既知の並列実行時の衝突と同じである。 [群 D の記録](../r50.15/results.md)

`git diff --check` は終了 0。指定の抽出は 0 行であった。新規の二つの Rust 実装ファイルにも同じパターンを直接適用し、該当する行は 0 行であった。

```sh
git diff 1a3622656c225127beddd9af36214acb37271208 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

未処置の P1 候補は今回の入力からは得ていない。Linux・ツールチェーン未導入の macOS での配布検査、work、段末のレビュー、F-CONN を取りまとめへ渡す。段末のレビューと処置の確認を F-CONN より前に行う。採取した一時資料は削除した。 [段末レビューの決定](../../README.md)

## 作業末の work（取りまとめ）

基準は `1a3622656c225127beddd9af36214acb37271208`（群 E の受け入れ）。手元の sandbox の外で実行した。先に同じ指定の `--dry-run` で選択を確かめた。取りまとめが本番のソース（`crates/benitoite/src`）の差分を読み、既定の構成の振る舞いが変わらないこと（CLI の入口を `main_with` に分けただけで、`formal-check` は機能 `formal-exchange` のときだけ有効）を確かめた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 1a3622656c225127beddd9af36214acb37271208 --test desugar_export --test coverage_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally |
| 終了状態と時間 | 終了 0、外側の時間 179 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored`（sandbox で失敗した HTTP の 6 件も通った） |
| 統合試験 | `coverage_export` 5 passed（1 ignored）、`desugar_export` 95 passed（3 ignored）。失敗 0 |
| 記録 | 生のログ 210,003 バイト、SHA-256 `aa51cd452edc9ff8e1e2977c68cb98cebdd941376431ef33b7e255c941e8ef03` |

Linux の動的依存と実 CLI、ツールチェーンの無い macOS での配布の検査は、取りまとめが割り当てる（別機の利用を含めて段末のレビューの前に諮る）。

## レビューの処置

群 F の候補 `1653b0095c1375a2d6ada04e163d371e9e04c694` 上で、[RV-R50.21](../../reviews/RV-R50.21.md) を処置した。

| 所見 | 処置 |
|---|---|
| 中-1 | `catalog_identity::manifest` が解析した `Value` を返すようにした。 `catalog::export` は一入力ごとに一度解析し、型の正規名付けと不透明型の走査では同じ値を借りる。試験側も大域状態を持たない。署名を変えた補助関数は `manifest`、`catalog_names`、`standard_data_names`、`opaque_applications`。 `coverage_export` は借用元のカタログを束縛してから読んでいる |
| 中-2・軽-5 | CLI の使用法、診断・報告の文言を `formal_check::text` と `cycle::text` に移した。Lean の理由と照合する定数は `SurfaceCheck/Main.lean`、`Exchange/ProofRecheck.lean`、`Exchange/ProofQueries.lean` の対応箇所を注記した。機能付きのヘルプは既定のヘルプに一節を追加する |
| 中-3 | 基準 `1a3622656` と変更後で全件の採取を実行した。照合で差が出たため、原因を分けて停止した |
| 中-4 | Linux のシステム領域に `/usr/lib64`・`/lib64` を加えた。 `readelf -l` の `PT_INTERP` が一つあり、その実体と `ldd` の各依存の実体がシステム領域にあることを検査する。合成情報の試験で、`/lib64` から `/usr/lib64` への解決を通し、`/opt/lean/lib64` のインタプリタ、`/usr/lib64-copy` の依存、インタプリタの重複を拒否した |
| 中-5 | 配布の実行時依存として PATH 上の `sha256sum` を明記した。実 `surfaceCheck` がハッシュの計算に失敗した場合は `environmentFailure`、終了 1 とする。macOS の開発環境で PATH を空のディレクトリだけにした対照は、Lean の stderr に `process 'sha256sum' exited with code 255`、CLI に `missing-sha256sum: exit=1 rust=accepted lean=environmentFailure` が出た。照会・応答 0 件で、受理・一致には数えない |
| 軽-1 | Rust が範囲外を判定した場合は `lean.status=notRun`、`lean.detail.source=rust`、`lean.detail.scope=outside` を返す。Lean の読者が実際に範囲外として断ったときは `lean.status=outside` を返す |
| 軽-2 | Rust の書き出し失敗は `lean.status=notRun`、`lean.detail.source=rustExport`、終了 3。一時領域の作成・入力ファイルの保存・一時領域の削除の失敗は `hostFailure`、終了 1。Lean の初回の準備失敗は `preparationFailed`、終了 1 |
| 軽-3 | `main.bnt` のないディレクトリでは通常の `check` と同じ使用法エラーを標準エラー出力に出す。静的検査の内部エラーでは通常の内部診断関数を使い、段とメインのスレッドの別を渡す |
| 軽-4 | `cli_process::formal_check::formal_check_reports_scope_host_and_reader_failures` を機能付き Unix の統合試験に加えた。ヘルプ、入口の診断、範囲外で子を起動しないこと、ホストと読者の失敗の区別、報告のない終了 0 を検査する |
| 軽-6 | 配布台本に `connection-proof.bnt` と単位値を返す `main` の組を加えた。作業環境の実 CLI で、照会 6、応答 6、`stage=rechecked`、`result={"ok":true}`、終了 0 を確認した |
| 軽-7 | 1 起動 60 秒の上限を使う。遅い配布先と大きい入力の未完了は R50.20 への引き渡しに記す |
| 中-6 | Linux とツールチェーン未導入の macOS での配布確認は未実施。手順と台本を取りまとめへ渡す |

| 配布の実行時依存 | 用途 | 確認した解決先 |
|---|---|---|
| PATH 上の `sha256sum` | `surfaceCheck` の `ProofQueries.digest` が資料の SHA-256 を求める | macOS 27.2.1 の作業環境で `/sbin/sha256sum`。Linux は未実施 |

`StandardSource.lean` がカタログの SHA-256 を照合する起動は Lean のビルド時の依存である。台本の確認はツールチェーンを PATH から外した作業環境で行った。

### 全件の書き出しの照合

前回の全 corpus 424.70 秒から、二版の全 corpus を約 14 分、そのほかの書き出しを含む採取を 15〜20 分と見積もった。ビルドは別に計った。両版を `git archive | tar -x` で順に同じ専用ディレクトリへ展開し、候補版にはこの処置の未コミットの Rust 差分を重ねた。Cargo は共有のビルド領域、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` を使った。下記の統合試験は `CARGO_PROFILE_TEST_OPT_LEVEL=1` として、両版で各一度採取した。

```sh
cargo test -p benitoite --features formal-exchange --test desugar_export --test coverage_export --no-run
cargo test -p benitoite --features formal-exchange --test desugar_export export_desugar_corpus -- --exact --ignored --nocapture
cargo test -p benitoite --features formal-exchange --test desugar_export -- --include-ignored --skip export_desugar_corpus --test-threads=1 --nocapture
cargo test -p benitoite --features formal-exchange --test coverage_export -- --include-ignored --test-threads=1 --nocapture
```

`BENITOITE_DESUGAR_DIFF_DIR`、`BENITOITE_COVERAGE_DIFF_DIR`、`BENITOITE_RESOURCE_TRACE_DIR` は専用の出力先とした。標準本体は試験が出力したプロセス番号付きのディレクトリを、照合では両版とも同じ相対名とした。資源は既定の test プロファイルで `cargo test -p benitoite --lib` の `resource_trace_file_`、`runtime::io::http::tests::exchange_respond_twice_and_releasing_checks_precede_socket_access -- --exact`、`with_failed_writer_reports_release_failure_unless_explicitly_closed` を実行した。全体予算用は `python3 -B scripts/check/generate-budget.py <出力先>` と `BENITOITE_AT_ENTRY_SOURCES=<出力先>` 付きの `scope_tables::at_entry::exports_at_entry_comparison -- --exact` を両版で実行した。

両版とも全 corpus の試験は終了 0 で、`1414 exported, 0 out of scope, 418 excluded (check error); 1832 inputs` を出した。生成ソースは `random-0.bnt` から `random-999.bnt` までの 1,000 ファイルで、すべてバイト一致した。残りの `desugar_export` は両版とも `97 passed; 0 failed; 0 ignored; 1 filtered out`、`coverage_export` は `6 passed; 0 failed; 0 ignored`。資源の三つの起動では 2 件、1 件、1 件、全体予算用の At は 1 件成功した。

| コマンドの外側時間 | 基準 | 変更後 |
|---|---:|---:|
| 最適化した書き出し試験のビルド | 64.29 秒 | 71.61 秒 |
| 全 corpus の採取 | 353.87 秒 | 446.63 秒 |
| 全 corpus を除く `desugar_export` | 23.12 秒 | 24.96 秒 |
| `coverage_export` | 5.31 秒 | 4.40 秒 |

全 corpus の採取は基準に比べて外側時間が 92.76 秒（26.2%）、ユーザー CPU 時間が 71.65 秒増えた。変更後の採取中は作業木側の局所検査も実行した。比較には R50.21 の書き出し器の変更も含まれる。カタログの再解析だけに要した時間の測定は未実施。

照合した書き出し資料は各版 1,755 ファイルで、1,750 ファイルがバイト一致した。これには全 corpus の五つの区間資料、生成ソース 1,000 ファイル、網羅性用の独立資料、資源の三文書、全体予算用の At が含まれる。基準を保存した macOS の `tar` は AppleDouble を 1,885 件付けた。アーカイブ内の署名を確認して資料と区別した。照合は終了 1 で、残る 5 ファイルの差は次の二つである。

1. `standard-bodies/catalog-capture.json` は書き出し器の退行である。 `catalog.rs` の `capture` が `alias_declaration` と `declared_bindings` の戻り値を直接 JSON に渡すため、`aliases[0]` と `bindings` にそれぞれ `{"Ok": ...}` が付いた。 `bindings` は 1,027 件、`aliases` は 1 件。二つの内側の値と残りの欄が基準と一致することを診断のために確認した。採取したファイルのバイト列は異なる。
2. `named-programs-{corpus,builtins,stdlib,coverage}.json` の四文書は採取先の衝突である。基準では全 corpus の後に `named::export_general_named_programs` が同じ `BENITOITE_DESUGAR_DIFF_DIR` へ同名の 9 入力を書いた。変更後は全 corpus を最後に採ったため、1,832 入力を扱った起動の四文書である。基準の全 corpus の四文書と、変更後の短い名前付き試験の四文書のバイト照合は未実施。

| 採取資料 | 基準のバイト数 | 基準の SHA-256 | 変更後のバイト数 | 変更後の SHA-256 |
|---|---:|---|---:|---|
| `desugar/named-programs-stdlib.json` | 189,666 | `56e5289b17032be06d74c6536b076f7b9623b98ea6a5daa5796b3e6cd4fe18bd` | 31,597,559 | `e6028203f4a2d1885d690430e4335df9e462d01625e9db88c88a5b7083a72022` |
| `desugar/named-programs-builtins.json` | 15,131 | `f14332d77d94985e368c3f56f9d654286bf521c0a502d649b1af65b54490b3f8` | 6,149,343 | `e7898358be72edb8b184d66129661559c386cd279c3ad5ea72db3b3de2390f39` |
| `desugar/named-programs-coverage.json` | 3,375 | `3208812ccf81d9c1608b8f6875b649d1defe9b61efc5b373ab72ca30a32f2d09` | 11,308,507 | `2a6d83f02517cef6717ea83f834c52192ab6518249ca5c95f6104ba0b78a3276` |
| `desugar/named-programs-corpus.json` | 159,272 | `514869416131e2d0bac107b6d28e252810eaec6450a27cba81260c603ca8d87e` | 349,716,790 | `7df2f9b8dea908ebdd59c5eeaaa4f5fa174e0acee5498b2f40a86f5b64be3aef` |
| `standard-bodies/catalog-capture.json` | 470,807 | `fde2fe12f43e5ef3e5faa809c4f0cabd78a5b4822e3078266995e675bc04853c` | 470,821 | `f64bbd6b61ec0e755fd68556a0744ac242e22d8456e9ac4c678161fcf08aa699` |

照合したファイルの相対パス、NUL、各 SHA-256 の 32 バイトをパス順につないだ一覧の SHA-256 は、基準が `bb47a4ac37a0ab7a4a00031fcf4f7cda977a5fdf826647b5fe67da4a81c8b462`、変更後が `fce5532ba8afeace3c86db8245c0db2526c214a10e900debc35ffcecc60a8025`。比較した資料の合計はそれぞれ 2,731,268,908 バイトと 3,129,673,677 バイトである。

### 局所検査

| コマンド | 終了と結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 0、50.08 秒 |
| `cargo build -p benitoite --all-targets --features formal-exchange` | 0、21.65 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、19.20 秒 |
| `cargo clippy -p benitoite --all-targets --features formal-exchange -- -D warnings` | 0、19.68 秒 |
| `cargo fmt --all -- --check` | 0、差分なし |
| `cargo test -p benitoite --test cli_process` | 0、`46 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --features formal-exchange --test cli_process` | 0、`47 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --lib exchange_tests` | 0、`15 passed; 0 failed; 1 ignored; 2158 filtered out` |
| `cargo test -p benitoite --lib` | 101、`2134 passed; 6 failed; 34 ignored`。失敗は前掲の HTTP 6 件で、いずれも `Operation not permitted` の sandbox の既知の失敗 |
| `python3 -B <R50.21>/test_check_distribution.py` | 0、`Ran 1 test`、`OK` |
| `python3 -B <R50.21>/check_distribution.py <機能付き benitoite> <surfaceCheck>` | 0、作業環境の macOS で 12 例。照会付きの受理とハッシュコマンド不在を含む。 `stopped: exit=1 rust=accepted lean=stopped` |

機能付きの CLI 試験の初回は、基準のアーカイブのビルドと重なって共有の `debug/benitoite` を別のビルドが差し替えた。ヘルプの件数は 0、既存の三つの試験で版の `commit` が `null` になった。アーカイブ側のビルドと実 CLI の起動を直列にし、上表の結果を得た。処置前の機能付き実行ファイルでも、範囲外が `outside`、一時領域の欠如が `preparationFailed`、入口の診断が標準エラー 0 バイトになることを確認した。

既定機能の `benitoite --help` に `formal-check` は 0 行。 `git diff --check` は終了 0。群 F の候補からの Rust 本体の追加行を指定の `unwrap`・`expect`・数値の `as` のパターンで抽出した結果は 0 行。作業末の work、F-CONN、他 OS の実行は未実施である。

### test-audit の作成時の関門

| 対象 | 観察する契約 | 捕まえる退行 | 既存の検査が届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| 機能付き `cli_process` の追加試験 | 実 CLI の報告・終了・診断と子の起動 | Rust の範囲外を Lean の判定にする、一時領域の失敗を Lean の準備失敗とする、報告のない終了 0 を受理する、入口の診断を落とす | 群 E は Rust CLI を介して Lean の子を起動しない。配布台本は Cargo の統合試験で起動しない | なし。機能付き実 CLI を使い、外部の読者だけを置き換える |
| `test_check_distribution.py` | ELF 読み取り結果に対する配布台本の許否 | RHEL 系の標準パスを拒否する、標準領域に似た外側のパスや別のインタプリタを通す | 作業環境は macOS であり、従来の配布台本に Linux 出力の対照がない | なし。固定の `readelf`・`ldd` の出力を使い、ファイル解決だけを置く |
| 配布台本の照会とハッシュコマンドの対照 | 実 `surfaceCheck` の再検査と実行依存の失敗が CLI に届くこと | 照会のない入口だけを通す、`sha256sum` の欠如を Lean の資料拒否や成功に数える | 従来の配布台本の受理例は照会 0 件。ハッシュコマンドのない環境での分類を扱わない | なし。同じ二つの実行ファイルを使い、対照では子の PATH からコマンドを外す |

### 申し送り

中-3 は差分の原因を特定した時点で止めた。標準カタログの採取の二箇所では試験側で `Result` を取り出す処置が要る。全 corpus と短い名前付き試験は別々の出力先で再採取して照合する。既存の二版の全 corpus は各一度実行した。原因の確認後の再採取・ソース修正は未実施である。

R50.20 には、比較の 60 秒上限に達した入力の判定と、一致未確認の四文書を引き渡す。Linux とツールチェーン未導入の macOS での配布検査は取りまとめの割り当てである。一時のソース、採取資料、ログを削除した。

| 採取ログ | バイト数 | SHA-256 |
|---|---:|---|
| 基準の全 corpus | 773 | `c5432fd9242dd1697f8746f2178e0f98b1b1126524a4c5b1e8b4e4da6c7b551b` |
| 変更後の全 corpus | 773 | `62fc46f989930edfefd2daba5a3e40283d7d87a550f5c68d1c9629e42a212f91` |
| ファイルの照合 | 3,714 | `fc60d50953fec201aa06ac58fd2ffc6a5e0f6fea6cf9dea734d8b9b3b14d829b` |
| 作業環境の配布台本 | 1,489 | `69c6f16cf8a05ff37ab04464acb3446c85499df1970c88328cd0c00cb5ef1318` |
| lib 全件 | 199,285 | `4664d50c7392844075471c9cabde400d877cdbe4ae39e2708dafe18c31353b40` |

### 中-3 の再照合

群 F の候補 `1653b0095c1375a2d6ada04e163d371e9e04c694` に前節の処置を重ねた作業木で続けた。 `catalog.rs` の `capture` は、別名と束縛の `Result` を試験側の `expect` で取り出し、`Vec<Value>` を JSON に渡す。 `exchange.rs` の `exchange::export_standard_bodies` に、書き出した `catalog-capture.json` の束縛と別名が空でない配列であり、各別名が型の本体を持つことを確かめる検査を足した。修正前の同じ試験は終了 101、`catalog bindings must be an array: "invalid exchange array: bindings"` で失敗した。

書き出し器の `json!`、`serde_json::to_*`、`Serialize` 実装とその呼び出しを `git grep -n -E` で列挙した。 `cargo rustc -p benitoite --features formal-exchange` の `--test desugar_export`、`--test coverage_export`、`--lib` にそれぞれ `-- --emit=mir=<一時資料>` を指定し、展開後の直列化への型引数も検査した。 `desugar_export` は 2,414 呼び出しで、`Result` を含む引数が修正前の 2 件から修正後の 0 件になった。 `coverage_export` の 195 呼び出しと、機能付きライブラリの `formal_check` の 70 呼び出しにも該当しない。 `Option` を含む計 40 件は、ガード、定義の所属、範囲・予算の観測、報告の理由など、不在を `null` で表す欄である。関係する欄の定義と呼び出しを照合し、新たに抽出が必要な箇所は得られなかった。

test-audit の関門を通した検査は `exchange::export_standard_bodies` である。守る契約は標準カタログの採取資料の配列と型本体の形。書き出し補助の `Result` の直列化で、配列や別名の行を包む退行を捕まえる。従来の同試験は採取の成功と標準本体を確かめるが、出力したカタログの欄を読まなかった。書き出したファイルを直接読み、本番の差し込み口は設けていない。

全 corpus の採取は前回の 353.87 秒と 446.63 秒から二版で約 14 分、短い試験を含む採取全体を 14〜17 分と見積もった。基準 `1a3622656` と群 F の候補を順に `git archive | tar -x` で作業木の `target/` 内の同じ場所に展開した。候補には当該作業木の Rust 差分を重ねた。Cargo には前節の共有ビルド先と `CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true`、採取時の `CARGO_PROFILE_TEST_OPT_LEVEL=1` を指定した。 `BENITOITE_DESUGAR_DIFF_DIR` を全 corpus と短い名前付き試験で別々にした。標準カタログの資料は `export_standard_bodies` が出力したディレクトリから読んだ。

```sh
cargo test -p benitoite --features formal-exchange --test desugar_export --no-run
BENITOITE_DESUGAR_DIFF_DIR=<短い試験の出力先> cargo test -p benitoite --features formal-exchange --test desugar_export named::export_general_named_programs -- --exact --nocapture
cargo test -p benitoite --features formal-exchange --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture
BENITOITE_DESUGAR_DIFF_DIR=<全 corpus の出力先> cargo test -p benitoite --features formal-exchange --test desugar_export export_desugar_corpus -- --exact --ignored --nocapture
```

各版で三つの書き出しを一度ずつ実行した。いずれも終了 0、`1 passed; 0 failed; 0 ignored; 97 filtered out`。全 corpus は両版とも `1414 exported, 0 out of scope, 418 excluded (check error); 1832 inputs`。短い名前付き試験の四文書は両版とも各 9 入力である。

| コマンドの外側時間 | 基準 | 変更後 |
|---|---:|---:|
| 最適化した書き出し試験のビルド | 62.40 秒 | 70.44 秒 |
| 全 corpus の書き出し | 376.47 秒 | 364.21 秒 |
| 短い名前付き試験の書き出し | 1.02 秒 | 1.26 秒 |
| 標準本体とカタログの書き出し | 0.40 秒 | 0.43 秒 |

全 corpus の二回の採取は計 740.68 秒。全 corpus の 1,009 ファイル、短い名前付き試験の 4 ファイル、標準本体とカタログの 7 ファイルはすべてバイト一致し、照合は終了 0。全 corpus の 1,009 ファイルには生成ソース 1,000 件と区間の資料 5 件を含む。両版の合計は各 2,860,797,787 バイト。相対パス、NUL、各 SHA-256 の 32 バイトをパス順につないだ一覧の SHA-256 は、両版とも `d038f6832adeb326fc4fcdd9b1a7bf73e3b481972fd9587c73c516e39e595178`。

| 一致した資料 | バイト数 | 両版の SHA-256 |
|---|---:|---|
| 全 corpusの `named-programs-builtins.json` | 6,149,343 | `e7898358be72edb8b184d66129661559c386cd279c3ad5ea72db3b3de2390f39` |
| 全 corpusの `named-programs-corpus.json` | 349,716,802 | `904381688b3f98a301a7918b0e3ee1ec56c226a12b5a3ab5bf30ec048d329912` |
| 全 corpusの `named-programs-coverage.json` | 11,308,507 | `2a6d83f02517cef6717ea83f834c52192ab6518249ca5c95f6104ba0b78a3276` |
| 全 corpusの `named-programs-stdlib.json` | 31,597,559 | `e6028203f4a2d1885d690430e4335df9e462d01625e9db88c88a5b7083a72022` |
| 短い名前付き試験の `named-programs-builtins.json` | 15,131 | `f14332d77d94985e368c3f56f9d654286bf521c0a502d649b1af65b54490b3f8` |
| 短い名前付き試験の `named-programs-corpus.json` | 159,272 | `514869416131e2d0bac107b6d28e252810eaec6450a27cba81260c603ca8d87e` |
| 短い名前付き試験の `named-programs-coverage.json` | 3,375 | `3208812ccf81d9c1608b8f6875b649d1defe9b61efc5b373ab72ca30a32f2d09` |
| 短い名前付き試験の `named-programs-stdlib.json` | 189,666 | `56e5289b17032be06d74c6536b076f7b9623b98ea6a5daa5796b3e6cd4fe18bd` |
| 標準本体の `catalog-capture.json` | 470,807 | `fde2fe12f43e5ef3e5faa809c4f0cabd78a5b4822e3078266995e675bc04853c` |

| 採取ログ | バイト数 | SHA-256 |
|---|---:|---|
| 修正前の退行試験 | 1,295 | `10243791708470208ddff6383e0d0509047cbf05851e1bb85cb7f7be25b5db2b` |
| 直列化する型の照合 | 8,370 | `c794ce6d56422faed22dd9d2ce8267bbc7b653db4f8f3601adc69c855209de5d` |
| 基準の全 corpus | 766 | `a11c8ad9a8e6272f279cac8d915bddcc46e987fd95f038cf7ba853c995bc0631` |
| 変更後の全 corpus | 766 | `c54e83be92beb1258e746d252910207279ae590762d7c4517b3d324d0a322dfe` |
| バイト照合 | 1,317 | `0459add7cd6e27a678208a88a8e4be24b9104579332335ed445cffc9c0e03553` |

| 局所検査 | 終了と結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 0、43.19 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、17.18 秒 |
| `cargo build -p benitoite --all-targets --features formal-exchange` | 0、55.29 秒 |
| `cargo clippy -p benitoite --all-targets --features formal-exchange -- -D warnings` | 0、19.40 秒 |
| `cargo fmt --all -- --check` | 0、差分なし |
| `cargo test -p benitoite --test cli_process` | 0、`46 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --features formal-exchange --test cli_process` | 0、`47 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --features formal-exchange --test coverage_export` | 0、`5 passed; 0 failed; 1 ignored` |
| `cargo test -p benitoite --lib exchange_tests` | 0、`15 passed; 0 failed; 1 ignored; 2158 filtered out` |
| `cargo test -p benitoite --lib` | 101、`2134 passed; 6 failed; 34 ignored`。失敗は前掲の HTTP 6 件で、sandbox の既知の失敗 |

`git diff --check` は終了 0。work、F-CONN、配布先での実機検査は未実施。

中-3 の二つの残件を閉じた。一時のソースの写し、採取資料、型の資料、ログを削除した。

## レビューの処置の後の work（取りまとめ）

基準は `1653b0095c1375a2d6ada04e163d371e9e04c694`（群 F の候補に R50.21 のレビューを置いた版）。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 1653b0095c1375a2d6ada04e163d371e9e04c694 --test desugar_export --test coverage_export --test cli_process` は fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally を選び、終了 0、外側の時間 194 秒。lib `2140 passed; 0 failed; 34 ignored`、`cli_process` 46・`coverage_export` 5・`desugar_export` 95 が成功、失敗 0。ログ 213,376 バイト、SHA-256 `cc6de325ea3eb7ff63fb0d18fec6dff06e621d6760be4c1a7605897365992acb`。Linux の配布の検査は、設計者の指示で推論サーバ（Debian 13、x86-64）で取りまとめが行う。

## Linux の配布の検査（取りまとめ、推論サーバ）

設計者の指示（2026-11-24）で、別機の推論サーバ（Debian GNU/Linux 13、x86-64、GLIBC 2.41）で行った。群 F の候補 `bf40e8e67`（`formal/` は `1653b0095` と同じ）を送り、`nice -n 10 lake build`（2,753 ジョブ、2,662 秒、終了 0、`sorry` 0）と `nice -n 10 cargo build -p benitoite --features formal-exchange --bin benitoite`（63 秒、終了 0）でビルドした。版は rustc 1.98.1（48a229cea）、cargo 1.98.1、Lean 4.34.1（5045d0056）。二つの実行ファイルを別の置き場へ `benitoite`・`surfaceCheck` の名前で写し、`env -i HOME=<一時> PATH=/usr/bin:/bin:/usr/sbin:/sbin LANG=C.UTF-8 /usr/bin/python3 -B <R50.21>/check_distribution.py <benitoite> <surfaceCheck>` を実行した。

| 項目 | 結果 |
|---|---|
| 終了と時間 | 終了 0、75 秒 |
| 実行ファイル | `benitoite`（機能付き、dev）673,578,824 バイト、SHA-256 `d602ba120a21cb9d430bef8cc064e8a0313fcade8eec50d1bede1bf5d84f26bf`。`surfaceCheck` 211,046,600 バイト、SHA-256 `b36489dde708c3d1ad7b9d39f483ec072815b9f34f8a7bfc6486ec65bce584eb` |
| 12 例 | `accepted`・`rechecked` は両側受理（終了 0）。`missing-sha256sum` は `lean=environmentFailure`（終了 1）。`rust-rejected` は `lean=notRun`（終了 2）。`outside` は `lean=notRun`、`missing` は `leanExecutableMissing`、`stale-corpus` は `versionMismatch`、`broken-corpus` は `preparationFailed`、`changed-basis`・`no-report` は `toolFailure`、`lean-rejected` は `rejected`、`stopped` は `stopped`（いずれも終了 1）。受理や一致に数えた失敗は無い |
| ELF の依存 | `surfaceCheck` の `NEEDED` は `libc.so.6`・`libm.so.6`・`libdl.so.2`・`libpthread.so.0`・`librt.so.1`・`ld-linux-x86-64.so.2` だけで、`RPATH`・`RUNPATH` は無く、インタプリタは `/lib64/ld-linux-x86-64.so.2`。`benitoite` の `ldd` は `libgcc_s.so.1`・`libc.so.6`・インタプリタだけ。全てがシステムの領域（`/lib/x86_64-linux-gnu`・`/lib64`）へ解決した |
| 要求する GLIBC の最新の版 | `benitoite` は GLIBC_2.39、`surfaceCheck` は GLIBC_2.17 |
| 記録 | 台本の出力 13,866 バイト、SHA-256 `8bdeaafbda9bfb5714ac391c6d434d5f62f3f428f9ac2a77ffa0ba195d6247b4` |

制約: 推論サーバにはコンテナの仕組みが無く、ツールチェーンを入れていない機械では試していない。Rust と Lean のツールチェーンはホームの下にあるが、検査は PATH をシステムの領域だけにし、ELF の依存と `RPATH`・`RUNPATH` が無いことでツールチェーンへ届かないことを確かめた。macOS は手元で、PATH からツールチェーンを外した 10 例と `otool -L` で確かめた（上の節）。ツールチェーンの無い macOS の機械での実 CLI は、システムの変更（新しい利用者の作成など）を要するので行わない（取りまとめの判断）。

RV-R50.21 の処置の確認（[RV-R50.21-check](../../reviews/RV-R50.21-check.md)、可）の軽-A（Debian での `environmentFailure`）は上の `missing-sha256sum` で確かめた。`cli_process` に偽の子の例を足す件と、軽-B（退行の試験が ignored の中にあり check-formal だけで走る）は R50.20 へ渡す。
