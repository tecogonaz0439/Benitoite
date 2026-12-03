# R50-L.13b の実装結果

2026-11-24。基準 B_WORK は `95a5f39fac4e1eb5e8238ac99da8e525f5ce4994`、ブランチは `m014/r50-l.13b` である。

## 固定証明書の適用条件

固定表を作る台本は、優先番号 0 の照会で再生した証明書だけを保存する。R50.17 の `generated-record-property` で拒否された 72 件を元の観測と照合すると、72 件とも優先番号 0 で同じ鍵の固定証明書が成立し、別候補では前提が異なっていた。[固定表の生成台本](../../../../../formal/tests/StandardBundleCertificates.lean) [R50.17 の再現](../r50.17/results.md#generated-record-property-の照会収集)

優先番号 0 の走査が検査済みで照会の不整合がなく、その鍵に一つだけ観測があり、固定証明書がそこで成立した場合に限り、別候補への適用を同じ前提と目標を持つ照会に絞る。適用する証明書は、その候補の値の文脈と操作数の上限で独立に再検査する。前提か目標が異なる場合は内部の証明を試し、成立しなければその候補の義務を未証明とする。元の走査で適用先を確定できない鍵は固定表で検査し、拒否や打ち切りを記録する。標準本体の上限は 40,960 操作である。

標準本体のある候補で、保留が枝の追加事実に限られる場合は、追加事実を仮定せずに同じ候補を再検査する。本体が検査済みとなり、先の走査で供給した各証明書が同じ鍵・前提・目標・sort・上限の照会で成立する場合に、この再検査を採る。先の走査に証明書の拒否、打ち切り、照会の不整合があれば、その結果を報告する。

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/CertificateScan.lean` | 標準本体の走査で、固定証明書の適用先を元の検査済みの照会に照合する |
| [`CheckFixedProofCollection.lean`](../../../../../formal/tests/CheckFixedProofCollection.lean) | `generated-record-property` を準備し、`Benitoite.Test.Property.integer` の固定証明書を使う正例と、同じ鍵の証明書を壊す負例を実行する |
| [`Axioms.lean`](Axioms.lean) と本記録 | 変更箇所の公理の表示と局所検査の証拠を記録する |

## 完了条件と検査

以下の `L` は `LAKE_LOCK_DIR=<共有ロックの置き場> <ロックの包み> codex-r50` である。Lean の既定ビルドは `lakefile.toml` の `-M 12288` を使い、個別の検査では同じ値を指定した。

| 完了条件・検査 | コマンドと出力 |
|---|---|
| 既定ビルド | `L build` は終了 0、`Build completed successfully (2752 jobs).`。最終差分はロック待ち 0 秒、実行 83 秒。`sorry` の警告と `sorryAx` は 0 行 |
| 照会走査の生成物 | `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` は終了 0、出力なし |
| 未変換入口とバッチ | `L env python3 -B <unit>/../r50.17/check_handoffs.py exchange <record-prefix> <出力> generated-record-property` は終了 0、実行 16 秒。未変換入口は `stage=collected`、`reason=null`、`result.ok=true`。Rust は受理、対象外 0。バッチは `matched=30`、他の分類はすべて 0 |
| 未変換入口の再検査 | 下記の `surfaceCheck` は終了 0、実行 9 秒。`stage=rechecked`、`round=0`、`reason=null`、`nextRound=null`、`result.ok=true`。選択した本体は 122 件で、応答・証明書の拒否・比較上限超過は各 0 件 |
| 固定証明書の正例と負例 | `L env lean -M 12288 --run <unit>/CheckFixedProofCollection.lean <corpus> <builtins> <stdlib>` は終了 0、実行 97 秒。下に出力を示す |
| 修正前の失敗 | 上の固定例を基準版の `CertificateScan.olean` で起動して終了 1、実行 32 秒。正例で `incomplete=true, integrityError=true, strict=true, queries=38` となった |
| 標準の束の受理 | `L env lean -M 12288 --run tests/StandardBundleCertificates.lean check N <input> <builtins> <operators>` は 8 束とも終了 0、実現 550・受理 550・保留 0。下に各束の出力を示す |
| 公理 | `L env lean -M 12288 <unit>/Axioms.lean` は終了 0。依存は `propext`、`Classical.choice`、`Quot.sound` の範囲である。下に完全名を示す |
| 照会走査の既存例 | `L env lean -M 12288 tests/CertificateScan.lean` は終了 0。`2492 declarations audited, no unexpected axioms or sorryAx`。同じ候補での衝突 2 件の拒否、sort の詰め替え、打ち切り、照会の不整合、record 射影、開いた場合と閉じた場合の逆向きの合流を確認した |
| 差分 | `git diff --check` は終了 0。下記の本番 Rust 差分の `grep` は終了 1、該当 0 行 |

```sh
git diff 95a5f39fac4e1eb5e8238ac99da8e525f5ce4994 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

未変換入口で収集した 517 の観測は、内部証明 410、供給済みの証明書 35、別候補で未証明の義務 72 であった。対象の `Property.integer` では優先番号 0 の固定証明書 23 件が成立し、優先番号 1〜5 の未証明の義務は順に 18・9・18・18・9 件であった。確認したプログラムは 1 件であり、照会文書の外部応答を要する行は 0 件であった。

`check_handoffs.py` が書いた初回照会の `queryRows` が空であることを確認し、同じ `basis` と空の `rounds` を持つ応答索引を作った。その索引を未変換入口に渡し、応答 0 回の再検査を実行した。次の `D` は `check_handoffs.py` が作った一入力のディレクトリである。

```sh
python3 -B - "$D" <<'PY'
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
queries = json.loads((root / "program/queries-0/queries.json").read_text())
report = json.loads((root / "program/report-0.json").read_text())
assert report["result"] == {"ok": True}
assert report["proofExchange"]["stage"] == "collected" and report["proofExchange"]["reason"] is None
assert queries["basis"] == report["proofExchange"]["basis"] and queries["queryRows"] == []
index = {"version": 1, "runs": [{"basis": queries["basis"], "rounds": []}]}
(root / "empty-answer-index.json").write_text(json.dumps(index) + "\n")
PY
L env <formal-bin>/surfaceCheck "$D/exchange/corpus.json" "$D/exchange/builtins.json" \
  "$D/exchange/stdlib.json" golden generated-record-property "$D/recheck.json" \
  --read-answers "$D/empty-answer-index.json" --write-queries "$D/recheck-queries" \
  --write-certificates "$D/recheck-certificates" --proof-multiplier 10 --proof-steps 100000
```

```text
fixed Property.integer proof: corrupted=false, status=undetermined, incomplete=false, integrityError=false, strict=true, queries=0
fixed Property.integer proof: corrupted=true, status=rejectedCertificate, incomplete=true, integrityError=true, strict=false, queries=0
```

修正前の対照は、`L env /bin/bash -c 'export LEAN_PATH="$1:$LEAN_PATH"; shift; exec lean -M 12288 --run "$@"' r50 <基準版のモジュールを含む検索パス> <unit>/CheckFixedProofCollection.lean <corpus> <builtins> <stdlib>` で実行した。検索パスには最初のビルド前に保存した `CertificateScan.olean` を置き、ほかのモジュールは最終の既定ビルドの成果物を指す。修正前の固定例は次の理由で失敗した。

```text
uncaught exception: fixed Property.integer proof: corrupted=false, status=undetermined, incomplete=true, integrityError=true, strict=true, queries=38
```

### 標準 8 束の出力

```text
bundle 1: realized=64 accepted=64 deferred=0 agrees=true
bundle 2: realized=72 accepted=72 deferred=0 agrees=true
fixed certificates: another body's proof and a shifted position rejected
bundle 3: realized=68 accepted=68 deferred=0 agrees=true
bundle 4: realized=75 accepted=75 deferred=0 agrees=true
bundle 5: realized=54 accepted=54 deferred=0 agrees=true
bundle 6: realized=70 accepted=70 deferred=0 agrees=true
bundle 7: realized=76 accepted=76 deferred=0 agrees=true
bundle 8: realized=71 accepted=71 deferred=0 agrees=true
```

### 公理の出力

```text
'_private.Benitoite.Release.Refinement.Surface.CertificateScan.0.Benitoite.Release.Refinement.Surface.CertificateScan.fixedBody' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CertificateScan.0.Benitoite.Release.Refinement.Surface.CertificateScan.sameQuestion' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CertificateScan.0.Benitoite.Release.Refinement.Surface.CertificateScan.fixedSource' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CertificateScan.0.Benitoite.Release.Refinement.Surface.CertificateScan.inspectFixedBody' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CertificateScan.0.Benitoite.Release.Refinement.Surface.CertificateScan.body' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.collectWith' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.collect' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.observe' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.observe_result' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## test-audit の作成時の関門

1. 標準本体を実際に準備して照会を収集し、元の照会に合う固定証明書で収集が完了することと、同じ鍵の不正な証明書を拒否して収集を未完了とすることを確かめる。
2. 別候補の異なる前提で証明書を使い回すと正例が失敗する。固定表の拒否を一律に通すと、存在しない前提番号を指定した負例が失敗する。
3. 標準の束の受理は通常検査の契約を確かめる。既存の照会の対照は利用者の証明書を検査し、固定表の適用条件は通らない。今回の対照は標準表の準備に続けて収集と報告の公開入口を通す。
4. 標準表の準備、照会の収集、報告の既存入口を使う。負例は準備済みの入力の一鍵だけを置き換える。

## 計画との差と申し送り

`check_handoffs.py exchange` の初回は、未変換入口が `stage=collected`、`result.ok=true` となり、固定証明書の拒否 72 件は別候補の未証明の義務として報告された。続く台本は、標準本体で従来から保留されていた照会 38 件の `productionLimit=40960` と `comparisonLimit=40960` を読んで `query comparison limit differs` で終了 1 となった。照会 38 件を `answer_proof_queries` に直接渡した試行も、最初の鍵の `unknown definition path` で終了 1 となった。38 件の義務はすべて枝の追加事実であり、追加事実を仮定せずに行う本体の再検査を加えた。

`cargo test --offline -p benitoite --test desugar_export named::export_generated_record_property -- --exact --nocapture` は、共有 Cargo ビルド先と `CARGO_INCREMENTAL=0` を指定して終了 101 であった。共有の試験実行ファイルは別の作業木の `CARGO_MANIFEST_DIR` を埋め込んでおり、この作業木の出力先を `output must stay inside this repository` で拒否した。照会の検査には R50.17 が再現に使った交換の三文書を再利用した。[書き出しと元の検査](../r50.17/results.md#generated-record-property-の照会収集)

最初の修正前の対照は、モジュールの検索パスに依存の `.olean` がそろわず起動前に失敗した。依存をそろえた後、上の修正前の失敗を確認した。ロックの待ち中に行った `ps -p <pid>` は `Operation not permitted` となった（sandbox の既知の失敗）。

作業末の work（`formal_build`）、sandbox 外の試験、別機の実行、全比較は取りまとめの割り当てであり、単位では未実施である。

## 入出力の照合値

| 資料 | バイト | SHA-256 |
|---|---:|---|
| `generated-record-property-corpus.json` | 191,317 | `e1fdab67855349b8856cb6ee4c6c0aaf1c61d775bd647fbd340baf2248f6be28` |
| `generated-record-property-builtins.json` | 3,088 | `e589cebf4c04621817d46fa782f187eb960991166926a0d35b8534666a4db593` |
| `generated-record-property-stdlib.json` | 32,071 | `7f51d245a14302f9350d2823d02c57f3b681719eac6be008f8e74f2f0c3a3717` |
| `standard-bodies-input.json` | 1,337,347 | `fa7a40ae3218ec40eccc1d3c294595f3bc778b36965d8009d4d96394c468bd79` |
| `standard-bodies-builtins.json` | 139,095 | `84608a8e2b8e888862d9065b12e81b9e4640ce382713ac47d4eb0531feeb495e` |
| `standard-bodies-operators.json` | 9,281 | `984fe59c8d279c2e28a906446288a7bb8fb123f9da701da08536efe1cdd0c5b7` |
| 既定ビルドの最終出力 | 393,239 | `9ac16a76fb789463cc04745c55f6fe2364778d0d8e49f1c3a8cbb5f3cc97330b` |
| 基準版の `CertificateScan.olean` | 608,008 | `3a0c9a84d075cf0b694bd0af769a2b075887f0baeed9f4e20c6d76538022b73c` |
| 台本の集約 `report.json` | 25,725 | `80ad02f0aa2e454250d6bbd9eec999aa3675368136d483eca8abd833c4824388` |
| 未変換入口の初回報告 | 1,715,821 | `239dfff5a1cd7eabad5d6f93cdbb658e77f7d638b1fd0a8453a449ec43594bf3` |
| 未変換入口の初回照会 | 593 | `a8459536fe557b0f655d5633f6d8c06e3760966cd420a92bdeb04dffa7c1cd6f` |
| 未変換入口の再検査報告 | 1,734,132 | `49eeb8ba207866e16797608044c94b8d32cc026b7f8efb8812c28a02856382c7` |
| バッチの報告 | 314,944 | `8f5f5f380071273ce2d7112ea8ef803fe2ed1b55fd8081d5925c5e207b5c6899` |

## レビューの処置

基準は `2670098515afd8278d14d3247b333bef7975e0bd` である。[RV-R50-L.13b](../../reviews/RV-R50-L.13b.md)

### 観測と作業計画

優先番号 0 で成立した固定証明書を別候補で使う条件と、問いが異なる場合の `declined` を C3 に記した。固定証明書を渡さない分岐の注釈もその動作に合わせた。枝の追加事実を仮定しない再検査は C1 に定め、単位の行に計画の変更として記した。[C1・C3](../signatures.md#1-証明書) [単位の行](../units.md#4-lean-先行と-r50-l06-の共同作業)

再検査を採った場合、仮定しなかった各照会を観測の `status="unused"`、`reason="branch fact not assumed in checked replay"`、`obligation="branchFact"` で報告する。元の照会と依存を表示し、応答を要求する照会と再計算で照合する照会からは除く。枝の事実を仮定しなかったことを示す内部状態を加え、報告には既存の欄を使った。

`CheckFixedProofCollection.lean` を `formal/tests/` に移し、壊した固定証明書で通常の検査も拒否することをアサーションにした。三つの再検査条件の対照は、全比較が既に呼ぶ `formal/tests/CertificateScan.lean` に置いた。[移した固定例](../../../../../formal/tests/CheckFixedProofCollection.lean) [再検査の対照](../../../../../formal/tests/CertificateScan.lean)

### 固定例の作成時の関門

1. 照会の収集と報告の入口で、採った再検査が使わなかった照会を残すことと、三つの条件を満たさない再検査では元の照会を発行することを確かめる。既存の破損対照は通常の検査による拒否も確かめる。
2. 枝の事実の観測を消す、再検査が検査済みであることを見落とす、供給済みの証明書の前提の変化を見落とす、または合流など枝の事実以外の保留を許すと、それぞれ対照が失敗する。
3. 既存の正例は三条件がすべて成り立ち、既存の破損対照は再検査に入る前に失敗する。今回の対照は、条件分岐に入らない対照と、再検査を採れない二種類の対照を区別する。
4. 標準本体として準備した表層プログラムを既存の `CertificateScan.collect` と `ProofQueries.report` に渡す。本番コードに試験用の引数や入口を加えていない。

### 条件を一つずつ外した対照

`CertificateScan.lean`（本番）の一時の写しを条件ごとに作った。`L env lean -M 12288 --root=<写しの根> -o <一時の検索パス>/Benitoite/Release/Refinement/Surface/CertificateScan.olean <写しの根>/Benitoite/Release/Refinement/Surface/CertificateScan.lean` でコンパイルした。一時の検索パスではこのモジュールだけを差し替え、ほかは既定ビルドの成果物を指す。その検索パスを `LEAN_PATH` の先頭に置き、`L env lean -M 12288 tests/CertificateScan.lean` を各版に実行した。いずれも指定のアサーションで終了 1 となった。

| 一時の写しで外した処理 | 失敗した対照 | 優先番号 0 で観測した状態と義務 |
|---|---|---|
| 再検査の結果に `unused` を記録する処理 | `unused branch fact` | 観測なし |
| `checked.progress == .checked` | `replay requires the fact` | `required/required` と `unused/branchFact` |
| `unless retained do return scanned` | `supplied proof changes premises` | `undetermined/required` と `unused/branchFact` |
| 保留した各鍵の義務が一つの `.branchFact` であることの確認 | `join is also pending` | `unused/branchFact` が 3 件 |

### 再検査の結果

Lean の実行には前節と同じ `L` を使った。一ファイルの検査には `-M 12288` を指定した。交換の三文書と標準の束の入力は、前節の照合値に記した同じ資料を用いた。

| 対象 | コマンドと出力 |
|---|---|
| 既定ビルド | `L build` は終了 0、`Build completed successfully (2752 jobs).`。ロック待ち 316 秒、実行 28 秒。`sorry` の警告と `sorryAx` は 0 行。初回の `ProofQueries.lean` の `Invalid match expression` は義務の型を明示して解消した |
| 生成物の照合 | `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` は終了 0、出力なし |
| 既存例と再検査の対照 | `L env lean -M 12288 tests/CertificateScan.lean` は終了 0。`2498 declarations audited, no unexpected axioms or sorryAx`。再検査の対照は 4 件とも成功した |
| `generated-record-property` の照会収集と比較 | `L env python3 -B <unit>/../r50.17/check_handoffs.py exchange <record-prefix> <出力> generated-record-property` は終了 0。 `stage=collected`、`result.ok=true`、未使用の枝の事実 38 件、外部応答を要する照会 0 件。バッチは `matched=30`、その他 0 件 |
| 未変換入口の再検査 | 前節に記した方法で空の応答索引を渡す `surfaceCheck` は終了 0。`stage=rechecked`、`result.ok=true`、選択された本体 122 件、応答 0 件、未使用の枝の事実 38 件 |
| 固定証明書の正例と負例 | `L env lean -M 12288 --run tests/CheckFixedProofCollection.lean <corpus> <builtins> <stdlib>` は終了 0。正例は `strict=true, queries=0, unusedBranchFacts=38`。負例は `status=rejectedCertificate, incomplete=true, integrityError=true, strict=false` |
| 標準の束 | `L env lean -M 12288 --run tests/StandardBundleCertificates.lean check N <input> <builtins> <operators>` は 8 束とも終了 0。実現・受理はともに束 1 から順に 64・72・68・75・54・70・76・71、合計 550 件。保留 0 件、`agrees=true` が 8 件。束 3 は `fixed certificates: another body's proof and a shifted position rejected` |
| 公理 | `L env lean -M 12288 <unit>/Axioms.lean` は終了 0。下に出力を示す |

照会収集と再検査の両方で `proofExchange.observations` は内部証明 410 件、供給済みの証明書 35 件、別候補の未証明の義務 72 件、使わなかった枝の追加事実 38 件であった。38 件はすべて `status="unused"` と所定の `reason`・`obligation` を持つ。次の条件で照会収集と再検査の両報告を確かめた。

```python
assert report["result"] == {"ok": True}
exchange = report["proofExchange"]
assert exchange["stage"] == expected_stage and exchange["reason"] is None
unused = [row for row in exchange["observations"] if row.get("status") == "unused"]
assert len(unused) == 38
assert all(row["obligation"] == "branchFact" and
           row["reason"] == "branch fact not assumed in checked replay" for row in unused)
```

基準 `2670098515afd8278d14d3247b333bef7975e0bd` からの本番 Rust 差分を前節と同じ式で検査し、`grep` は終了 1、該当 0 行であった。`scripts/` の差分は 0 件なので `test_policy.py` は未実施。作業末の work、sandbox 外の試験、別機、全比較は取りまとめの割り当てであり、この処置では未実施である。

固定例の初回は `Expr` の名前が曖昧で、束縛の引数も `BindKind` と一致しなかった。`Surface.Expr` と `.bind` に直して再実行し、既存例と四つの対照が成功した。

#### 公理の出力

```text
'_private.Benitoite.Release.Refinement.Surface.CertificateScan.0.Benitoite.Release.Refinement.Surface.CertificateScan.fixedBody' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CertificateScan.0.Benitoite.Release.Refinement.Surface.CertificateScan.sameQuestion' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CertificateScan.0.Benitoite.Release.Refinement.Surface.CertificateScan.fixedSource' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CertificateScan.0.Benitoite.Release.Refinement.Surface.CertificateScan.inspectFixedBody' depends on axioms: [propext]
'_private.Benitoite.Release.Refinement.Surface.CertificateScan.0.Benitoite.Release.Refinement.Surface.CertificateScan.body' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.Evidence' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.CertificateScan.Draft.pendingKeys' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.CertificateScan.Draft.hasQueryFailure' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.CertificateScan.collectWith' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.collect' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.observe' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.observe_result' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.ProofQueries.0.Benitoite.Exchange.ProofQueries.scanBody' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofQueries.report' depends on axioms: [propext, Classical.choice, Quot.sound]
```

#### 出力の照合値

| 資料 | バイト | SHA-256 |
|---|---:|---|
| 既定ビルドの最終出力 | 391,972 | `94e007c55edccf75eb09dc114bc085f2191d8377ac3b5b68d5950e7f51553819` |
| 条件と観測を外した四つの対照の出力 | 888 | `c651634a1288dd3937dfb703fdc56abed84348a5a6d5e2e69eaee39d6415a43c` |
| 公理・一巡・固定例・標準 8 束の連続実行の出力 | 3,976 | `a84ef3580f54788fb3912ff804db20a7f9f1507e34ccaac095ef3a60ae38193f` |
| 台本の集約報告 | 25,675 | `6324e5604ddead274540ab9a9323f4aaf8c6d04af4a433c6bc8f66495fd4365e` |
| 未変換入口の初回報告 | 1,838,695 | `7b5c96ddef322e3dc5b3af41f15e210fa4f10b08e874d77e8a3cfd07a4acc615` |
| 未変換入口の再検査報告 | 1,857,007 | `aa9a03b8fd2d40ff343747a9d54f06c12106ea92fabd40b1e17fd95acc413471` |
| バッチの報告 | 314,944 | `0b74e643c9a38a86fdbe29f8f0daf2a2a5f6ff137975b6c701cb022e4ff6917d` |

### F-CONN への申し送り

必須の義務や合流が保留されている場合、枝の事実なしでは再検査が成立しない場合、供給済みの証明書の照会が変わった場合は、元の保留が残る。標準本体の照会を台本が `query comparison limit differs` で拒否した場合は、定義の正規名・照会の鍵と義務・本番上限と比較上限を記録する。応答器に渡せることを別に確かめ、標準本体の経路を `unknown definition path` で拒否した場合は、その理由を比較の失敗に残す。

優先番号 0 の候補で元の問いを確定できない鍵は、従来の固定表で再検査する。拒否が残った場合は、供給した証明書そのものの不正と、同じ鍵に異なる前提・目標が現れた場合を照会の証拠で区別する。該当する入力を採取し、Rust が受理した差は P1 候補に残す。

### 処置の確認への対応

基準は `5450ce6b025218b3161181023daca140041689de` である。全比較の `certificate-scan-axioms` が実行する `formal/tests/CertificateScan.lean` に合成の固定表を使う対照を二つ加えた。C16 には、観測の `unused` を `proof.unused` に含めず、`proof.used`・`proof.unused`・`proof.proved` を応答だけから数えることを記した。[処置の確認](../../reviews/RV-R50-L.13b-check.md) [固定例](../../../../../formal/tests/CertificateScan.lean) [C16](../signatures.md#c16-入力ごとの比較結果)

対照は、整数 `x` が 5 に等しいという篩を条件の型に持ち、真の枝で `0 < x` を要求する。関係付きの候補では、引数の型から得た四つの前提の後に枝の事実 `x = 5` があるので、証明書はその前提を使う。候補 2・5 では、その枝の事実が照会の前提にない。証明書の鍵・ゴールと候補ごとの期待は、入力と規則から固定した。

| 確認 | コマンドと結果 |
|---|---|
| 既定ビルド | `L build` は終了 0。 `Build completed successfully (2752 jobs).`。 `sorry` の警告と `sorryAx` は 0 行 |
| 全比較と同じ起動 | `formal/` で `L env lean -M 12288 tests/CertificateScan.lean` は終了 0、実行 2 秒。 `2498 declarations audited, no unexpected axioms or sorryAx` |
| 壊した固定証明書 | `corrupted fixed certificate` は候補 0〜5 が `rejectedCertificate`。 `strict=false`、`incomplete=true`、`integrityError=true` |
| 問いが異なる候補 | `fixed certificate in another context` は候補 0・1・3・4 が `undetermined`、候補 2・5 が `required`。後者の理由は `required query was not proved`、発行した照会は 0 件。 `strict=true`、`incomplete=false`、`integrityError=false` |
| 破損対照の期待を変更 | 一時の写しで候補 0 の期待を `rejectedCertificate` から `undetermined` に変え、`L env lean -M 12288 <写し>` を実行した。 `corrupted fixed certificate: expected ... got ...` で終了 1 |
| 別の問いの対照の期待を変更 | 別の一時の写しで候補 2 の期待を `required` から `rejectedCertificate` に変え、同じコマンドを実行した。 `fixed certificate in another context: expected ... got ...` で終了 1 |

作成時の関門では、（1）報告の鍵・候補・状態と通常の検査の判定を守ること、（2）固定証明書の拒否を落とした場合や別の問いに証明書を供給した場合に失敗すること、（3）既存の合流や再検査の対照は固定表のこの二経路を確かめないこと、（4）既存の `observe` と `report` を使い、本番へ差し込み口を足さないことを確認した。

実データの `formal/tests/CheckFixedProofCollection.lean` は手動再現用に残した。リポジトリの根から、指定の共有 Cargo ビルド先と `CARGO_INCREMENTAL=0` で `cargo test --offline -p benitoite --test desugar_export named::export_generated_record_property -- --exact --nocapture` を実行し、`BENITOITE_DESUGAR_DIFF_DIR` に指定した作業木内の出力先から三文書を得る。既に書き出した三文書も使える。次の `record_dir` にはそのディレクトリの絶対パスを入れる。この手動再現は今回未実施である。

```sh
L env lean -M 12288 --run tests/CheckFixedProofCollection.lean \
  "$record_dir/generated-record-property-corpus.json" \
  "$record_dir/generated-record-property-builtins.json" \
  "$record_dir/generated-record-property-stdlib.json"
```

本番 Rust 差分の指定の `grep` は終了 1、該当 0 行である。作業末の work と全比較は取りまとめの割り当てであり、今回は未実施である。

| 出力 | バイト | SHA-256 |
|---|---:|---|
| 既定ビルド | 391,193 | `798bf8f93a492f0245db9a7089fc2b5edd632112c4de2223651e223e1a853500` |
| 固定例 | 4,572 | `0a236bb469849783182f9c0305adb1a753dcfb012502bf770b5798fa13eb5f2a` |
| 破損対照の期待を変更した写し | 4,629 | `8a38c5d5cbaa2de64c975f4db152ab1dc28aee9a92aeae5419637f5d435124c5` |
| 別の問いの対照の期待を変更した写し | 4,788 | `ec8083a67b0ec054fe2a51858f5b21692daf4bdfcce685e404693b1166ea08db` |

## 作業末の work（取りまとめ）

基準は `95a5f39fac4e1eb5e8238ac99da8e525f5ce4994`。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 95a5f39fac4e1eb5e8238ac99da8e525f5ce4994` は `formal_build` を選び、終了 0、外側の時間 2 秒（この単位のビルドの後で増分なし）、`selected checks passed`。ログ 440 バイト、SHA-256 `3f1409ceb475e23b4e7f4c2024050854c23eb3a3116a6a198bec4e6ec6c9510f`。

## レビューの処置の後の work（取りまとめ）

基準は `2670098515afd8278d14d3247b333bef7975e0bd`（R50-L.13b の本体）。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 2670098515afd8278d14d3247b333bef7975e0bd` は `formal_build` を選び、終了 0、外側の時間 1 秒（処置のビルドの後で増分なし）、`selected checks passed`。ログ 420 バイト、SHA-256 `b541b120de1d3afbba40c9b5a4e9c4ccf397de8b9033e2e81a76ad5aca14b463`。

## 二回目の処置の後の work（取りまとめ）

基準は `5450ce6b025218b3161181023daca140041689de`。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 5450ce6b025218b3161181023daca140041689de` は終了 0、外側の時間 0 秒。ログ 409 バイト、SHA-256 `99b61b003dcd4c16c6fac902f36f13f8f09147b51add51774bef1bdad246dd0c`。取りまとめが `formal/tests/CertificateScan.lean` の二つの対照の差分を読み、期待が独立に固定されていることを確かめた。処置の確認（[RV-R50-L.13b-check](../../reviews/RV-R50-L.13b-check.md)）の条件の軽-2 はこれで閉じた。
