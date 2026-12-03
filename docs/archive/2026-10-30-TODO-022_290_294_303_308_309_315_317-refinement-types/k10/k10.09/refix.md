# K10.09 期待台帳の証拠の再固定

開始版は `eba4aaff7f1569abc4c3e8422033b0ff1059d050`（`m014/k10-int`）。
[合成レビュー後半の中-1](../../reviews/RV-K10.09-second.md#中-1-期待台帳の指紋が現在の-exchange-manifestjson-と合っていない)に対し、[J-R60-11 の案 A](../../r60/detail.md#j-r60-11-ゴールデンの文言の変更で変わる比較の期待の証拠をどう再固定するか)を適用した。

## 更新前の不一致

[K10.08 の記録](../k10.08/named-final-counts.md#全比較の計画に残る証拠の差)と同じ二つの照合を実行した。
`draft.py` を読み込んで `expected_changes()` を直接呼ぶと「承認済みの登録と現行期待が異なる」で停止した。
また、現行台帳を一つの `surface-all` 単位として `_require_independent_surface_expectations()` に渡すと、最初の対象外の鍵 `('golden', 'testdata/concurrency/c12-all-results.bnt', 'program', None)` で `approved surface expectation lacks its independent material` となった。計画の作成や書き出しは起動していない。

## 更新した証拠と全行の比較

[期待台帳](../../../../../scripts/check/fixtures/formal-surface-expectations.json)の P1 対象外 24 行で、[交換 manifest](../../../../../crates/benitoite/tests/desugar_export/exchange-manifest.json)を指す `evidence` の SHA-256 だけを更新した。大きさは更新前後とも 590,459 バイトである。

| 更新前の SHA-256 | 更新後の SHA-256 |
|---|---|
| `54bee26f5bae462da9553e887ac30f024f1e69c5ad889e0d12631da864874be8` | `778b3d9f5ba63ae8943053268c8d5746fca498e9a893fc792fdd1afe9db2f52c` |

独立起草には `draft-surface-expectations` と同じ `_draft_surface_expectations()` を使った。CLI は出力先をリポジトリ内に限るため、一時ファイルを指定の場所に置く条件では関数を直接呼び出した。独立起草は 523 行、説明のない行は 0、開始版との判定差は 0 だった。独立起草に含まれない別承認の `budget-whole-inner` 1 行は、証拠を含めて開始版と同じである。

開始版と更新後の 524 行を比較した。全行で鍵・順序・判定（Rust と Lean の `status`・`code`・`location` と `comparison`）・承認は同じで、`batch` と `reason` にも差はない。24 行では該当の証拠参照だけが変わり、ほかの 500 行は行全体が一致した。更新後の証拠 1,003 種を実ファイルの大きさと SHA-256 に照合し、すべて一致した。

リポジトリの根から、次の読み取り専用のコマンドで全行の比較と照合を再実行できる。

```sh
PYTHONPATH=scripts/check python3 -B - <<'PY'
from copy import deepcopy
import json
from pathlib import Path
import subprocess

import formal_plan as f

base = "eba4aaff7f1569abc4c3e8422033b0ff1059d050"
ledger = Path("scripts/check/fixtures/formal-surface-expectations.json")
manifest = "crates/benitoite/tests/desugar_export/exchange-manifest.json"
old_ref = dict(path=manifest, bytes=590459,
               sha256="54bee26f5bae462da9553e887ac30f024f1e69c5ad889e0d12631da864874be8")
new_ref = f._reference(f._REPO, f._REPO / manifest)
assert new_ref == dict(path=manifest, bytes=590459,
                      sha256="778b3d9f5ba63ae8943053268c8d5746fca498e9a893fc792fdd1afe9db2f52c")
start = subprocess.check_output(["git", "show", f"{base}:{ledger}"])
before = json.loads(start)
after = f._read(ledger)
draft = f._draft_surface_expectations()
index = lambda rows: f._unique(list(rows), lambda row: f._row_key(row["key"]), "期待")
approved = index(before)
independent = index(item["draft"] for item in draft["drafts"])
assert len(approved) == len(after) == 524
assert len(independent) == 523 and not draft["unexplained"]
assert independent.keys() <= approved.keys()
assert approved.keys() - independent.keys() == {("golden", "budget-whole-inner", "program", None)}
for key, row in independent.items():
    for field in row.keys() - {"approval", "evidence"}:
        assert row[field] == approved[key][field], (key, field)

expected = deepcopy(before)
changed = 0
for row in expected:
    refs = [ref for ref in row["evidence"] if ref["path"] == manifest]
    if refs:
        key = f._row_key(row["key"])
        assert row["reason"] == "outOfScope" and row["comparison"] == "notComparable", key
        assert row["lean"]["status"] == "outOfScope" and row["rust"]["status"] == "accepted", key
        assert refs == [old_ref] and new_ref in independent[key]["evidence"], key
        refs[0].update(bytes=new_ref["bytes"], sha256=new_ref["sha256"])
        changed += 1
assert changed == 24 and after == expected
encode = lambda ref: json.dumps(ref, separators=(",", ":")).encode()
assert start.count(encode(old_ref)) == 24
assert ledger.read_bytes() == start.replace(encode(old_ref), encode(new_ref))

refs = {tuple(sorted(ref.items())) for row in after for ref in row["evidence"]}
assert len(refs) == 1003
for ref in sorted(refs):
    f._artifact(f._REPO, dict(ref))
f._require_independent_surface_expectations({"units": [{"stage": "surface-all", "expected": after}]})
print(f"台帳 {len(after)} 行、独立起草 {len(independent)} 行、未説明 {len(draft['unexplained'])} 行")
print(f"証拠だけ変更 {changed} 行、行全体が不変 {len(after) - changed} 行")
print(f"証拠 {len(refs)} 種の指紋と独立期待の照合が一致")
PY
```

## 検査結果

| 検査 | 結果 |
|---|---|
| 現行台帳と独立期待の照合 | 終了 0。台帳の写しの SHA-256 を旧値に戻すと証拠の不一致、`comparison` を変えると判定の不一致として、それぞれ拒否した |
| [K10.08 の起草台本](../k10.08/draft.py)の `expected_changes()` | 終了 0。現行の 524 行と一致した。計画全体の起草は未実施 |
| `scripts/check.sh --level work --base eba4aaff7f1569abc4c3e8422033b0ff1059d050 --only python_syntax` | 終了 0。検査用の Python の構文解析に成功 |
| `formal_plan.py` の表層関連の自己検査を個別実行 | 終了 0。`_test_surface_verdicts`（判定の差の拒否）、`_test_program_scope`（P1 対象外の照合）、`_test_program_surface_counts`（群別件数）、`_test_publish_surface_reports`（表層報告の参照） |

この環境では `ps` を実行できない。自己検査の一括入口 `--self-test` には、macOS で `ps` による常駐量の監視を使う `_test_memory_limits` などが含まれるため、一括実行はせず、表に挙げた `ps` を使わない項目と実台帳の照合を個別に実行した。 `lake` と全比較は実行していない。

## ほかの固定資料

`git grep` で新旧 SHA-256 の先頭（`54bee26f`、`778b3d9f`）と manifest のパスを検索した。再固定前の SHA-256 が現行台帳の外にあったのは、[K10.05 の登録結果](../k10.05/results.md)、[K10.05 の登録レビュー](../../reviews/RV-K10.05-registration.md)、[K10.08 の件数の記録](../k10.08/named-final-counts.md)、[K10.09 の合成レビュー後半](../../reviews/RV-K10.09-second.md)の 4 件である。いずれも当時の記録であり、変更していない。旧 R50.20c・R60.23 の台帳にも当時の manifest の指紋が残る。現行の照合用に更新を要する固定資料は、指定の台帳以外には見つからなかった。

[K10.05 の登録時の検査](../k10.05/verify_adoption.py)の `verify_registered()` を現行版に当てると、台帳の再固定後も「交換 manifest の入力外の欄が変わった」で止まる。登録時の manifest と現行の固定件数の差を拒む検査であり、台帳を最新にしてもこの結果は変わらない。登録時の資料・旧計画・manifest・処理系は変更していない。
