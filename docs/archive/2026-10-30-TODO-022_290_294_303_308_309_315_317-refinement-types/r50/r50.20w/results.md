# R50.20w 段末のレビュー（ChatGPT Pro）の処置: 比較の正規化と予算の分割の反例

- 基準: `145dd983f38ddf5ca786a30377d18a16a385b34b`（ブランチ `m014/r50.20w`）
- 担当: Claude（実装担当）。2026-11-26
- レビューの回答: [RV-R50-close-chatgpt.md](../../reviews/RV-R50-close-chatgpt.md)、処置: [RV-R50-close-chatgpt-handling.md](../../reviews/RV-R50-close-chatgpt-handling.md)

## 中-1: 比較の正規化を、パスの欄と実際の置き場に限る

### 保存資料でパスが出る欄の調べ

[scan_roots.py](scan_roots.py) で、F-CONN の 5 回目の二つの合成（`merged-reuse` と `merged-full`）の、左右で SHA-256 の違う JSON の資料 14,864 件を開き、R50.20t の正規化（`_COMPARE_RESULT_ROOT`）が書き換える文字列の欄を数えた（mpgz690edgew、93 秒）。標準出力の欄（`stdout`）は JSON として開いて中も数えた。

| 欄 | 資料 | 文字列の形 |
|---|---|---|
| `commandExits[].argv[]` | 証明の記録 `proof-report.json` | 部分の結果の置き場の絶対パス。その部分の今の回の置き場のほか、前の回から写した入力の子の起動は、前の回の置き場（F-CONN の 4 回目の `results` など）を指す |
| `directories.coverage`・`.desugar`・`.interval` | 区間の `manifest.json` | 作業木からの相対パス（`target/<回>/results/<部分>/data/…`） |
| 資料の参照の `path`（`commandExits[].artifact`・`inputs[].batch.report`・`proofRuns[].final`・`rounds[].{queries,issued,responses,certificates,recheck}`） | 証明の記録 | 置き場を含まない。部分の ID で始まる相対パスであり、R50.20t の正規表現は ID そのものを `<results>/` に替えていた（左右で同じなので結果は変わらなかった） |
| `stdout` の中 | — | 置き場のパスはなかった |

資料の参照（`path`・`bytes`・`sha256` を持つ行）の参照先は、比べる JSON の資料、大きさと SHA-256 で比べる資料（`.bnt`・`.gz`・`.stderr`・`.stdout`）、比べない資料（`.log`）、部分の資料にないもの（入力の corpus など）の四つだった。

### 直したこと

`scripts/check/formal_plan.py` の比較の正規化を次のように改めた。

| 対象 | R50.20t | 今回 |
|---|---|---|
| 置き場のパスを替える欄 | `/` を含む全ての文字列 | `argv`・`command`・`directories` の中の文字列と、資料の参照の `path` だけ（`_COMPARE_PATH_FIELDS`）。照会・応答・証明書・corpus の文字列は書き換えない |
| 置き場の接頭部 | 部分の ID の前の任意の文字列 | その ID の部分の実際の置き場だけ（`_compare_side`・`_relocated`）。置き場は、比べる合成の `results.json` から辿る各部分の `part.json` の、起動（`command`）の `--output` の親と、子の起動の記録（`commandExits` の `argv`）の絶対パスのうち部分の ID の前である。絶対パスか、その末尾の要素からなる相対パスで照合する |
| 資料の参照の `bytes`・`sha256` | 常に除く | 参照先を部分の資料から引く（大きさと SHA-256 が部分の資料の記録と同じで、パスの末尾が参照の `path` と一致する資料。`_compare_referent`）。参照先が比べる資料なら参照先の部分とパスに替え、比べない資料（`.log` など）なら `excluded` の印に替えて報告の `excludedReferences` に数える。比べない資料かどうかは引いた参照先で決め、参照の `path` の名前だけでは決めない（処置の確認の軽-1）。参照先が見つからない参照は大きさと SHA-256 をそのまま比べる |
| 標準出力の欄（`stdout`）の中 | 同じ規則 | 経過時間の欄を除くだけ（`_timing_only`）。置き場のパスも参照の SHA-256 も比べる |

`.log` は R50.20t の前から比較の対象の外であり（`_compare_ignored`）、その中身はこの比較の主張に入らない。参照の側で黙って除くことをやめ、数を報告に出した。`excludedReferences` が数えるのは、左の合成の、右と大きさか SHA-256 が違う JSON の資料の中の参照だけである（比べ直す資料に限る）。両方の合成の全ての参照の数ではない。報告の出力の文言にもこの範囲を書いた（処置の確認の軽-2）。

子の起動の記録（`commandExits` の `argv`）から辿る置き場は、確かめずにそのまま使う。前の回から写した入力の記録が前の回の正しい置き場を指すことは、写しの検証（`_check_reused_inputs`・`_cited_unit`）の責任であり、比較はその検証を通った合成を前提とする（処置の確認の情報-4）。

新しい定数と関数（`_COMPARE_PATH_FIELDS`・`_timing_only`・`_compare_side`・`_relocated`・`_compare_referent`）は比較の側だけで使うので `_REUSE_DRIVER_EXCLUDED` に加え、消した `_COMPARE_RESULT_ROOT` を外した（自己検査の「reuse structure」「reuse driver」が通る）。ただし、比較の起動の SHA-256（`_driver_digest`）は変わる。`compare-results` の結果を表示する `_main` の行は除外の外にあり、その文言を変えたためである。各版の自身の除外の集合で求めた値は、F-CONN の 5 回目の版 `51d57833c` が `bd025b82…`、基準 `145dd983f` が `0b33e97e…`（R50.20v の変更で既に 5 回目の版と違っていた）、`17f133cf0` が `cf638f56…`、処置の確認の処置の後の版が `e629e620…` である。写す判断の定義の SHA-256（`_reuse_definition_digest`）も、除外の側の関数を変えたので変わる（`145dd983f` の `4c7d4424…` から `8450f85a…`）。したがって、次の F-CONN でこの版を使うと、前の回の結果の写しは使えず、やり直しになる見込みである（処置の確認の軽-3）。

### 自己検査

`_test_reuse` の比較の場面に、次を足した。

- 照会の資料（`queries.json`）と証明書の資料（`certificates.json`）と、それを大きさと SHA-256 で指す証明の記録。左右の置き場（絶対と相対）と経過時間だけが違う資料は一致する（`timingOnly` 3、`excludedReferences` 2）。
- 前の回の置き場で走った子の起動の記録を `part.json` に持たせ、証明の記録の `argv` がその置き場を指す。一致する。
- 照会の `Term.string` を `"/alpha/case-0000/data"` と自身の等式から、`"/beta/case-0000/data"` と `"/alpha/case-0000/data"` の等式に変える。`queries.json` が生の資料の差になる。
- 同じ照会に対する `substitute` 証明書の文字列項を `"/alpha/case-0000/data"` から `"/beta/case-0000/data"` に変える。`certificates.json` が生の資料の差になる。
- `argv` の接頭部を、部分の実際の置き場でない `/elsewhere/…/results` に変える。生の資料の差になる。
- 比べる資料にない参照先（`corpus.json`）の SHA-256 を変える。生の資料の差になる。

直す前の正規化（HEAD の `_without_timing` など）に新しい試験を当てた版を一時に作って走らせ、照会の場面が `compare hid a changed string of queries.json: []` で、照会の場面を除くと証明書の場面が `compare hid a changed string of certificates.json: []` で失敗することを確かめた。

### F-CONN の 5 回目の比べ直し

mpgz690edgew の基準の版の作業木（`51d57833c`。R50.20t と同じ）に直した `formal_plan.py`（SHA-256 `38b8becf328c3b2ad71526486e822bd69abec67df1b7671c4735b8bda28b42f0`）だけを写し、`compare-results --left merged-reuse --right merged-full --strict-raw` を新しい出力の名前で走らせた。合成と F-CONN の作業木の中身は変えていない。

| 回 | 終了 | 外側の時間 | 結果 |
|---|---|---|---|
| 1（置き場を `--output` からだけ辿る版） | 1 | 265 秒 | 生の資料の差 1 件（[compare-r50w-1.json](compare-r50w-1.json)、[compare-r50w-1.log](compare-r50w-1.log)） |
| 2（子の起動の記録からも辿る版） | 0 | 267 秒 | 166 部分、53,695 行、171,204 ファイル、差 0 件、生の資料の差 0 件、時間・参照だけの差 14,864 件、比べない資料を指す参照 5,034 件（[compare-r50w.json](compare-r50w.json)、[compare-r50w.log](compare-r50w.log)） |

1 回目の差は `named-final-0000` の `data/desugar/surface-check/proof-report.json` だった。[raw_diff.py](raw_diff.py) で欄ごとに調べると、違い 28,148 件は全て `commandExits[].argv[]` であり、左（再利用あり）は前の回（F-CONN の 4 回目）から写した入力の子の起動の置き場を、右（再利用なし）は今の回の置き場を指していた。`surface-all-0000` の `part.json` の `commandExits` も、写した入力について同じ前の回の置き場を記録している。前の回の置き場は部分の実行の記録から辿れるので、置き場の出どころに子の起動の記録を加えた（上の表）。判定に関わる欄の違いではない。比べない資料を指す参照 5,034 件は、調べで数えた `.log` の参照（証明の記録 4,838 件、区間の `manifest.json` 196 件）と同じ数である。

## 軽-2: 予算の分割で受理が狭くなる反例

[budget_narrowing.py](budget_narrowing.py) で、レビューの説明どおりの入力を作った（外側で非 Top の At の結果 `outer`、四つのラムダ、各ラムダに旧の `checkPathIn` の bind 2 個と At の bind 4,096 個、最後に `outer` を `Result.Ok(value)` で開き `pathInValue` で射影する）。`benitoite check` が `main` を求めるので、`sample` を呼ばない `main` を足した。対照は各ラムダの At の bind を 4,095 個にした形（`--at-binds 4095`）である。

| 入力 | バイト数 | SHA-256 |
|---|---|---|
| `budget-narrowing.bnt` | 1,430,013 | `d95b926a36d3313ce3b80444d6acb7836c356dad0d97ce699ae315de60ebb369` |
| `budget-narrowing-control.bnt` | 1,429,665 | `a9cfa053d01c3971c6a4154f6aebe5b91290cf2b5f65fd6a3de6d1e02d5d7973` |

m1macmini に三つの版の作業木を作り、版ごとに別の `CARGO_TARGET_DIR` で release の CLI を作って検査した（`repo` と `r50int` は変えていない）。今の版の Rust は、R50 段末のレビューの対象 `528b769326943d20d9d059d097079a8626c8b955` と同じである（HEAD との差は文書だけ）。

| 版 | ビルド | 反例 | 対照 |
|---|---|---|---|
| `c7327220462638420aa97d99d1fad2a1b453ba6a`（予算の分割の直前） | 終了 0、125 秒 | 終了 0、受理、2 秒 | 終了 0、2 秒 |
| `6b90fc279c00f89285675c061e8ac448a461ce69`（直後） | 終了 0、126 秒 | 終了 2、E0401、2 秒 | 終了 0、2 秒 |
| `528b769326943d20d9d059d097079a8626c8b955`（今の版の Rust） | 終了 0、123 秒 | 終了 2、E0519 `budgetExceeded`（At の解析が全体の操作数 65,536 を超えた注記）、2 秒 | 終了 0、2 秒 |

レビューの三つの版の結果を再現した。費用の内訳と記録は [r50.22/results.md](../r50.22/results.md) の「二つの Run の費用の対応」と「分割で受理が狭くなる形」に書いた。拡大の行の理由は [at-traversal-table.md](../r50.22/at-traversal-table.md) で書き直した。

## 処置の確認の処置

処置の確認（Claude、`17f133cf0`、判定は「重・中なし、取り込んでよい」）の指摘を、同じ作業木で直した。

| # | 所見 | 処置 |
|---|---|---|
| 軽-1 | `_compare_referent` が、比べない資料かどうかを参照先を引く前に参照の `path` の名前だけで決め、部分の資料にない `../../outside.log` や `reuse/corpus.json` の SHA-256 の違いを隠す | 比べない資料も索引に入れ（比べない資料の印つき）、大きさ・SHA-256・接尾部が一致した参照先が比べない資料のときだけ `excluded` にした。比べる参照先を先に選ぶ。見つからなければ大きさと SHA-256 をそのまま比べる。自己検査に、二つの形の SHA-256 の違いが生の資料の差になる場面を足した。自己検査の既存の場面にあった部分の資料にない `.log` の参照は、実際の資料（`command-0000.log`）の参照に替えた |
| 軽-2 | `excludedReferences` の範囲 | 数の範囲（左の合成の、右と違う JSON の資料の中の参照だけ）を、報告の出力の文言（`… in the left side's differing JSON files`）・コメント・本記録に書いた |
| 軽-3 | 「比較の起動の SHA-256 は変わらない」は誤り | 上の「直したこと」の段落を直した（各版の SHA-256 と、次の F-CONN で写しがやり直しになる見込み） |
| 情報-4 | 子の起動の記録の置き場をそのまま信用する | 写しの検証の責任である前提を `_compare_side` のコメントと本記録に書いた |
| 情報-5 | `argument.startswith("/")` の前の型の確かめ | `isinstance(argument, str)` を付けた |
| 軽-7 | `r50.22/results.md` の第 1 項の「本体」 | 「定義（内側の本体を含む）の以前の一つの Run が、どの途中の状態でも超過しない場合」と書き直し、第 2 項も「定義の以前の一つの Run が、…回復していた場合」に揃えた |
| 情報-6・情報-8 | 経過時間の鍵をどの階層でも除く既存の挙動、拡大の行の範囲の署名の条件 | 申し送りに一文ずつ書いた |

確かめたこと:

| コマンド | 機械 | 終了 | 外側の時間 |
|---|---|---|---|
| `python3 -B scripts/check/formal_plan.py --self-test` | m4macmini | 0 | 5 秒 |
| `17f133cf0` の比較の関数に新しい試験を当てた一時の版の `--self-test`（数の照合を外す） | m4macmini | 2（想定どおり、`compare hid a path or reference outside the result roots: ['outside']`） | 6 秒 |
| 確認の再現台本（probes）を直した版で | m4macmini | 0 | 数秒 |
| `python3 -B scripts/check/test_policy.py` | m4macmini | 0 | 44 秒 |
| `compare-results --left merged-reuse --right merged-full --strict-raw --output compare-r50w-2.json`（mpgz690edgew の基準の版の作業木、`formal_plan.py` の SHA-256 `33d973e7…`） | mpgz690edgew | 0 | 253 秒 |
| `bash scripts/check.sh --level work --base 145dd983f38ddf5ca786a30377d18a16a385b34b`（`--dry-run` は 12 ファイルを分類し `== stop:` なし。選ばれたのは policy_selftest だけ） | m4macmini | 0 | 43 秒 |

確認の再現台本では、部分の資料にない `.log` の参照と `reuse/` で始まる参照の SHA-256 の違いが、どちらも生の資料の差になった。F-CONN の 5 回目の比べ直しの結果は前回と同じだった（[compare-r50w-2.json](compare-r50w-2.json)、[compare-r50w-2.log](compare-r50w-2.log)。166 部分、53,695 行、171,204 ファイル、差 0 件、生の資料の差 0 件、時間・参照だけの差 14,864 件、比べない資料を指す参照 5,034 件）。実際の保存資料の `.log` の参照は、全て部分の資料の大きさと SHA-256 で参照先が見つかった。

## 走らせたコマンド

| コマンド | 機械 | 終了 | 外側の時間 |
|---|---|---|---|
| `python3 -B scripts/check/formal_plan.py --self-test`（最後の版） | m4macmini | 0 | 6 秒 |
| 直す前の正規化に新しい試験を当てた一時の版の `--self-test`（照会の場面あり／なし） | m4macmini | 2（想定どおり） | 各 6 秒 |
| `scan_roots.py merged-reuse merged-full` | mpgz690edgew | 0 | 93 秒 |
| `compare-results … --strict-raw --output compare-r50w-1.json` | mpgz690edgew | 1 | 265 秒 |
| `raw_diff.py … named-final-0000 data/desugar/surface-check/proof-report.json` | mpgz690edgew | 0 | 約 60 秒 |
| `compare-results … --strict-raw --output compare-r50w.json` | mpgz690edgew | 0 | 267 秒 |
| `cargo build --release -p benitoite --bin benitoite`（三つの版） | m1macmini | 0 | 上の表 |
| `benitoite check`（三つの版、反例と対照） | m1macmini | 上の表 | 各 2 秒 |
| `python3 -B scripts/check/test_policy.py` | m4macmini | 0 | 44 秒 |
| `bash scripts/check.sh --level work --base 145dd983f38ddf5ca786a30377d18a16a385b34b`（`--dry-run` は 12 ファイルを分類し `== stop:` なし。選ばれたのは policy_selftest だけ） | m4macmini | 0 | 42 秒 |

mpgz690edgew の Python は `systemd-run --user --scope -q -p MemoryMax=16G` の下で走らせた。

## 計画からのずれ

- 1 回目の比べ直しで、前の回から写した入力の置き場が残った。置き場の出どころに子の起動の記録を加えて比べ直した（上記）。
- 三つの版を一つの `CARGO_TARGET_DIR` で続けてビルドすると、二つ目以降が作り直されず同じ実行ファイルになった（三つの SHA-256 が同じだった）。版ごとに別の `CARGO_TARGET_DIR` でビルドし直した。最後の三つの実行ファイルの SHA-256 は互いに違う。
- 反例に `main` を足した（上記）。

## 申し送り

- 条件 3（F-CONN の 6 回目の結果で後半の変更を含む最終状態を確かめること）は、取りまとめが別に行う。
- 比較の報告に `excludedReferences` の欄を加えた。`.log` の中身は今も比較の外である。
- 経過時間の鍵（名前が `Nanos` で終わる欄と `_COMPARE_TIMING_FIELDS`）は、R50.20t の前からの挙動どおり、どの資料のどの階層でも除く。照会・証明書などの意味の資料にこの名前の鍵が現れると、その違いは比べない（処置の確認の情報-6）。
- 拡大の行の理由（`r50.22/at-traversal-table.md`）は、拡大の署名が `RangeAdmission::Covers` を持ち、`admits_indices` が行き先と元の契約の被覆を判定することを前提とする。範囲の署名の条件（許容の形、節の剛な範囲の変数と範囲変数の扱い）を変えるときは、この理由を見直す（処置の確認の情報-8）。
- mpgz690edgew の基準の版の作業木の `scripts/check/formal_plan.py` は、処置の確認の処置の後の版に替わっている。m1macmini の三つの作業木と target（合わせて約 5 GB）は、片付けの判断を取りまとめに任せる。

## 取り込みの後の作業末の検査（取りまとめ）

統合の枝の `984a1135e`（R50.20w の取り込み）を、m4macmini の統合の作業木で検査した。

| コマンド | 終了 | 外側の時間 | 選ばれた単位 |
|---|---|---|---|
| `bash scripts/check.sh --level work --base 1e303095b9ba35c4e53bc6e00bc0a8760baea4f5` | 0 | 43 秒 | policy_selftest（`scripts/check/formal_plan.py` の変更による） |
