# R40.20 の実装結果

2026-11-19。基準 B_WORK は `790d706e0418073fb0c03fb0bb48488cd853c21b`。コマンドの作業ディレクトリは `<repo>` である。git の書き込み操作は行っていない。

## 範囲と変更したファイル

先に R40.06b・.06c・.06d の results.md、units.md の共通の指示と R40.20 の節、detail.md、signatures.md 第3.4・3.5節、checks.md、judgments.md 冒頭の回答表を確認した。依頼文の R40.20 の写しと units.md に食い違いはない。`private/AGENTS.md` はこの worktree に存在しなかった。

| ファイル | 変更 |
|---|---|
| `tools/derive/derive.py` | 別名の記述子と `baseRecord`・`aliasType`・任意の `aliasConstraints`、全体の `recordPredicate` を検証する。これらを宣言の意味ハッシュの材料へ含める。依存の走査を篩の基と別名の基まで辿る。生成前には、全体の述語と別名を欄の篩と独立に明示拒否する。 |
| `tools/derive/type_graph.py` | 別名の展開済みの型から基の record への辺を残す。R40.06d の篩の基・有限基底の処理は維持した。 |
| `tools/derive/test_derive.py` | 宣言ハッシュ・型の辺と不正な行、全体だけの述語と別名の明示拒否、篩のない対象の基準版との一致の3件を追加した。既存の組込みの不透明な欄の表へ PathBases の容器と別名の行を追加した。 |
| `tools/derive/README.md` | 読み取る在庫・意味ハッシュ・明示拒否の範囲を記載した。 |
| `r40/r40.20/results.md` | 本記録。 |

処理系の受理と診断、公開の API、標準のソース、生成テンプレートと版の定数は変更していない（P1）。篩の生成は引き続き拒否する。許可されたファイルの外の追随修正はない。

## 修正前の再現と途中の修正

本番のコードを変更する前に、追加した2件を実行した。

```text
python3 -B tools/derive/test_derive.py -v Management.test_record_refinement_inventory_hashes_and_edges Management.test_whole_record_and_alias_refusals_without_refined_fields
FAIL: test_record_refinement_inventory_hashes_and_edges
AssertionError: 'ced59ba1b88702c4f1a3ad00a937c2aca995e4af5f650f6c534e6110be595a8e' == 'ced59ba1b88702c4f1a3ad00a937c2aca995e4af5f650f6c534e6110be595a8e'
FAIL: test_whole_record_and_alias_refusals_without_refined_fields
AssertionError: ValueError not raised
Ran 2 tests in 1.196s
FAILED (failures=2)
exit: 1
```

前者は `recordPredicate` だけを変えた宣言のハッシュが同じになる失敗、後者は欄に篩がなく全体だけに義務がある在庫の拒否漏れである。欄の述語だけの変更は、全体へ射影した述語の差と分離して確認する。別名は基の欄と全体の述語を同じに保ち、別名の追加の述語だけでハッシュが変わることを確認する。

汎用の別名の準備に `W[A: Trait.Show]` を書いた最初の追加試験は、宣言収集の E0425（`the constraint Trait.Show cannot be written here`）で止まった。処理系の規則は変えず、実際のソースは `W[A]` とし、在庫形式の任意欄 `aliasConstraints` の検証とハッシュは独立した JSON の入力で確かめる形へ直した。言語が別名の制約を受理することの証拠には数えない。

最初の全件は `Ran 57 tests in 119.909s`、`OK` であった。その後の差分の確認で、PathBases の表の型名の変数が既存の JSON/Property の用途名の変数と重なり、型名の検査が用途名を再検査する形になっていたため、`type_label` へ分けた。既存の型名の検査を維持する修正であり、最初の全件は最終の証拠に数えず、個別と全件を再実行した。

全体だけの `recordPredicate` も在庫の読者の独立した入力として検査する。現在の構文から在庫へ出る全体の述語は欄の条件から収集されるため、欄に篩を残したままでは全体の明示拒否を検査できない。篩のない基 `SpanRaw` の別名 `W` の拒否は、実際のソースの収集と Manager の preview/check を通して確認する。

## 完了条件と検査結果

追加・拡張した完全名の存在は、unittest の読込みで確認した。成功の実行とは分けている。Rust の試験は追加していないため、Cargo の `--exact` の代わりに Python の完全名を1件ずつ指定した。

```python
import sys, unittest
sys.path.insert(0, 'tools/derive')
import test_derive
suite = unittest.defaultTestLoader.loadTestsFromModule(test_derive)
def tests(suite):
    for test in suite:
        if isinstance(test, unittest.TestSuite):
            yield from tests(test)
        else:
            yield test
for test in tests(suite):
    if any(part in test.id() for part in ('record_refinement_inventory', 'whole_record_and_alias', 'ordinary_generation_and_record', 'builtin_opaque_fields')):
        print(test.id())
print('tests:', suite.countTestCases())
```

```text
test_derive.Management.test_builtin_opaque_fields_require_checked_conversions
test_derive.Management.test_ordinary_generation_and_record_keep_baseline
test_derive.Management.test_record_refinement_inventory_hashes_and_edges
test_derive.Management.test_whole_record_and_alias_refusals_without_refined_fields
tests: 57
```

| 完了条件 | 実行した完全名と確認 |
|---|---|
| 欄の篩の述語だけが違う record の意味ハッシュ | `Management.test_record_refinement_inventory_hashes_and_edges`。全体の述語を揃え、欄だけの差でハッシュが変わる。全体だけの差、別名だけの述語の差、任意の制約の差も検査する。束縛名だけの変更は同じハッシュである。 |
| 別名の target の全体の述語と型の辺 | 同じ完全名。`People.W` から基の `People.Person` へ到達し、辺が型引数付きの基を保持する。不正・欠落した別名の材料と不正な全体の述語を拒否する。 |
| 篩のない record の本文と記録の維持 | `Management.test_ordinary_generation_and_record_keep_baseline`。String・Integer・Boolean・List の4欄を持つ対象で JSON・Property・Show・Order を同時に生成し、基準版の本文と完全な意味構造の SHA-256 と一致する。 |
| 全体の述語と別名の明示拒否 | `Management.test_whole_record_and_alias_refusals_without_refined_fields`。欄に篩のない全体だけの義務と、そのような依存先を拒否する。基の欄に篩のない `type W = SpanRaw{s | …}` は実際の収集を通り、preview/check が `derive.unsupported_refinement: alias target` で拒否し、ファイルを変えない。 |
| PathBases の欄の拒否（DET-R12） | `Management.test_builtin_opaque_fields_require_checked_conversions`。既存の拒否3型を保ち、PathBases の直接・List 内・別名を JSON/Property の両方で拒否し、出力とファイルを変えない。 |

完全名の個別の実行は次のとおりである。いずれも終了0である。外側の時間は、ハッシュと辺が1.194秒、全体と別名の拒否が0.894秒、基準版の維持が0.283秒、PathBases の表が2.239秒であった。

```text
python3 -B tools/derive/test_derive.py -v Management.test_record_refinement_inventory_hashes_and_edges
test_record_refinement_inventory_hashes_and_edges (__main__.Management) ... ok

----------------------------------------------------------------------
Ran 1 test in 1.104s

OK
```

```text
python3 -B tools/derive/test_derive.py -v Management.test_whole_record_and_alias_refusals_without_refined_fields
test_whole_record_and_alias_refusals_without_refined_fields (__main__.Management) ... ok

----------------------------------------------------------------------
Ran 1 test in 0.807s

OK
```

```text
python3 -B tools/derive/test_derive.py -v Management.test_ordinary_generation_and_record_keep_baseline
test_ordinary_generation_and_record_keep_baseline (__main__.Management) ... ok

----------------------------------------------------------------------
Ran 1 test in 0.182s

OK
```

```text
python3 -B tools/derive/test_derive.py -v Management.test_builtin_opaque_fields_require_checked_conversions
test_builtin_opaque_fields_require_checked_conversions (__main__.Management) ... ok

----------------------------------------------------------------------
Ran 1 test in 2.139s

OK
```

2つのバイナリを先にビルドした。外側の時間は derive_inventory が35.615秒、benitoite が31.479秒であった。コマンドは `rtk proxy` 経由で出力を加工せず、subprocess の `timeout=1200` を付けて実行した。20分を超えたコマンドはない。

```text
cargo build -p benitoite --example derive_inventory
   Compiling benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 35.54s
exit: 0
```

```text
cargo build -p benitoite --bin benitoite
   Compiling benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 31.44s
exit: 0
```

最終のソースで derive 全件を実行し、57件すべて成功した。R40.06d の54件に3件を追加した数であり、既存の除外や削除はない。外側124.762秒、終了0である。

```text
python3 -B tools/derive/test_derive.py
.........................................................
----------------------------------------------------------------------
Ran 57 tests in 124.667s

OK
```

局所の build・clippy・fmt はすべて終了0であった。fmt は出力なしであり、Rust の整形による変更は発生していない。

```text
cargo build -p benitoite --all-targets
   Compiling benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 07s
exit: 0; 外側 67.953秒
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
   Compiling benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 25.72s
exit: 0; 外側 25.835秒
```

```text
cargo fmt --all -- --check
exit: 0; 外側 4.779秒
```

Rust の lib の件数も、最後の実行の成否とは別に収集した。

```text
cargo test -p benitoite --lib -- --list
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.17s
2119 tests, 0 benchmarks
exit: 0; 外側 1.446秒
```

局所の検査の最後に lib 全件を一度実行した。2080件成功、sandbox の既知の6件失敗、既存の除外33件であり、その他の失敗はない。R40.06d と総数・成功・失敗・除外の件数は同じである。この単位で Rust の試験の削除や除外の追加は行っていない。終了101を全件の成功とは数えていない。

```text
cargo test -p benitoite --lib
running 2119 tests
test result: FAILED. 2080 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 107.18s
exit: 101; 外側 107.317秒
```

**sandbox の既知の失敗**は、次の6件だけである。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

前の4件は次の理由であり、後の2件はその下の理由であった。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```


## 篩のない対象と基準版の直接比較

基準版は R40.06b・.06c・.06d の取り込み後の B_WORK である。`git show` で取り出した基準版の derive.py と type_graph.py を一時的なモジュールとして読み、同じ実際の在庫を基準版と現在の generate/structure へ渡した。基準版のファイルは書き換えていない。入力は新規の `test_ordinary_generation_and_record_keep_baseline` と同じ4欄・4機能であり、次の比較を実行した。

```python
import subprocess, sys, types
from pathlib import Path
sys.path.insert(0, 'tools/derive')
import derive, test_derive
base = '790d706e0418073fb0c03fb0bb48488cd853c21b'
def baseline(name, path):
    module = types.ModuleType(name)
    module.__file__ = str(Path(path).resolve())
    sys.modules[name] = module
    source = subprocess.check_output(['git', 'show', base + ':' + path], text=True)
    exec(compile(source, module.__file__, 'exec'), module.__dict__)
    return module
old_graph = baseline('baseline_type_graph', 'tools/derive/type_graph.py')
old = baseline('baseline_derive', 'tools/derive/derive.py')
old.TypeGraph = old_graph.TypeGraph
p = test_derive.Management()
p.setUp()
try:
    p.source.write_text('public record Person\n name: String\n age: Integer\n active: Boolean\n scores: List[Integer]\nend record\n')
    p.config_value['targets'][0].update(json={'encode': 'encodePerson', 'decode': 'decodePerson'}, property={'generator': 'genPerson', 'shrinker': 'shrinkPerson'}, show=True, order=True)
    p.save_config()
    inv = derive.collect(p.root, p.config)
    target = inv['targets'][0]
    dependencies = old.TraitDependencies(inv, set())
    dependencies.infer()
    inv['_traitDependencies'] = dependencies
    before = old.generate(target, inv, old.Imports({}, set(), inv['modules']))
    after = derive.generate(target, inv, derive.Imports({}, set(), inv['modules']))
    assert (before.body, before.names) == (after.body, after.names)
    assert old.structure(target, inv) == derive.structure(target, inv)
    print('baseline/current generated body, names and complete structure identical')
    print('baseline generated body SHA-256:', old.migrate.sha(before.body.encode()))
    print('baseline structure SHA-256:', old.digest(old.structure(target, inv)))
finally:
    p.doCleanups()
```

`python3 -B -` で実行し、終了0、外側0.341秒であった。出力は次のとおりである。

```text
baseline/current generated body, names and complete structure identical
baseline generated body SHA-256: f02dba7bdf94656b1721ea60a6a643491a683cc9cf7e7c0a81fd6dc73b16aaba
baseline structure SHA-256: ba26354be1623f03c983e4feb1b628845fea8c752c4e4d874579ebc76ba402b6
```

新規試験の固定値はこの基準版の出力を使う。生成記録の意味構造と生成本文が同じという比較であり、編集した道具の入力 SHA-256 まで同じとするものではない。篩のある対象では structure の既存の生成前拒否も残すため、述語のハッシュの試験はその材料である record_structure を直接確かめる。

## test-audit の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 在庫の record・別名の型と義務の検証、述語が宣言の意味ハッシュへ入ること、別名から基の record へ到達できること、未対応の義務を生成の前に拒否することを守る。篩のない対象は基準版と本文・生成名・記録の意味構造が一致することを守る。PathBases は JSON と Property の両方で、直接・容器・別名の欄から作成へ進まないことを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 全体の述語・別名の追加の述語・別名の制約をハッシュから落とす、別名の基の辺を落とす、未知の述語や不整合な基を読む、欄の篩の検出だけで拒否したつもりになる、PathBases を包むと拒否を免れる変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の署名のハッシュ試験は record の行を通らず、既存の篩の拒否は欄の検出で成功してしまう。在庫の読者・ハッシュ・生成前拒否の境界へ主となる3件を追加し、既存の Project の準備を共有した。PathBases の拒否は既存の表へ行を足し、別の試験へ重ねていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の collect・validate_inventory・record_structure・TypeGraph・generate・Manager を使う。処理系の段を置き換えず、本物の在庫と CLI を使用する。全体だけの述語と任意の制約は、JSON の読者へ明示した入力を渡す。

本番のコードは derive.py が57行追加・29行削除、type_graph.py が5行追加・1行削除（計62行追加・30行削除）である。試験は test_derive.py が143行追加・2行削除であり、削除の2行は既存の表の列挙と型名の照合の書換えである。既存の試験の削除、拒否の行の削減、ignore の追加はない。新しい試験は深い入れ子や長いリストを使わず、10秒を超える単独の試験は追加していない。Lean の定義を行にした試験ではないため、Lean の定義名を期待の出典とする行はない。

## 共通指示10の grep

```sh
git diff 790d706e0418073fb0c03fb0bb48488cd853c21b -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

`git diff --check` は出力なし・終了0であった。

出力0行、grep の終了値1である。対象の Rust のディレクトリの差分自体が0であり、試験外の該当行も0である。篩の型と述語を真・Top・空へ既定化する処理は追加していない。依存の走査で名前付き record 以外を辺から除くのは宣言グラフの範囲の限定であり、述語の検証とハッシュ、生成前の義務の拒否は別に保持する。事実も義務も捨てて受理しない。

## 計画からのずれと申し送り

版の切り替えと篩型の読取りは前単位のままとし、この単位は在庫の追加行とグラフ・ハッシュ・明示拒否だけを扱った。R40.21 が対応するまでは `recordPredicate` と `kind: "alias"` を明示拒否する。全体だけの義務と別名の拒否の試験は、R40.21 で扱う形へ変えるまで残す。

標準のソースを変えていないため、gen_skill と標準の本体の個別4件は対象外である。新しい試験は Python だけであり、Cargo の `--exact` で名指しする新しい Rust の試験はない。Lean のビルド、check-formal.sh、長い検査、golden の network の10入力は未実施である。レビューと取り込み・受け入れは取りまとめが行う。

取りまとめの work は担当では未実施であり、[r40/results.md](../results.md) の群の締めの行を正とする。
