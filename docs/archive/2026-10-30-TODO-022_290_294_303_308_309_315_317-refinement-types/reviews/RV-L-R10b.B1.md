# RV-L-R10b.B1: Lean の先行作業 L-R10b の段 B1 の早期レビュー（Opus）

- 依頼: 2026-11-15、取りまとめ。段 B1（比較・加減算・符号反転の精密な別名 66 名、完成表と実 δ への接続、旧名の保持、既存の条件の再証明）の定義・言明・仮定を、B2 へ進む前に Claude Opus 5.5 のサブエージェントに確かめてもらった。
- 対象: 枝 `m014/r10b-lean` の `512140937`（段 B1 の開始版は `e3bf81110`）。
- 担当はリポジトリと git に書き込まなかった。リポジトリの外に置いた一時の検査ファイルを、作業木の `formal` で `lake env lean -M 12288` により三回検査した。最後の一回は終了 0、1.13 秒、最大常駐量 約 1.94 GB だった。前の二回は検査ファイルの書き方の誤りで終了 1 だった。最後の一回の内容は次のとおりである。
  - 主な補題と例の `#print axioms`
  - 実 δ での overflow の境界 10 件
  - Float の NaN・±0・幅の取り違え 8 件
  - Byte・Character・Decimal・UnsignedInteger64 の比較 5 件
  - 全 66 件の別名の δ が旧名の δ と定義上等しいこと
  - 篩の解釈 7 件
  - 署名の結果の番号
- 監査の台本 `audit-b1-signatures.py`・`audit-b1-structure.py` も、基準 `e3bf81110` と対象 `512140937` で再実行した。どちらも終了 0 で、既存の 18,208 言明は同一、追加は 118 件だった。
- 以下は担当の報告の要旨と所見である。処置は末尾の「処置」の節に書く。

## 結論

健全性の問題は見つからなかった。B2 へ進めてよい。B2 へ進む前に直す必要のある所見は無い。

- 算術の篩は正常結果だけに掛かる。署名の結果の篩は無条件だが、`Outcome.Typed` は `.err`・`.exit` で `True` になる（B1 で不変）。応答の証明が篩の証拠を作るのは正常値の枝だけで、根拠は既存の `checked_math` である。overflow は `IntegerOverflow` のままである。実 δ で次の境界を確かめた。
  - Integer8 の 127+1、-128-1、-128 の negate
  - Integer16・Integer32・Integer64・UnsignedInteger64 の最大値+1
  - UnsignedInteger16 の 0-1
  - Integer64 の最小値の negate
- Float の比較の篩は、結果の Bool と IEEE の比較述語の同値である。真偽は既存の `StandardOrderResponse.response_values` が証明している。証明書の核の `le_refl`・`eq_refl` は整数の原子にしか当たらず、NaN>0 が偽であることから NaN<=0 を導く経路は無い。実 δ で次を確かめ、IEEE と一致した。
  - NaN（Float32・Float）
  - ±0
  - 幅の取り違え（他方の幅の値を渡すと none）
- `sorry`・`admit`・`axiom` は 0 件。公理は propext・Classical.choice・Quot.sound の三つだけで、`ofReduceBool` も現れない。
- 次の定義のファイルは開始版から不変である。
  - CoreAssumptions の定義
  - `BuiltinResponse`・`ExternalCheck`・`Logic`・`CertificateKernel`・`ClosedEvaluation`・`StandardFloat`・`StandardInteger`・`Typing`・`StandardModelCompletion`・`StandardModelCore`
  - `Exchange/`
- `complete_core` は、既存の `completion_core` に全 458 行の場合分けの証明を当てて得ている。部分表の成功で代用したり、成り立たない前提の下で空虚に証明したりしてはいない。
- maxHeartbeats の引き上げは、言明が同じ証明の計算予算だけに効く。

## 所見

1. **【軽】07-04 の対応表の古い行数。** 「01-12 との対応」の表の `StandardModelPureRows` などの行が「演算子の107行」のままである。新しいモジュールの行も無い。本文は更新済みで、表だけが食い違う。
2. **【軽】`RangeStandardIORows.lean` 11 行のコメントが「全392行」のまま。** 証明は全行を場合分けしており、正しさには影響しない。
3. **【軽】計画 第7.2.9節の比較の篩の展開が無い。** `StandardOrderResponse.predicate kind op (var 2) (var 1)` とだけ書いており、種類ごとの展開を処理系が Lean から読み直す必要がある。展開は次のとおりである。
   - 整数七幅と Byte は整数の原子を使い、greater 系は引数を入れ替える。
   - Character・Float32・Float・Decimal は `compare <sort>` を使う。
4. **【軽】`audit-b1-signatures.py` は theorem・lemma の頭部だけを比べる。** 保護対象でないファイルの def・abbrev・instance・inductive の本体の変更は捕まえない。B1 では担当が差分を全部読み、既存の定義の変更が意図したものだけであることを確かめた。B2 以降は宣言的規則の定義が変わるので、def 系の本体の差を一覧に出す機能を足すとよい。
5. **【軽】`audit-acceptance.py` の `--target WORKTREE` は、`surfaceCheck` のバイナリがソースより新しいかを確かめない。** 最終の build の後に実行したという運用だけに頼っている。
6. **【情報】B5 の範囲の例。** 次の二点がまだ例に無い。一般の健全性の定理があるので不健全ではない。
   - 精密な Bool の偽の枝から `x <= 0` を要求するプログラムを、実入口が断ること。
   - wrong sort の拒否の例が、型の不一致の理由で断っていること（支持や名前の欠けで断る例と区別されていない）。
7. **【情報】旧交換への影響。** 旧 Rust の出力は `.refined` の名前を出さないので、交換の参照閉包へ新しい行は入らない。交換の入力が `%….refined` を旧の形の署名で名乗る場合は、標準表の精密な署名との不一致として断られるようになる。害のない締め付けであり、B6 の全比較で確かめれば足りる。
8. **【情報】計画 第4.2節との経路の違い。** 計画は `integerChecked_normal` から導くとしていたが、実装は同じモジュールの `response_values` を新設して再利用した。private を外から参照しておらず、意図からは外れていない（`B1-declarations.md` に記録がある）。
9. **【情報】写しと受理の保持の証拠は言われたとおり。** 01-12・07-04 の本文の追加は Lean の定義と一致し、後の予定は書いていない。R へ補完した 7 件の再実行は、同じ入力・表・証明書で補完の前後を比べている。

## 処置

| 所見 | 処置 |
|---|---|
| 1【軽】07-04 の表 | 取りまとめが直した。演算子の行数を 175 行（精密な別名の 66 行を含む）にし、新しい 7 モジュールの行を足した |
| 2【軽】コメントの行数 | Lean のファイルを変えると build が要るので、B2 の依頼に写して B2 で直す |
| 3【軽】第7.2.9節の展開 | 取りまとめが表に「比較の述語の展開」の行を足した |
| 4【軽】監査の台本の def 系 | B2 の依頼に写す（def・abbrev・instance・inductive の本体の差の一覧を出す） |
| 5【軽】受理の監査のバイナリの鮮度 | B2 の依頼に写す（バイナリとソースの更新時刻を比べる） |
| 6【情報】 | B5 の受け入れ条件へ足すよう、b への申し送りに写す |
| 7【情報】 | B6 の全比較で確かめるよう、b への申し送りに写す |
| 8・9【情報】 | 処置なし |
