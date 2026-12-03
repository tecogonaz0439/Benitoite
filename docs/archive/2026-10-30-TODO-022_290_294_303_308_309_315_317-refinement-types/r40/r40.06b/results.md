# R40.06b の実装結果

2026-11-19。基準 B_WORK は `bfa2b4137f121601e070af19156c93663e5962ff`。git の書き込み操作は行っていない。

**続きの追記:** 取りまとめの指示で同じ作業木のまま R40.06c へ進め、欄の元の型を読む変更の後、(c) の Python 全件が成功した。次の段落以降の「未完了」と失敗2行は、R40.06b 単体で止めた時点の記録として残す。続きの詳細は [R40.06c の結果](../r40.06c/results.md)に記す。

```text
cargo build -p benitoite --example derive_inventory
Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.98s
python3 -B tools/derive/test_derive.py
Ran 53 tests in 150.212s
OK
```

**完了条件 (a)・(b)・(d) と Rust の局所の検査は確認済みである。(c) は未完了である。** record 直下の欄の篩は現在の在庫の読出し元で既に除かれ、その修正は R40.06c の範囲に割り当てられている。単位の外へ踏み込まず、この点の範囲確認を依頼した。拒否を期待する試験の行は残している。

## 範囲と変更したファイル

この単位は道具の在庫を変更し、処理系の受理規則は変更しない（P1）。Lean のビルドと長い検査は未実施である。`private/AGENTS.md` はこの worktree に存在しなかった。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/examples/derive_inventory/schema.rs` | 篩型・述語・項の出力。構成子と欄の参照を解決済みの名前へ写し、本体専用の変数は不具合として拒否する。 |
| `crates/benitoite/examples/derive_inventory/mod.rs` | 出力の在庫版を4から5へ更新。関数の表の収集範囲は変えていない。 |
| `crates/benitoite/examples/derive_inventory/README.md` | 版5と述語・項の明示的な契約。 |
| `crates/benitoite/tests/declarations.rs` | 版の期待の更新と、在庫の独立した読者で元の型へ戻す試験1件。 |
| `tools/derive/derive.py` | 在庫版5・ハッシュ版5・生成器3.2.0-refinement・Property型板版4、篩型の検証・意味ハッシュ・生成前の明示拒否。 |
| `tools/derive/test_derive.py` | 版の期待、版4の旧manifest/record拒否、篩型の読取りとハッシュ、生成の拒否の試験。 |
| `tools/derive/README.md` | 新しい版と移行、在庫に出る篩型の生成拒否。 |
| `r40/r40.06b/results.md` | 本記録。 |

R40.03 の試験用の写しである `src/builtins/funcs/map.rs`・`src/builtins/table.rs`・`src/prelude/stdlib/Map.bnt`・`src/typeck/tests/refinement.rs` は編集していない。写しの篩付きの非公開宣言を含めた実際の標準のソースで検査した。標準のソースをこの単位では変更していないため、gen_skill の再生成と標準の本体の個別4件は担当では未実施である。

## 文書と依頼文の差

`judgments.md` の冒頭に依頼文が指す「設計者の回答」の表が存在しなかった。依頼文の明示回答を採り、J-R40-8 の推す版と J-R40-17 の案aを実装した。`signatures.md` 第3.4節の `Refined` は実際には `RefinedTy` という名前である。欄・構成子・関数の契約は変更せず、実在する型を使用した。

## 修正前の再現

次を実行し、既存4件の失敗を再現した。

```text
cargo test -p benitoite --test declarations
inventory_json_keeps_user_key_mappings_as_strings
inventory_json_preserves_resolved_types_order_spans_and_input_hashes
inventory_preserves_ranges_and_standard_signature_relationships
inventory_v2_preserves_kinds_anonymous_implementations_and_opaque_boundaries
called `Result::unwrap()` on an `Err` value: "invalid declaration inventory type, kind, or signature"
test result: FAILED. 30 passed; 4 failed; 1 ignored; 0 measured; 0 filtered out; finished in 21.05s
```

## 完了条件と完全名の確認

Cargo は `rtk proxy` 経由で出力を加工せず実行した。存在と成功を分けて確認した。個別の実行以降は subprocess の `timeout=1200` を指定し、20分を超えたコマンドはなかった。

(b) は篩付き引数・結果・依存する引数に加えて入れ子の関数型も在庫へ書き、JSONバイトを読み戻して、独立した型・述語の読者で宣言収集の元の型と構造比較した。自己と前の引数の参照の区別、篩の束縛名、標準の非公開関数の残存も検査した。期待は処理系のJSON出力から転記せず、宣言収集の型と独立した読者を使用した。Lean の受理の行を増やす単位ではなく、Lean の定義を行にした表の試験は追加していない。

```text
cargo test -p benitoite --test declarations -- --list
inventory_json_keeps_user_key_mappings_as_strings: test
inventory_json_preserves_resolved_types_order_spans_and_input_hashes: test
inventory_preserves_ranges_and_standard_signature_relationships: test
inventory_v2_preserves_kinds_anonymous_implementations_and_opaque_boundaries: test
inventory_writes_refined_signatures: test
36 tests, 0 benchmarks

cargo test -p benitoite --lib -- --list
2122 tests, 0 benchmarks
```

```text
cargo test -p benitoite --test declarations -- --exact inventory_json_keeps_user_key_mappings_as_strings
test inventory_json_keeps_user_key_mappings_as_strings ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 35 filtered out; finished in 0.38s
```

```text
cargo test -p benitoite --test declarations -- --exact inventory_json_preserves_resolved_types_order_spans_and_input_hashes
test inventory_json_preserves_resolved_types_order_spans_and_input_hashes ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 35 filtered out; finished in 0.26s
```

```text
cargo test -p benitoite --test declarations -- --exact inventory_preserves_ranges_and_standard_signature_relationships
test inventory_preserves_ranges_and_standard_signature_relationships ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 35 filtered out; finished in 0.16s
```

```text
cargo test -p benitoite --test declarations -- --exact inventory_v2_preserves_kinds_anonymous_implementations_and_opaque_boundaries
test inventory_v2_preserves_kinds_anonymous_implementations_and_opaque_boundaries ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 35 filtered out; finished in 0.13s
```

```text
cargo test -p benitoite --test declarations -- --exact inventory_writes_refined_signatures
test inventory_writes_refined_signatures ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 35 filtered out; finished in 0.21s
```

```text
cargo test -p benitoite --test declarations
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.21s
test result: ok. 35 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 24.01s
```

```text
cargo build -p benitoite --example derive_inventory
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.73s
```

```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.60s
```

```text
cargo fmt --all -- --check
```

```text
cargo test -p benitoite --lib
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
running 2122 tests
test result: FAILED. 2083 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 115.17s
```

## (c) の確認と範囲の問題

新しい在庫の読取り、述語だけが違う関数の意味ハッシュの差、束縛名の変更によるハッシュの不変、旧在庫版1〜4の拒否、未知の述語・項・不正な定数・番号の拒否を試験した。旧manifest/recordの既存の試験の表へ版4の行を追加した。

```text
python3 -B tools/derive/test_derive.py Management.test_refined_inventory_reader_and_predicate_semantic_hash Management.test_older_inventory_record_requires_new_review_and_protects_old_body
Ran 2 tests in 7.673s
OK
```

保存済みの例は版4の生成記録を持つため、既存の `test_json_and_property_two_modules_all_basic_types_and_containers` の従来の最初の `check()` は新しい契約では `derive.migration_required` になる。例のファイル自体は編集せず、試験を旧記録の拒否→本文のdiffが空の確認→確認済みmanifestの適用（変更ファイル0）→従来のcheckと実行へ更新した。拒否を取り除いたり、生成本文の期待を実装に合わせて変えたりしていない。

```text
python3 -B tools/derive/test_derive.py PropertyGeneration.test_json_and_property_two_modules_all_basic_types_and_containers
Ran 1 test in 3.013s
OK
```

ただし、次の実際のソースの欄は、在庫へ来る前に篩が除かれる。

```benitoite
public record Person
  name: Integer{x | x >= 0}
end record
```

読出した型は次のとおりである。

```json
{"arguments":[],"head":{"name":"Benitoite.Integer.Integer","tag":"named"},"ix":{"fixed":"top"},"tag":"application"}
```

`mod.rs` の `Output::record` は `adt.ctors.first().fields` を読み、元の欄の型を保持する `TypeckOutput::record_field_types` を読んでいない。`units.md` の R40.06c の「目的」はこの読出し元の変更を明示に同単位へ割り当てている。したがって R40.06b の在庫の型の行の実装だけでは、上の型を `derive.unsupported_refinement` で拒否できない。参照先のレコードの直下の欄も同じである。一方、`name: List[Integer{x | x >= 0}]` は内側の篩が在庫に残り、新しい拒否が働く。

新しい `test_refined_target_refusal_precedes_generation_and_leaves_files` は、直接の欄・容器の内側・参照先の欄の3行すべてについて、生成の前に `derive.unsupported_refinement` で拒否しファイルを変えないことを要求する。直接の欄と参照先の欄の2行は失敗している。期待する拒否の行は減らさず、読出し元をこの単位へ含めるか、完了条件(c)を在庫に実際に出る篩型の行までとするかの範囲確認を依頼した。

最初のPython全件の実行中に `derive.py` を編集したため、入力ハッシュの照合で1件が失敗した。この実行は完了の証拠に使わず、ソースを固定した全件で確認し直した。clippy の最初の実行では新しいenumのワイルドカードの分岐6箇所を断られたため、構成子の列挙を明示して修正した。補助の関数への置き換えの途中の未使用関数も修正し、上記の局所の最終検査は成功した。

保存済みの記録の移行を含めた最終のソースで、Python全件を改めて実行した。終了値1であり、次の2行の失敗が残る。sandbox の既知の失敗ではなく、上記の在庫の読出し元に関する未完了である。他のエラーはなかった。

```text
python3 -B tools/derive/test_derive.py
FAIL: test_refined_target_refusal_precedes_generation_and_leaves_files (__main__.Management) (field='Integer{x | x >= 0}')
AssertionError: ValueError not raised
FAIL: test_refined_target_refusal_precedes_generation_and_leaves_files (__main__.Management) (field='Detail')
AssertionError: ValueError not raised
Ran 53 tests in 107.118s
FAILED (failures=2)
```

この時点では、依頼文の「単位の節の外で受理の規則を変える必要が出たら、止めて報告する」と、`units.md` の R40.06c への明示の割り当てに従い、読出し元の変更を先取りせず、未完了として範囲の確認を依頼した。その後、取りまとめの指示でR40.06cまで続けて解消した。最初の失敗の出力は上に残す。

## 篩のない対象の基準版との比較

`git show bfa2b4137f121601e070af19156c93663e5962ff:tools/derive/derive.py` で取り出した基準版の生成器を一時的なPythonのモジュールとして読み、実際に新しい在庫が収集した同じ入力を、基準版と変更後の `generate`・`structure` へ渡して比較した。元のファイルやgitの状態は変更していない。対象は String・Integer・Boolean・List[Integer] の4欄を持ち、JSON・Property・Show・Orderを同時に選んだ。観測結果は次のとおりである。

```text
ordinary target: JSON / Property / Show / Order generated body and names identical
structure differences only: hashVersion, inventoryVersion, templates
declarationSha256 / dependenciesSha256 / customSignaturesSha256 / configSha256 and all remaining structure fields identical
```

版の欄とProperty型板の版3→4はJ-R40-8の指定による差であり、本文は変えていない。意味ハッシュの各材料は一致する。意味ハッシュの版とこれらの版の材料が変わるため、最終の意味ハッシュは再確認が必要になる。

比較に用いた入力と実行の台本は次のとおりである（リポジトリの根で実行）。

```sh
python3 -B - <<'PY'
import sys, types, subprocess
from pathlib import Path
sys.path.insert(0, 'tools/derive')
import derive, test_derive
source = subprocess.check_output(['git', 'show',
    'bfa2b4137f121601e070af19156c93663e5962ff:tools/derive/derive.py'], text=True)
old = types.ModuleType('derive_before_refinement')
old.__file__ = str(Path('tools/derive/derive.py').resolve())
sys.modules[old.__name__] = old
exec(compile(source, old.__file__, 'exec'), old.__dict__)
p = test_derive.Management()
p.setUp()
try:
    p.source.write_text('public record Person\n name: String\n age: Integer\n active: Boolean\n scores: List[Integer]\nend record\n')
    t = p.config_value['targets'][0]
    t['json'] = {'encode': 'encodePerson', 'decode': 'decodePerson'}
    t['property'] = {'generator': 'genPerson', 'shrinker': 'shrinkPerson'}
    t['show'] = True
    t['order'] = True
    p.save_config()
    inv = derive.collect(p.root, p.config)
    target = inv['targets'][0]
    deps = derive.TraitDependencies(inv, set())
    deps.infer()
    inv['_traitDependencies'] = deps
    before = old.generate(target, inv, old.Imports({}, set(), inv['modules']))
    after = derive.generate(target, inv, derive.Imports({}, set(), inv['modules']))
    assert before.body == after.body and before.names == after.names
    a, b = old.structure(target, inv), derive.structure(target, inv)
    assert set(a) == set(b)
    changes = [k for k in a if a[k] != b[k]]
    assert set(changes) == {'inventoryVersion', 'hashVersion', 'templates'}
    assert a['templates'] == {'json': '1', 'property': '3', 'show': '2', 'order': '2'}
    assert b['templates'] == {'json': '1', 'property': '4', 'show': '2', 'order': '2'}
    print('ordinary target: JSON / Property / Show / Order generated body and names identical')
    print('structure differences only: ' + ', '.join(sorted(changes)))
    print('declarationSha256 / dependenciesSha256 / customSignaturesSha256 / configSha256 and all remaining structure fields identical')
finally:
    p.doCleanups()
PY
```

## test-audit の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 在庫の公開JSONの型・述語・参照の保存、独立した読者による元の型との構造の一致、在庫と承認の版の境界、述語の意味ハッシュへの包含、未対応の篩の生成前拒否を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 基の型だけを書く、標準の非公開の関数を表から除く、自己と前の引数を取り違える、述語をハッシュから落とす、旧版の承認を再使用する、容器や依存先の篩を見落として生成する変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の在庫の範囲の例は述語を持たず、基だけを書く誤りを検出しない。Rust の試験は実際の在庫の出力境界、Python の試験は外部JSONの読者・意味ハッシュ・編集前拒否という別の危険を持つ境界である。旧manifest/recordの試験は既存の表へ版4の行を追加した。既存の Project と準備を共有し、類似の署名・拒否は一つの試験の表へまとめた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の collect_declarations・inventory・collect・validate_inventory・structure・Manager を使用し、本番の公開範囲を増やしていない。

既存の試験は削除していない。深い入れ子・長いリストの試験は追加していない。新規のRustの試験は0.21秒、Pythonの読取りの個別試験と旧版拒否の既存試験の2件は合計7.673秒であり、長い試験へ分類する追加はない。

本番のコードは Rust の schema.rs が263行追加・3行削除、mod.rs の版が1行追加・1行削除、Python の derive.py が191行追加・16行削除（計455行追加・20行削除）である。テストは declarations.rs が122行追加・2行削除、test_derive.py が86行追加・6行削除（計208行追加・8行削除）である。版の期待と移行の準備を更新した行を含む。試験の削除や、そのためだけにあった本番のコードの削除はない。

## 局所の検査の補足

`cargo fmt --all -- --check` は出力なし・終了値0であった。最後の lib 全件は終了101であり、sandbox の既知の失敗は次の6件だけである。前の4件は `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、後の2件は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` であった。33件の除外は既存の `#[ignore]` であり、この単位で除外を追加していない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

## 共通指示10の grep

```sh
git diff bfa2b4137f121601e070af19156c93663e5962ff -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は次の6行、終了値0であった。

```diff
+                    m = map::map_insert(ctx, m, key(ctx, kind, n), Value::Int(-n), "test").unwrap();
+                let values = list::from_values(ctx, &values, "test").unwrap();
+                        let result = result.unwrap();
+                                .unwrap()
+                                .map(|(k, _)| ctx.decimal(k).unwrap().to_text())
+                        let longer = list::from_values(ctx, &[Value::Int(1); 4], "test").unwrap();
```

6行とも試験用の R40.03 の写しの `map.rs` の試験モジュールに属し、この単位の追加ではない。この単位の本番コードに該当する追加行は0である。事実も義務も捨てていない。`null` の項の位置は元の `Option<Term>::None` を同じ位置に残すものであり、新しく未知へ落とす処理ではない。述語の写しができない場合、成功・true・空へ落とさず在庫を拒否する。

## 取りまとめへ委ねる検査

`scripts/check.sh --level work` は取りまとめが行う。Lean のビルド、check-formal.sh、長い検査、goldenのnetwork/の10入力は担当では未実施である。レビューと受け入れも取りまとめが行う。

試験用の写しを除いた状態の declarations 全件は未実施である。写しを残したまま実行した既存全件と、試験用の関数に依存しない新規の型の読取りが、この単位の機能の証拠となる。標準から宣言を除いた状態での全件成功の代わりにはならないため、取りまとめが写しを除いた後に declarations 全件を再実行する。

## R40.06c 完了後の最終確認

取りまとめが別名の型を出力へ残す2ファイルの追加も許可したため、R40.06cを完了した。R40.06bの(a)の既存4件と(b)の新規1件、およびR40.06cの新規1件をそれぞれ完全名で実行し、全て `test result: ok. 1 passed` であった。各完全名のコマンドと出力は [R40.06cの最終の記録](../r40.06c/results.md)に写した。

```text
cargo test -p benitoite --test declarations
test result: ok. 36 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 21.83s
python3 -B tools/derive/test_derive.py
Ran 53 tests in 114.820s
OK
cargo build -p benitoite --example derive_inventory
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s
```

全ターゲットの build・clippy・fmt は成功し、最後のlib全件は2083件成功・sandbox既知6件失敗・既存の除外33件であった。R40.06bの(a)〜(d)の担当の確認は全て完了した。公開の欄の追加の完全な型とコメントは、R40.06cの「署名の変更」に記した。取りまとめのworkと写しを除いた状態の再実行は引き続き取りまとめへ委ねる。
