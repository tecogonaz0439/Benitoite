# RV-R10b.38c4b-perf の依頼（Codex、本レビュー）

## 対象

取りまとめ（Claude）が実装した性能の対策のコミット `9c0075adc5e2d7132f0abdbba10a9b2d8ef48d42`（親 `ce34a0eec25f16a700c86ad65156ac8be4f16d90`、ブランチ `m014/r10b.38c4b`）。差分は `git diff ce34a0eec25f16a700c86ad65156ac8be4f16d90 9c0075adc5e2d7132f0abdbba10a9b2d8ef48d42`。経緯・原因・測定は `r10b/r10b.38c4/results.md` の「群 C〜E から残る退行の対策」にある。前の対策のレビュー（`reviews/RV-R10b.38c4-perf-*`）も参考にする。

変更は `crates/benitoite/src/typeck/context.rs` の `Body::finish_refine_obligations` と、その補助（`always_kept_links`・`recorded_obligation_context`・`always_kept_context`）である。

1. 自明な義務（値の項を持たず、確定した行き先が篩の無いスカラーで、出どころの基の型そのもの）は、判定を省いて `RefineVerdict::Accepted { usage: [] }` とし、記録する文脈を作らず空の文脈で記録する。
2. 記録する文脈（`narrow` でない形）を、義務の型・値と常に残す節がどの局所も参照しないときは、`bind` の局所を飛ばす表で辿る。

## 観点（優先の順）

1. **受理・拒否・診断の不変**: 1 で省いた判定が、取り込み前と同じ結果（受理と、出る診断）になるか。`debug_assert_eq!` は debug の構成でしか働かない。判定の前の処理（局所が文脈に無い場合の除去、断った呼び出しのスロット、`slot_bases` など）と、判定の後の処理（記録、`refine_results`、診断の重ね方）で、自明な義務の扱いが変わって結果が変わる経路が無いか。範囲付きの整数（`RangeIndex`）・別名・型パラメータの行き先で、基の型の等しさが受理を変える形が無いか。見落としがあれば入力を作り、取り込み前（`ce34a0eec`）とこのコミットの `check --diagnostics=json` を比べる。
2. **記録の変化**: 自明な義務の記録（`TypeckOutput::refine_obligations` の文脈）が空になる。これを読む本番のコードが無いか（試験だけか）。書き出し（Lean への交換）・診断・`refine_results` の番号の対応が変わらないか。
3. **2 の同値性**: 速い経路の結果が、従来の `obligation_context_refs`（`narrow` でない形）と常に同じか。表（`always_kept_links`）の作り方（親が子より先に積まれる前提、印の値）、局所の判定、`return` の順序、型が未確定の場合の `None` の扱い。
4. 試験の不足（この変更を守る試験が要るか）と、AGENTS.md「実装の規約」に反する点。

## 進め方と書く場所

- ソースと試験を変えない。git の書き込み操作をしない。HTTP の試験と golden の `network/` は走らせなくてよい。探りの入力は一時領域に置く。
- 所見は `reviews/RV-R10b.38c4b-perf-report.md`（新規）に、所見ごとに重さ（受理・拒否が変わる／診断だけ／保守性）、ファイルと行、根拠、修正案を書く。読めば確定する誤り・実行して確かめた事実・推測を分ける。所見が無い観点も確かめた範囲を書く。報告に手元の絶対パスを書かない（`<repo>` と書く）。
- 最後の応答は所見の数と重さの一覧だけを短く書く。
