# RV-R50-L.11 の処置の確認

対象はコミット `91fac7878`（親 `52e2c284c`）である。`git diff 52e2c284c 91fac7878` を読んだ。比べたのは、改造の `r50/r50-l.11/results.md` の「レビューの処置」以降の節、`r50/signatures.md` の C17 の差分、`check_entries.py`・`check_c16.py`・`check_default_parity.py`・`reproduce_entry_rejection.py`、旧欄を読む台本の差分である。Lean・Rust・Python は実行していない。所見はすべて机上の判断である。

## 1. 中-1（`--proof-steps` の経路と定理）

- **準備の関数。** `prepareWithProofSteps` は次の形になった。上限の範囲を確かめ、`prepareCanonical` で準備し、その結果の `input` だけを `CertificateScan.withInheritedLimit prepared.input proofSteps` に替える。
- **既定の経路。** `prepareCheckedParts` は親版 `8cfa96f43` と同じに戻った。`git diff 8cfa96f43 91fac7878 -- formal/Benitoite/Exchange/CheckInput.lean` の差分は、import 一行と `prepareWithProofSteps` の追加だけである。したがって `prepareCanonical` と既定の経路の判定は親版と同じである。
- **`Main` の交換の経路。** `--proof-steps` を付けた交換の経路の検査入力は、親版と同じ形（`prepareCanonical` の後に `withInheritedLimit`）に戻った。
- **新しい公開の定理（`ProofRecheckSound.lean`）。**
  - `inheritedPreparation` は、`prepareWithProofSteps … = .ok ready` から、`prepareCanonical … = .ok original` と `ready = {original with input := withInheritedLimit original.input limit}` を導く。
  - `inheritedRecheck` は、この関係を通して `proofRecheck_sound h (some limit)` をそのまま適用する。`ProofRecheck.checkTable ready.input …` の受理は、定理の仮定の `match` の形に定義から一致する。
  - `inheritedStrict` は、`checkProgramAccepted_sound` を `withInheritedLimit` 後の入力に適用し、`original` についての `CheckedUnder` と `Accepted` を導く。
  - これで交換あり・なしの全プログラムの判定が、`--proof-steps` の経路でも健全性に結び付いた。
- **完成表への接続。** `proofRecheck_completed_sound`・`proofRecheck_response_exists` と、実入口の定理の完成表への接続（`prepareCanonical_completed_sound`）は、系として新たには述べていない。ただし `inheritedPreparation` が `prepareCanonical … = .ok original` を与え、`inheritedRecheck`・`inheritedStrict` が `CheckedUnder` を与えるので、既存の定理に一段で渡せる（情報-1）。
- **言明と公理。** 既存の定理の言明は変わっていない。差分に `axiom`・`sorry`・`implemented_by`・`extern`・`unsafe` の追加はない。results.md には、既定ビルド（2,752 ジョブ、`sorry` の警告 0）と、三定理の公理が `propext`・`Classical.choice`・`Quot.sound` の範囲であることが記録されている。

中-1 は閉じた。

## 2. 中-2（再利用と追加照会の数え方）

- **報告の形。** 報告の欄は足していないが、`finishExchange` は再利用した答え（`borrowed`）を `responses` の先頭に `round=0` の行として出す。状態は `respond` が付けた `used`・`unused`・`undetermined` のままで、`used` には理由 `"reused original certificate"` が付く。
- **回で区別できる。** 回 1 以降の行は `state.responses`（`advance` で読んだ Rust の応答）だけなので、回 0 の行は再利用に限られる。回で両者を区別できる。
- **`aboveProductionLimit`・`comparisonLimitExceeded` の走査。** 走査も回 0 の行を含むようになった。
- **C16 の集計。** C17 に足した「`proved`・`used` は回 0 の行を含めて数える」により、C16 の `proved`・`used` から再利用が落ちることはなくなった。
- **`proof_chain` の照合。** 固定の定数で照合しており、出力から期待を作っていない。照合しているのは次の点である。
  - 回 0 の行が 6 行で、すべて `RETURN` の path である。
  - `used` の行が `[(RETURN,0),(ADDITIONAL,1)]` である。
  - `responses` が全 12 行である。
  - 追加照会の文書が回 1 で 6 行、すべて `ADDITIONAL` である。
  - 受理後の索引の回が空である。

中-2 は閉じた。ただし、R50.17 の集計に注意点が一つある（情報-2）。

## 3. 中-3（旧欄の読者と親版との比較）

- **旧欄の読者の書き換え。** 現役の読者の書き換えは、欄名の置き換えと、旧 manifest の固定期待を v2 の形へ写すことだけである。期待を出力から作ってはいない。
  - `check_named.py` の `surface_manifest_counts`・`surface_manifest_outcome` は、固定の manifest を写す。必須の判定（`required check is not covered:`）の行には別の v2 の期待を要求し、無ければ失敗する。
  - `remaining_counts` は `unconverted` を `outOfScope` に数え、Lean の `counts` と同じ内訳で照合する。
  - `test_try_exchange.py` の旧版の拒否は、終了・理由に加えて、v2 の件数・`inputKeys`・理由付きの `notReached` を固定の期待で照合する形に強まった。
- **`check_default_parity.py`。** 親版の Batch と All を `git show` で取り出し、同じ固定入力 10 件で実行して、現行の既定の出力と比べる。親版の出力を期待にするのはこの台本の目的（親版との一致）どおりであり、現行の出力から期待を作ってはいない。照合する項目は次のとおりである。
  - 終了値の一致
  - 件数（`q11`↔`tailMatchNormalized` を読み替えたもの）
  - `tailMatchAgrees`
  - `outcomes`・`mismatchExamples` の行ごとの全欄（`check` を除き、`tailMatch*` を旧名に、`unconverted` を `outOfScope` に読み替える）
  - 入力・定義・件数の各欄
- **件数 0 の扱い。** `inputs > 0` と `outcomes` が空でないことを要求し、文書全体の拒否では `preparationErrors` が空でないことを要求する。件数 0 を成功に数えていない。

中-3 は閉じた。残る点が二つある（軽-1・軽-2）。

## 4. 軽-1〜6 の処置

| 所見 | 確認 |
|---|---|
| 軽-1 | `tailMatchOriginalError` は通常の定義だけに出し、元の本体を `checkDef` で検査する。`D` には元の宣言の view、上限には `functionSteps n` を使い、結果の `path`・`reason` か null を出す。親版の `q11OriginalError` と同じ式である。実装の行には出さない。閉じた |
| 軽-2 | 定義の必須の判定の位置を `[0,i,1]` にした。`required_check` が `[0,0,1]` と先行順 0 を固定の期待で照合する。閉じた |
| 軽-3 | results.md の「交換を指定したときの終了値」で、次の約束を後段へ渡した。終了 0 の `collected` は応答待ちである。`failed` は表の生の判定が受理でも失敗である。照会のない分類付きの拒否は交換の場合に終了 1 になる。構造の失敗は終了 2 である。`check`・`counts`・終了 0 だけで一致を作らない。既定と交換で `check` の上限の意味が違うことも書いた。閉じた |
| 軽-4 | R50.17 へ渡した（同じ鍵で sort または上限だけが違う元の応答を使う対照）。引き渡しとして可 |
| 軽-5 | 台本は、両入口が同じ照会に同じ 6 件の答えを返すことを確かめる形に改めた。docstring に基準版の拒否は履歴であることと、内容の照合は Lean が行うことを書いた。閉じた |
| 軽-6 | 各分類に、二行のうち一方を欠く対照（`row keys differ`）を加えた。`counts.outOfScope` が `category="outOfScope"` と `"unconverted"` の和であることは results.md に書き、`check_named.remaining_counts` も同じ内訳で数える。C17 の本文には内訳が書かれていない（軽-3）。それ以外は閉じた |
| 情報-1（前回） | 恒久の試験への接続を R50.17・R50.18 へ渡した。引き渡しとして可 |

## 残りの所見

### 軽-1 親版との比較で `check` の中身を照合していない

- 箇所: `check_default_parity.py` の `legacy_outcome`。
- 問題: `check` は状態・段の値域と「`accepted` ⇔ `error` が null」だけを確かめて捨てている。型付けの拒否について `check.location.path`・`check.reason` が旧の `error.path`・`error.reason` と一致することは照合していない。現行の出力の `error` と `check` の食い違いは、この台本では捕まらない。
- 修正案: 段が `typing` の行で `check.location.path == error.path` と `check.reason == error.reason` を、`unknown` では `error.kind == "unknown"` を照合する。R50.18 の C16 の照合に入れてもよい。

### 軽-2 `check_named.py` の全件の経路をこの処置では実行していない。未変換の行で失敗の理由がわかりにくい

- 箇所: `check_named.py` の `check_programs` と `surface_manifest_outcome`。
- 問題: 全件の corpus を読む `check_programs` は全比較の段にあり、今回は実行されていない（results.md も未実施と書く）。また、manifest に `category="outOfScope"`・`kind="unconverted"` の行が加わると、`result.pop("q11Paths")` が KeyError で止まる。今の manifest に該当の行は 0 件である。失敗する側に止まるので弱め方ではないが、理由がわかりにくい。
- 修正案: R50.18 で `unconverted` の行を明示の分岐で写すか、理由付きで断る。全比較で `check_programs` を一度通す。

### 軽-3 C17 の本文に `counts.outOfScope` の内訳がない

内訳は results.md にだけ書かれている。R50.18 が C17 を正として行から件数を数え直すと、内訳を取り違えるおそれがある。C17 の件数欄の説明に一文足すとよい。

### 情報-1 完成表と資源付きの保証は合成で得る

`--proof-steps` の経路の完成表・資源付きの保証は、`inheritedPreparation`（または `inheritedRecheck`・`inheritedStrict`）の結果を `prepareCanonical_completed_sound` や `proofRecheck_completed_sound` に渡せば得られる。系としては述べていない。07-04 などで保証を引くときは、この合成を名指しすればよい。

### 情報-2 回 0 の行は元の入口の答えの写しである

再利用した行は、未変換の入口の run で既に数えた Rust の答えと同じものである。R50.17・R50.18 は入口ごとの C16 の件数とは別に、Rust を呼んだ回数や応答の総数を数えるとき、回 0 の行を新しい応答に数えないこと。

## 判定

**可。**

中-1〜中-3 は閉じた。残る軽-1〜軽-3 と情報-1・情報-2 は、R50.17・R50.18 への引き渡しと C17 への一文の追記で足りる。この単位を止める条件ではない。
