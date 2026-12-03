# R60-L.01 の結果（formal/ のコメントの作業 ID の置き換え、TODO-317）

基準のコミットは `3c0d927c651fc4a6e2bd5dffdaab73eeed68234c`、置き換えのコミットは `79819ee5e946669e76a0cf3908d119ebc6c7ec1f` である。編集は手元（m4macmini）の作業木で行い、ビルドと検査は mpgz690edgew（Linux、x86_64、12 コア、125 GB）の別の作業木（`/home/tecogonaz/src/benitoite-m014/r60l`）で行った。単位の定義は [units.md](../units.md) の R60-L.01 の行、[detail.md](../detail.md) の第3.4節と J-R60-9（案 A）である。

## 数え直し

検索は台本 [scan_ids.py](scan_ids.py) で行った。`formal/` の git で管理するファイルのうち、Lean は `--` と `/- -/`（入れ子を含む）のコメントの中だけ、Python は `#` のコメントと三重引用符の文書文字列の中だけを読む。文字列リテラルの中は数えない。正規表現は次の形を拾う。

| 形 | 例 |
|---|---|
| 段と単位の ID | `L00.03`・`L40.6c`・`R40-L.15g`・`R50.09b` |
| レビューの ID | `RV-L00`・`RV-PL10`・`RV-R40.B`・`RV-R40-stage`、重さと番号（`中2`・`軽-4`・`重大1`）、`レビューの c03` |
| 判断と問いの番号 | `J-R40-5`・`DET-01`・`判断 5`・`問 17` |
| 段・計画の行の名前だけ | `L10`・`L30`・`R30`・`K10`・`C19`・`C2`・`S23`・`D4c`・`Q9`・`0.0.8 の R47` |
| 改造の文書への参照 | `units.md`・`placement.md`・`results.md`・`reviews/`・`plan-l10-l50`・`l00.08/` |

実行はリポジトリの根で `python3 -I docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/r60-l.01/scan_ids.py . [--rev <コミット>] [--list]` である。

数式と変数の記法（`K1`・`R0`・`F1 and … and Fn`・`{V1 ↦ W1, …}`・`S1 = U1`・`m1 = D1`）と、Lean の名前空間 `V19`・`H04` は除外の集合に入れた。

| | 行 | ファイル |
|---|---:|---:|
| 基準（`--rev 3c0d927c…`） | 292 | 67 |
| 置き換えの後 | 0 | 0 |
| 参考: 第3.4節の形（段と単位・`RV-`・`J-`・`DET-`）だけの基準の数 | 170 | 46 |

基準の該当の一覧は [base-hits.txt](base-hits.txt)（293 行、最後の行は合計。SHA-256 `eda6b039a049e8798964223d3092011f9d26d1807e66d6c9d3a6e0bccf437edc`）である。種類の内訳（該当の数）は、段と単位の ID 134、問いの番号 50、判断の番号 41、レビューの重さと探りの番号 33、計画の行の名前（`C2`・`C4`・`C6a`・`S23`・`F3` など）32、段の名前だけ 28、`RV-` 24、`DET-` 15、`J-` 6、改造の文書の参照 12 である（一行に複数の形があるので合計は行の数を超える）。

見込みの 99〜144 行を超えた理由は、第3.4節の数えが段と単位の ID の形を主にしていたのに対し、判断の番号（0.0.13 の改造の `decisions.md` の判断 5 など）、問いの番号（0.0.13 の L00.08 の一括の問い）、計画の行の名前（0.0.14 の L40 と R50 の詳細の `C14`・`C19`・`S23`、R50 の署名の `C2`〜`C4`、TODO-162 の段階の `C1`〜`C7b`）も保管した改造の文書を引く形として数えたためである。編集の最初の 15 分で数え、残りも同じ単位で続けた。

正規表現では拾えない次の語も `git grep` で探し、同じ方針で直した: `義務 N`（0.0.13 の L00.02 の義務の番号）、`申し送り N`、`language-rules A2・B1・B2`（0.0.13 の調べの文書）、`案 BA`、`群のレビュー`、`の試行の補題`。

## 置き換えの方針と例

- 根拠を示す位置は、01-12・07-04 の節の名前（「設計書 01-12「…」」の形）、または定理・定義・モジュールの名前へ置き換えた。新しい作業の ID は書いていない。
- 単位の経緯だけを示す括弧（どの単位で加えたか）は、根拠の節があれば節へ、なければ消した。「L20.2 の前の」のように旧の定義を指す語は、変更の内容（「範囲の変数の個数の文脈を加える前の」）で言い換えた。
- 0.0.13 の L00 のモデルの番号は、そのモデルのモジュールの名前に置き換えた（L00.01 → `Scope.RepresentationExamplesI`、L00.03 → `Scope.SignatureExamples`、L00.05 → `Scope.InferenceExamples`、L00.06 → `Scope.CompatExamples`、L00.07 → `Scope.SwitchExamples`）。「L10 で定める」などの前方の参照は、定めた側の名前（`Scope/RangeCover.lean`、`CIDR.mem_iff_prefixMem`、`Surface.ScopeConnection`、`config_step_target_sound`）に置き換えた。

| 前 | 後 |
|---|---|
| `原子は等しくない（判断 5。構造の等号）。` | `原子は等しくない（構造の等号。設計書 01-12「操作の対象の範囲の領域と被覆」）。` |
| `他の種類の対象を許さない（RV-L00 中2）。` | `他の種類の対象を許さない（`Range.MemK`）。` |
| `/-- 節の添字 S の許容（L30.1）。` | `/-- 節の添字 S の許容（設計書 01-12「ハンドラ」）。` |
| `（L00.03 のモデルの `target_sound` の本番版。` | `（`Scope.SignatureExamples` のモデルの `target_sound` の本番版。` |
| `一段の対象健全性（L30.4）の部品であり、` | `一段の対象健全性（`config_step_target_sound`）の部品であり、` |
| `上限の値（DET-08）は L40 と R20 で置く（問 24）。` | `上限の値は `Surface.ScopeState` が定める（設計書 01-12「Scope の局所解析の予算と忘却」）。` |
| `# 型の情報を付けた表層の構文（C1・C2・C4・C5a-1・C6a-1・C6a-2・C6a-3・C7b-2）` | `# 型の情報を付けた表層の構文（設計書 01-12「型の情報を付けた表層の構文と型付け」）` |
| `宣言表は検査器が準備する。C4 にこの欄はない。` | `宣言表は検査器が準備する。交換の証明書 `ExchangeCertificate` にこの欄はない。` |

範囲の外に残したもの:

- コメントでない箇所: `formal/tests/CertificateScan.lean` の `IO.println "C17 …"` 2 行と `formal/tests/test_certificate_scan.py` の `print("C17 …")` 1 行（試験の出力の文字列）、`#guard` の見出しの文字列（`"c09 の拒否"` など）、JSON の `about` の文字列（`formal/tests/range-exchange/standard-scope-declarations.json` の `l70/g/…`）。変えるとコメント以外の変更になるので変えていない。
- Markdown の文書: `formal/README.md` 258 行（保管したレビューの記録の置き場所を、当時の形式化の段階の名前 C1〜C7 で示す段落）、`formal/tests/batch4-exchange/README.md` 18 行（`Q11`）、`formal/tests/batch5-exchange/README.md` 5 行（`D29`）。単位の編集範囲（Lean のコメント）の外であり、取りまとめの判断に回す。
- 案の名前（`案 A`・`案 (i)` など）と、合成表の行の番号（`p291`・`b105` など）。前者はファイルの中で比較の対象を示し、後者は標準表の項目の名前である。

## 変更がコメントだけであること

台本 [comment_only_diff.py](comment_only_diff.py) で確かめた。変えた各ファイルの基準の版と新しい版を字句で分け、文字ごとにコメントの中かを印し、`git diff -U0` の追加・削除の行を分類する（行の空白以外の全ての文字がコメントの中なら comment）。補強として、コメントと空白を除いた残りが新旧で一致することを確かめる。小さな例（コードとコメントの混ざった行、文字列の中の `--` と `#`）で分類が正しいことを先に確かめた。

```
$ python3 -I docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r60/r60-l.01/comment_only_diff.py . 3c0d927c651fc4a6e2bd5dffdaab73eeed68234c
files=68 added_comment=327 added_code=0 removed_comment=333 removed_code=0 failures=0
```

68 ファイル（Lean 62、Python 6）、追加 327 行・削除 333 行がすべてコメントの中であり、コードは全ファイルで一致した。変えた Python の 6 ファイルは `ast.parse` で構文を確かめた。

## ビルドと検査

mpgz690edgew で `repo` に bundle（`31ba23f48..m014/r60-l.01`）を取り込み、`git worktree add` で作業木 `r60l` を作った。`repo/formal/.lake`（7.7 GB）を `rsync -a` で写してから（7.6 秒）既定の `lake build` を走らせた。`lakefile.toml` の `moreLeanArgs` は `["-M", "12288"]` である。起動は `systemd-run --user --scope -q -p MemoryMax=32G -p MemorySwapMax=0` の下で、`/usr/bin/time -v` で測った。

| コマンド | 終了 | 外側の時間 | 最大常駐量 | 備考 |
|---|---:|---:|---:|---|
| `lake build`（既定の対象） | 0 | 57分03秒（22:05:40〜23:02:43） | 8,994,156 KB | `Build completed successfully (2755 jobs)`。作り直し 1297、`sorry` の警告 0、`error` 0 |
| `lake env lean -M 12288 tests/RecordProjection.lean` | 0 | 2.3 秒 | 1,816,848 KB | 既定の対象の外の変えたファイル。`sorry` 0 |
| `lake env lean -M 12288 tests/refinement_type_audit.lean` | 0 | 90.9 秒 | 4,542,924 KB | 同上。`sorry` 0 |
| `lake env lean -M 12288 Benitoite/Release/Refinement/Surface/ValueCallTrial.lean` | 1 | 1.2 秒 | 1,066,876 KB | 同上。誤り 12 件。基準の版のファイルでも同じ 12 件（位置と文言が一致）であり、本単位の変更によらない。どのモジュールからも import されず、既定の対象に入っていない |
| `bash scripts/check.sh --level work --base 3c0d927c651fc4a6e2bd5dffdaab73eeed68234c --dry-run` | 0 | — | — | 68 ファイルの変更で `formal_build` だけを選んだ |
| `bash scripts/check.sh --level work --base 3c0d927c651fc4a6e2bd5dffdaab73eeed68234c` | 0 | 2 秒 | 180,300 KB | `formal_build`（`lake build` と sorry の拒否）。前の行のビルドの後なので作り直しはない。`selected checks passed` |

`lake build` が変更を拾ったことは、変えた Lean の 62 ファイルのうち既定の対象に入る 59 モジュールがすべて `Built` の行に現れたことで確かめた（例: `[479/2755] Built Benitoite.Scope.Domain`、`[485/2755] Built Benitoite.Release.Atom`）。基礎のモジュール（`Release.Atom`・`Release.Typing` など）のコメントが変わったので、その後ろのほとんどを作り直した。

計画からのずれと申し送り:

- 件数が見込みの上限 144 行を大きく超えた（基準 292 行・67 ファイル）。理由は「数え直し」の節のとおりで、見込みの時間（60〜90 分）は、編集が約 30 分、ビルドの待ちが約 57 分だった。
- `ValueCallTrial.lean` は基準の時点で単独の検査に通らない（既存の誤り 12 件）。本単位では変えず（コメント以外の変更になる）、取りまとめへ渡す。
- Markdown の 3 か所と文字列の中の計画の行の名前は範囲の外に残した（前の節）。
- Lean のソースが変わったので、F-CONN の再利用の指紋が変わる（J-R60-9 の案 A のとおり K10 の F-CLOSE で扱う）。
