# C2 の三機試行の採用・所要の調査と本番判断

2026-12-02、候補 `402196448c447c2a952fa4c4cf8ba919f45cec18`、木 `d60020d86ba5ed277fd3aa3ef9fcb061fd2255a2` の正式な計画から三部分を一度ずつ実行し、すべて終了 0 となった。設計者は実測と所要の調査を受け、三部分を一度だけ採用したうえで、同じ候補・計画の全件を一回実行することを承認した。再試行の選択は `rss-watch-race-once` である。[試行票](evidence/common/pilot-decision.json)・[設計者の本番票](evidence/common/worker-decision.json)

本記録は三試行の実績と本番前の判断を保存する。本番の成功や V10 全体の受け入れは、この試行と承認から導かない。以下の時刻・時間は原記録の値を用い、未取得の開始・終了時刻を補っていない。

## 候補・計画・承認の連鎖

| 対象 | 原 SHA-256 |
|---|---|
| 正式計画 | `38fdc4230be1b4d9b79761a16581e45ea526bca4d47879612b7cabe2d2196e4e` |
| 本体上限の記録 | `837f0b5cc57f5702d632644179a2b81731a0aab3ea8b92ab350330b185f199a9` |
| 部分の割当表 | `1b5c745b56a45de54d28edc983eab023917af12c0dc9f357fe86a7c626d65d50` |
| 正式ディレクトリの目録 scripts.tree.json | `7cb3206ab8e1ea553dd03a992a30036a0944fa5ffae3cbff49020844023e7091` |
| .08 完了票 | `99324811bc2282212ba20eb2e477468df350510be97d111c4760bb0323438a38` |
| 試行の判断票 | `5b0509e8a70df988382b0a96b1b4898baa707b8890358fa3398c1cbfeb2ddd9e` |
| 本番の判断票 | `381caa97fedd02c4c590339deb2ccadf4ae583010883c758118059e27c97c549` |

試行票は運用担当が三機の一部分ずつを許可した票、本番票は設計者が実測を受けて全件を承認した票である。[.08 完了票](evidence/common/stage08-receipt.json)は CLI・配布・勧告の局所完了を記録し、V10.09 の最終全比較の成功を前提にしていない。元の候補 C の実射や事前検査17段の部分を本番へ流用せず、同じ C2 の正式試行三部分だけを採用する。[割当表](evidence/common/parts.tsv)

票の `scriptSha256` は run.sh 単体のSHAではなく、正式ディレクトリの32原本を列挙した目録のSHAである。目録には歴史的な事前検査の資料も含み、32件すべてを今回の本番で実行するという意味ではない。生成した [正式計画](evidence/generated/execution-plan.json.gz)、[本体上限の記録](evidence/generated/body-limits.json.gz)、[台本目録](evidence/generated/scripts.tree.json.gz)は原指紋を付けた圧縮viewで保存した。各生成物の内部指紋は原本を指し、公開版の指紋へ書き換えていない。

また、[V10 の59義務](../../detail.md)は改造全体の受け入れの単位であり、今回の試行三部分とは別の数である。.08 が .09 へ引き渡す O084・O086・O157 の「根拠の区分」の三行も、CLIから未観測の形式化の証拠を区別するための行である。三機試行が成功しても、59義務やこの三行を一括して受け入れたことにはならない。

## 三機の実測と採用部分

| 機械 | 部分 | 入力 | 比較行 | 外側 wrapper | stage | 内側 part | stage − part | 終了 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| MPG | `surface-all-0002` | 40 | 145 | 153.951秒 | 148.600秒 | 138.998秒 | 9.602秒 | 0 |
| M1 | `surface-all-0000` | 40 | 70 | 112.216秒 | 107.587秒 | 96.024秒 | 11.563秒 | 0 |
| Intel | `surface-all-0001` | 40 | 83 | 191.040秒 | 182.431秒 | 158.798秒 | 23.633秒 | 0 |

wrapper は運用の包み、stage は正式 run-worker の観測、part は正式部分の時計である。転送や束の準備の全時間をこの三つのいずれかへ含めたとは扱わない。M1 の比較行は受理46・比較対象外12・Rustでの除外12、Intel は受理66・除外17、MPG は受理145であり、同じ40入力でも比較の量と分布が異なる。各行の区分は原 part のまま保存している。[再集計](timing-analysis.json)

MPG の stage のプロセス最大常駐は6,361,944,064 bytes、scope の最大は7,052,636,160 bytes、実効上限は64 GiB、swap上限は0だった。M1 は8,061,157,376 bytes、Intel は6,359,199,744 bytesのプロセス最大常駐を得た。M1 と Intel の scope の最大・実効上限は null であり、未観測値へ64 GiB等を補わない。プロセスの最大常駐、scope の最大、part が起動した子の最大は異なる欄として保存する。

| 機械 | part | wrapper | status | stage の生出力を正規化した写し |
|---|---|---|---|---|
| MPG | [part](evidence/mpgz690edgew/part.redacted.json) | [wrapper](evidence/mpgz690edgew/wrapper.redacted.json) | [status](evidence/mpgz690edgew/status.redacted.json) | [log](evidence/mpgz690edgew/stage.redacted.log) |
| M1 | [part](evidence/m1macmini/part.redacted.json) | [wrapper](evidence/m1macmini/wrapper.redacted.json) | [status](evidence/m1macmini/status.redacted.json) | [log](evidence/m1macmini/stage.redacted.log) |
| Intel | [part](evidence/intelmacmini/part.redacted.json) | [wrapper](evidence/intelmacmini/wrapper.redacted.json) | [status](evidence/intelmacmini/status.redacted.json) | [log](evidence/intelmacmini/stage.redacted.log) |

## 旧58秒・61秒との差と判別できる範囲

[K10.08 の旧参考](../../../k10/k10.08/results.md#起動の記録取りまとめ2026-11-29)は別候補の中央 `surface-all-0014` の外側約58秒、M1 `surface-all-0003` の約61秒である。[当時の part の集計](../../../k10/k10.08/aggregate/stages.json)では、内側はそれぞれ50.367秒、52.677秒だった。C2 の部分・候補・母集団は異なる。K10 の起草は旧キーの所属を保ち、V10 は現行の固定目録から起草し直すため、同じ機械の一部分というだけでは入力も負荷も一致しない。[起草の相違](../README.md#k1008-からの差)

中央の外側148.600/58は約2.56倍だが、同一入力を測った退行倍率ではない。外側の差約90.6秒のうち、内側partの差は約88.6秒で、外側付加分の増加は約2秒である。旧58秒は整数の記録なので、この分解も概数として読む。起動の包みだけが増加の主因だったとは説明できない。

| C2 の part 内 | MPG | M1 | Intel |
|---|---:|---:|---:|
| 記録された子の起動数 | 124 | 48 | 69 |
| 子の wall 合計 | 80.811秒 | 37.816秒 | 82.415秒 |
| part − 子の wall 合計 | 58.187秒 | 58.208秒 | 76.383秒 |

中央の子は、surfaceCheckの照会・再検査42回27.877秒、surfaceCheckAll40回27.646秒、製品上限でのsurfaceCheck40回24.682秒、応答器2回0.607秒だった。最も長い子は1.143秒で、全終了0・timeoutなしである。証明応答と再検査の追加四起動は合計2.523秒で、約90秒の差の主因にはならない。

子時間以外には、全束JSONの読取、索引・上限の検査、入力別の書出し、全artifactのハッシュ、原報告の再読等が入る。正式な part の時計はこれらを含む。[実装の時計と呼出し](../../../../../scripts/check/formal_plan.py)を読み、`_run_plan`、`_surface_part`、`_exchange_inputs` の範囲を確認した。しかし親CPU時間、I/O待ち、各処理の時計、当時の競合状態は取得していない。残差の主因や旧との差をJSON処理・ディスク・競合・処理系の退行へ一意に帰属させることはできない。新しい測定を行ったという記録にもしていない。

## 見積りの範囲と本番への選択

[実測からの見積り](evidence/common/pilot-estimate.json)は判断票ではない。partの時間を重み40で割り、同じ機械の通常表層へだけ外挿した。残る入力はgoldenを1、randomを3として重みを加算した。残る通常表層は、M1が9部分・重み570で直列換算約22.8分、Intelが9部分・重み567で約37.5分、中央が43部分・重み2690で約155.8分となる。中央を5並列とした約31.2分は完全並列の理想下限であり、wall予測として採用していない。

この外挿が対象としない部分は75件あり、入力が大きいJSON、非表層、独立検査等を含む。全件のID・機械・段・実行波は見積りの `excluded` に保存した。これは所要予測の対象外であり、正式検査からの免除を意味しない。golden/randomの違い、I/Oや機械間の競合も、三つの試行だけでは代表できない。

設計者の本番票は、通常表層の実測外挿と全体2.5〜4時間の参考幅を分け、該当時の再試行約25〜30分を別枠にした。中央の空き106.25 GiBは部分回収時と合成前に再確認する条件を記録している。この判断票は本番を許可したもので、本番の終了時刻や全比較成功を記録したものではない。

## 再試行と原本の保存

承認は「全件を一回実行し、メモリ監視の競合だけ該当部分の再試行を一回認める」である。初回の原記録で、プロセスの終了とメモリ監視の競合を特定できる場合に限り、同じ機械・候補・計画の該当部分を一度再試行し、初回失敗も保存する。適格な他nodeを中央だけに限定しない。正式な条件・原因と修正の記録・attempt指定は [起動手順](../launch.md)・[正式 run.sh](../run.sh)・[適格性検査](../retry.py)に従う。中央にのみある後続serialと `close --attempt` の経路も維持する。ここで新しい再実行は起こしていない。

## 原本・公開版の指紋と再読方法

[索引](evidence-index.json)は三機と共通票の28原本、生成原本3件の計31件について、原容量/SHAと公開コピーの容量/SHAを別に保存する。共通のparts.tsvと票は重複保存せず、三機それぞれの出どころと原指紋を索引の別行で残した。実機のrepo・home・scope・ローカルボリュームを含む値は役割名へ置換した閲覧用の写しであり、原manifestの内部SHAを公開SHAへ書き換えていない。判断票二つ、.08票、見積りは私的パスを含まないため、元の全バイトで保存した。

固定した台本と歴史資料のC2 Git原本指紋は [出どころ](source-origins.json)に記録した。原本の全文を重複して写していない。[入力31件の固定指紋](source-pins.json)・[全公開ファイルの指紋](manifest.json)

このディレクトリで `python3 -B verify.py .` を実行すると、公開ファイル、三機の採用、判断の連鎖、時間の集計と内部リンクを読み直せる。原受領物から新しく公開コピーを作る場合は `python3 -B prepare.py --raw <原受領ディレクトリ> --preparation <正式準備の原受領ディレクトリ> --repo <清浄なC2の読取先> --output <未存在出力>` を使う。これは保存済み原本を読む処理で、製品・公式検査・別機を起動しない。
