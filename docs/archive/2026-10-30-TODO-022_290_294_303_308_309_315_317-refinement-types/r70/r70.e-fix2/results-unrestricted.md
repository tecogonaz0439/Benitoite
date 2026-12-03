# R70.E-fix2 選言を捨てる試行での線形算術

これは初回候補を止めた時点の記録である。試行の対象を絞った後の結果は [results.md](results.md) に記す。

2026-11-28。作業枝は `m014/r70.e-fix2`、基準 B_WORK は `bffd6c7ccc6483b2fb55ab00419d892304c22d62`。Rust 1.98.1 の既定構成で、変更前後の CLI を同じ作業木の入力に対して実行した。git の書き込みは行っていない。

**採用を停止した。** [disequality-10](../r70.24/sources/disequality-10.bnt) は既定の上限で受理するようになった。一方、`Character` の等号の推移を示す追試では、同じ上限で基準版が受理、候補版が E0475 となった。候補の差分は再現のため作業木に残した。

## 候補の変更

`discard_trial` が待ちを読み終えたとき、適用した遷移と次の事実の位置を呼び出し側へ返す。呼び出し側は、既に持つ鍵の表と同じ計上器で `close_branch` を呼ぶ。線形算術が閉じた場合だけ、返された反証の節を `Consume`・`DiscardTodo` で包む。割当を返した場合は、その割当を元の枝の反例にせず、枝を印へ戻して従来の `Cases` に進む。上限超過などの停止はそのまま返す。試行に別の上限を置かず、取り消した試行の使用数も戻さない。関数の署名、公開の型、表層の前提、独立検査器、証明書の形、交換の形式は変更していない。

## 実 CLI の新旧比較

[比較台本](compare.py)で、ゴールデンの `.bnt` 1,060 本（補助モジュールも含む）、`.mode` が指すディレクトリ入口 108 件、check でも有効な sidecar 指定を渡した 11 件、R70.24 の [inputs.tsv](../r70.24/inputs.tsv) と [controls.tsv](../r70.24/controls.tsv) の全 26 件を比較した。両版で `check --report=json` を実行し、終了状態・報告の判定・診断の順序と重大度・符号・主位置を照合した。R70.24 の入力と設定の SHA-256 は目録の値と照合した。合計 1,205 対で、変更は次の 1 件だけだった。[比較の差分](p1-changed.json)

| 入力・上限 | 基準版の判定・符号・主位置 | 候補版の判定・符号・主位置 |
|---|---|---|
| [disequality-10](../r70.24/sources/disequality-10.bnt)、既定 100,000 | 拒否・終了 2・E0475。`return x` の `x`、2 行 10–11 列、バイト範囲 `[415, 416)` | 受理・終了 0。診断なし |
| [character-transitive](sources/character-transitive.bnt)、CLI 250,000（目録外の追試） | 受理・終了 0。診断なし | 拒否・終了 2・E0475。`return z` の `z`、2 行 10–11 列、バイト範囲 `[112, 113)` |

ゴールデンには判定・符号・主位置が変わった入力はなく、`.diag.json` は変更していない。比較の全行は大きいため、バイト数と SHA-256 を残す。基準版は 693,792 バイト、`ab80619cee8ad7ea892a8eae0979c10a445e6bd6c1aa1ca4fce46fdaf569483b`。候補版は 692,976 バイト、`c94fc8a897f2e9acb1c6387fd589c4aeeada0766362471c735b8a855f7259298`。

### O020 の steps と問い合わせ

どちらの版も `BENITOITE_DEV_PROOF_ATTEMPTS=1` を指定し、CLI の上限は指定しなかった。表の問い合わせと合計 steps には、採用しなかった経路も含む。

| 入力 | 基準版の判定・問い合わせ・合計 steps | 候補版の判定・問い合わせ・合計 steps | 採用した葉の最大 steps・枝・証明書の節点（旧 → 新） |
|---|---|---|---|
| [disequality-0](../r70.24/sources/disequality-0.bnt) | 受理・1・13,750 | 受理・1・13,750 | 13,750・1・52 → 13,750・1・52 |
| [disequality-10](../r70.24/sources/disequality-10.bnt) | E0475・2・200,000 | 受理・1・27,940 | 100,000・10・367 → 27,940・1・72 |

基準版の `disequality-10` は値と型の両経路でそれぞれ 100,000 steps に達した。候補版は値の経路で 1 葉を `proved` と報告した。通常の `proof::decide` は `proof::kernel::check_certificate` が成功したときだけ `Proved` を返すので、この葉の証明書が Rust の独立検査を通ったことを確認できる。

### 受理が狭まる追試

[character-transitive](sources/character-transitive.bnt) は `y = x` と `z = y` から `z = x` を示す。既存の探索試験で `Character` の等号の推移が使用数の検査に失敗したため、同じ含意を表層の関数で確かめた。250,000 steps では基準版の 1 問い合わせが 211,619 steps で証明し、候補版の 2 問い合わせはそれぞれ上限に達した。400,000 に上げると両版とも受理し、候補版の 1 問い合わせは 328,633 steps だった。候補では、捨てる試行の算術が閉じずに割当を返した場合にも使用数が残るため、`Cases` で展開するまでの費用が増える。[全 5 点の判定と使用数](character-transitive.json)

リポジトリの根から、`old` と `new` に両版の実行ファイルへのパスを指定して再現する。

```sh
unit=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r70/r70.e-fix2
python3 "$unit/compare.py" "$old" "$new" "$(mktemp -d)"
for bin in "$old" "$new"; do
  BENITOITE_DEV_PROOF_ATTEMPTS=1 "$bin" check --report=json --proof-steps=250000 \
    "$unit/sources/character-transitive.bnt"
done
```

## 局所の検査と時間

Cargo の実行には `--offline --locked` を付けた。時間はビルドやロックの待ちも含む外側の時間である。探索の退行試験は証明書の形と独立検査を、CLI の退行試験は表層の問い合わせが既定の上限で受理されることを検査する。試験用の公開 API は足していない。

| 検査 | 終了 | 結果・外側の時間 |
|---|---:|---|
| 基準版の `cargo build -p benitoite --bin benitoite` | 0 | Cargo の表示で 1 分 44 秒 |
| 基準版の `cargo test -p benitoite --lib unrelated_disequalities_are_not_expanded` | 101 | 後置の線形矛盾で `Cases` が 1,023 個となり失敗。定数の矛盾の前後 2 行は先に通過。140.08 秒 |
| 基準版の `cargo test -p benitoite --lib necessary_disequality_is_expanded` | 0 | `x <> 0` があれば `Cases` 1 個の証明書を独立検査で受理し、除くと `Open`。172.59 秒 |
| 基準版の `cargo test -p benitoite --test cli_process unrelated_disequalities_fit_default_proof_steps` | 101 | 既定 100,000 で意図どおり E0475 となり失敗。173.11 秒 |
| 候補版の `cargo build -p benitoite --bin benitoite` | 0 | 18.58 秒 |
| 候補版の `cargo test -p benitoite --lib proof::search::tests` | 101 | 37 件成功、3 件失敗、1 件無視。定数・線形算術それぞれの矛盾の前後 4 行で `Cases` 0、必要な不等号の対照と失敗した試行の計上も成功。27.64 秒 |
| 両版の実 CLI の比較台本 | 0 | 1,205 対。目録内は新規受理 1 件、狭まり 0 件。35.97 秒 |
| 両版の `character-transitive` の実 CLI 追試 | 0・2 | 計 10 呼び出し、約 1 秒。上限 250,000 で受理が狭まることを確認し停止 |
| 基準版の `cargo test -p benitoite --test random_programs random_differential -- --exact --nocapture` | 0 | 300 件、反例 0。試験自体は 77.82 秒で 180 秒の制限内。外側は 251.19 秒 |

候補版の探索試験の失敗はすべて使用数の退行であった。`arithmetic_inside_cases_is_closed` の `Character` の推移は 307,498 steps で試験の基準 210,000 を超えた。`equality_does_not_expand_open_branches` の `Character` の等号は 10,564 steps で試験の基準 10,000 を超えた。`character_equality_with_another_key_stays_open_within_default_budget` は 100,000 steps で `Open` を返さずに停止した。これら 3 件の上限と期待は変更していない。

受理の狭まりを見つけた時点で、候補版の lib 全件、全ターゲットのビルドと clippy、fmt の検査モード、golden・cli_process・random_programs の全件を実行せずに止めた。候補版で追加した CLI 退行試験そのものは実行していないが、同じ入力で実 CLI が受理することは確認した。候補版の `random_differential` の所要時間は未確認である。ネットワークを要する検査の失敗は観測していない。20 分を超えたコマンドはなかった。

## Lean の確認

Lean 4.34.1 の `lake build surfaceCheck` は開始したが、受理の狭まりを見つけた後に中断した（終了 130）。新規受理の 1 件に対する Lean の実入口の判定は未確認である。取りまとめがこの候補を照合する場合は、リポジトリの根で以下を実行し、`formal-check` が `surfaceCheck` 本体を呼んで得た終端応答の `lean.status` と終了状態を記録する。

```sh
(cd formal && lake build surfaceCheck)
cargo build --offline --locked -p benitoite --bin benitoite --features formal-exchange
target/debug/benitoite formal-check \
  docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r70/r70.24/sources/disequality-10.bnt \
  --lean-bin formal/.lake/build/bin/surfaceCheck
```
