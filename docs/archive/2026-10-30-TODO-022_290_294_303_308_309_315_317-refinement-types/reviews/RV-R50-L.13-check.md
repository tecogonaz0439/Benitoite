# RV-R50-L.13 の処置の確認

確認は一度だけ行った。対象と読み方は次のとおりである。

- 中-1: `git diff 3f973d293 c0616f223`（ブランチ `m014/r50.17`）
- 中-2: `git diff 52feaf07b 3fff7a97b`（ブランチ `m014/r50.17e`）

どちらも `git show`・`git diff` で読み、作業木は変えていない。検査の再実行と Lean の探りも行っていない。

## 判定

**可。** 中-1・中-2 の処置はどちらも条件を満たす。残りは軽 2 件と情報 2 件で、いずれも受け入れを止めない。軽-1〜3 は、取りまとめが units.md に R50.18 への引き渡しとして書くことを前提にする。

## 中-1（版 9 への追随）: 済み

- `scripts/check/formal_plan.py` について
  - `_DOCUMENT_VERSIONS` に `"coverage-program": 9` が加わり、`"coverage": 8` と二つの役割に分かれた。
  - `_comparison_sources` は `named-programs-coverage.json` を役割 `coverage-program` で読み、独立の網羅性（`named-all`・`future`）は役割 `coverage` で読む。
  - 段の入力を写す `_stage_inputs_copy` でも、独立の二段（`_COVERAGE_STAGES`）は `coverage`、`program-coverage` は `coverage-program` で版を照合する。比較器を起動する前に版の違いで止まる。
- 自己検査（`_test_merge` の `coverage-versions`）は、まず独立の版 8 とプログラムの版 9 を両方の段で受理させる。次にプログラムの文書だけを版 8 に戻し、`coverage-program exchange version differs from plan` で拒否されることを確かめる。期待する版は固定の表から取り、出力から作っていない。一つの役割に戻す退行と、版 8 のプログラム文書を通す退行の両方がこの試験で捕まる。
- `scripts/check/test_policy.py` の二箇所の固定の表も、`coverage-program: 9` に揃った。
- 07-04 の 875・881 行と `formal/README.md` の 189 行は「coverage は版 8、coverage-program は版 9」に直った。範囲の独立入力の説明（947 行）も版 9 に改めた。
- results.md の「網羅性の二つの版」には、次の実行の記録がある。
  - 局所の `run`: 独立の二段とプログラムの段がどれも一致し、`at-open-io` は `matched=1`。
  - 版 8 のプログラム文書を台本と Lean の両方が終了 2 で拒否したこと。
  - `check-formal.sh --self-test` と `test_policy.py` が終了 0 だったこと。

軽: 07-04 の 947 行の範囲の独立入力の説明は「版 9 のプログラムの網羅性の手書きの入力」だけを挙げている。しかし `formal/tests/test_range_exchange.py` は、版 8 の独立の網羅性の入力（`coverage`）も持つ。「版 8 の網羅性と版 9 のプログラムの網羅性」と併記すると、文と試験が揃う。

## 中-2（f04・f02 の書き出し）: 済み

### 両入口の受理

results.md によれば、R50-L.13 を取り込んだ後のビルドで元の golden 二入力に `check_handoffs.py golden-prefix` を実行し、終了 0 を得ている。

- 未変換の入口はどちらも `ok=true` である。
- バッチは `matched=4`、`mismatched=0`、`tailMatchNormalized=0` である。
- `f04_list_spread` は `tailMatchPaths=[]`、`replacements=0` で、元の書き出しは末尾の補正なしに受理された。
- `f02_bindings` は `reused=1`、`rejectedCertificates=0` である。

これは合成の対照でなく元の書き出しでの結果であり、条件を満たす。

### 書き出しの変更

変更は `exchange.rs` だけである。

- f04: `block_exits` と `match_arms_exit` は 01-06「必ず抜ける文」に沿う。`return`、および全ての枝・腕が抜ける `if`・`match`・`block`・`with` を「抜ける」と判定し、呼び出しの引数や束縛の右辺には下りない。末尾にあって全ての腕が抜ける `match` に限り、篩のない宣言の結果型も `matchE.ret` に書く（`return_type_in_scope(true)`）。
- f02: 注釈のない束縛で、右辺が算術の観測型の表（`ordinary_types`）にあるときに、型検査が記録した束縛の型（`expression_ty(b.id)`）を書く。固定例の試験（`exported_shadow_binding_type_keeps_inferred_relation`）は、`self = 束縛前の x + 1`（番号 0 と 1）を独立の期待として照合する。

### Lean による検査と負例

Lean は書き出された注釈を検査するので、信頼の前提は増えない。

- `check_annotations.py` は、`tail-match-result` と `shadow-binding` について次の二つを確かめた。
  - 原本は未変換の入口で受理される（終了 0）。
  - 注釈だけを変えた対照は `type or certificate check failed` で拒否される（終了 1）。変えたのは、末尾の注釈を `String{false}` に、束縛型の加数を 1 から 2 にした二箇所である。
- この結果から、`E_Match` が腕を注釈の型で検査していること、`B_Bind` が右辺を束縛型で検査していることがわかる。誤った注釈は受理にならない。

### 本番のソースの差分

`git diff --stat 52feaf07b 3fff7a97b -- crates/benitoite/src` は空であり、本番のソースの差分は 0 件である。取りまとめの work も同じ点を記している（終了 0、lib `2140 passed`）。

### 軽: 新しい二例の負例が恒常の検査に入っていない

- 問題: `tail-match-result` と `shadow-binding` の負例は、改造のディレクトリの単位の台本（`r50/r50.17e/check_annotations.py`）だけが確かめている。`check-formal.sh` が使う `formal/tests/test_result_annotations.py` の `CASES` は、既存の 6 例のままである。書き出し（`export_annotation_rejection_sources`）には二例が加わったが、全比較の経路では、原本の受理も対照の拒否も確かめていない。
- 修正案: 二例を `test_result_annotations.py` の `CASES` に移す。R50.18 への引き渡しに加えてよい。

## 情報

- 情報-1: f02 の処置は `shadow` に限らない。注釈がなくワイルドカードでない束縛で、右辺が `ordinary_types` にあるものすべてに、型検査の束縛型を書く。Lean が証明できない篩が書き出されると、新しい P1 の差として現れる。これは受理が拒否に変わる向き（失敗する側）であり、弱めではない。全比較の結果で確かめればよい。区間解析の独立交換（`record_origins`）では、末尾の注釈も束縛型も従来の選び方を保っている。
- 情報-2: R50.17 の記録に新しい差として `generated-record-property` が載った。照会の収集（`CertificateScan.collect`）が固定の証明書表を全候補に渡し、72 件が拒否されている。R50-L.13 は再生（`selectUses`）の側だけを候補ごとに分けたので、この差は同じ種類の問題の別の経路にあたる。R50-L.13 の続きで直すときは、固定の証明書の優先と、拒否を `integrityError` として残す扱いを弱めないことを確かめる必要がある。
