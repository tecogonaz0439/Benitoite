# R50-L.15 の実装結果（Lean の受理の段の索引化）

基準のコミットは `8b138d45751e584331a7aeaef73ae1dc4b434fcf`（`m014/r50.20l` の基）である。作業は mpgz690edgew（Linux、x86_64、12 コア）の作業木で行った。作業木の根を `<repo>`、作業の出力先を `<out>`（`<repo>/target/r50-l.15`）、基の Lean の実行ファイルの置き場を `<old-bin>`、F-CONN の採取の結果の置き場を `<fconn>`、F-CONN の束を `<bundle>`、R50.20k の採取先を `<r50.20k>` と呼ぶ。Lean のプロセスは `lakefile.toml` の `-M 12288` で走らせ、単一ファイルの `lake env lean` にも `-M 12288` を付けた。

背景は改造の README の「budget-whole-inner の Lean の受理の段の索引化」（2026-11-25、設計者の決定）である。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/AcceptIndex.lean`（新規） | 番号の表（`Std.HashMap`）を作る関数、表で引く受理の版、リストの版との一致の定理を置く。 |
| `formal/Benitoite/Release/Refinement/Surface/CheckAcceptBase.lean` | `primResolve_eq_ix`、実行に使う `acceptFnIx`・`acceptDefIx` と、`@[csimp]` の等号 `acceptFn_eq_ix`・`acceptDef_eq_ix` を加えた。既存の定義と定理は変えていない。 |
| `formal/Benitoite.lean` | 新しいモジュールを全体の import に加えた。 |
| `docs/design/07-quality/07-04-formal-semantics.md` | 「道具と置き場所」に、実行が索引の版を `@[csimp]` で使うことと理由を加えた。「01-12 との対応」の型検査器の入口の受理の行に同じことを一文で、モジュールの表に `Surface.AcceptIndex` を加えた。レビューの処置で、`holeLam` の削除済みの判定（`holeLam_eq_decide`・`holeLamDecide`）を引く三か所を今の実装に合わせた（下の「レビューの処置」）。 |
| [`AcceptIndex-axioms.lean`](AcceptIndex-axioms.lean)、[`compare.py`](compare.py)、[`compare_tree.py`](compare_tree.py)、[`report_digest.py`](report_digest.py)、[`measure.py`](measure.py)、[`stages.lean`](stages.lean)、[`pytests.sh`](pytests.sh)、本記録 | 公理の依存の確認、新旧の判定の比較（実行の比較・出力の木の比較・報告の SHA-256）、所要の計測、段ごとの計測（R50.20k の道具の写し）、Python の試験の実行に使った台本。 |

## 索引の形と理由

受理の段は、同じ本体の出現と記録を番号（`Key`、すなわち `Interval.OperationKey`）で何度も引く。リストの版は引くたびに本体全体の列を作り直すか辿るので、一つの本体の At の数を n とすると、全体で n の二乗に比例する手間がかかる。索引の版は、本体ごとに次の表を一度だけ作って共有する。

| リストの版（引くたびの線形探索） | 索引の版 | 表 |
|---|---|---|
| `CheckAccept.primResolve key body k`（`occurrences` の `find?`。`call?`・`standardTable.apiAt` が呼ぶ） | `AcceptIndex.resolveLookup (resolveMap key body) k` | 番号から解決先への表。同じ番号は先に現れる値を残す（`firstIndex`） |
| `AtScopeAccept.dispatched`（`recordsAt` の `filter` を二回。`acceptRecords` は記録ごと、`legacyTable.apiAt` は番号ごとに呼ぶ） | `dispatchedIx (dispatchIndex resolve records) k` | 番号から「記録があり全記録で由来を認定できるか」への表。記録のない番号は表にない |
| `ScopeAccept.acceptCall` の `statesAt records k`（旧の記録の `filter`。規則を持つ出現ごとに呼ぶ） | `acceptOccurrence T (localRecords (statesIndex records) k) …` | 番号から状態の列への表。列の順はリストの版と同じ |
| `OpenScopeAccept.acceptBody` の `(selections …).lookup`（規則を持つ出現ごとに `selections` を作り直して `lookup`） | `firstIndex (selections …)` を一度作って引く | 番号から選択への表 |

重複した計算も一度にした。`acceptFn`・`acceptDef` は `acceptAt` と `tableFor` で At の記録（`bodyRecords`）を二回作り、`OpenScopeAccept.acceptBody` は閉じた由来の判定（`ScopeAccept.acceptBody`）と残りの照合で旧の解析（`ScopeLower.analyzeBody`）を二回走らせていた。索引の版は、解決の表・At の記録・振り分けの表・旧の解析を本体ごとに一度だけ作る。

表の型には `Std.HashMap` を選んだ。理由: `getElem?_insert`・`getD_insert` などの補題がそろっており、`Key` の等号は導出した `DecidableEq` なので `LawfulBEq` から `LawfulHashable` が従う。`Std.TreeMap` は `Key` の順序とその法則の補題を新たに要し、配列の添字は前順の番号の算術を証明に持ち込む。ハッシュ値は `AcceptIndex` で `Interval.OperationKey` に与えた（定義名と前順の番号を `mixHash` で混ぜる）。

実行への置き換えは `@[csimp]` の等号で行った。`acceptFn_eq_ix : @acceptFn = @acceptFnIx` と `acceptDef_eq_ix : @acceptDef = @acceptDefIx` により、これより後に定義した関数（`acceptMethod`・`acceptProgram`・`checkProgramAccepted` と交換の入口）の実行は索引の版を使う。受理の定義（`primResolve`・`tableFor`・`acceptAt`・`acceptDef` など）と健全性の定理はリストの版のまま変えず、定理の文も証明も触れていない。以前の `holeLam_eq_decide`（L70 の G で追加し、R50-L.03b で削除）と同じ種類の置き換えである。今の `formal/` の `@[csimp]` はこの 2 件だけである。理由: 主言明・受理の健全性の補題の証明をそのまま流用でき、置き換えの正しさを一致の定理だけに集められる。

`acceptFnIx`・`acceptDefIx` は、`resolveMap` の表を `let` で先に作り、引く関数 `resolveLookup m` へ渡す。表を作る式を引く関数の中に置くと、引くたびに作り直さない保証がないためである。受理の段の所要が At の数にほぼ比例すること（下の「段ごとの時間」）は、表を本体ごとに一度だけ作っていることと合う。

## 足した一致の定理

すべて `AcceptIndex` と `CheckAccept` の名前空間にある。新しい公理と `sorry` はない。

| 定理 | 内容 |
|---|---|
| `firstIndex_get?` | `(firstIndex l)[k]? = (l.find? (·.1 = k)).map (·.2)` |
| `firstIndex_lookup` | `(firstIndex l)[k]? = l.lookup k` |
| `resolveLookup_eq`、`CheckAccept.primResolve_eq_ix` | `primResolve key body = resolveLookup (resolveMap key body)`（関数として等しい） |
| `dispatchedIx_eq` | `dispatchedIx (dispatchIndex resolve records) k = dispatched resolve records k` |
| `acceptRecords_eq_ix`、`legacyTable_eq_ix` | `acceptRecords`・`legacyTable` は振り分けの表で引く版と等しい |
| `statesIndex_getD`、`acceptOccurrence_local` | `(statesIndex records).getD k [] = statesAt records k`。一つの出現の受理は、同じ番号の状態だけを持つ短い記録の列で同じ値になる |
| `acceptBody_eq_ix` | `ScopeAccept.acceptBody` は、解析の結果と状態の表から照合する `closedAcceptIx` と等しい |
| `openAcceptBody_eq_ix` | `OpenScopeAccept.acceptBody` は、解析・状態・選択を一度だけ作る `openAcceptBodyIx` と等しい |
| `CheckAccept.acceptFn_eq_ix`、`acceptDef_eq_ix`（`@[csimp]`） | `@acceptFn = @acceptFnIx`、`@acceptDef = @acceptDefIx` |

主言明・公理・仮定・交換の契約（[`signatures.md`](../signatures.md)）は変えていない。

## 公理の依存

[`AcceptIndex-axioms.lean`](AcceptIndex-axioms.lean) を `<repo>/formal` で `lake env lean -M 12288` に渡した（終了 0、外側 0.93 秒、最大常駐 3,997,056 KiB）。前の 22 件は、`formal/README.md` の一覧のうち受理の段に関わる主定理と補題（`checkProgramAccepted_main`・`linked_main`・`surface_guarantees`・`checkProgramAccepted_sound`・`acceptProgram_sound`・`Accepted.at_dispatch`・`at_ranges`・`at_method_ranges`・`AtScopeAccept` の `at_dispatch_total`・`dispatch_cases`・`record_ranges`・`acceptBody_target`・`productionRules_sound`・`analyzeBody_sound`・`analyzeBody_requiredIndex`・`scope_check_connection`・`scope_local_connection`・`scope_local_typed`・`scope_check_core`・`prepare_sound`・`prepare_agrees`・`prepare_entry`）である。同じ入力を変更の前（基準のコミットのビルド）にも渡した。

| 対象 | 前 | 後 |
|---|---|---|
| 上の 22 件 | 全件 `propext`・`Classical.choice`・`Quot.sound` | 全件同じ |
| 足した 13 件（上の表の定理） | なし | 全件 `propext`・`Classical.choice`・`Quot.sound` |

## 01-12 と 07-04

01-12 は `CheckAccept.tableFor`・`AtScopeAccept.dispatched` などの定義を受理の手順として述べる（「At の成功値の局所解析と受理」）。これらの定義は変えていないので、01-12 の写しは直していない。07-04 の「01-12 との対応」の `primResolve` の前提の記述と、入力の対応の記述も、定義を変えていないので直していない。07-04 の「道具と置き場所」は「規範の検査器・受理・脱糖はそのまま実行でき」と書くので、実行が受理の段で索引の版を `@[csimp]` の等号で使うことを、その直後に加えた。同じ段落の「入口は実行用の複製を持たない」は、「規範の定義との等号を証明していない実行用の複製を持たない」に改めた（レビューの処置）。

## ビルドと検査

| コマンド（`<repo>` から） | 終了 | 外側の時間 | 最大常駐 |
|---|---|---|---|
| `cd formal && /usr/bin/time -v lake build`（既定の対象。七つの実行ファイルを含む） | 0（2,755 件、`declaration uses 'sorry'` 0 件） | 15 分 06 秒 | 8,980,796 KiB |
| `OUT=<out>/pytests sh pytests.sh`（[台本](pytests.sh)。surfaceCheck・surfaceCheckAll を呼ぶ formal/tests の試験 11 本） | 全件 0（下の表） | 計 691 秒 | — |
| `cargo build --offline -p benitoite --features formal-exchange --example answer_proof_queries`（`test_proof_recheck.py` が使う処理系の example） | 0 | 1 分 23 秒 | — |
| `cd formal && lake build desugarDiff builtinCheck coverageDiff coverageProgramDiff surfaceCheck surfaceCheckAll intervalDiff` | 0（2,424 件、既定のビルドの後なので新たな構築なし） | 0.35 秒 | 186,260 KiB |
| `python3 -B formal/tests/test_range_budget_sources.py --rust-dir <fconn>/range-budget-0000/data/desugar/range-budget --output-dir <out>/range-budget-comparison` | 0 | 4.38 秒 | 363,104 KiB |
| `bash scripts/check.sh --level work --base 8b138d45751e584331a7aeaef73ae1dc4b434fcf --dry-run` | 0（13 件の変更から `formal_build` だけを選んだ。`== stop:` なし） | — | — |
| `bash scripts/check.sh --level work --base 8b138d45751e584331a7aeaef73ae1dc4b434fcf` | 0（`formal_build`、`selected checks passed`） | 15 分 13 秒 | 8,983,772 KiB |

| 試験 | 終了 | 外側の時間 |
|---|---|---:|
| `test_batch2_exchange.py` | 0 | 29.2 秒 |
| `test_batch3_exchange.py` | 0 | 45.3 秒 |
| `test_batch4_exchange.py` | 0 | 91.1 秒 |
| `test_batch5_exchange.py` | 0 | 83.3 秒 |
| `test_extensible_exchange.py` | 0 | 133.5 秒 |
| `test_named_exchange.py` | 0 | 96.8 秒 |
| `test_range_exchange.py` | 0 | 19.4 秒 |
| `test_try_exchange.py` | 0 | 115.3 秒 |
| `test_width_exchange.py` | 0 | 36.0 秒 |
| `test_certificate_scan.py` | 0 | 12.5 秒 |
| `test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 0 | 28.8 秒（最大常駐 367,740 KiB） |

最初の実行では、`test_range_rejections.py` と `test_proof_recheck.py` を引数なしで走らせて、引数の不足で終了 1 になった。`test_proof_recheck.py` は、実行ファイルを渡すと処理系の example がないため終了 1 になり、上の cargo のビルドの後に走らせ直して終了 0 になった。台本は走らせ直した形に直してある。

`test_range_rejections.py`・`test_range_sources.py`・`test_entry_acceptance.py` は、最初の段階では走らせなかった。レビューの処置で、必要な処理系の CLI・書き出し・解き手を作業木でビルドして走らせた（下の「拒否の経路の比較」）。

## 所要と判定の比較

### R50.20k の入力

R50.20k と同じ corpus（mutate 済みの `runs`・`runs2` の corpus。SHA-256 は前の行と一致）と同じ builtins・stdlib で、新しい `surfaceCheck` を [`measure.py`](measure.py) で走らせた（置き場は環境変数 `NEW_SURFACE`・`R50_20K`・`FULL_CORPUS`・`FULL_PACK`・`FULL_PREV` で与えた。上限 600 秒、全体の予算の入力は 3,600 秒）。「前」は R50.20k の記録（基の実行ファイル）である。時間は外側の時間、「検査」は報告の `checkNanos`（型付けと受理）である。

| 入力 | 前の外側 | 前の検査 | 前の最大常駐 | 後の外側 | 後の検査 | 後の最大常駐 | 判定 |
|---|---:|---:|---:|---:|---:|---:|---|
| single-64 | 0.71 秒 | 0.06 秒 | 363,376 KiB | 0.67 秒 | 0.05 秒 | 362,808 KiB | 同じ（ok） |
| single-512 | 1.98 秒 | 1.17 秒 | 368,732 KiB | 1.20 秒 | 0.43 秒 | 368,776 KiB | 同じ（ok） |
| single-1024 | 4.77 秒 | 3.77 秒 | 371,568 KiB | 1.95 秒 | 1.01 秒 | 370,844 KiB | 同じ（ok） |
| single-2048 | 16.64 秒 | 15.25 秒 | 386,172 KiB | 3.97 秒 | 2.67 秒 | 387,212 KiB | 同じ（ok） |
| single-4094 | 65.40 秒 | 63.23 秒 | 450,976 KiB | 9.78 秒 | 7.73 秒 | 450,096 KiB | 同じ（ok） |
| whole-512 | 17.02 秒 | 15.60 秒 | 378,416 KiB | 3.13 秒 | 1.80 秒 | 378,556 KiB | 同じ（ok） |
| whole-1024 | 74.68 秒 | 72.46 秒 | 416,972 KiB | 6.30 秒 | 4.20 秒 | 419,740 KiB | 同じ（ok） |
| whole-1536 | 189.46 秒 | 186.42 秒 | 445,304 KiB | 10.25 秒 | 7.37 秒 | 446,608 KiB | 同じ（ok） |
| whole-2048 | 362.11 秒 | 358.29 秒 | 472,608 KiB | 14.68 秒 | 11.03 秒 | 472,504 KiB | 同じ（ok） |
| whole-3072 | 記録なし（R50.20k で完了しなかった） | — | — | 25.57 秒 | 20.37 秒 | 539,104 KiB | ok |

判定は `result` の一致に加え、時間の欄（名前が `Nanos` で終わる欄）を除いた報告の全体が前の報告と一致した（whole-3072 を除く 9 件）。全体の比較は [`report_digest.py`](report_digest.py) で行った。両側の報告から時間の欄を除き、キーを整列した JSON の SHA-256 を比べる。結果の行は [`report-digests.jsonl`](report-digests.jsonl) にある（9 件と全体の入力の 2 件、計 11 行がすべて `same: true`）。前の終了状態は R50.20k の記録の行（`runs/rows.jsonl`・`runs2/rows.jsonl` の `exit`）による。

### 全体の入力（budget-whole-inner）

corpus は `<fconn>/budget-whole-inner-0000/corpus.json`（13,884,784 バイト、SHA-256 `96a502c1266c883e6f349a87bf915838aac5ed4835873efe43a1c497d70b47eb`）、builtins・stdlib は `<bundle>/whole-budget/at-entry/budget-whole-inner/` の `named-programs-builtins.json`（SHA-256 `9de3a2241c11d27c52a86deeb748fe6aad25cddcf21675dcf0ec958d8206f12e`）と `named-programs-stdlib.json`（SHA-256 `e35a3305c28956abbd3ece668561a708263851a8c9782fea9eb582b2ed758d4d`）である。

| | 終了 | 外側の時間 | 検査（`checkNanos`） | 準備（`preparationNanos`） | 最大常駐 | 判定 |
|---|---|---:|---:|---:|---:|---|
| 前（基の実行ファイル、上限 5,400 秒） | 1 | 54 分 23 秒 | 3,256.5 秒 | 5.7 秒 | 600,204 KiB | `ok=false`、`cover={reason: unknownSource, key: {definition: fn:43, surfacePreorder: 82481}}` |
| 後 | 1 | 38.94 秒 | 32.1 秒 | 5.7 秒 | 600,372 KiB | 同じ |

時間の欄を除いた報告の全体も前と一致した（[`report-digests.jsonl`](report-digests.jsonl) の `budget-whole-inner`。両側とも `23f82f96b182e5b6c90d7495e7b33572495ecc5318ae8db4dc6a9487b77bffb1`）。前の終了 1 は前の記録の `time.log`（`Exit status: 1`）による。前の実行の corpus は、その `time.log` の起動の行が同じ `<fconn>/budget-whole-inner-0000/corpus.json` を指す。この corpus の SHA-256 は、F-CONN の部分の記録（`budget-whole-inner-0000/part.json` の成果物の欄。前の実行より前に書かれた）に `96a502c1…` と記されており、今の SHA-256 と一致する。`measure.py` の行の前の値の `exit`・`corpusSha256` が空なのは、台本が前の記録からこの二つを読まないためである。

### 段ごとの時間（解釈実行）

R50.20k の段ごとの計測の道具（[`stages.lean`](stages.lean)。Lean のソースは変えず、`lake env lean -M 12288 --run` で解釈実行する）を、新しいビルドで走らせた。前の値は R50.20k の記録である。

| 入力 | 前の checkProgram | 前の acceptProgram | 後の checkProgram | 後の acceptProgram |
|---|---:|---:|---:|---:|
| single-1024 | 13,714 ms | 29,222 ms | 13,076 ms | 104 ms |
| single-2048 | 記録なし | 記録なし | 32,920 ms | 208 ms |

受理の段は At の数にほぼ比例するようになった。残りの所要の大半は型付け（`checkProgram`）であり、数を 2 倍にすると時間は 2.4〜2.9 倍になる（上の二つの表の検査の時間）。型付けは受理の段の外であり、依頼の範囲（受理の段の索引化）に入らないので、直していない。二乗以上の伸びは受理の段の外では見つけていない。

### ほかの入力での判定の一致

[`compare.py`](compare.py) で、基の実行ファイル（`<old-bin>`。環境変数 `OLD_BIN`）と新しい実行ファイル（`NEW_BIN`）を同じ入力で走らせ、終了状態と、時間の欄を除いた報告の全体と、書き出したファイル（照会・証明書）の SHA-256 を比べた。

| 入力 | 実行 | 一致 |
|---|---|---|
| F-CONN の at-entry の 37 行（`<fconn>/at-entry-0000/data/desugar/at-entry/` の各入力） | `surfaceCheck`・`surfaceCheckAll` を各 37 回 | 74 / 74 |
| 表層の部分 `surface-all-0014`（5 入力） | 部分の記録（`part.json`）の `surfaceCheck`・`surfaceCheckAll` の 12 の argv を、出力先だけ替えて再生 | 12 / 12 |
| range-budget の 3 行 | 上の `test_range_budget_sources.py` の出力を、F-CONN の出力（基の実行ファイル）と比べた。Lean と比べる 2 行の `surfaceCheck.json`・`surfaceCheckAll.json`。`numbering-stop` は Rust だけの行（Lean は `notApplicable-numbering-limit`）で、両方とも同じ扱い | 4 / 4 |

食い違う入力はなかった。

### 拒否の経路の比較

上の比較は、全体の入力を除くと受理の経路が中心である。レビューの処置で、型付けの誤りで拒否する入力、受理の段で拒否する入力、`fn:` で関数を選ぶ経路（`surfaceCheck` の `timedCheck` が `acceptDef` を直接呼ぶ分岐）を足した。拒否の試験が要る処理系の CLI・書き出し・解き手は、作業木でビルドした。

| コマンド（`<repo>` から） | 終了 | 外側の時間 |
|---|---|---:|
| `cargo build --offline -p benitoite --features formal-exchange --bin benitoite` | 0 | 55 秒 |
| `BENITOITE_DESUGAR_DIFF_DIR=<out>/ea-export cargo test --offline -p benitoite --features formal-exchange --test desugar_export exports_entry_acceptance -- --nocapture` | 0（1 件） | 7.5 秒 |
| `python3 -B formal/tests/test_entry_acceptance.py <out>/ea-export/entry-acceptance <out>/ea-comparison target/debug/examples/answer_proof_queries` | 0（`entry acceptance variants: 4 of 4 accepted`） | 18.4 秒 |
| `python3 -B formal/tests/test_range_sources.py --exports <fconn>/range-sources-0000/data/desugar/range-sources --cli target/debug/benitoite --output <out>/range-source-comparison`（内部で `test_range_rejections.py` の `run_rejections` を同じ書き出しに走らせる） | 0（`status: passed`） | 68.6 秒 |

新旧の比べ方と結果は次のとおりである。

| 入力 | 実行 | 経路 | 一致 |
|---|---|---|---|
| entry-acceptance の 19 入力（上の書き出し） | [`compare.py`](compare.py) の `exports`。各入力の全プログラムの `surfaceCheck`・`surfaceCheckAll` と、各定義を `fn:` で選ぶ `surfaceCheck` | 全プログラムの経路で型付けの誤り（`type or certificate check failed`）の拒否 10 件、`fn:` の経路で同じ拒否 10 件と受理 30 件、`surfaceCheckAll` の不一致を含む報告 10 件 | 78 / 78（[`compare-entry-acceptance.jsonl`](compare-entry-acceptance.jsonl)） |
| F-CONN の range-independent の呼び出しの記録 23 件（`<fconn>/range-independent-0000/data/desugar/range-exchange-comparison/call-*`） | `compare.py` の `calls`。記録の入力を全プログラムの経路で、記録の報告が関数を選んでいれば同じ `fn:` の経路でも走らせる | 全プログラムの経路で受理の段の拒否（`notCovered`・`budgetExceeded`）15 件・型付けの誤り（`declared effect range does not cover the inferred range`）2 件・準備の拒否（終了 2）3 件、`fn:` の経路で受理の段の拒否（`notCovered`・`unknownSource`・`budgetExceeded`）5 件・型付けの誤り 2 件・受理 9 件、`surfaceCheckAll` の不一致を含む報告 3 件 | 39 / 39（[`compare-range-exchange-calls.jsonl`](compare-range-exchange-calls.jsonl)） |
| range-sources（上の `test_range_sources.py` の出力と、F-CONN の同じ段の出力） | [`compare_tree.py`](compare_tree.py) で名前に surface を含む JSON を同じ相対パスどうしで比べた（時間と常駐量の欄を除く） | 新の報告の結果は受理 26、型付けの誤り 5、受理の段の拒否 2 | 66 / 66（[`compare-range-sources.json`](compare-range-sources.json)） |
| range-budget（上の 3 行。同じ道具で比べ直した） | `compare_tree.py` | 受理の段の拒否 2 | 4 / 4（[`compare-range-budget.json`](compare-range-budget.json)） |

F-CONN の range-sources の出力は、基の実行ファイルと基の処理系の CLI で作られている。新しい側の CLI は作業木でビルドしたもので、処理系のソースは基と同じである。

記録を書いた後に `AcceptIndex.lean` の文書のコメントの語を一つ直したので、作業末の work は既定のビルドを作り直した（上の表の 15 分 13 秒）。上の計測と比較は、その前のビルド（コードは同じ）で行った。全体の入力だけは作り直した後のビルドでも走らせ、終了 1、外側 39.13 秒、検査 32.3 秒、最大常駐 599,500 KiB、判定は前と同じだった。

## 結果の保存

`<out>` の生の出力は一時の置き場であり、引用元にしない。大きな出力は次のとおりである。

| 出力 | 大きさ（バイト） | SHA-256 |
|---|---:|---|
| 既定のビルドのログ | 406,939 | `fa03049aaa5a1d0245d238030f16dc627f43b1802ef9b0dd562a67b51ac7869a` |
| 全体の入力の新しい報告（`budget-whole-inner-surface.json`） | 1,432 | `5193eb49ee6381172bb9b451abf0cf33669ccfe8c7955363cec06b8189e0e9a0` |
| range-budget の比較の `summary.json` | 2,545 | `1b86bd2ea8ddfb30a018454fa146f079ff69dff91b9e833713c8fc5f58369e50` |
| 公理の依存の出力（前） | 2,787 | `72b84b89b38555619f38e7a2737aad9cc2874ad4c1385c2a10088f6d1464b569` |
| 公理の依存の出力（後） | 4,475 | `6199095b1522cabe00ab6b0135758eb46419cfd2b2e24c039b56c524a8b2ef1e` |

計測と比較の行は、この記録の [`measure-rows.jsonl`](measure-rows.jsonl)（計測の 11 行）、[`report-digests.jsonl`](report-digests.jsonl)（11 行）、[`compare-at-entry.jsonl`](compare-at-entry.jsonl)（74 行）、[`compare-surface-all-0014.jsonl`](compare-surface-all-0014.jsonl)（12 行）、[`compare-entry-acceptance.jsonl`](compare-entry-acceptance.jsonl)（78 行）、[`compare-range-exchange-calls.jsonl`](compare-range-exchange-calls.jsonl)（39 行）、[`compare-range-sources.json`](compare-range-sources.json)・[`compare-range-budget.json`](compare-range-budget.json) に写した。

## 計画からのずれと申し送り

- 依頼の「主な定理の前後の `#print axioms`」は、受理の段に関わる 22 件と足した 13 件で行った。
- 600 秒の上限は、直した後の全体の入力の所要（外側 38.94 秒）を見て取りまとめが決める。
- 型付け（`checkProgram`）の伸びは線形より大きい（2 倍の数で 2.4〜2.9 倍）。全体の入力では検査の 32 秒の大半を占める。直すかは取りまとめの判断に委ねる。
- `random_differential` は、作業末の work が Rust の単位を選ばなかったので走っていない。
- 受け入れの前提: Rust と Lean の接続を閉じる区切りで、`check-formal.sh` 全体（F-CONN の全件。at-entry・range-rejections・entry-acceptance・range-sources・whole-budget を含む）を新しい実行ファイルで通し、拒否の鍵と理由の一致を確かめる。それまでは、この置き換えの経験的な確認は上の比較の範囲（受理の経路と、拒否の経路の上の入力）に限られる。

## レビューの処置（RV-R50-L.15）

レビューの判定は条件付き可だった。処置は二つ目のコミットで行った。

| 指摘 | 処置 |
|---|---|
| 中-1 (a) 07-04「道具と置き場所」の「入口は実行用の複製を持たない」が、足した `@[csimp]` の文と食い違う | 「入口は、規範の定義との等号を証明していない実行用の複製を持たない」に改め、「受理の段だけは、等号を証明した索引の版を `@[csimp]` で使う」と続けた。同じ段落に、`formal/` の `@[csimp]` は今回の 2 件だけであることを加えた。 |
| 中-1 (b) 07-04 の三か所（「篩を含む形式化の範囲」の `Surface.Desugar` の段落、「道具と置き場所」、「01-12 との対応」の `ValueRenamingFixed` の行）が、R50-L.03b で削除済みの `holeLam_eq_decide`・`holeLamDecide` を引く | 今の実装に合わせた。`holeLam` は判定 `lambdaIndependent` の `if` で直接計算し、`shiftImage_pair_iff` はこの判定と「ずらした像である」という命題の同値を示し、性質 1 の証明（`Surface.Property1Partial`）はこの同値で判定と命題を行き来する。 |
| 軽-1 本記録が引く先例が今の実装にない | 「以前の `holeLam_eq_decide`（L70 の G で追加し、R50-L.03b で削除）と同じ種類の置き換えである。今の `formal/` の `@[csimp]` はこの 2 件だけである」と改めた。 |
| 軽-2 07-04 のモジュールの表に `Surface.AcceptIndex` がない | `Surface.CheckAcceptBase` の行に加え、役割に番号の表と一致の定理を足した。 |
| 軽-3 報告の全体の一致の根拠がない。全体の入力の前の `exit`・`corpusSha256` が空 | `report_digest.py` と `report-digests.jsonl` を置き、前の終了状態と corpus の SHA-256 の出どころを書いた（「R50.20k の入力」「全体の入力」）。 |
| 軽-4 拒否の経路の比較がない | 「拒否の経路の比較」を足し、走らせていなかった三本を走らせた。受け入れの前提を申し送りに書いた。 |
| 情報-1 `Hashable` の実例が大域に置かれている | 処置していない。実例は今も一つだけである。Lean のコメントを変えると既定のビルドを作り直す（約 15 分）ので、注記は見送った。将来 `Interval/Identity.lean` で `deriving Hashable` を足すときは、`AcceptIndex` の実例を消す。 |
| 情報-2 受理の段の外に残る伸び | 処置なし（申し送りの型付けの項のとおり）。 |

処置の作業末の検査は、次のとおりである。Lean のソースは変えていないので、既定のビルドは作り直していない。

| コマンド（`<repo>` から） | 終了 | 外側の時間 |
|---|---|---:|
| `bash scripts/check.sh --level work --base 3dbc6b1816a05ecaed290b4421d64242b2cc282d --dry-run` | 0（10 件の変更。`nothing to check: only documents changed`、`== stop:` なし） | — |
| `bash scripts/check.sh --level work --base 3dbc6b1816a05ecaed290b4421d64242b2cc282d` | 0（`selected checks passed`） | 0.09 秒 |
