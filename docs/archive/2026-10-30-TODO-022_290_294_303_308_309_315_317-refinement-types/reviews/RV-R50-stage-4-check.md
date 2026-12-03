# RV-R50-stage 観点 4 の処置の確認

## 判定

**可。** 確認の対象は次のとおりである。

- 作業木 `<repo>-r50u` のブランチ `m014/r50-f-int`、HEAD `9aa805c89`。
- 差分 `git diff 7cd3942b3 9aa805c89`。
- 改造の `r50/r50-s.fix/results-rust.md`・`results-lean.md`、`r50/r50.20a/results.md`、`r50/checks.md` の追記。

ここで「改造」は `<repo>/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を指す。作業木のファイルは変えていない。台本・`cargo`・`lake` は走らせておらず、差分と記録を読んで判断した。

重-1・中-1〜3 は、どれも台本か計画に実装されている。どの処置も、失敗・打切り・未承認の差を成功に数えない向きになっている。下の「残り」はどれも、満たさないと F-CONN が失敗するか開始できない項目である。成功を誤って増やすものは無いので、R50.20 で扱えば足りる。

## 所見ごとの確認

| 所見 | 処置 | 確認の結果 |
|---|---|---|
| 重-1 生成入力が全件範囲外 | `generate_formal` の `formalWith` を `File.openReader` の Reader を `with` で束縛する形に替えた。資源の一重・二重と、早期返却の `if`・`match` の抽選は従来のまま。manifest の `p1OutsideByGroup` を空にした。`draft_full_plan.py` は生成入力 1,000 件を「対象内」と断言する。入力ごとの範囲外の名前が固定表と一致しなければ拒否する。`surface_count_basis` で母数を固定表から作る。旧集計は `historicalProgramReports` へ移した | 済み。乱数で作る部分は変えず、共通の補助だけを差し替えている。種 32 件の書き出しで、範囲外の名前 0 件・分類と件数が固定表と一致した。種 4 件を Lean の実入口で受理した（results-rust の「P1 の生成入力」）。残る 968 件は F-CONN の `check_programs` が入力ごとの固定値と照合し、違えば失敗する。`surfaceCounts` の作り直しの手順（拒否と範囲外を除き、`surfaceChecks` と `scopes.outOfScope` を足す）は checks.md「独立した期待の準備」に書かれ、新しい集計の固定は R50.20 にある |
| 中-1 非一致の行の期待 | `draft-surface-expectations` が書き出しを使わずに起草する。範囲外の行は manifest の `p1Outside` とカタログから作る。Rust の拒否の行は `routing-manifest.json` と golden の `.diag.json` の先頭のエラーから、符号・一次位置のファイル・バイト範囲を作る。`NoMainFile` の行は入口の失敗として作る。full の `prepare` は、範囲外と Rust の拒否の全鍵に承認済みの期待を要求する（`_prepared_surface_keys`）。C16 の観測値は、書き出しが corpus に置く `rustDiagnostic` を `_surface_rows` が欄へ渡す。`detail` の先頭の符号と照合し、読み戻しでは元の corpus とも照合する | 済み。期待の出どころは固定の資料で、実行の出力ではない。符号や位置を変えた期待を拒否する対照が、自己検査にある。一次位置を独立に決められる資料が無い拒否 26 件は、起草の `unexplained` に残る。承認済みの期待が無いかぎり `prepare` が止まるので、出力から埋める道は無い（残り 1） |
| 中-2 600 秒の打切り | `_approved_budget_timeout` は、鍵・`notComparable`・`budgetWholeInnerTimeout`・Rust の `rejected/E0519`・Lean の `unknown` が全て一致する承認行を要求する。`_budget_whole_row` は、その承認があり、子が timedOut（code と signal が null）で、壁時計が 600 秒以上のときだけ `notComparable` にする。`_part` は `surface.json` を要さず、子の記録と Rust の元診断を照合する。`_compared_part` はこの 1 行だけを例外とし、成功件数には加えない | 済み。承認なし・短い打切り・signal の対照は、どれも失敗になる（`_test_budget_timeout`）。承認があっても、Lean が期限内に判定を返した場合は、分類の不一致として失敗する。これは J50-10 の「旧期待のままでは終了 1」と合う。実時間の 600 秒の試行は R50.20 に割り当てられている |
| 中-3 `formal-check` の試験の入口 | 段 `formal-check-test`（`cargo test -p benitoite --features formal-exchange --test cli_process formal_check::`）を加えた。`_check_gate` は成功 1 件以上を要求し、段の一覧と時間上限の自己検査にも入れた。試験に、`sha256sum` の失敗が `environmentFailure` になる例を足した | 済み |
| 軽-1 `cargoFeatures` | `_export_argv` が cargo の書き出しの段に機能を渡す。`_verify_export_commands` は、`prepare`・`verify` で実際の argv と計画を照合する。最適化レベル 1 も計画に固定した | 済み |
| 軽-2 終了値 | 比較の失敗は `_compare` で `_ComparisonFailure`（終了 1）を投げ、形式の誤りは `_require`（終了 2）のまま。自己検査で分類を確かめる | 済み |
| 軽-3 一巡が空でないこと | full の merge と verify で、未変換とバッチの両入口に、回 1 以上の応答が各 1 件以上あることを要求する（`_require_external_rounds`）。回 0 の再利用は数えない | 済み |
| 軽-4 使用数の下限 | `_verify_proof_run` は、`comparisonStepsExhausted` かつ `limit ≤ used + 1` かつ `used ≤ limit` のときだけ認める。上限 70 に対して 69・70 は完了、68・71 は失敗する対照がある | 済み |
| 軽-5 `formal-check` の「拒否」の表示 | R50.20 に引き渡した（results-rust の表） | 引き渡し済み |
| 軽-6 manifest の旧い集計 | `historicalProgramReports` へ改名し、新しい集計の作り方を checks.md に書いた | 済み。新しい集計と、`named` の旧い `desugarKnownDifferences` の扱いの確定は R50.20 にある |
| 軽-7 P1 の状態の表 | R50.20 の取りまとめに引き渡した | 引き渡し済み |
| 軽-8 範囲外の名前の判定の二重実装 | R50.20 に引き渡した | 引き渡し済み |

倍率 1 の並走（観点 1 の中-1 の処置）も、観点 4 の範囲に関わるので読んだ。`_production_result` は、打切り・signal・終了値 0 と 1 以外・報告の欠けを非受理の観測に数えない。いずれも `_exit` か `_compare` で失敗になる。merge は、初回と再検査後の数が等しく、しかも正であることを要求する。

## 残り（R50.20 の F-CONN の前）

1. **拒否 26 件の独立の資料。** checks.md は「独立に位置を確定できない入力は未確認として残す」と書く。しかし台本には、承認済みの期待が無い鍵を残して進む道が無い。`prepare` が止まるし、期待の `location=null` は実際の位置と合わず `_rows` で失敗する。したがって 26 件すべてに独立の資料を補うまで F-CONN は始まらない。失敗する側の挙動なので安全だが、「未確認として残す」の意味をこの事実に合わせて書き直すとよい。
2. **C16 の受け入れの条件 3 の文言。** 改造の `r50/signatures.md` の C16 の条件 3 は、今も「候補の F-CONN は…`expectedRejection` とする」と書く。実装と checks.md は `excluded` に符号と位置を加えて照合する。どちらかに揃える。
3. **引き渡しの受け手の記録。** 軽-5・7・8 と観点 1・3 の引き渡しは、`r50-s.fix/results-rust.md` と `results-lean.md` の表だけにある。`r50/units.md` の R50.20 の行は更新されていない。これまでの群のように R50.20 の行から辿れるようにする。
4. **生成入力の固定表の全件照合と所要。** 生成器の変更が固定表と合うことは、種 32 件でしか確かめていない。残りは F-CONN の `check_programs` で確かめることになり、合わなければ失敗する。また `surface-all` に、新しく生成入力 1,000 件が入る。局所の試行は生成 4 入力でロック取得後に約 34 秒で、単純に掛けると単機で約 2.4 時間が増える。各入力は未変換・バッチ・倍率 1 の子を持つ。J50-16 の見込みに反映する。
5. **R50.20 の既定の項目。** 次の三つは R50.20 の既定の項目どおりに扱う。
   - 600 秒の実時間の試行。
   - 新しい `surfaceCounts` と分類の固定。
   - Range・CheckedIndex に固有の再生の確認（checks.md「照会と外部証明書の再生の確認」）。
