# C2の監視競合5子とC3の対応する実結果

C2でRSS見張りの失敗を記録した4部分5子について、C3の同じ入力と役割の原票を読んだ。C3の5子はOS・監視とも終了0、signalなし、timeoutなし、reasonはnullであった。出力JSONはresult.ok=trueであり、その後は空白だけで、C2の監視失敗の末尾はない。この記録は当該5子の観測に限り、全件の成功率、競合の再発率、競合が常に起きないことを推定しない。全C3の受け入れは別の全件原票とレビューで判断する。

C2はコミット `402196448c447c2a952fa4c4cf8ba919f45cec18`、C3は `b34f502269fa717c98150c05cc792f2a10e42012` である。同一性はgroup/input、surfaceCheckの役割、productionまたはround/phase、部分のid/stage/範囲/keys/rowKeys/固定期待を照合した。さらに5子が読むcorpus.json、builtins.json、stdlib.jsonの15参照はC2/C3の原partに記された長さ・SHAがすべて一致した。実道具の実体指紋は候補ごとに原partのtoolArtifactsへ保持している。同じ入力名だけを同一性の根拠にはしていない。

| 部分 / 入力 | 子の役割 | C2の関連する全行 | C3の関連する全行 |
|---|---|---|---|
| surface-all-0004 / `testdata/eval/width-unsigned-u32-add-overflow.bnt` | production | 3行 / {"matched": 3} | 3行、全matched |
| surface-all-0029 / `random-28.bnt` | round 1 / recheck | 55行 / {"mismatched": 1, "matched": 54} | 55行、全matched |
| surface-all-0029 / `random-32.bnt` | round 1 / recheck | 49行 / {"mismatched": 1, "matched": 48} | 49行、全matched |
| surface-all-0043 / `random-376.bnt` | production | 54行 / {"matched": 54} | 54行、全matched |
| surface-all-0061 / `random-833.bnt` | production | 49行 / {"matched": 49} | 49行、全matched |

5子に関連する210行はC3で全matched、Rust/Lean acceptedである。C2の0029の2入力には各1行のmismatchedがあり、ほかの関連行はmatchedである。C2で関連行がmatchedだったことと、元の正式部分や子が非0だったことは別の記録として残した。C2の部分終了は0004/0043/0061が1、0029が2、対象5子の記録上の終了はすべて2である。C2の原log末尾は `formal plan: process-tree RSS watch failed: child is missing from the ps process list` である。C2では別のOS終了原票を保存しておらず、OS終了は不明である。JSON ok=trueやC3のOS終了0から補完しない。

| 部分 | 原計画の入力位置（先頭を含み末尾を含まない） | 入力keys | C2/C3それぞれの全結果行 |
|---|---|---|---|
| surface-all-0004 | [160, 200) | 40 | 115 |
| surface-all-0029 | [976, 1001) | 25 | 1299 |
| surface-all-0043 | [1326, 1351) | 25 | 1297 |
| surface-all-0061 | [1776, 1801) | 25 | 1294 |

4部分の全4005行は、各候補の原partを正規化したgzipにすべて収めた。210行はその内数である。比較区分や期待内の除外を含む全部分の内訳はsummary.jsonのparts、5子と210行の範囲はrows、全行の本文は各partのrowsでたどれる。部分内の別の子や他の部分を、当該5子の観測から受理していない。

[要約と参照](summary.json)、[原本と公開コピーの指紋目録](evidence-index.json)、[全5行の原表（gzip）](comparison.redacted.json.gz)、[原表の原・公開・展開後指紋](comparison-info.json)を保存した。限定コピーはC2の原log5件、C3の原log5件・outcome5件・production/recheck報告5件、両候補の原part各4件である。個人の絶対パスを`${C2_REPO}`/`${C3_REPO}`、端末固有名を`<central-host>`へ置換した後、mtime=0のgzipにした。原本の長さ・SHA、公開圧縮物の長さ・SHA、展開後の長さ・SHAを分けており、正規化版のSHAを原本のSHAとして扱わない。パス等の置換が不要なlog/outcome/報告は展開後の全バイトが原本と同じである。

公開ディレクトリで `python3 -B verify.py .` を実行すると、全コピーの圧縮・展開後指紋、全partの候補と範囲、対象子の役割と15入力参照、5子の出力JSON・末尾・OS/監視、210行の全比較を再照合する。製品やSSHは起動しない。公開物だけでは正規化前の全バイトを復元できないため、原SHAは保管した原本との照合に用いる。
