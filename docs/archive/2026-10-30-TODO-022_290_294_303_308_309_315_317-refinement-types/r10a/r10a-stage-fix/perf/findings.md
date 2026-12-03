# R10a 段末の処置の性能の退行の調べ（2026-11-11、Opus の調査担当）

対象: before `d45496400`、after `a7fccee47`（m014/r10a-stage-fix）。リポジトリのソースは変えていない。試しの変更は一時の worktree で行い、差分は取りまとめが控えた（計数器と旧の経路への切り替えを含む）。

## 1. 段ごとの時間（交互に 20 回、中央値）

道具: `target/bench/builds/<commit>-default/` の release の `benitoite` と `timing-probe`（`check` の段の時間）。入力は `scenarios/constraints.py` の生成と同じ。short の入力の command は全て `check` なので、run の段（VM）は測定に含まれない。

| 入力 | 状態 | CLI 全体 | typeck | resolve | load_parse |
|---|---|---:|---:|---:|---:|
| interval-width-Integer16-256 | before | 16.68 ms | 8.95 ms | 1.10 | 2.05 |
| | after | 18.43 ms | 10.69 ms | 1.10 | 2.07 |
| higher-1-300 | before | 32.64 ms | 23.82 ms | 1.26 | 2.49 |
| | after | 34.30 ms | 25.88 ms | 1.27 | 2.49 |

増えたのは typeck だけ（+1.7 ms、+2.1 ms）。その中でも `Body::solve`（制約の解決）にほぼ全てがある。

## 2. プロファイル（samply、10 kHz、関数を複製して 16 倍・8 倍にした入力）

interval-width（Integer16 の 256 行を 16 関数）: 増分 +2765 標本のうち
- `Solver::record_provenance` +1884（68%）。呼び出し元は `solve_pair` が 2237（after）／20（before）。`Constraint::Base` を解いた直後の `self.record_provenance(&to, &from, &reason)`（`typeck/solve.rs` 2085・2097 行）である。`equal` 経由の分は 1432 → 1099 に減った（Equal が Base に置き換わったため）。
- record_provenance の中身: `Provenance::connect` 1263（`solve/provenance.rs` 79 行。根を BTreeMap で何度も引き直す）、`Solver::origin_shape` 914（同 630 行。毎回 `ITy` を複製し、`BTreeSet` を確保する）、自身 524、malloc 225。
- 残りは `equal_with_outer` +360、`zonk_checked` +299、`bind` +264 など、Base の数が増えた分の単一化。

higher-1-300（8 倍）: 増分 +769 標本は分散している。`propagate_effects` +361（中は zonk）、`zonk_checked` +348、`record_provenance` +185、新しい `flow_pair` +79（Flow ごとの `zonk(to)`、`solve.rs` 970 行）、`erase_parameter_refinements` +53。`collect_interval` の +212〜309 はインライン化の変化で、子の `snapshot_types` は before にも同程度ある。

## 3. 計数（after に計数器を入れた一時のビルド）

| 入力 | Base を解いた数 | Base 直後の record_provenance | 全 record_provenance | equal | connect | 義務を積んだ数 | 義務の finalize |
|---|---:|---:|---:|---:|---:|---:|---:|
| interval-width-Integer16-256 | 3366 | 3364 | 8440 | 4604 | 2576 | 0 | 0 |
| higher-1-300 | 1537（保留 601） | 936 | 6405 | 4084 | 4485 | 904 | 0 |

interval-width は 1 行あたり Base が 13（二項演算 4 個 × 3、単項 1）。before は Equal 8 個だった。義務は 0 で、この入力の退行は義務ではなく Base による。higher は義務を 904 積むが、全て `finish_refine_obligations` の `zonk(to).has_refinement()` で落ち、finalize は 0 回。

## 4. 原因

1. `Constraint::Base` を解くたびに、`equal(&to, &base)` が中で `record_provenance(to, base)` を行い、続けて `record_provenance(to, from)` を行う（`solve.rs` 2071〜2099 行）。Base は二項演算ごとに 3 個（被演算子 2・結果 1、`generate.rs` 669・1518 行）、単項演算ごとに 1 個できるので、由来の記録の回数が before の約 1.8 倍になった。
2. 由来の記録が一回ごとに高い。`connect` は `root` と `component` を合わせて 6 回ほど BTreeMap を引き、経路を縮めない。`origin_shape` は型を複製し、型変数ごとに `BTreeSet` を確保する。
3. higher では、それに加えて Flow ごとの `flow_pair` の zonk と、エフェクトの伝播の zonk が増えた（伝播の増分の内訳は未確認）。

確度: interval-width の原因（1・2）は高い（標本の 68% が一つの呼び出し位置にあり、計数と合う）。higher の内訳は中程度（分散していて、propagate_effects が増えた理由は確かめていない）。

## 5. 直す案（受理と診断は変えない）

試しに入れた変更:
- A. `Provenance::connect` を、根を一度だけ引いて経路を縮める形に書き換える（`solve/provenance.rs` 79 行）。親を読むのは `root` と `connect` だけで、根の選び方は変わらない。
- B. `origin_shape` を、参照のまま辿って最後に一度だけ複製する形にする。訪れた変数の記録は、8 個までは固定の配列に置いて確保しない（同 630 行）。結果は元と同じ。
- C. Base の結果が `from` と同じで型変数も Error も含まないとき、直後の `record_provenance(to, from)` を省く（`solve.rs` 2097 行）。`equal` が同じ組をすでに記録しており、もう一度記録しても状態は変わらない（Var どうしの組ができないので辺も増えない）。interval-width で 3364 回中 1296 回を省いた。

実測（交互に 20 回、CLI 全体の中央値。trial_old は同じビルドで旧の経路に切り替えたもの）:

| 入力 | before | after | trial_old | trial_opt |
|---|---:|---:|---:|---:|
| interval-width-Integer16-256 | 17.20 | 19.16 | 19.38 | 18.32 |
| higher-1-300 | 33.32 | 35.22 | 35.78 | 34.93 |
| classes-300 | 49.56 | 42.89 | 43.17 | 42.52 |

A〜C で interval-width の退行の約半分（−1.06 ms）、higher の約 1/3（−0.85 ms）が戻る。同じビルドの新旧の経路で、`crates/benitoite/testdata` と `tests` の `.bnt` 1049 個の `check --diagnostics=json` の出力と終了状態が全て一致した（golden と cargo test は実行していない）。

試していない追加の案（見込み）:
- D. Base の解決で `zonk(&from)` を一度だけ行い、`equal` の中の `contains_error` の 2 回の zonk と合わせて使い回す。または、Base の結果を `to` に直接 bind できる場合（`to` が束縛されていない新しい変数で `base` が確定した型）の近道を作る。由来の記録を同じにする必要があるので、出力の一致の確認が要る。残りの差（Base の数による単一化の増分、interval-width で約 0.4〜0.6 ms）に効く見込み。
- E. `flow_pair` と `finish_refine_obligations` の `zonk(..).has_refinement()` を、型を組み立てずに束縛を辿って篩の有無だけを答える関数に置き換える（`solve.rs` 970 行、`context.rs` 853 行）。higher の flow_pair 分（増分の約 10%）に効く見込み。
- F. `propagate_effects` の zonk の増分は、効果の制約の数か巡の数が増えたためと推測するが確かめていない。数えてから判断する。

義務を積む範囲は変えていない。

## 6. 他の処理系の方式（取りまとめ、2026-11-11 に一次資料で確認）

型変数の束縛の連鎖を辿るとき、三つの処理系とも、辿った経路を代表へ直接つなぎ直す（経路を縮める）。案 A はこれと同じ方式である。

| 処理系 | 場所 | 方式 |
|---|---|---|
| OCaml の型検査器 | `typing/types.ml` の `repr`（`repr_slow_path`・`repr_update`） | `Tlink` の連鎖を辿って代表を求め、連鎖の各節を代表へつなぎ直す。後戻りのために変更の記録（`Ccompress`）にも残す。出典: https://github.com/ocaml/ocaml/blob/trunk/typing/types.ml |
| GHC | `GHC/Tc/Zonk/TcType.hs` の `zonkTcTyVar`（`Note [Sharing in zonking]`） | zonk でメタ変数の `Indirect` の連鎖を辿り、zonk した結果をメタ変数へ書き戻して短絡する。出典: https://github.com/ghc/ghc/blob/master/compiler/GHC/Tc/Zonk/TcType.hs |
| rustc（ena） | `src/unify/mod.rs` の `inlined_get_root_key` | union-find の根を求め、親を根へ張り替える（"Path compression" の注釈）。根のつなぎは rank による。出典: https://github.com/rust-lang/ena/blob/master/src/unify/mod.rs |
