# RV-R10b.38c4-perf の依頼（Codex、本レビュー）

## 対象

R10b.38c4 で取りまとめ（Claude）が実装した性能の対策のコミット `1720806e2b111ad4c4cdd8d73cbb31473ac9729e`（親 `5871f4c75d97095467d8206bb4dd4396d9b26716`）。作業ディレクトリは git の worktree（ブランチ `m014/r10b.38c4`）である。差分は `git diff 5871f4c75d97095467d8206bb4dd4396d9b26716 1720806e2b111ad4c4cdd8d73cbb31473ac9729e` で読める。経緯・原因・測定は `r10b/r10b.38c4/results.md` の「取りまとめの性能の対策（2026-11-16）」にある。設計案は `r10b/r10b.38c/design.md`（特に第3.3節・第4.2節の 6・不変条件 L1〜L3・L5・L6）。

対策は三つである。

1. `solve.rs` の `solve` の入口と `solve/layers.rs` の `drop_unread_operators`: 層の材料が演算子の関係だけで、照合（`Body::matches`）と分解する束縛（`Body::bindings`）も無い本体では、演算子の規則を捨てて第二相に入らない。段4 の生成の時点の狭い関門（`configure_operator_layers` など）を外した。
2. `solve/provenance.rs` の `depends_on_pending_result`: 前向きの閉包（`pending_closure`）を値の記録のたびに作り直す代わりに、新しい逆向きの表 `binding_sources` を辿る。
3. `context.rs` の `finish_refine_obligations`: 行き先が推論の型変数で、確定した行き先が出どころの基の型そのもののスカラーで、値の項を持たない義務を作らない。

## 観点（優先の順）

1. **受理・拒否・診断の不変（P1 を含む）**: 1 の「関係を読む後段」は、篩付きの行き先への義務（材料として制約・組・規則の型に篩が現れる）と、網羅性の領域の絞り込み（`matches`・`bindings`）だけとした。ほかに、演算子の関係の層を読んで受理・拒否・診断・出力（`TypeckOutput` の型、Lean への書き出し、区間解析、型クラスの選択、`narrowed`、診断の文面の型の表示など）を変える後段が無いかを、コードを読んで確かめる。見落としがあれば、その後段に届く入力を作り、取り込み前（`5871f4c75` または `f02ab928669d05369aacdf68e18f46b2a43438c8`）とこのコミットで `check --diagnostics=json` の結果が変わるかを実行して確かめる。
2. **2 の同値性**: 逆向きの探索が、前向きの閉包（契約を持つ変数で止まる）と常に同じ答えを返すか。`binding_dependents` へ辺を足す全ての箇所で `binding_sources` も足しているか。辺を消す箇所が無いか。
3. **3 の健全性**: この形の義務を省いても常に受理になるか（Lean の `Ty.LeQ.forget`）。行き先が推論の型変数の場合だけに限った理由（宣言の型への引数の義務の記録を試験が確かめている）が妥当か。範囲付きの整数（`RangeIndex`）や型の別名で、基の型の等しさが受理を変える形が無いか。
4. **試験の変更が弱める方向でないか**: `typeck::tests::refine_check::layers_follow_sources_after_cores`、`typeck::effects::tests::lazy_resources_and_taskgroup_placement`、`tests/desugar_export.rs` の `export_operator_reference_core_arguments` の変更。
5. 再帰の枠・確保・大域の状態など、AGENTS.md「実装の規約」に反する点。

## 進め方と書く場所

- ソースと試験を変えない。git の書き込み操作をしない。sandbox はソケットを断るので、HTTP の試験と golden の `network/` は走らせなくてよい。探りの入力を作るときは一時領域に置く。
- 所見は `reviews/RV-R10b.38c4-perf-report.md`（新規）に書く。所見ごとに、重さ（受理・拒否が変わる／診断だけ／保守性）、ファイルと行、根拠（読んだコードの箇所、実行した入力とコマンドと出力）、修正案を書く。読めば確定する誤りと、実行して確かめた事実と、推測を分けて書く。所見が無い観点も「無し」と、確かめた範囲を書く。
- 最後の応答は所見の数と重さの一覧だけを短く書く。
