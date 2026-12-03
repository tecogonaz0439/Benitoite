# RV-V10.09-partial の処置

[レビュー報告](RV-V10.09-partial.md)の重 2 件、中 2 件、軽 8 件を処置した。照合の対象は候補 C `a1daf115c75c067dacf516e6d17eaf6e847b60bb`、F `bb4d01fb7cd5f41b53bf8d4180c50a4b21ee7450`、C3 `da99256d4766ffd41609a0e5744a6df6c4084f74` である。設計者の指示に従い、合成と期待台帳の変更は行わない。

| 指摘 | 処置 |
|---|---|
| 重 1 | 案 (a)。C と C3 の通常ビルドはそれぞれ `raw/` に記録する。計画と初回の指紋に照合するのは C の `raw` である。両版に C の 40 桁の `BENITOITE_BUILD_COMMIT` を明示した `pinned/` 同士は、同じ作業木の物理パス・出力先・環境を要求し、三実行ファイルの大きさと SHA-256 をすべて完全一致させる。通常の CLI に埋め込まれる Git の値と由来を含め、通常ビルドのファイルは一切書き換えない。 |
| 重 2 | 案 (a)。`collect.sh fixed` を F の作業木で行い、二つのテストを再実行して `fixed-tests/` に直接記録する。`rust-candidate` と `rust-c3` も `rust-checks/` に直接記録する。元の作業木、HEAD、node、Python の実ファイルと版、段ごとのコマンド・終了・秒数、各 Rust 実行ファイルのパス・大きさ・指紋は採取時に観測する。旧形式から作り直した記録は読まない。 |
| 中 1 | README と `collect.sh` で PATH、ホスト名、Cargo 出力先、非増分、`BENITOITE_FORMAL_*` の初期状態をそろえ、重い段を外側 24 GiB・swap なしの scope に置く。既存の 64 GiB の起動は呼び重ねない。Git の版は取りまとめが切り替える。race1 の道具と初回の一致を採用表に明記する。 |
| 中 2 | 起動判断・配分、`worker_status` の引数と実際のパス、race1 の欠落・再失敗、予定外の初回失敗、F の成功・失敗ログ、clippy の診断、採取時の HEAD・node、`named()` の依存・指紋・件数、`counts.summarize`、Rust の通常ビルドの参照先と埋め込み指定時の不一致を自己検査に加えた。 |
| 軽 1 | C→C3 の差分を、二つの Python テスト、Rust のテスト、名指しした台本と記録だけに限定した。K10.08 の超過入力の期待資料などは許さない。 |
| 軽 2 | リポジトリの差分を束の相対パスや道具名と比べる検査は削った。F の差分は指定ファイルと完全一致、C3 は明示したファイルだけを許す。束の指紋は計画から、ソースの読み取り元は計画のコマンド・Git の元ソースから、それぞれ照合する。 |
| 軽 3 | `worker_status` はパスの末尾に加え、取りまとめ機の実際の計画、束、出力先と一致させる。 |
| 軽 4 | 固定目録から再計算した全件数を 1,938・74,092・22,535 と照合する。 |
| 軽 5 | F の状態を前後に採取し、初回の `toolArtifacts` の Python SHA-256 と、初回の node に照合する。Python の版も観測して残す。初回の `version` 欄は Python の版番号ではないため、両版の番号が一致したとは記さない。 |
| 軽 6 | 起動判断票を再読するとき、`partial/` を除く既存の台本と `scripts.tree.json` を直接照合する。 |
| 軽 7 | 統合正例一組と、小規模の入口ごとの正例を区別する。自己検査は C3 のソースをコミットから `git show` で読む。 |
| 軽 8 | README の長いシェル手順を採取台本への起動順に整理し、配布用の束と機械別ログの扱いを表に足した。 |

指摘自体で採らなかったものはない。重 1 の候補 (b) は、設計者が同じ埋め込み指定でのビルドを選んだため採らない。重 2 の候補 (b) は、旧形式で観測していない情報を代用できず、再採取できるため採らない。軽 2 は異なる名前空間を比べる検査の維持ではなく、レビュー案にある削除を採った。

手元の Python 3.9.6 で統合正例 1 組、小規模正例 3 組、負例 45 件を確認した。小規模の計画と集計の試験では、全件の期待台帳や実機で作る C16・区間報告を省き、対象の読み手を実行した。Bash 3.2 で採取台本と README の起動例の構文を確認した。実機の再採取、同じ埋め込み指定での三実行ファイルの一致、named-final と局所対照は未確認である。[作業木と実行順](../v10/f-final/partial/README.md)

## 実機で分かった走り直しのビルド差

取りまとめの報告では、競合で走り直した 7 部分はすべて終了 0 だった。走り直しの起動で `run.sh` と同じ環境を設定しなかったため、応答器の指紋は初回の `4d2b14e0…` から `b94d3707…` に変わった。報告のあった三つの Lean ビルドの道具は初回と一致した。別の実行では、非増分で C → C3 → C の順に作った応答器が三回とも `bf69bf62…` で、初回の指紋とは異なった。ここに記した接頭辞は取りまとめの報告に基づき、手元で原資料を読んだ値ではない。

前節の中 1 の「一致を明記する」を、道具ごとの比較の記録に改めた。元の検証で両方のビルドを候補・計画・機械・終了 0 に照合した上で、指紋の組を記録する。応答器以外の不一致は拒む。応答器だけが違う場合は、完全な指紋と原因・判断者のそろった取りまとめの判断票を要求し、両ビルドの参照を添えて計画からのずれとして記録する。各部分の実行ファイルは、実際に参照した側のビルドに照合する。走り直しに限った許容を named-final に広げない。

前節の重 1 について、計画の応答器を照合する基準は、後から作った C の通常ビルドから、実際に使った初回のビルドの記録に改めた。計画と初回の記録の一致は引き続き必須である。C の通常ビルドが初回を再現できなかった場合も、実測した値と不一致を別に残す。同じ埋め込み指定・環境で作った C と C3 の三実行ファイルの完全一致は引き続き要求する。その一致は、初回または走り直しの道具を再現した証拠ではない。二つの CLI の従来の指紋照合は変えない。

Python 3.9.6 の自己検査で、応答器だけが違い、計画からのずれが記録される正例を確認した。Lean と別の Rust 実行ファイルの指紋差、判断票の欠落・不備、計画と初回の応答器の指紋差を拒んだ。合計は統合正例 2 組、小規模正例 3 組、負例 50 件である。[採取と判断票](../v10/f-final/partial/README.md)

## 実機での停止と処置

mpgz690edgew で `collect.sh` を順に走らせ、止まるたびに原因を実データで確かめて台本を直した。直しは実際の記録の形を正しく読むことと、それに見合う照合の追加に限る。初回・走り直しの出力、計画、配分、判断票、採取物は書き換えていない。走り直しは繰り返していない。prepare の 1 回目は二台の mini の結果を送る前の起動であり、台本の誤りではない。

| 回 | 停止した段と内容 | 原因 | 直し | コミット |
|---|---|---|---|---|
| prepare 2 回目 | `logs/mpgz690edgew/race1/status.json` がない | 走り直しは配布束 `pack-mpgz690edgew/` の計画と束で起動し、記録を `race-retry/` に置いた | 実際の起動記録を読み、配布束の計画の SHA-256 と束の目録を照合する | `cc6c43ec8` |
| prepare 3 回目 | `fixed-tests/tools-before.sha256` の行が不正 | Lake のビルドの置き場に実行ファイルごとの `.rsp` がある | `.rsp` を付随ファイルとして読み、七つの道具の照合は変えない | `6acb1e6f0` |
| prepare 4 回目 | 通常の CLI の指紋が起動時の記録と違う | 全比較のどの部分も使わない最適化ビルドを、空の出力先から作り直すと起動時の記録と一致しない | 両方の値を残す。C と C3 の同一性は pinned 同士の完全一致で引き続き要求する | `9f206c37e` |
| prepare 5 回目 | `surface-all-0003` で「比較で競合した子がない」 | 本番の上限の検査（証明交換のない `surfaceCheck`）が競合で落ちると、比較の行は matched のまま部分の終了だけが 1 になる | 競合した子が全て本番の検査で原ログに印がある場合に限り受け入れ、説明できない mismatched の行は引き続き拒む | `3883ef412` |
| prepare 6 回目 | 1,658 秒で、集計の区間の照合が `r50/r50.11/evidence/interval-check.py` の終了 1 で停止 | R50.11 の台本が、依存する関数型の除外を R50.12 で戻す前の件数（`outsideDependentFunction` 17 件、除外の計 19 件）を固定している。候補 C の `interval-manifest-0000` の除外は `range-selection-waits.bnt` の `.main`（`outsideRangeVariable`）と `tester-outside-refinement.bnt` の `.show`・`.main`（`outsideGeneratedTester`）の 3 件で、候補 C の試験 `export_interval_manifest`（`crates/benitoite/tests/desugar_export/interval.rs`）の期待と完全に一致した | `counts.py` で R50.11 の台本を呼ばず、同じ構造の検査（18 入力、検査器の成功 17、失敗は `invalid` だけ、資料と観測の 17 鍵）と外部の別本体の観測（四入力の型付きの根と `%body:` の数）を行い、除外の照合を候補 C の試験の期待に替えた。期待は台本に固定し、`git show` で読んだ候補 C の試験のソースの期待の組と一致することも確かめる | `60174416f` |

6 回目の直しは照合を緩めていない。R50.11 の検査は理由ごとの件数と合計だけを見ていたが、新しい検査は入力ごとに除外の定義・理由・本体の並びと、`excludedDefinitions`・`excludedBodies`・`enumerationComplete` を候補 C の試験の期待と完全一致させる。外部の別本体の観測は R50.11 と同じ条件で数える。自己検査に、実機と同じ形の区間の資料の正例と、R50.11 の除外が残った資料・件数の欄の差・別本体の欠落・試験の期待の組の削除・理由が二つの組の 5 負例を加えた。なお、元の `v10/f-final/readback.py` も同じ R50.11 の台本を呼ぶので、合成の経路で読み直す場合は同じ箇所で止まる。この台本は変えていない。

7 回目の集計で prepare（1,655 秒）、named（864 秒）、s10-capture（432 秒）は終了 0 だった。s10-audit は 46 秒で、既存の `v10/f-final/s10.py` の解析上限の照合が「E0519 の主位置に対応する定義または先行順番号が異なる」で止まった。S10 の独立目録（`inventory.rs` の `budget_position`）は、Rust の E0519 の主位置の UTF-8 バイト範囲（1,429,447〜1,429,464）に一致する番号付きの式を `.sample` の先行順番号 82,482 と求めた。Lean の `cover.key` は `fn:43`（`.sample`）の 82,481 で、Rust の E0519 の診断の `data.scope.surfacePreorder` も 82,481 である。形の食い違いではなく、主位置と先行順番号の対応という中身の不一致であり、直すには `s10.py`・`inventory.rs` か処理系の判断を要するので、台本を直さずに取りまとめへ報告した。s10-audit が作った空の `s10-audit-partial/` と記録 `logs/mpgz690edgew/s10-audit-partial/` は残してあり、照合をやり直すときは改名して退避する。局所対照は S10 に依存しないので、続けて別に起動した。

局所対照は 57 秒で止まった。`constant-writer-build`（54 秒）は終了 0、`constant-controls`（3 秒）は「single: writer が終了 1」で終了 1 だった。writer の標準エラーは `EOF while parsing an object, line 1 column 1` である。既存の `v10/f-final/controls.py` は `writer-request.json` を `observe.write`（字下げ付きの複数行の JSON）で書いてそのまま標準入力に渡すが、`binding_relation_inventory` は標準入力を 1 行ごとに 1 件の JSON（JSONL）として読むので、1 行目の `{` で失敗する。`controls.py` の誤りであり、部分の台本では直せないので取りまとめへ報告した。後続の P1 標本の writer・表層、手書き交換、`close.py controls` は走っていない。`constant-controls/`（`single/` だけ）と記録 `logs/mpgz690edgew/constant-writer-build/`・`logs/mpgz690edgew/constant-controls/` は残してあり、局所対照をやり直すときは改名して退避する。

### 取りまとめの判断に基づく直し（2026-11-30）

取りまとめは、`controls.py` の writer への渡し方の直しと、E0519 の先行順番号のずれを調べて S10 の独立目録の側の誤りなら直すことを許した。

**E0519 の先行順番号**: 82,481 が正しく、独立目録の数え方が誤っていた。根拠は次のとおりである。

- 束の `whole-budget/source/budget-whole-inner.bnt` のバイト 1,429,447〜1,429,464 は `Scope.pathInValue` で、`case Result.Ok(value) -> Scope.pathInValue(path: value)` の呼び出しの頭（呼ぶ名前の式）だけを指す。
- 候補 C の処理系では、E0519 の主位置は名前の参照の具体化で受け取る範囲（`typeck/context.rs` の `scope_shape(node, span, …)` から `scoped_calls.rs` の `Pending.span`、`diagnostic(…, span, …)` の `primary_label`）、つまり頭の範囲である。番号は `ScopeRejection.preorder = call.preorder`（`typeck/scope/accept.rs`、`scoped_calls.rs` の拒否）で、`ScopeCall.preorder` は呼び出し式の先行順番号である（`typeck/scope/mod.rs`）。
- 旧の `inventory.rs` の `budget_position` は、主位置と同じ範囲の式の出現を探したため、頭の出現 82,482 を拾った。
- 直した `budget_position` で、候補 C の作業木から同じ方法で一時に採取した。呼び出し式は先行順番号 82,481、範囲 1,429,447〜1,429,477（`Scope.pathInValue(path: value)` の 30 バイト）、頭は 82,482 だった。Rust の診断の `data.scope.surfacePreorder` と Lean の `cover.key` の 82,481 に一致する。一時の採取の `expected.jsonl` は元の採取と SHA-256 が同じで、`budget.json` の違いは `originalPosition` だけだった（一時の置き場は消した）。

K10.08 の S10 の `budget.json` には `originalPosition` がなく、この照合は V10.06 で加えたものなので、以前に通った記録はない。

`inventory.rs` の直しは、主位置と同じ範囲の式を、範囲付きの標準の呼び出し（`numbered.calls`）の頭として持つ呼び出しに結ぶ。頭は、呼び出し式の番号と最初の引数の番号の間にあり、範囲が主位置と完全に一致する式の出現とする。呼び出し式の範囲は主位置で始まって主位置より後で終わることを要求し、該当する呼び出しが一つ、頭が一つでなければ止める。`originalPosition` には呼び出し式の番号に加えて頭の番号 `headPreorder` と `callSpan` を残す。`s10.py` の照合は変えていない。Lean の `cover.key` との完全一致の条件はそのままで、緩めていない。

**定数の対照の writer への渡し方**: `controls.py` は依頼を 1 行の JSON（末尾に改行一つ）で `writer-request.json` に書き、そのバイト列を標準入力に渡す。照合の条件は変えていない。`guard_selftest.py` に、実機と同じ形の依頼（空白と非 ASCII のパスを含む）が writer と同じ 1 行ずつの読み方で一件として読める正例と、上書きと字下げ付きの JSON の負例 2 を加えた。

**起動の仕方**: 観測器は候補 C の作業木の変更していないものを使う決まりだったが、直した二つは台本の作業木の版を使う。`collect.sh` は S10 の採取と照合を `<台本の作業木>/…/v10/f-final/s10.py` で起動し、候補の作業木を引数で渡す。定数の対照は `env PYTHONPATH=<候補の作業木の f-final> python3 -B -P <台本の作業木の f-final>/controls.py constants …` で起動し、`draft`・`observe` と `ROOT` は候補 C のものを使う。`-P` のため、局所対照の段は Python 3.11 以上を確かめる。`close.py controls` はこの起動の形と二つのパスを照合し、使った `controls.py` の SHA-256 を記録に残す。S10 の照合は、採取と同じ台本の作業木の `s10.py`・`inventory.rs` の指紋を `capture.json` と照合する（既存の照合）。

退避: `s10-expected/`、`s10-audit-partial/`、`constant-controls/` と、記録 `logs/mpgz690edgew/` の `s10-capture/`・`s10-audit-partial/`・`constant-writer-build/`・`constant-controls/` を `*.attempt1` に改名して残し、s10-capture・s10-audit・local-controls をやり直した。

残る課題: `v10/f-final/readback.py` は R50.11 の `interval-check.py` を呼ぶので、合成の経路で読み直すと同じ箇所で止まる。今回の部分の締めでは使わないので直していない。`f-final/` の台本を変えたので、`close.py prepare` の起動判断の台本の指紋の照合（`scripts.tree.json`）は今の台本の作業木では通らない。prepare は終了 0 で済んでおり、やり直さない。

やり直しの結果（台本の作業木 `abd8931ae`）: s10-capture は 379 秒、s10-audit は 45 秒、local-controls は 415 秒で、いずれも終了 0 だった。

- S10: 1,939 入力（golden 938、random 1,000、解析上限 1）を照合した。上限の照合の差は四種ともに 0、Lean の未完は 0。束の本体 51,979、部分の本体 51,937。製品上限の超過は 5 入力・照会 56 で、集計と一致した。`budget.json` の `originalPosition` は `.sample` の 82,481（頭 82,482、呼び出し式の範囲 1,429,447〜1,429,477）で、Lean の `cover.key` と一致した。
- 局所対照: 定数の対照 3 件（9.6 秒）、P1 標本 32 件の受理（writer 108 秒、表層 243 秒、バッチ matched 1,619、他の分類は 0）、手書き交換（3.7 秒）を照合し、`partial-result/local-controls.json` を作った。

候補 C の作業木は HEAD が C のまま清浄で、応答器の指紋は `4d2b14e0` のままである。
