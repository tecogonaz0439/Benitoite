# R40.27 再棚卸しの表と義務の閉鎖 の結果

2026-11-20。担当は Claude（Opus 5.5 のサブエージェント）。作業木は `<repo>`、ブランチは `m014/r40.e`、基準 B_WORK と HEAD はともに `c12350057356a5eb90f9c3b0db570250980c42c0` である。git の書き込み操作は行っていない。

**結果**: 表（[inventory-final.md](inventory-final.md)）の全行に完全名か残る段を書き、引いた完全名160件（cargo）と16件（test_derive.py）の存在と成功を確かめた。ただし O067 の完了の判定に含まれる `test_derive.py` の全件は **67件中1件が失敗する**（第5節）。原因は R40.24 の例の変更で、直すには既存の試験の期待を変える必要があるので、補足12に従い直さずに止めて取りまとめへ返す。表の O067 の行は「未完」と書いた。

## 1. 変えたファイル

| ファイル | 内容 | 触ってよい根拠 |
|---|---|---|
| `r40/r40.27/inventory-final.md`（新規） | 再棚卸しの表 | 単位の触るファイル |
| `r40/r40.27/results.md`（新規） | 本書 | 同上 |
| `r40/r40.27/list-cited.txt`・`exact.log`・`test_derive.log`・`examples.log`（新規） | `--list` の出力のうち引いた完全名の行、`--exact` の出力の行、test_derive.py の全件の出力、例のコマンドの出力（手元の絶対パスは `<repo>`・`<tmp>` に置き換えた） | 同上 |
| `r40/r40.27/probes/l15-length.bnt`・`l15-member.bnt`（新規） | DET-L15 の実行の探りの入力 | 同上 |
| `r40/r40.30/results.md`〜`r40.33/results.md` | 末尾に「証明書付きで Lean が受理する形」の節（RV-R40.DF 軽-1） | 補足24 |
| `r40/r40.31/results.md` | 末尾に pos_effect の根拠と行の名前の直しの記録（軽-3） | 補足24 |
| `r40/r40.22/results.md` | 末尾に生成器の篩の示し方の記録（軽-4） | 補足24 |
| `r40/r40.25/results.md` | 末尾に Codec の失敗の `expected` の表示の記録（軽-5） | 補足24 |
| `r40/r40-cx-review/handling.md` | 第1節の表に RV-R40.DF の7行、第7節を新規 | 補足24 |
| `r40/obligations.md` | 末尾の R50 の表の二行（出どころに R40.01b・.07・.09・.31 と群 F、閉じる条件に `outsideDependentFunction` の全件） | 補足12（記録の追随。受理・API・試験の期待を変えない）。RV-R40.DF 軽-1・軽-2 の修正の案と 取りまとめの申し送りの控えの RV-R40.DF の行がこの二行を名指しする |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | `layers_follow_sources_after_cores` の pos_effect の行のコメント2行 | 補足24（軽-3。期待は変えない） |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `inferred_type_arguments_follow_result_variance` の一行の名前とコメント（期待の `Some(C::E0514)` は同じ） | 補足24（軽-3） |

本番のコード・標準の `.bnt`・生成物は変えていない。`tools/derive/test_derive.py` は失敗の原因を確かめるために一度だけ一行を変えて走らせ、元に戻した（第5節）。`git status --short` の最終の出力は上の表のファイルだけである。

## 2. 完了条件1: 表の全行に完全名か残る段

inventory.md の第2節（九モジュール、表の行の全て）・第3節（R40 で足した関数の9行）・第4節（読者。27ファイルの表を、今の grep の30ファイルと grep の語を含まない9ファイルの39ファイルへ広げた）、obligations.md の第1節の22義務・第2節の17申し送り・末尾の R50 の表の2行、取りまとめの申し送りの控え（git の外の作業用の文書）の R50 への申し送りと docs/todo の候補を、inventory-final.md の第1〜7節に並べた。各行の「試験の完全名」か「残る段」の欄は空でない。試験の無い行（文書の読者、判断で閉じた申し送り9・10）は「文書のため試験なし」「試験なし」と書いて残る段を入れた。

完全名は `target: name` の形で書き、次の台本で表から抜き出して `--list` の出力と照合した（`git grep` は使っていない）。

```text
python3 cited.py <tmp> inventory-final.md
cited 176 missing 0
checked_args 1
declarations 8
desugar_export 13
golden 1
l21_json 5
lib 60
property_library 14
reference_examples 1
refinement_domains 49
runtime_builtins 6
scoped_calls 1
stdlib_doc_examples 1
test_derive 16
```

台本は inventory-final.md から `` `[a-z_0-9]+: [名前]` `` を抜き、`test_derive` 以外は `list-<ターゲット>.txt` の `: test` の行の名前と、`test_derive` は第5節の全件の実行の出力の名前と照合する。

あわせて、R40 の各単位の results.md に `--exact` で書かれた完全名190件（重複を除く）を同じ出力と照合した。存在しないのは次の2件で、どちらも試験として置かなかったものである（R40.01b の一時の探り、R40.02 の停止で追加しなかった試験）。表には引いていない。

```text
r40.01b desugar_export export_length_map_local_return_certificate
r40.02 lib typeck::tests::refinement::standard_testers_map_only_in_standard_sources
```

## 3. 完了条件2: 完全名の存在（`--list`）

次のコマンドを実行した。全て終了0である。引いた完全名の行と各ターゲットの件数の行を [list-cited.txt](list-cited.txt)（11,677 バイト、SHA-256 `6fb098a9072d5830c438b2dea72857c73e78c8f7046f5ccc2788d2b3b4acd567`）に写した。`: test` の行は160行で、引いた cargo の完全名の数と一致する。

```sh
cargo test -p benitoite --lib -- --list
for t in <crates/benitoite/tests/ の44ターゲット>; do cargo test -p benitoite --test $t -- --list; done
```

件数の行（引いたターゲットだけ。全ターゲットの出力の大きさと SHA-256 は下の表）:

```text
lib: 2158 tests, 0 benchmarks
checked_args: 11 tests, 0 benchmarks
declarations: 37 tests, 0 benchmarks
desugar_export: 72 tests, 0 benchmarks
golden: 2 tests, 0 benchmarks
l21_json: 7 tests, 0 benchmarks
property_library: 23 tests, 0 benchmarks
reference_examples: 1 test, 0 benchmarks
refinement_domains: 79 tests, 0 benchmarks
runtime_builtins: 35 tests, 0 benchmarks
scoped_calls: 69 tests, 0 benchmarks
stdlib_doc_examples: 1 test, 0 benchmarks
```

引いた行の例（list-cited.txt から）:

```text
## cargo test -p benitoite --test refinement_domains -- --list
o131_list_length: test
o142_nonempty_list_is_usable: test
o143_same_length_index_is_usable: test
## cargo test -p benitoite --lib -- --list
typeck::tests::refinement::collision_names_point_to_refined_definitions: test
prelude::tests::composed_names_cover_standard_registrations: test
```

全ターゲットの `--list` の出力（生の記録はスクラッチに置き、大きさと SHA-256 だけを残す）:

| 出力 | バイト | SHA-256 |
|---|---:|---|
| lib | 178,567 | `e04205e75d39edca10ea3eb54180a1db45f674ed4e80d7680db6d892bbeb58a4` |
| checked_args | 756 | `29d49152b84935fba2fc3d9ba8b94da4d9484916ee29cbfb1b43c17bbb4148e0` |
| declarations | 2,416 | `01d1ae34ac6fb5cca803e2cf99b3de0af67f4c5028b7944da6ea3270b3dc62b7` |
| desugar_export | 3,556 | `1a5d8fe1ff559580d35938c7c905c588d75a0e74f89829dec2cfeedd5d722739` |
| golden | 85 | `d56b716598cccb0b5ba801ed984bc35d40e6b9dc77d13ba512ec3cc9cf3feec9` |
| l21_json | 366 | `c7d2b7ee3ac435b25eec759b93f86d47f6fdb4bebed54ad35b47e0ae060ab306` |
| property_library | 1,400 | `6e340ba2c91eb893ff81e991ed17f780ddf1101b2a34c24d9c439f6d4ee5d2c4` |
| reference_examples | 86 | `383b55272c6c059ec6f79df2a70bc2db0d546303d0417dfd4700ad2980810c7f` |
| refinement_domains | 3,627 | `0d9a4b897e7cec05131bf9b0e3c7c9ca7d1ff8642d0f9dd38f1e670211b688c7` |
| runtime_builtins | 2,286 | `21aa89b9145714634d45009d1f02856b5259369c70beb2df5327b6b144018f9b` |
| scoped_calls | 4,479 | `4b116050e633ae7f6cec6ffeae507078588b68a1d3a7d5a813732b11336d6a6a` |
| stdlib_doc_examples | 68 | `74f6423d02f02a5549bece9d41a53f0aa210b3a872fe22a1e14b52738962b280` |

引かなかった32ターゲットも `--list` を実行し、全て終了0だった（件数は build_info 5、call_allocations 3、cli_process 46、coverage_export 4、external_signals 3、fmt_command 23、http_descriptor_exhaustion 1、http_exchange_release 3、interrupt_process 11、io_modes 13、l10_console_clock_process 3、l13_external_commands 7、l23_csv 1、l24_time 1、l30_http_server 12、l31_http_serve_and_helpers 6、l32_http_client 15、named_arguments 22、network_faults 3、open_062 8、open_062_http 4、package_command 16、random_programs 7、scope_annotations 20、skill_docs 8、skill_examples 4、spec_examples 7、test_command 52、verify 3、vm_handlers 9、vm_lazy 2、vm_reference_cells 3）。

## 4. 完了条件3: 完全名の成功（`--exact`）

ターゲットごとに、引いた全ての完全名を一つのコマンドの `--exact` に並べて実行した。出力の `test <名前> ... ok` の行と `test result` の行を [exact.log](exact.log)（12,356 バイト、SHA-256 `324bba84e5a24ab19fdc1d76c7504dcab5b2ca85ca24a8707715fe006da72209`）に写した。時間は外側の時間である。

| コマンド | 終了 | 時間 | 出力の行 |
|---|---:|---:|---|
| `cargo test -p benitoite --lib -- --exact <60名>` | 0 | 4秒 | `test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 2098 filtered out; finished in 3.33s` |
| `cargo test -p benitoite --test checked_args -- --exact <1名>` | 0 | 1秒未満 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 10 filtered out; finished in 0.31s` |
| `cargo test -p benitoite --test declarations -- --exact <8名>` | 0 | 2秒 | `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out; finished in 1.37s` |
| `cargo test -p benitoite --test desugar_export -- --exact <13名>` | 0 | 12秒 | `test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 59 filtered out; finished in 11.83s` |
| `cargo test -p benitoite --test l21_json -- --exact <5名>` | 0 | 1秒 | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 1.49s` |
| `cargo test -p benitoite --test property_library -- --exact <14名>`（最初の表の版） | 0 | 8秒 | `test result: ok. 13 passed; 0 failed; 1 ignored; 0 measured; 9 filtered out; finished in 8.10s` |
| `cargo test -p benitoite --test property_library -- --exact unknown_continuation_at_exact_budget_reports_limit` | 0 | 1秒未満 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 22 filtered out; finished in 0.38s` |
| `cargo test -p benitoite --test reference_examples -- --exact code_examples_in_the_language_reference_behave_as_written` | 0 | 2秒 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.30s` |
| `cargo test -p benitoite --test refinement_domains -- --exact <49名>` | 0 | 14秒 | `test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 13.83s` |
| `cargo test -p benitoite --test runtime_builtins -- --exact <6名>` | 0 | 8秒 | `test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 29 filtered out; finished in 7.47s` |
| `cargo test -p benitoite --test scoped_calls -- --exact legacy_relative_dynamic_input_is_invalid_target` | 0 | 2秒 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 1.37s` |
| `cargo test -p benitoite --test stdlib_doc_examples -- --exact standard_doc_examples_behave_as_written` | 0 | 2秒 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.56s` |
| `BENITOITE_GOLDEN_FILTER=test/opaque-wrapper cargo test -p benitoite --test golden -- --exact golden_suite` | 0 | 1秒 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.58s`（`--nocapture` で `golden: 2 cases`） |

property_library の最初の版で ignored の1件は、長い試験の `maximum_work_budget_advances_skip_sequences_without_stack_growth`（`#[ignore = "long: ..."]`）である。補足14に従い走らせず、表の「非公開28」の行を長くない `unknown_continuation_at_exact_budget_reports_limit` に替えて実行した。引いた160件の全てが `... ok` である（exact.log の `ok` の行は、この160件と第6節の2件の計162行）。

test_derive.py の16件の成功は第5節の全件の出力から読んだ。15件が `ok`、1件（`PropertyGeneration.test_json_and_property_two_modules_all_basic_types_and_containers`）が `FAIL` である。

## 5. O067 の test_derive.py の全件と例の三コマンド

| コマンド | 終了 | 時間 | 出力の行 |
|---|---:|---:|---|
| `python3 -B tools/derive/test_derive.py -v` | 1 | 129秒 | `Ran 67 tests in 129.306s`、`FAILED (failures=1)` |
| `python3 -B tools/derive/derive.py check --root tools/derive/examples --config tools/derive/examples/derive.json` | 0 | 1秒未満 | `generated regions and records match` |
| `target/debug/benitoite check tools/derive/examples/People.bnt` | 0 | 1秒未満 | 出力なし |
| `target/debug/benitoite test tools/derive/examples/People.bnt` | 0 | 1秒未満 | `test result: ok. 2 passed; 0 failed` |
| `target/debug/benitoite check tools/derive/examples/Bounded.bnt` | 0 | 1秒未満 | 出力なし |
| `target/debug/benitoite test tools/derive/examples/Bounded.bnt` | 0 | 1秒未満 | `test result: ok. 4 passed; 0 failed` |

全件の出力は [test_derive.log](test_derive.log)（7,043 バイト、SHA-256 `93d83feae007dd8382771fb8d7675fef17e5023d5bcb788c4104628c78f78c05`）、例のコマンドは [examples.log](examples.log)（778 バイト、SHA-256 `f05010c0a7bf825f7096cbdb57d99533b214f1d2ece1420535ae02ecca1b6d18`）にある。失敗の行:

```text
FAIL: test_json_and_property_two_modules_all_basic_types_and_containers (__main__.PropertyGeneration)
derive.DeriveError: No such file or directory (os error 2)
AssertionError: "derive.migration_required" does not match "No such file or directory (os error 2)"
```

単独の再実行（`python3 -B tools/derive/test_derive.py -v PropertyGeneration.test_json_and_property_two_modules_all_basic_types_and_containers`）も同じく失敗した（`Ran 1 test in 0.008s`、`FAILED (failures=1)`）。

**原因**: この試験は保存した例の4ファイル（`People.bnt`・`Address.bnt`・`derive.json`・`derive.generated.json`）を一時の作業場へ写し、`derive.migration_required` を期待して `check` を呼ぶ。R40.24（`9be268c59`）が `derive.json` に `Bounded.bnt` の2対象を足し、`derive.generated.json` を版3の記録へ移行した。このため (1) 写さない `Bounded.bnt` を読んで `No such file or directory` になる。(2) 試しに写す名前に `Bounded.bnt` を足して走らせると、次は `AssertionError: ValueError not raised` になる。試験のコメント「保存した版4の記録は旧承認である」の前提が、R40.24 の移行で成り立たなくなった。

**処置**: 通すには、試験の期待（`derive.migration_required` の `assertRaisesRegex` とその後の preview・apply の手順）を変える必要がある。補足12の「既存の試験の期待を変える必要が出たら止めて報告する」に当たるので、試しの一行を元に戻し（`git status --short` に `test_derive.py` は無い）、取りまとめへ返す。`scripts/check.sh` は `tools/derive/*.py` の構文だけを検査し `test_derive.py` を走らせないので、R40.24 の work では見つからなかった。R40.24 の results.md は test_derive.py の全件を走らせていない（R40.23 の記録の全件 `Ran 67 tests in 128.139s`、`OK` は R40.24 の前）。

## 6. 局所の検査

| コマンド | 終了 | 時間 | 出力の行 |
|---|---:|---:|---|
| `cargo test -p benitoite --no-run --all-targets`（最初のビルド。target は消してあった） | 0 | 数分 | 全ターゲットの `Executable` の行 |
| `cargo build -p benitoite --all-targets`（試験の2ファイルを直した後） | 0 | 10秒 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.47s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 7秒 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.90s` |
| `cargo fmt --all -- --check` | 0 | 4秒 | 出力なし |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::inferred_type_arguments_follow_result_variance typeck::tests::refine_check::layers_follow_sources_after_cores`（直した2試験） | 0 | 5秒 | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 2156 filtered out; finished in 4.03s` |
| `cargo test -p benitoite --lib`（最後に一度） | 0 | 122秒 | `test result: ok. 2125 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 121.13s` |

lib の全件では `runtime::io::http::tests` の6件も成功した。この環境はソケットの操作を断らないので、sandbox の既知の失敗は0件である。

## 7. test-audit の作成時の関門

新しい試験は足していない。変えたのは既存の一行の名前とコメント（`refinement.rs`）とコメント（`refine_check.rs`）だけである。その変更について答える。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 宣言の篩付きの `Fail` が、値の型から推論で決まる型引数 E を篩付きに変えないこと（E0514 の拒否）を守る。行の名前を、この実際の拒否の理由に合わせた。`pos_effect` の行は、推論で決める Fail の型引数を基の型に決め、篩付きの値を部分型で渡して受理する契約を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 宣言の Fail の篩を推論の型引数へ持ち込む変更（E が篩付きになり E0514 が出なくなる）で失敗する。名前とコメントだけの変更なので、失敗の条件は変わらない。
3. **既存のテストがその失敗を捕まえないのはなぜか。** 同じ表（`inferred_type_arguments_follow_result_variance`）の既存の行であり、新しい層に試験を足していない。Lean の根拠の (g) の行と同じ表に置かれている。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 要しない。

## 8. 共通の指示10の grep

```sh
git diff c12350057356a5eb90f9c3b0db570250980c42c0 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了状態1である。`git diff --check` は終了0（`handling.md` の末尾の空行を一度直した後）。

## 9. P1

本単位は受理の規則を変えていない。新しく受理する形は無い。DET-L15 の実行の探り（[probes/l15-length.bnt](probes/l15-length.bnt) は `error[E0474]: the refinement condition is not satisfied`、終了2。[probes/l15-member.bnt](probes/l15-member.bnt) は出力なし、終了0）は既存の処理系の判断を読んだだけで、受理の行の追加ではない。前者と同じ入力の `#guard` は Lean に無い。処理系は断るので、Lean より多くを受理する形ではない。

## 10. 計画からのずれと申し送り

- **O067 は未完**: 第5節の test_derive.py の1件。直し方（試験の写す例と移行の手順を R40.24 の後の例に合わせるか、試験の入力を版4の記録の固定の写しにするか）と、test_derive.py を検査の割り当て（checks.md）に入れるかは取りまとめが決める。
- **inventory.md 第4節の読者の数**: grep の対象が27ファイルから30ファイルに増え、読者は39ファイルになった（inventory-final.md 第3節）。
- **O119 (2) の閉じ方**（RV-R40.DF 軽-4）: 標準の関数は型付け、derive の生成物は実行時の検査で示している。obligations.md の O119 を分けて書くか、生成器を直すかは取りまとめが決める。R40.22 の results.md に追記した。
- **DET-L15 の長さの拒否の行**: 試験の行が無い。足すかは群のレビューか後の単位で決める。
- **申し送り3**: `List.get` の署名の維持を直接確かめる行が無い。性能の short と確保の回数は未測定（`tools/bench/results/` に R40 の群 B の後の記録が無い）。
- **RV-R40.DF 中-1** は本単位の割り当ての外で、未処置のまま取りまとめへ返す（handling.md 第7節）。
- **obligations.md の変更**: 末尾の R50 の表の二行だけを直した（補足12。第1節）。O119 の行は変えていない。
- **docs/todo の候補**: inventory-final.md 第7.1節の9件（登録は取りまとめ）。
- inventory-final.md の第7.2節は R40.28 が受け持つ項目の参考の一覧であり、R40.28 の作業木（`Benitoite-r40`）は触っていない・読んでいない。
- 手元の空きは開始時に 19 GiB（30 GiB を切っていた）、終わりに 51 GiB だった。別の作業木の担当が片付けたと見られる。本単位は片付けをしていない。
- 20分を超えたコマンドは無い。長い検査・Lean のビルド・`scripts/check.sh` の work は走らせていない（work は取りまとめ）。

外側の時間は、読み・ビルド・検査・書き出しを含めて約1時間40分（概算）である。見込みの上端60分を超えたが、2倍以内である。
