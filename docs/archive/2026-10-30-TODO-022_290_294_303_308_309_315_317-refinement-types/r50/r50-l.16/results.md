# R50-L.16 の実装結果（Scope の受理の拒否の理由を揃える。Lean 先行）

基準のコミットは `e9c67063c8488afa606425302bfd5c52bc901921` である。作業は mpgz690edgew（Linux、x86_64、12 コア）の作業木で行った。作業木の根を `<repo>`、作業の出力先を `<out>`、基の Lean の実行ファイルの写しの置き場を `<old-bin>`、F-CONN の採取の結果の置き場を `<fconn>`、F-CONN の束の `whole-budget/at-entry/budget-whole-inner/` を `<bundle>`、調査の試行の corpus の置き場を `<probe>` と呼ぶ。Lean のプロセスは `lakefile.toml` の `-M 12288` で走らせ、単一ファイルの `lake env lean` にも `-M 12288` を付けた。同じ機械では、別の作業木で R50.22 の作業が並行して走っていた。

背景は改造の README の「Scope の必須の判定の予算の形と拒否の理由」（2026-11-25、設計者の決定）、調査は [investigation.md](investigation.md)、案は [design-options.md](design-options.md) である。本単位は決定の 2A・3A・4A を Lean に入れ、予算の形（決定の (1)、二つの Run）は 01-12 と Lean のまま変えていない。

## 変えた定義

| ファイル | 変更 |
|---|---|
| `Surface/ScopeAccept.lean` | 案 3A: `acceptIxAt`・`acceptIxs`・`nonAbsoluteReason` を加え、`acceptOccurrence` の「契約が絶対範囲の列でない」分岐を `.error .unknownSource` から `.error (nonAbsoluteReason …)` に変えた。記録の状態の順・位置の順に、絶対範囲の契約の位置は `acceptRange`、絶対範囲でない契約の位置は既知なら `notCovered`・未知なら `unknownSource`・超過なら `budgetExceeded` とし、失敗する位置がなければ `notCovered` とする。規則があれば必ず拒否する形は保つ。案 2A: `acceptBody` に既定値 `false` の引数 `atExceeded` を加え、超過の印を `result.1.exceeded.isSome \|\| atExceeded` にした。`CoverFailure` の説明を 01-12 の表に合わせた。 |
| `Surface/OpenScopeAccept.lean` | `acceptBody` に同じ引数を加え、閉じた由来の判定と残りの照合の両方へ渡す。 |
| `Surface/AcceptIndex.lean` | 索引の版 `closedAcceptIx`・`openAcceptBodyIx` に同じ引数を加えた。`acceptOccurrence_congr` に `nonAbsoluteReason` の合同を加えた。 |
| `Surface/AtScopeAccept.lean` | 案 4A: `acceptIndex`・`acceptCall` の引数を `Option RangeIx` から `RangeIx` にし、`exceeded` を除いた。`acceptRecord` の `source? = none` の腕は、未知と超過の理由を返さず `notCovered` で拒否する（`acceptRecords` は振り分けた番号の記録だけを渡し、その全記録で `source?` が `some` なので、この腕には届かない。`acceptRecord_dispatched`。振り分けの判定が変わって届いたときに拒否の向きに倒れるよう、RV-R50-L.16 の処置で `.ok ()` から改めた）。At の解析の最後の Run の超過 `bodyExceeded` を加えた。 |
| `Surface/CheckAcceptBase.lean` | `atExceeded`（At の最後の Run の超過）を加え、`acceptFn`・`acceptDef` が旧の受理へ渡す。索引の版 `acceptFnIx`・`acceptDefIx` は At の解析を一度だけ走らせ、その `.1` と `.2` を使う。報告用の `BodyRuns`・`bodyRuns`・`programRuns` を加えた。 |
| `SurfaceCheck/Main.lean` | 報告に欄 `scopeRuns` を足した（下の「surfaceCheck の報告の欄」）。 |
| `Exchange/ObserveExamples.lean`、`Surface/AtScopeEntryExamples.lean`、`Surface/ScopeAccept.lean` の `Examples` | 理由の各分岐の例（下の「足した例」）。 |

`acceptFn`・`acceptDef` の型（引数の列）は変えていない。依頼は両者にも「引数を一つ加える」と書くが、両者は同じ本体の At の解析を自分で行うので、印を引数で受け取らず、内部で `atExceeded` を計算して旧の受理へ渡す形にした。このため `Accepted`・`acceptProgram`・`checkProgramAccepted` と主言明の文は変わらない。

## 足した定理と文を直した定理

新しい公理と `sorry` はない。

| 定理 | 内容 |
|---|---|
| `ScopeAccept.allOk_eq_ok_iff` | `allOk xs f = .ok () ↔ ∀ x ∈ xs, f x = .ok ()` |
| `acceptRange_ofIndex_ok_iff`・`acceptRanges_ofIndex_ok_iff`・`acceptCall_ok_iff` | 超過の印は範囲の受理を変えない |
| `acceptOccurrence_ok_iff` | 一つの出現の受理は超過の印によらない |
| `acceptBody_ok_iff` | 本体の受理は At の超過の印によらない |
| `acceptOccurrence_nonAbsolute` | 規則付きの出現の契約が絶対範囲の列でなければ、`nonAbsoluteReason` の理由で拒否する |
| `AtScopeAccept.acceptRecord_dispatched` | 振り分けた番号の記録は由来を認定した記録として `acceptCall` で検査する |
| `AtScopeAccept.acceptRecord_source` | 受理した記録は由来を認定した記録である（RV-R50-L.16 の処置） |
| `OpenScopeAccept.acceptBody_ok_iff` | 開いた範囲の受理も At の超過の印によらない（同） |
| `CheckAccept.acceptFn_ok_iff`・`acceptDef_ok_iff` | 入口の受理は、At の検査と、印を `false` とした旧の受理の双方の成功と同値である（同） |
| `CheckAccept.bodyRuns_eq` | 報告の二つの Run は受理が使う旧の解析と At の解析の最後の Run であり、At の Run の超過は `atExceeded` に等しい |

文を直した定理は次のとおりである。どれも受理から被覆を導く内容は変えず、受理の仮定を `atExceeded` で一般化した（又は実入口の印を明示した）だけである。

- `ScopeAccept`: `acceptBody_occurrence`（結論の印を `… \|\| atExceeded` にした）、`acceptBody_sound`・`acceptBody_some`・`acceptBody_sound_unrecorded`・`acceptBody_some_unrecorded`・`acceptBody_ranges`・`acceptBody_ranges_all`。
- `OpenScopeAccept`: `acceptBody_sound`・`acceptBody_no_ranges_of_closed`・`acceptBody_no_ranges`（既定値 `false` の引数を加えた）。`BodyRanges` は変えず、`acceptOccurrence_ok_iff` で移す。
- `AcceptIndex`: `acceptBody_eq_ix`・`openAcceptBody_eq_ix`（印を引数に加えた）。`CheckAccept.acceptFn_eq_ix`・`acceptDef_eq_ix`（`@[csimp]`）は文を変えず、証明で `atExceeded`・`bodyRecords`・`bodyExceeded` を展開する。
- `AtScopeAccept`: `acceptIndex_sound`・`acceptCall_sound`・`acceptCall_widen`（引数の型）。
- `CheckAccept`: `Accepted.def_body`・`Accepted.def_body_no_ranges`・`Accepted.method_body`・`acceptFn_legacy`（受理の文に実入口の印 `atExceeded A key body` を明示した）。`CheckAcceptedRanges` の補助の定理を一般化した。
- `ScopeSound`（`ScopeConnection.lean`）: `OccurrenceAccepted.of_body`・`of_open`・`scope_check_connection_at`・`scope_local_connection_at`（受理の仮定を一般化）。`OccurrenceAccepted` の定義は変えず、`acceptOccurrence_ok_iff` で移す。

主言明（`checkProgramAccepted_main`・`legacy_checkProgramAccepted_main` など）・公理・仮定の文は変えていない。

## surfaceCheck の報告の欄

報告の最上位に欄 `scopeRuns` を足した。本体ごとに、鍵と、旧の由来の解析（`legacy`）と At の成功値の解析（`at`）の最後の Run の `stopped`（`null` か `{scope, resource}`）と `wholeOperations` を書く。名前・形・版の扱い・値の意味は [run-state-contract.md](run-state-contract.md) に書き、RV-R50-L.16 の処置で形と値の意味を 07-04「交換の形式の版」の予算入力の段落へ写した（正は 07-04）。`Main.lean` のコメントも 07-04 の節を引く。入力の版（corpus 19・table 10）は変えていない。`surfaceCheckAll` には書かない。

## 足した例

| 置き場 | 例 | 確かめ方 |
|---|---|---|
| `ScopeAccept` の `Examples` | 起点付きの契約で、リテラルの既知の範囲 → `notCovered`、由来のない局所 → `unknownSource`、同じ局所で `atExceeded := true` → `budgetExceeded`、旧の解析の上限を 0 にした本体 → `budgetExceeded`（上限内なら `unknownSource`）、既知の範囲は印があっても `notCovered` | `by rfl` |
| `Exchange/ObserveExamples.lean` | 例 B: 本番の規則の表で `Scope.checkPathIn("/data/**", …)` に起点付きの契約 → `notCovered`。表と解析が一致しない未知 → `unknownSource`。同じ未知を、bind で計上する本体にして上限を 0 にする → `budgetExceeded` | `#guard`（同じファイルの `acceptFn` の例と同じ形） |
| `Surface/AtScopeEntryExamples.lean` | 例 A: 実入口 `checkProgramAccepted` で、At の成功値の起点付きの射影を、全体の操作数の上限 3（両方の解析が超過）・5・6（At の解析だけが超過）で `budgetExceeded`、7 で受理。`bodyRuns` で二つの Run の超過も確かめる | `#guard at_entry%`（同じファイルの既存の例と同じ形） |

本番の規則の表と実入口を通す例は、`rfl`・`decide` ではなく、同じファイルの既存の例と同じ評価（`#guard` と `cbv`）で確かめた。本番の規則はパターンの解析などを含み、定義の展開による `rfl` の検査が重いためである。理由の三分岐そのものは、`ScopeAccept` の `Examples` の `rfl` でも確かめている。

## 公理の依存

[axioms.lean](axioms.lean) を `<repo>/formal` で `lake env lean -M 12288` に渡した。前半は R50-L.15 の一覧（受理の段に関わる主定理と補題 22 件と、R50-L.15 で足した 13 件）である。同じ前半を、変更の前（基準のコミットのビルド）にも渡した（終了 0、外側 0.92 秒、最大常駐 4,015,784 KiB）。RV-R50-L.16 の処置で、漏れていた 9 件と、処置で足した定理・腕を変えて影響を受ける定理 7 件を一覧に足し、処置の後のビルドで全 78 件を調べ直した（終了 0、外側 0.96 秒、最大常駐 3,999,184 KiB）。

| 対象 | 前 | 後 |
|---|---|---|
| R50-L.15 の一覧の全件 | 全件 `propext`・`Classical.choice`・`Quot.sound` | 全件同じ |
| 足した 9 件（最初の記録） | なし | `allOk_eq_ok_iff` は `propext`、`acceptRange_ofIndex_ok_iff`・`acceptRanges_ofIndex_ok_iff` は `propext`・`Quot.sound`、残り 6 件は三つ |
| 文を直した定理と、それを使う定理（`Accepted.def_ranges`・`accepted_check_connection`）の計 18 件 | 記録なし | `AtScopeAccept.acceptIndex_sound`・`acceptCall_sound`・`acceptCall_widen` は `propext`・`Quot.sound`、残りは三つ |
| 処置で足した一覧 9 件（`acceptBody_some`・`acceptBody_sound_unrecorded`・`acceptBody_some_unrecorded`・`acceptBody_no_ranges_of_closed`・`Accepted.def_body_no_ranges`・`acceptDef_no_ranges`・`acceptDef_no_ranges_of_closed`・`acceptOccurrence_congr`・`legacy_checkProgramAccepted_main`） | 記録なし | 全件三つ |
| 処置で足した定理と影響を受ける定理 7 件（`acceptRecord_source`・`OpenScopeAccept.acceptBody_ok_iff`・`acceptFn_ok_iff`・`acceptDef_ok_iff`・`no_at_legacy`・`Accepted.at_body`・`at_method`） | 記録なし | 全件三つ |

全 78 件のうち、三つは 72 件、`propext`・`Quot.sound` は 5 件、`propext` だけは 1 件であり、`sorryAx` はない。

## 01-12 と 07-04

- 01-12「Scope の必須の判定の受理と拒否の理由」: 理由の表の `notCovered`・`unknownSource`・`budgetExceeded` の意味を改め、絶対範囲でない契約の理由を必須の判定の結果で決める段落と、旧と At のどちらかの最後の Run の超過で `budgetExceeded` とする段落を加えた。
- 01-12「At の成功値の局所解析と受理」: 「未知と予算超過の要求は Top であり、…」を、振り分けた出現の要求は認定した添字であり、未知と予算超過の理由は旧の受理が決める、に改めた。予算の段落（At の操作数と保持数は旧解析とは別に同じ `Limits` で検査する）は変えていない。
- 01-12 の開いた範囲の受理の段落の「認定できない狭い契約は `unknownSource`」に、予算を超えた本体では `budgetExceeded` を添えた。
- 07-04: 「閉じた由来の判定で固定した絶対範囲の契約を取り出せなければ `unknownSource`」を改めた。拒否理由の比較の予算入力の段落に、二つの解析の最後の Run と `scopeRuns` の比較を加えた。「At の選択添字の局所の由来と受理」に、At の受理が添字だけを比べることと、旧の受理が At の超過の印を受け取ることを加えた。

01-06・02-05・02-10 は R50.22 が直すので触っていない。

## ビルドと検査

| コマンド（`<repo>` から） | 終了 | 外側の時間 | 最大常駐 |
|---|---|---|---|
| `cd formal && /usr/bin/time -v lake build`（既定の対象。七つの実行ファイルを含む） | 0（2,755 件、`declaration uses 'sorry'` 0 件） | 19 分 26 秒 | 8,986,340 KiB |
| `cd formal && lake build desugarDiff builtinCheck coverageDiff coverageProgramDiff surfaceCheck surfaceCheckAll intervalDiff` | 0（2,424 件、既定のビルドの後なので新たな構築なし） | 0.43 秒 | 181,964 KiB |
| `bash scripts/check.sh --level work --base e9c67063c8488afa606425302bfd5c52bc901921 --dry-run` | 0（15 件の変更から `spec_tally`・`spec_examples`・`formal_build` を選んだ。`== stop:` なし） | — | — |
| `bash scripts/check.sh --level work --base e9c67063c8488afa606425302bfd5c52bc901921` | 0（`spec_tally`、`spec_examples` 7 件、`formal_build`、`selected checks passed`） | 2 分 15 秒 | 4,507,136 KiB |
| `python3 -I formal/tests/test_range_exchange.py --output <out>/range-exchange` | 0 | 20 秒 | — |
| `python3 -B formal/tests/test_range_budget_sources.py --rust-dir <fconn>/range-budget-0000/data/desugar/range-budget --output-dir <out>/range-budget-comparison` | 0 | 5 秒 | — |

work は Lean と設計書の変更なので Rust の lib を選ばず、`random_differential` も選ばれなかった。work の後に足したのは本記録と比較の記録だけであり、足した後の dry-run（21 件の変更）も同じ三つを選んだ。同じ時点の `lake build` は新たな構築なし（2,755 件）で終わった。途中のビルドで、`ScopeAccept` の旧の解析の超過の例が一度失敗した（`.last` の呼び出しは計上の段を作らないので、上限 0 でも旧の解析が超過しなかった）。bind で計上する本体に直した。

## 実入口の確認

台本は [run-entry.sh](run-entry.sh)（置き場は環境変数で与える）と [compare.py](compare.py)（R50-L.15 の `compare.py` を写し、判定と理由を分けて比べる形にした）である。

### budget-whole-inner と上限を変えた試行

corpus は `<fconn>/budget-whole-inner-0000/corpus.json`（SHA-256 の先頭 16 桁 `96a502c1266c883e`）、builtins・stdlib は `<bundle>` の `named-programs-builtins.json`（`9de3a2241c11d27c`）・`named-programs-stdlib.json`（`e35a3305c28956ab`）である。試行の corpus は調査で作った `<probe>/corpus-whole<N>.json` で、全体の操作数の上限だけが違う。六つを並行して走らせた。行は [budget-whole-inner.jsonl](budget-whole-inner.jsonl) にある。

| 実行 | 全体の上限 | 終了 | 結果 | 旧の Run（停止・全体の操作数） | At の Run（停止・全体の操作数） | 外側の時間 | 最大常駐 |
|---|---:|---|---|---|---|---:|---:|
| 旧の実行ファイル | 65,536 | 1 | `unknownSource`、`fn:43`／82481 | （欄なし） | （欄なし） | 85.1 秒 | 596,376 KiB |
| 新 | 65,536 | 1 | `budgetExceeded`、`fn:43`／82481 | なし・49,159 | 全体の操作数・65,536 | 69.4 秒 | 591,424 KiB |
| 新（試行 `17928edc727d190f`） | 1,000,000 | 0 | 受理 | なし・49,159 | なし・65,546 | 77.5 秒 | 592,972 KiB |
| 新（試行 `ac54996299d05d96`） | 60,000 | 1 | `budgetExceeded`、同じ鍵 | なし・49,159 | 全体の操作数・60,000 | 80.0 秒 | 592,688 KiB |
| 新（試行 `08fc01431559fee1`） | 40,000 | 1 | `budgetExceeded`、同じ鍵 | 全体の操作数・39,999 | 全体の操作数・40,000 | 71.1 秒 | 592,608 KiB |
| 新（試行 `d385a1c1d28336b2`） | 10 | 1 | `budgetExceeded`、同じ鍵 | 全体の操作数・9 | 全体の操作数・8 | 74.7 秒 | 593,520 KiB |

外側の時間には、報告の `scopeRuns` のために二つの解析をもう一度走らせる分を含む（新だけ。計時の `checkNanos` には含まない）。二つ目の本体 `fn:44` は全ての実行で、二つの Run とも止まらず全体の操作数 0 であった。F-CONN の元の上限では At の解析だけが超過し、旧の解析は超過しない。新は、この場合も同じ鍵で `budgetExceeded` を返す。調査が費用から推定した「上限 60,000 で旧の Run は約 49,000」は、報告の値（49,159）で確かめられた。上限を広げると受理し、狭めると予算の超過で拒否する。時間は並行の実行と別の作業の負荷を含むので、R50-L.15 の単独の値（約 39 秒）とは比べない。

### F-CONN の三段の新旧の比較

`<old-bin>`（基準のコミットのビルドの写し）と新しい実行ファイルで同じ入力を走らせ、終了状態と報告（時間の欄と `scopeRuns` を除く）を比べた。`sameVerdict` は拒否の理由の名前を伏せた比較、`sameReport` は理由を含む比較である。

| 入力 | 実行 | 新の結果 | sameVerdict | sameReport |
|---|---|---|---|---|
| at-entry の 37 行（`<fconn>/at-entry-0000/data/desugar/at-entry/`） | `surfaceCheck`・`surfaceCheckAll` を各 37 回 | 受理 37、`surfaceCheckAll` 37 | 74 / 74 | 74 / 74 |
| range-independent の呼び出しの記録（`<fconn>/range-independent-0000/data/desugar/range-exchange-comparison/call-*`） | `compare.py calls`。全プログラムの経路と、記録が選んだ `fn:` の経路 | `notCovered` 14、`unknownSource` 2、`budgetExceeded` 4、型付けの誤り 4、受理 9、準備の拒否（終了 2）3、`surfaceCheckAll` 3 | 39 / 39 | 39 / 39 |
| range-budget の 2 行（`last-run-exceeded`・`inner-exceeded-outer-recovered`） | `compare.py budget`。比較の段の候補なしの corpus と書き出しの builtins・stdlib | `budgetExceeded` 1、`unknownSource` 1、`surfaceCheckAll` 2 | 4 / 4 | 4 / 4 |

行は [cmp-at-entry.jsonl](cmp-at-entry.jsonl)・[cmp-calls.jsonl](cmp-calls.jsonl)・[cmp-budget.jsonl](cmp-budget.jsonl) にある。判定（受理と拒否、拒否の位置）が入れ替わった入力はない。理由が変わった入力も、この三段にはない。理由が変わったのは budget-whole-inner の 1 行（`unknownSource` → `budgetExceeded`）だけである。range-budget の `inner-exceeded-outer-recovered` は、内側だけ超過して出口で回復した本体であり、新でも `unknownSource` のままである。

## 計画からのずれと申し送り

- `acceptFn`・`acceptDef` には引数を加えず、内部で `atExceeded` を計算した（上の「変えた定義」）。
- `AtScopeAccept.acceptRecord` の `source? = none` の腕は、最初は理由を返さない `.ok ()` とし、RV-R50-L.16 の処置で `.error .notCovered` に改めた。この腕は `acceptRecords` からは届かない（`acceptRecord_dispatched`）。依存の型で腕そのものを消す形は、振り分けの判定と記録の列の作り方を変えるので採らなかった。
- 例 A・例 B の実入口の例は `#guard` で確かめた（上の「足した例」）。
- 報告の `scopeRuns` は、受理と同じ表で二つの解析をもう一度走らせて作る（計時の外）。`surfaceCheck` の外側の時間はその分だけ延びるので、外側の時間を記録や比較に使うときは、この二度目の解析を含むと書く。
- 最初の記録で申し送った懸念（規則の選ぶ位置が絶対範囲の契約で覆われ、選ばない位置に絶対範囲でない契約がある出現を、処理系だけが受理しうる）は、RV-R50-L.16 のレビューで再現しなかった。二つ目の範囲の位置を持つ規則付きの呼び出しは二つの widen だけであり、その二つ目（行き先）は標準署名の許容で一つ目を覆わなければならないので、この形は両側とも拒否する。設計者の了承を受けて閉じた。`nonAbsoluteReason` の「失敗する位置がなければ `notCovered`」の分岐も、同じ理由で型付けを通った入力からは届かないが、そのまま残した。

## レビューの処置（RV-R50-L.16）

レビューの判定は「可」であった。軽 1〜4 と情報 5〜7 を次のとおり処置し、基準 `1f3a8ff929e91d0a0e14da5fd37893a7b1061d73`（最初の L.16 のコミット）の上の新しいコミットにした。上の各節は処置の後の状態に直してある。

| # | 処置 |
|---|---|
| 軽 1 | [axioms.lean](axioms.lean) に漏れていた 9 件を足し、「公理の依存」の件数を直した |
| 軽 2 | `AtScopeAccept.acceptRecord` の `source? = none` の腕を `.error .notCovered` にした。受理した記録が由来を認定した記録であること（`acceptRecord_source`）を足した。`dispatch_cases`・`at_dispatch_total`・`record_ranges`・`acceptRecord_dispatched`・`no_at_legacy` は文も証明も変えずに通った |
| 軽 3 | `OpenScopeAccept.acceptBody_ok_iff`（開いた範囲の受理も印によらない）と、`CheckAccept.acceptFn_ok_iff`・`acceptDef_ok_iff`（入口の受理と「`acceptAt` が ok かつ印 `false` の旧の受理が ok」の同値）を足した。01-12・07-04 の「受理するかどうかを変えない」の引用に加えた |
| 軽 4 | `scopeRuns` の形と値の意味を 07-04「交換の形式の版」の予算入力の段落に【決定】として写した。`Main.lean` の `scopeRunsJson` のコメントは 07-04 の節を引く形にした。[run-state-contract.md](run-state-contract.md) の冒頭に、正が 07-04 にあることを書いた |
| 情報 5 | 懸念 1 は再現しなかった（設計者の了承を受けて閉じた）。「計画からのずれと申し送り」の項を直した |
| 情報 6 | 01-12 の表の `unknownSource` を「旧の由来の解析と At の成功値の解析のどちらの最後の Run も超過せずに、…」に改めた |
| 情報 7 | 外側の時間に、報告のための二度目の解析を含むことを「実入口の確認」と「計画からのずれと申し送り」に書いた |

### 処置の後のビルドと検査

| コマンド（`<repo>` から） | 終了 | 外側の時間 | 最大常駐 |
|---|---|---|---|
| `cd formal && /usr/bin/time -v lake build`（既定の対象） | 0（2,755 件、`declaration uses 'sorry'` 0 件） | 18 分 18 秒 | 8,991,292 KiB |
| `cd formal && lake build desugarDiff builtinCheck coverageDiff coverageProgramDiff surfaceCheck surfaceCheckAll intervalDiff` | 0（2,424 件、新たな構築なし） | 0.33 秒 | 188,444 KiB |
| `cd formal && lake env lean -M 12288 <この記録の置き場>/axioms.lean` | 0（78 件。上の「公理の依存」） | 0.96 秒 | 3,999,184 KiB |
| `bash scripts/check.sh --level work --base 1f3a8ff929e91d0a0e14da5fd37893a7b1061d73 --dry-run` | 0（9 件の変更から `spec_tally`・`spec_examples`・`formal_build` を選んだ。`== stop:` なし） | — | — |
| `bash scripts/check.sh --level work --base 1f3a8ff929e91d0a0e14da5fd37893a7b1061d73` | 0（`spec_tally`、`spec_examples` 7 件、`formal_build`、`selected checks passed`） | 14 秒 | 2,396,584 KiB |

### 処置の後の実入口の確認

[run-entry.sh](run-entry.sh) を、比べる相手（`OLD`）を処置の前の L.16 の実行ファイル（`1f3a8ff92` のビルドの写し）にして走らせ直した。行は [budget-whole-inner-rv.jsonl](budget-whole-inner-rv.jsonl)・[cmp-at-entry-rv.jsonl](cmp-at-entry-rv.jsonl)・[cmp-calls-rv.jsonl](cmp-calls-rv.jsonl)・[cmp-budget-rv.jsonl](cmp-budget-rv.jsonl) にある。

- budget-whole-inner: 処置の前後とも終了 1、`budgetExceeded`、`fn:43`／82481 であり、`scopeRuns` も一致した。上限を変えた四つの試行も、受理（1,000,000）と `budgetExceeded`（60,000・40,000・10）、二つの Run の値が最初の確認と同じであった。外側の時間（六つを並行に走らせ、報告のための二度目の解析を含む）は 92〜94 秒、最大常駐は 596,284〜601,036 KiB であった。
- 三段の比較: at-entry 74 / 74、range-independent 39 / 39、range-budget 4 / 4 で、判定（`sameVerdict`）も理由を含む報告（`sameReport`）も全行が一致した。両側が `scopeRuns` を書いた 72 の報告で、`scopeRuns` も全て一致した。
