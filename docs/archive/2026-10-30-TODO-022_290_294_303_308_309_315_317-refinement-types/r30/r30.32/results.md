# R30.32 の結果（性能の対策）

2026-11-18。実装は取りまとめ（Claude）。設計者の指示（2026-11-16「性能の対策は Claude が実装し Codex にレビューを頼む」）と、R30 の段末のレビューの前の問い合わせへの回答（2026-11-18「段末のレビュー前にまとめて対策。調査は実装と並行してよい」）による。基準は `2ce82fb5a021ea9dfd08c3cbbb12911e5d14ee59`（R30.30 の記録の後）。

## 対象と処置

| # | 出どころ | 処置 | コミット |
|---|---|---|---|
| (1) | docs/todo の TODO-340（標準の宣言の検査が起動を遅くする） | CLI の `check`・`run`・`test`（`test --check` と文書の例を含む）で、標準のモジュールの関数と実装のメソッドの本体を、利用者の本体から届くものだけ型検査し、脱糖も届くものだけを作る（`typeck/reachable.rs`、`TypeckOutput::skipped_bodies`）。ライブラリの入口（`pipeline::check`・`check_files`・`check_text`）は全てを検査する。方式の調査は [research-stdlib.md](research-stdlib.md)（推す案 (d2)）。設計書は 02-05「検査の単位と手順」、02-01「検査と実行の経路」、02-06 の冒頭に書いた | `4c39966d3`、`a94f980ac` |
| (2) | 群 B のレビュー（RV-R30.B）の所見5 | コード生成で、全てのトップレベルの定義の必要な起点を、宣言のグラフを一度作って逆向きの辺で伝える形にした（`ir/required.rs` の `required_bases_for`）。定義ごとの到達の辿り直しをやめた | `048677829` |
| (3) | 群 A のレビュー（RV-R30.A）の所見4 | 範囲付きの組込みの呼び出しで、範囲の式（パスの要素の文字列を含む）を複製して `Vec` に積むのをやめ、プログラムの表の借用の固定長の列（`builtins/iface.rs` の `RangeRefs`、上限 4）で渡す | `048677829` |
| (4) | 群 A のレビュー（RV-R30.A）の所見5 | 篩の実行時の検査で、型引数の解決ごとの循環の検出の `BTreeSet` を段の数の上限に替え、層ごとの環境の複製をやめて、呼び出しごとに一度写した並びの篩の変数の像だけを差し替えて戻す（`runtime/refine_check.rs`） | `048677829` |

## 計時（release、開発機、中央値）

(1) の前の試しの計時（試しの差分で標準の本体の検査を全て飛ばした場合。取り込んでいない）: 空の main の `check` 13.6→8.0 ms、`import Benitoite.Trait` の `check` 23.0→10.9 ms。

処置の後（25 回の中央値、ms。開始は R30 の開始 `46f3ff1ea`、R30.27 は `851987f53`、今は `4c39966d3`）:

| 入力 | 段 | 開始 | R30.27 | 今 |
|---|---|---:|---:|---:|
| 空の main | check | 14.41 | 14.42 | 8.60 |
| 空の main | run | 18.93 | 18.61 | 9.56 |
| `import Benitoite.Unofficial.IO.Process` | check | 14.62 | 16.19 | 9.23 |
| 同上 | run | 17.24 | 20.11 | 10.81 |
| `import Benitoite.Trait` | check | 22.08 | 24.08 | 11.75 |
| 同上 | run | 27.21 | 32.22 | 13.38 |

(3) の範囲付きの組込みのループ（`Scope.checkPathIn` と `Scope.pathInValue` を 20 万回）: 開始 0.19 秒、R30.27 0.21 秒、(2)〜(4) の後 0.20 秒。

同じ機械で Lean の作業と処理系の試験が並んで走っていたので、値のばらつきは大きい。段末の前の short の比較で改めて確かめる。

## 試験

- 追加: `ir::required::tests::required_bases_for_all_entries_match_single_entries`（全ての入口を一度に求めた結果と入口ごとの結果が等しい。相互再帰と、起点を要求する宣言を共有する入口を含む）、`pipeline::tests::cli_entry_checks_reachable_standard_bodies_only`（CLI の入口は呼ばれる標準の本体と推移的に呼ぶ補助を検査し、呼ばれない本体を飛ばす。飛ばしても脱糖・IR の検査・コード生成が通る。全てを検査する入口は何も飛ばさない）。
- golden（845 入力、CLI を通す）で、`try … or die` の原因の表示の Show の辞書（`try_kinds`）が届く範囲から漏れて `missing required implementation`（処理系の不具合）になることを見つけ、届く範囲の収集に加えた。直した後は golden・lib の全件・`cli_process`・`runtime_builtins`・`scoped_calls`・`refinement_domains`・`stdlib_doc_examples` が成功した。
- work は別機で走らせた: `scripts/check.sh --level work --base 2ce82fb5a021ea9dfd08c3cbbb12911e5d14ee59`（`4c39966d3` の版。自動の選択、統合テストの全て）、外側 647 秒、終了 1。失敗は `random_programs::random_differential` の 60 秒の予算の超過一件だけで、反例は 0 件（300 本、71.7 秒。同じ別機の R30.23 の前は 71.4 秒）だった。

## レビュー

[RV-R30.32](../../reviews/RV-R30.32.md)（Codex）: 条件付き可、重・中なし。所見1（設計書が全ての本体の検査を書いたまま。コメントの見出しの誤り）と所見2（試験だけの入口と、試験のコメントの言い過ぎ）を `a94f980ac` で直した。所見3（届く範囲の繰り返しが表全体を毎回見る）は情報で、繰り返しの回数は届く深さで抑えられる。大きな利用者の入力での費用は段末の前の short で見る。

## 申し送り

- Lean L1 の独立レビュー（RV-R30-L1）の所見1の形（`with` の値のブロックの中の At の bind と Ok の腕の射影）を、処理系が受理することを確かめた（[with-at-value.bnt](with-at-value.bnt)、`check` が終了 0）。Lean の側を処理系に合わせる処置（L1 の段 D4b）の後、処理系と Lean の照合の単位でこの入力を使う。

## short の比較（処置の後）

before=`46f3ff1ea`（R30 の開始）、after=`000a4435f`（R30.32 の記録の後）。[記録](../../../../../tools/bench/results/2026-11-18-000a4435-comparison/results.md)。退行の疑い 0 件（群 A〜D の後は 7〜24 件）、目標の達成 92 件、判定不能 2 件。関数の呼び出しの各項目は R30 の開始より約 6 ms 速い。同じ機械で Lean の作業が並んで走っていた。比較の記録の `unavailable_probes` の「public API helper build failed」（参照インタプリタの値の変換の測定の補助が写した `refinterp/convert.rs` をクレートの外でビルドできない）は、R30 の群 A の short（`a5782b3c`）から全ての short に出ていた。測定の道具の問題として docs/todo の TODO-343 に登録した。
