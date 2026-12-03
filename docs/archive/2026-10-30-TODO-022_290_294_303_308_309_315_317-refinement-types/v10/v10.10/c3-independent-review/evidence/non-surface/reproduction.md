# 再読の入口と指紋の区別

`verify-readback.py --evidence <本記録の読解票の置き場> --out <まだ存在しないJSON>` は、保存した読解票だけを再集計する。製品、形式化した比較、別機、Git は起動しない。JSON を gzip にまとめた場合も、同じ基本名に `.gz` を付けたファイルを読める。JSONL は `attributions.jsonl.gz` のまま置く。検査は全 9,897 鍵、公式 raw 9,661 と正規化後同一 236、全 6,044 入力帰属、70 比較の固定契約と結果、45,651 観測差、C16 の母数、未完了の区分を確認する。

この再集計は、元の全 raw 本文をもう一度読んだとの主張ではない。全 byte の再検査には、各票が列挙する旧新の原本が必要である。大きい原本は元 bytes/SHA と、実施した全入力の限定投影へ結んでいる。複写を引用する場合は元と先の SHA の一致を示し、別の原本を新たに読んだ数へ加えない。空の stdout の全バイトが同じであることだけから、異なる入力の意味を一致と判定しない。

## 全入力の限定投影

35 原本を限定投影した台本は `project-interval.py`、固定した読取部は `projection-helper.py`、入力は `large-meaning-04.request.json` である。保存済みの旧新合成がある場合の形は次である。

```sh
python3 -B project-interval.py \
  --old-root <保存済みの旧合成> --c3-root <保存済みC3合成> \
  --request large-meaning-04.request.json --helper projection-helper.py \
  --out <新しい投影出力>
```

原結果と各 part の SHA、機械、artifact の bytes/SHA を入口で確認し、元 JSON の全文をハッシュして全入力を解析する。出力は各入力の実 identity、全体と子欄の canonical SHA、指定した意味欄、入力順である。`projection-original-index.json` は今回の元索引そのものであり、各投影の元 SHA と gzip SHA を持つ。公開する要約の SHA は、原 JSON の SHA や元投影 gzip の SHA と区別する。

共通 Rust 観測の全差を出した台本は `project-observation-differences.py`、入力は `observation-differences-08.request.json` である。引数の形は上と同じであり、`--request` と `--out` だけを別のものにする。これは全共通入力を実 name で結んで異なる leaf 値を列挙し、追加・削除と前後の全原 SHA も検査する。今回の原索引と原差は `observation-differences-index.json` と `observation-differences.jsonl.gz` に元バイトで保存する。

`read-observation-differences.py` はこの全差を再検証し、元位置を実入力の Git ソースと明示した依存先へ逆写像する。元の旧新 Git blob と、再読票を作るための 35 投影が別に必要である。原本が揃っていない環境でこの経路を実施済みとしない。`verify-readback.py` は、公開済みの結果票から検査できる範囲だけを担う。

## 小さい原本と公開用の複製

`read-actions.py`、`read-new-entry.py`、`read-alias-materials.py`、`read-named-materials.py`、`read-remaining-sources.py`、`read-new-negatives.py` は、今回の原束から選んだ小さい資料の読取手順である。入力の原 bytes/SHA と固定 Git 根拠を各結果票へ列挙した。実合成からの原本選択には、正しい機械の情報を持つ `named-materials-by-owner-06.request.json` を使う。拒否された初稿の要求を成功した取得の根拠には使わない。

`contracts.public.json` と `build-reading.public.json` は、個人の checkout の root を実票の `--input` から得た記号へ置き換えるために別名で作った。この二票では対象文字列がもともと相対引数または記号であり、元の JSON と全バイトが一致した。その原／公開の指紋は `public-normalization.json` に並べた。公開時に gzip へ圧縮する場合は、その gzip の bytes/SHA をさらに別欄へ記録する。

`read-contracts.public.py` は、元の読取台本のローカル専用 Git root を `Path.cwd()` に変えた公開用の写しである。実行時には元の `parts.json` と旧新の Git 履歴を用意し、Git の根で実行する。今回実際に使った元台本と公開用写しの指紋は `reader-source-normalization.json` で区別する。公開用の写し自体を別の製品検査の実施として数えていない。

元票の全 leaf の意味を直接独立読解した範囲と、全原指紋・実 input-owner・固定比較台本から帰属した範囲は `attributions.jsonl.gz` の各行で分かれる。`semantic_complete=false` を自動で昇格させない。本候補の最終受入れは全ての再読票で `false` のままである。
