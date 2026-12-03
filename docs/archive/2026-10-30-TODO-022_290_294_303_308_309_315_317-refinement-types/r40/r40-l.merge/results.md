# Lean の三つの枝を合わせた版の確かめ（R40-L.merge）

- 対象: ブランチ `m014/r40-lean-merge` の `8a838aedfb023cd3bd77144202d8195c56784c2c`（一つ目の枝 `m014/r40-lean`〔R40-L.13a〜.13d・.07・.07b・.07c〕に、二つ目 `m014/r40-lean-x`〔3033e23fa〕と三つ目 `m014/r40-lean-c` を合わせた）。担当は取りまとめ（Claude Opus 5.5）。2026-11-20。
- 衝突の解き方: 二つの枝の行の和。`Surface/ParenValueEntryExamples.lean` は一つ目（R40-L.07c）の版。`L/StandardModelScoped.lean` の `scoped_fromCharacters` の simp の並びが衝突の区切りで途中で切れたので、一つ目の版の全体へ戻した。
- 既定の build: 推論サーバで `lake build`（`private/tools/lean/remote-lake.sh` 経由）が終了0、`Build completed successfully (2571 jobs)`（2026-11-19）。
- 主な言明の照合: `statements.py`（R40-L.07b の台本の基準を `6d06ef8d86bb20b56e55290049f0cfc6b55cef48` にした写し）が終了0。7ファイルの全バイトの一致と16言明の一致、`PASS: main statements, core typing rules, desugar_typed, checkProgramAccepted_sound`。記録は [statements.log](statements.log)。
- A-L: 既にある 28 単位の `r40-l.*/axioms.lean`（R40-L.01a1〜.13d）を、合わせた版で推論サーバの `lake env lean -M 12288` で走らせ直した。28件とも終了0。依存する公理は propext・Quot.sound・Classical.choice だけで、`sorryAx` は無い。記録は [axioms.log](axioms.log)（28件の出力の連結）。
- 全比較（`scripts/check-formal.sh`）は走らせていない（R50 の F-CONN）。
