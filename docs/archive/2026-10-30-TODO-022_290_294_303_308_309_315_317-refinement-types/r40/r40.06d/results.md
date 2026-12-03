# R40.06d の実装結果

2026-11-19。基準 B_WORK は `e7512ae1dee70d6131d3a87dd4707ee634e9c563`。git の書き込み操作は行っていない。コマンドの作業ディレクトリは `<repo>` である。

## 範囲と変更したファイル

J-R40-16 の案aに従い、List の長さの下限を、既存の強連結成分ごとの最小費用へ反映した。処理系の型検査・受理規則・公開の署名・標準のソース・生成テンプレートは変更していない。P1 と Lean の行との照合は、この単位では対象外である。

| ファイル | 変更 |
|---|---|
| `tools/derive/type_graph.py` | 篩の基を型の辺・型パラメータ・縮小器の等値制約の走査へ含める。List の長さの下限から、同じ成分内の必要な要素の費用を加算する。 |
| `tools/derive/test_derive.py` | 在庫形式の型の木を直接渡し、有限基底・最小費用・拒否を対照する表形式の試験を1件追加した。既存の試験と期待は変更していない。 |
| `r40/r40.06d/results.md` | 本記録。 |

`private/AGENTS.md` はこの worktree に存在しなかった。先に [R40.06b の結果](../r40.06b/results.md)と [R40.06c の結果](../r40.06c/results.md)を読んだ。`units.md` の当該単位の節と依頼文の写しに食い違いはない。ただし、`judgments.md` の冒頭には依頼文が指す設計者の回答表がなく、J-R40-16 の本文は案aを推す記述のままであった。依頼文の補足の明示回答（案a）を採った。

## 費用の意味と対応範囲

既存の費用は、再帰する成分内の record の節点数である。同じ成分内の record は1節点を持ち、別の成分の生成には独立した予算を使う。この意味を保ち、List の下限が `k > 0` なら費用を `k × 要素の最小費用` とする。要素の最小費用が未定なら有限基底を確定しない。下限が0なら、要素の有限基底がなくても空Listの費用は0である。

対照の Pair2 は、`Pair2.items: List[Leaf]{xs | 2 <= List.length(xs)}` と `Leaf.next: Option[Pair2]` の2つの record で同じ成分を作る。Leaf は None を選べるので最小1、items は葉2つ分の2、Pair2 全体は自身の1を足して3である。成分の外の record まで費用を合算する変更は行っていない。

List の自己に対する `listLength` と整数定数の比較（`eq`・`le`・`lt`、整数の `compare` の `eq`・`le`・`lt`・`ge`・`gt`）、連言、真、重なった篩の層を読む。大小の向きと厳密不等号を整数の上下限へ直す。対応外の関係・選言などを0へ落とさず `derive.unsupported_refinement`、上下限が矛盾する場合は `derive.empty_refinement` とする。拒否の理由は費用を未確定のまま保持し、対象から到達する record の Property の検査で報告する。無関係な宣言だけを理由に対象を拒否しない。これらは最小費用を誤って確定させないためのグラフ内の判定であり、生成の実装ではない。

List 以外の篩では、基の型に含まれる節点の費用を読む。述語への所属を成功と判定する処理はない。既存の生成入口の `reject_refined_target` は維持しているため、篩付きの対象を生成できるようにはしていない。R40.20・R40.22 では、在庫の検証・意味ハッシュ・生成・縮小の対応と併せてこの費用計算を接続する必要がある。

## 修正前の再現

本番のコードを変える前に、新規の試験を実行した。

```text
python3 -B tools/derive/test_derive.py FiniteBases.test_refined_container_finite_bases
FAIL: test_refined_container_finite_bases (__main__.FiniteBases) (case='positive-self')
AssertionError: 0 not found in set()
Ran 1 test in 0.001s
FAILED (failures=16, errors=1)
```

16行の失敗は、篩の基を辺として読まず、自己再帰・相互再帰を再帰の成分として認識しないものであった。残り1件のエラーは試験の準備の誤りであり、型パラメータを持つ Tree の再帰の参照へ引数を渡していなかった。この参照を `Tree[T]` に直し、試験の期待は変更していない。修正後は、下限が必要な費用・有限基底・拒否までを検査している。

## 完了条件と局所の検査

新規の試験の存在を、実行の成功とは別に確認した。Python の試験だけを追加したため、完全名の収集は unittest の既存の読込み口を使った。

```python
import sys
import unittest
sys.path.insert(0, 'tools/derive')
import test_derive
suite = unittest.defaultTestLoader.loadTestsFromTestCase(test_derive.FiniteBases)
for test in suite:
    print(test.id())
print('tests:', suite.countTestCases())
```

```text
test_derive.FiniteBases.test_refined_container_finite_bases
tests: 1
```

成功の確認は、完全名を指定して実行した。

```text
python3 -B tools/derive/test_derive.py -v FiniteBases.test_refined_container_finite_bases
test_refined_container_finite_bases (__main__.FiniteBases) ... ok
Ran 1 test in 0.001s
OK
```

| 完了条件 | 上の完全名で実行した表の行と確認結果 |
|---|---|
| (a) 正の下限を持つ自己再帰の拒否 | `positive-self` が `derive.no_finite_base`。有限基底は未確定（`None`）であり、費用0ではない。 |
| (b) 有限基底の対照 | `ordinary-tree` の最小1・欄0、`two-leaves` の最小3・欄2。同じ成分の葉2つ分を含む。 |
| (c) 下限のない篩 | `upper-only` の最小1・欄0、`upper-parameter` の `List[T]` の欄0。型パラメータと縮小器の等値制約も残る。 |
| 新しい対照の行 | 厳密不等号、逆向きの比較、等号、連言、複数の篩の層、0と負の下限、外側が空にできる入れ子、相互再帰、必須の篩付きの辺、Integer の予算の上限、未対応の関係と矛盾、無関係な record の通過。22行と拒否4行を実行した。 |

最終の実装で Python 全件を実行し、完了条件の全件は成功した。

```text
python3 -B tools/derive/test_derive.py
Ran 54 tests in 101.180s
OK
exit: 0
```

Rust の lib の存在の確認も、最後の全件の成功・失敗の確認とは別に実行した。この単位で Rust の試験は追加していない。

```text
cargo test -p benitoite --lib -- --list
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.15s
2119 tests, 0 benchmarks
exit: 0
```

局所の検査の最後に lib 全件を一度実行した。2080件成功・sandbox の既知の6件失敗・既存の除外33件であり、その他の失敗はない。既存の除外は変更していない。

```text
cargo test -p benitoite --lib
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
running 2119 tests
test result: FAILED. 2080 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 100.61s
exit: 101
```

**sandbox の既知の失敗**は次の6件である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

前の4件は `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、後の2件は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` である。終了101を全件の成功とは数えていない。

Cargo の局所の検査は `rtk proxy` 経由で出力を加工せず、subprocess に1200秒の上限を指定して実行した。上限に達したコマンドはない。Python だけを変更しており、以下の検査後に Rust のソースの変更はない。

```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 36.14s
exit: 0
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.22s
exit: 0
cargo fmt --all -- --check
exit: 0
```

fmt は出力なしであり、整形による Rust の変更は発生していない。

## 途中の検査と修正

最初の Python 全件は `Ran 54 tests in 101.372s`、`OK` であった。その後、補助の関数を `_` 付きの非公開名へ揃え、追加の診断文を定数へまとめた。

見直しでは、長さを解析できない無関係な record が1つあると、通常の対象までグラフの構築時に拒否する問題を再現した。

```text
unrelated refined record blocks ordinary target: derive.unsupported_refinement: minimum requires simple List length bounds
```

これを、理由と未確定の費用を保持し、到達する対象の検査で拒否する形へ修正した。新規の表の拒否4行では、同じグラフにある無関係な Plain の通過と、問題の Node の拒否の両方を確かめる。

また、担当が Python 全件と全ターゲットのビルドを並行させた実行では、ビルドによる CLI バイナリの更新を検出して次の2件が失敗した。ソースの意味の失敗や sandbox の失敗とは分け、この実行を完了の証拠には使わない。以降はビルドが完了した入力で Python 全件を実行した。

```text
ERROR: test_new_imports_stay_in_the_region_and_alias_collisions_are_rejected (__main__.Management)
derive.DeriveError: embedded input mismatch
ERROR: test_older_inventory_record_requires_new_review_and_protects_old_body (__main__.Management)
derive.DeriveError: input hash mismatch: <repo>/target/debug/benitoite
Ran 54 tests in 109.393s
FAILED (errors=2)
```

## test-audit の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 在庫形式の型の木から求める有限基底の有無、成分内の最小節点数、`derive.no_finite_base` の拒否、篩の基にある依存・型パラメータ・縮小器の等値制約の保存を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 篩の基を辺から落とす、List の正の下限を0にする、厳密不等号の1を落とす、連言や重なった層の一方を落とす、空にできる外側の容器に要素の有限基底を要求する、未対応の関係や矛盾を費用0で受ける変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の再帰生成の試験は篩のない容器を使う。既存の篩の生成拒否の試験は、グラフへ渡す前に篩を拒否するため、この費用計算を検査できない。依頼されたグラフの境界へ1件の表形式の試験を追加し、型・述語・在庫の準備を共有した。受理と拒否を同じ試験で対照し、他の層へ重ねて試験を加えていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の `TypeGraph`・`minimum`・`cost`・`validate` を使い、実際の在庫の行と同じ辞書を入力する。公開の契約や生成入口への試験専用の変更はない。

試験の削除、期待の変更、拒否の行の削減、ignore の追加はない。深い入れ子や長いリスト、10秒を超える新規試験は追加していない。Lean の定義を行にした表ではないため、Lean の定義名を期待の出典とする行はない。期待は手で数えた最小節点数と J-R40-16 の規則から書き、実装の出力から写していない。

## 共通指示10の grep と差分の確認

```sh
git diff e7512ae1dee70d6131d3a87dd4707ee634e9c563 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行・grep の終了値1である。Rust の対象ディレクトリの差分自体が0であるため、試験外の該当行も0である。Python の `_MinimumError` を捕えた後の `continue` は、理由を `_minimum_errors` に保存し、費用を `None` のままにする。到達する record の `validate(..., 'property')` がこの理由で拒否するため、事実や義務を捨てて受理する処理ではない。`true` の述語の通過は実際の真の構成子だけを読むものであり、評価不能な述語の既定化ではない。

`git diff --check` は出力なし・終了値0であった。本番のコードは `type_graph.py` が83行追加・1行削除、試験は `test_derive.py` が130行追加・0行削除である。削除した本番の1行は、各 record の費用を求める式を例外の保持を伴う形へ移したものである。既存の試験は削除していない。

## 計画からのずれと申し送り

担当は指定された2ファイルと本記録だけを変更した。List の対応外の述語と矛盾する長さを明示的に拒否する行は、未知の下限を費用0として扱わないために加えた。生成・縮小と、型検査の受理や診断の変更は行っていない。

取りまとめの補足に従い、`scripts/check.sh --level work` は担当では未実施であり、取りまとめへ委ねる。Lean のビルド、`scripts/check-formal.sh`、長い検査、golden の `network/` の10入力も未実施である。標準のソースを変更していないため、`gen_skill` と標準の本体の個別4件は対象外である。新規の試験は Python だけであり、Cargo の `--exact` で名指しする新規の Rust 試験はない。レビューと受け入れは取りまとめが行う。
