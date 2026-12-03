# R30.31 の結果（段の最後の work と段の検査）

2026-11-18。担当は取りまとめ（Claude）。単位の節（[units-de.md](../units-de.md)）と [checks.md](../checks.md) 第7.3節・第7.6節のとおり、計画の検査の割り当ての中の検査だけを行った。全比較（`scripts/check-formal.sh`）は設計者の決定（2026-11-18、[plan.md](../../plan.md)）で R50 の F-CONN に任せる。`doc_default` と `check-heap.sh` は [detail.md](../detail.md) 第6節の表で R30 の全ての単位が対象外である。設計者の指示（2026-11-18）で、取りまとめの Rust の検査は別機（開発機より遅い arm64）で走らせた。

## 段の最後の work

`scripts/check.sh --level work --base 4c39966d3aecc40d3bef191eea07858eff0893a5`（R30.32 の処置から R30.33 まで。自動の選択に `formal_build` を含む）を、Lean のビルド済みの成果物がある開発機で走らせ、外側 570 秒、終了 0 だった（[R30.33 の results.md](../r30.33/results.md) の「取りまとめの work」）。開発機でほかの重い作業が走っていなかったので、`random_programs::random_differential` も 60 秒の予算の内で成功した。

## 段の検査

| 検査 | コマンド | 結果 |
|---|---|---|
| S-V | `scripts/check.sh --level stage --base 46f3ff1ea104039c1a1cb777f94b91e864ab0f91 --only tests_related,heap_local,stress_local --test scoped_calls --test runtime_builtins --test io_modes --test l32_http_client --test vm_handlers --test refinement_domains`（版 `372ecf962`） | 別機、外側 331 秒、終了 0。既定・heap-verify・gc-stress の三つの構成で六つの統合テストが全て成功（`l32_http_client` の実の送受信を含む） |
| release_stack | `scripts/check.sh --level release --base 46f3ff1ea104039c1a1cb777f94b91e864ab0f91 --only release_stack`（版 `372ecf962`） | 別機、外側 222 秒、終了 0。10 件成功 |
| stack_probe | `cargo run --release -p benitoite --example stack_probe -- measure <形> max all`（13 の形） | 下の表 |
| short | `python3 tools/bench/compare/run.py --tier short --state before=46f3ff1ea --state after=7be24bcb7`（[記録](../../../../../tools/bench/results/2026-11-18-7be24bcb-comparison/results.md)） | 外側 131 秒。退行の疑い 0 件、目標の達成 91 件、判定不能 3 件（時間の差が小さく比率を判定できない 2 件と、値の変換の測定の補助のビルドの失敗。後者は docs/todo の TODO-343） |

## stack_probe

最初の測り（版 `372ecf962`）で、`list-type` が R10b の最後の値の 1,523,712 バイト（一段 1,510）から 1,622,016 バイト（一段 1,608）に増えていた。設計者の基準（R10b の最後の値から測りの刻み三つ、約 5% 以内なら記録だけ）のちょうど境目なので、原因を調べた。R30 の版ごとに測ると、R30.27b の後（`a90a5d177`）は 1,510、R30.32 の一つ目のコミット（`048677829`。必要な起点の一度の走査・範囲の借用・篩の環境）で 1,608 になっていた。段ごとに測ると構文解析の段で増えていた。このコミットは構文解析器を変えていないので、クレートのほかの変更でコンパイラーのインライン化の判断が変わったとみる。関数の枠を比べると、型の構文解析の再帰で一段ごとに通る `parse_named` の枠が 800 から 1,328 バイトに増え、型引数の列の読み取り（`comma_list` と `push_type`）がそこへインライン化されていた。型引数の列の読み取りを `#[inline(never)]` の補助の関数に、型の位置の値引数の読み取りを `#[cold]` の補助の関数に分けた（`7be24bcb7`、AGENTS.md「再帰の深さ」）。

直した後の 13 の形（形、段、深さ、最初の刻み、最大のバイト数、一段あたり）:

```text
call,all,996,3604480,7176192,7172
binary-right,all,498,573440,1114112,2171
binary-left,all,996,1114112,2211840,2204
pipe,all,996,1130496,2228224,2204
unary,all,996,835584,1654784,1644
parentheses,all,996,262144,491520,460
list-type,all,997,589824,1163264,1149
function-type,all,997,475136,933888,919
refined-type,all,499,278528,524288,983
refinement-predicate,all,993,65536,81920,32
refinement-decomposition,all,995,901120,1785856,1776
named-refinement-arguments,all,997,65536,65536,0
mutual-data-variance,all,1000,131072,262144,262
```

R10b の最後の値を上回るのは `refinement-decomposition`（1,753,088 から 1,785,856 バイト、一段 1,743 から 1,776。刻み一つ、1.9%）だけで、基準の内なので記録だけにする（R30.07 から同じ値）。`list-type` は一段 1,510 から 1,149、`call` は 7,599 から 7,172 に減った。直しの後、構文解析の lib の試験（140 件）・`pipeline::tests::stages_fit_the_measured_stack_*`（5 件）・`spec_examples`（7 件）・clippy・fmt が成功した。直しの work は別機で走らせた: `scripts/check.sh --level work --base 372ecf9629a885f6dffeb77022268414857b765d`、外側 583 秒、終了 1。失敗は `random_programs::random_differential` の 60 秒の予算の超過一件だけで、反例は 0 件（300 本、71.5 秒）だった。

補記（2026-11-18、取りまとめ）: 直しの work（版 `7be24bcb7` の後、終了 1）は tests_related の失敗で止まっていた。`random_programs` より後の統合テストと、source_rules・skill_generated・spec_tally は走っていない。R30.36 の版でこれらを名指しして走らせ、全て成功した（`r30/r30.36/results.md` の「取りまとめの確かめと work」）。段の最後の work（上、終了 0）は全ての単位を走らせている。
