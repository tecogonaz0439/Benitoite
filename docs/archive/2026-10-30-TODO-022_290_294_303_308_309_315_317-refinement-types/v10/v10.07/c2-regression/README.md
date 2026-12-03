# 候補 C2 の作業末と改造全体の回帰検査

候補 `402196448c447c2a952fa4c4cf8ba919f45cec18`、木 `d60020d86ba5ed277fd3aa3ef9fcb061fd2255a2` を mpgz690edgew の専用の作業木で検査した。作業末の 12 単位は 393 秒、改造全体の 18 単位は 5,875 秒で、両方とも終了 0 だった。[実機の時刻・入力と出力の指紋](origin.json)

作業末は `scripts/check.sh --level work --base fb31e92d1854eec41b745769c2633bf5ad2e640a --test scoped_calls`。改造全体は候補 C の V10.07 と同じ基準 `80e8127a4f7edff946529153b2002666cc35edc1`、同じ 18 単位を名前で指定し、両方ともメモリ上限 24 GiB、swap 上限 0 の scope で実行した。公式の全比較準備は同機の回帰検査の開始前に完了した。[前の候補の条件と二つの失敗](../../results.md#前の候補で失敗した検査)

実行前の一般の変更分類は `scripts/check-heap.sh` と `scripts/release/licenses.sh` に自動分類がなく終了 3 だった。V10.07 の計画で定めた 18 単位を明示した dry-run は終了 0 で、本実行も同じ 18 単位を完了した。手元へ割り当てた許諾と依存の勧告は別に照合した。

| 単位と検査内容 | 作業末 | 改造全体 |
|---|---|---|
| `fmt` Rust の書式 | 成功 | 成功 |
| `lint_default` 既定構成の Clippy | 成功 | 成功 |
| `lib_default` 既定構成のライブラリテスト | 1 集計、成功 2,215、失敗 0、ignored 34 | ― |
| `tests_related` scoped_calls 統合テスト | 1 集計、成功 72、失敗 0、ignored 0 | ― |
| `source_rules` 実装の仮置きと unsafe の許可 | 成功 | 成功 |
| `skill_generated` Skill の生成物と同梱一覧 | 成功 | 成功 |
| `spec_tally` 仕様印の集計と初回リリースの完了条件 | 成功 | 成功 |
| `heading_refs` 設計書の見出し参照 | 参照 6,085 件、不一致 0 件 | 参照 6,085 件、不一致 0 件 |
| `spec_examples` 仕様と付録の例 | 1 集計、成功 7、失敗 0、ignored 0 | ― |
| `reference_examples` 英語リファレンスの例 | 1 集計、成功 1、失敗 0、ignored 0 | ― |
| `python_syntax` Python の構文 | 成功 | 成功 |
| `migrate_selftests` ソース移行器の自己検査 | Python 6 件。Python 10 件 | Python 6 件。Python 10 件 |
| `lint_heap` ヒープ検証構成の Clippy | ― | 成功 |
| `test_default_all` 既定構成の全テスト | ― | 55 集計、成功 5,162、失敗 0、ignored 80 |
| `test_heap_all` ヒープ検証構成の全テスト | ― | 55 集計、成功 5,176、失敗 0、ignored 80 |
| `test_stress` 割り当てごとの GC を使うストレステスト | ― | 45 集計、成功 2,966、失敗 0、ignored 47 |
| `doc_default` Rust の文書テスト | ― | 2 集計、成功 34、失敗 0、ignored 1。compile-fail 17 件 |
| `skill_eval_selftest` Skill 評価器の自己検査 | ― | 成功 |
| `policy_selftest` 検査方針の自己検査 | ― | Python 44 件 |
| `long_only` 長時間テストの二構成 | ― | 90 集計、成功 82、失敗 0、ignored 0 |
| `heap_checks` Miri とヒープの到達可能性 | ― | 3 集計、成功 162、失敗 0、ignored 4 |
| `formal_build` 既定の Lean ビルドと未完証明の検査 | ― | 成功 |

集計は同じ単位に属する Cargo の各報告の和で、別構成での実行はその都度数えた。長時間テストの各構成、二種類の Miri と到達可能性の検査、個別の回帰の結果は原ログから抜き出した。[作業末の内訳](work.json)・[改造全体の内訳](change.json)

旧候補で失敗したヒープ構成の二つの割り込みテスト、長時間テスト二構成の `measure_scope_budget`、O097 の値の等号を確かめる `at_dynamic_failure_details_equal_source_constructors` が成功した。英語リファレンスの例を `reference_examples` が、日本語訳との用語・見出しの対応を O102 の文書照合が扱った。[O097 の修正前後](../../v10.08/c1-ticket/regression.md)・[O102 の文書照合](../../v10.08/c2-evidence/o102.md)
