# R10b.42a 型の範囲の誤りの位置の退行の直し

取りまとめ（Claude）が実装し、Codex がレビューした（性能の対策・退行の防止は取りまとめが実装する、2026-11-16 の設計者の指示）。

## 見つけた経緯

R10b.42 を取り込んだ後の段の work（基準 `303cb67485ed78eeb37a66d66db215fc54962e8e`、自動の選択で全ての統合テスト）で、`cargo test -p benitoite --test cli_process` の `scoped_diagnostics::scoped_diagnostic_fields_and_effect_repairs_reach_cli` が失敗した（終了 1、45 件成功・1 件失敗）。`Scope.PathIn["/data/**", "/x"]` の E0520 の注記が `found: "/data/**", "/x"` になり、期待 `found: ["/data/**", "/x"]` に合わない。R10b.42 の前の版（`303cb6748` と同じコード）の実行ファイルでも同じ注記になり、R10b.42 由来ではない。

原因は R10a.15（`4a70a1917`）が `resolve/scope.rs` の `type_scope` で、型の範囲の正規化の誤りの位置を `scope.span`（角括弧を含む群）から `scope.element_span()` に変えたことである。R10a.22（`17272b86b`）の範囲パラメータを一つ持つ別名の分岐も同じ位置を写した。cli_process は計画で R60・R70 の段の検査に割り当てられており（plan.md の S-C）、R10a・R10b の段では走っていなかった。

## 直し

`type_scope` の二つの分岐の `scope_error` の位置を `scope.span` に戻した（`c7a96707f`）。エフェクトの範囲の位置は 0.0.13 から `element_span()` であり、変えない。

## 検査

| コマンド | 結果 |
|---|---|
| `cargo test -p benitoite --test cli_process` | 46 件成功 |
| `cargo test -p benitoite --lib resolve::` | 66 件成功 |
| `cargo test -p benitoite --test golden` | 2 件成功 |
| `scripts/check.sh --level work --base 303cb67485ed78eeb37a66d66db215fc54962e8e`（fmt・lint_default・lib_default・全ての統合テスト・source_rules・skill_generated・spec_tally） | 終了 0、外側 539 秒、最大常駐量 1.84 GB |
| `scripts/check.sh --level work --base 303cb67485ed78eeb37a66d66db215fc54962e8e --only release_stack` | 終了 0、10 件成功、外側 92 秒 |

## レビュー

[RV-R10b.42a](../../reviews/RV-R10b.42a-report.md)（Codex、212 秒）: 要修正 0、情報 4 件。原因の見立てと別名の分岐の揃えは妥当。型検査の側の `element_span()` の使い所（`typeck/decls.rs` の範囲変数・別名の種類の検査、E0419 の重複の位置）は 0.0.13 の期待を壊していない。設計書 02-10・02-04 と食い違わない。処置は不要。
