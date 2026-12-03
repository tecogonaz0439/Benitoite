# R70.E-fix2 選言を捨てる試行での線形算術

2026-11-28。作業枝は `m014/r70.e-fix2`、基準 B_WORK は `bffd6c7ccc6483b2fb55ab00419d892304c22d62`。Rust 1.98.1 の既定構成で、新旧の実 CLI を同じ作業木の入力に対して実行した。git の書き込みは行っていない。

入力から作った線形の選言に限り、捨てる試行で上下端の矛盾を調べる案を採った。指定の比較範囲で受理の狭まりや拒否診断の変化はなく、新規受理の 1 件は Lean の実入口でも受理された。

取り込みの後、拒否の符号と主位置は変わらないが、注記の使用数に不一致が見つかった。[末尾の追試と修正](#作業末の検査で落ちたゴールデン)に、追加試行を前提の選言に限った結果を記す。

## 試行する条件

[初回候補](results-unrestricted.md)では、選言を捨てて待ちを読み終えるたびに、区間・差分・消去・整数の分枝と割当までを同じ上限で試した。この候補は `disequality-10` を受理したが、`character-transitive` を上限 250,000 で拒否し、使用数を検査する既存の探索試験 3 件にも失敗した。矛盾が見つからない試行でも割当の探索に steps を使い、その後に元の選言を場合分けしていた。

今回の候補では、入力の前提と結論から作った否定標準形にある選言で、左右がともに線形式のときだけ、捨てた後の事実の上下端を調べる。入力の正規化直後の配列の長さを保持し、補題を適用して後から足した選言と区別する。これにより、`Character` の比較を符号位置の比較へ移す補題などから生じた選言では、上端と下端を求める試行すら繰り返さない。対象の選言でも、上下端を一巡して矛盾がなければ、差分・消去・割当の探索に進まずに元の `Cases` へ戻る。通常の枝の葉では、従来どおり全ての算術経路を使う。

上下端が矛盾したときは、既存の `close_interval` が作る `Derive` と `CloseLinear` の節を、試行の `Consume` と `DiscardTodo` の節で包む。捨てた条件を除いた弱い前提でも矛盾するため、選言の変数が残りの前提に現れる場合でもこの証明は成り立つ。矛盾なし、または上下端の演算が固定幅で表現できない場合は、証明書の節を足さず、枝を印へ戻す。内部の不具合と steps 超過はそのまま返す。

左右の節の検査、線形式の取り出し、上下端の検査、証明書の生成には同じ計上器を使う。取り消した試行の使用数も戻さず、別の内部上限は置かない（U08）。区間の関数を `proof` 内から呼べるようにしたが、関数の署名、公開の型、独立検査器、表層で作る前提、交換の形式は変更していない。この絞り方は、任意の入力で任意の steps 上限に対する受理の単調性を保証するものではない。試行の対象になった枝には追加の steps がかかり得るため、指定された入力と上限で新旧を照合した。

## P1 の実 CLI 比較

[比較台本](compare.py)で、ゴールデンの `.bnt` 1,060 本（補助モジュールを含む）、`.mode` が指すディレクトリ入口 108 件、`check` でも有効な sidecar 指定の 11 件、R70.24 の [inputs.tsv](../r70.24/inputs.tsv) と [controls.tsv](../r70.24/controls.tsv) の全 26 件を比較した。両版で `check --report=json` を実行し、終了状態・判定・診断の順序と重大度・符号・主位置を照合した。R70.24 の入力と設定の SHA-256 は目録の値と一致した。

1,205 対のうち判定が変わったのは次の 1 件のみで、受理から拒否に変わった入力はない。両版が拒否した入力の符号・主位置はすべて一致した。ゴールデンの `.diag.json` は変更していない。[診断と判定の差分](p1-interval-changed.json)

| 入力・上限 | 基準版の判定・符号・主位置 | 今回の候補版の判定・符号・主位置 |
|---|---|---|
| [disequality-10](../r70.24/sources/disequality-10.bnt)、既定 100,000 | 拒否、終了 2、E0475。2 行 10–11 列の `x`、バイト範囲 `[415, 416)` | 受理、終了 0、診断なし |

全行の投影は基準版 693,792 バイト（SHA-256 `ab80619cee8ad7ea892a8eae0979c10a445e6bd6c1aa1ca4fce46fdaf569483b`）、候補版 692,976 バイト（`7b1b50bd62615b0f26a2fb98f3e3e96b6b1231fc1d883b1ce78182d061d86dcf`）。

### O020 の使用数

両版とも `BENITOITE_DEV_PROOF_ATTEMPTS=1` を指定し、証明の上限は既定の 100,000 とした。合計 steps には採用しなかった経路も含む。候補版の `disequality-10` は値の経路で 1 葉を `proved` と報告した。通常の `proof::decide` は `proof::kernel::check_certificate` が成功したときだけ `Proved` を返すため、当該証明書は Rust の独立検査を通っている。

| 入力 | 基準版の判定・問い合わせ・合計 steps | 候補版の判定・問い合わせ・合計 steps | 採用した葉の最大 steps・枝・証明書の節点（旧 → 新） |
|---|---|---|---|
| [disequality-0](../r70.24/sources/disequality-0.bnt) | 受理・1・13,750 | 受理・1・13,750 | 13,750・1・52 → 13,750・1・52 |
| [disequality-10](../r70.24/sources/disequality-10.bnt) | E0475・2・200,000 | 受理・1・27,942 | 100,000・10・367 → 27,942・1・72 |

### Character の等号の推移

[character-transitive](sources/character-transitive.bnt) では、指定の 5 点（25,000、50,000、100,000、200,000、400,000）に、初回候補で狭まった 250,000 を加えて照合した。6 点とも新旧の終了状態・符号・主位置・問い合わせ数・使用数が一致した。[全点の記録](character-interval.json)

| 上限 | 両版の判定・符号・主位置 | 両版の問い合わせ・合計 steps |
|---|---|---|
| 25,000、50,000、100,000、200,000 | 拒否、終了 2、E0475。2 行 10–11 列の `z`、バイト範囲 `[112, 113)` | 各 2 問い合わせ、各上限の 2 倍 |
| 250,000、400,000 | 受理、終了 0、診断なし | 各 1 問い合わせ・211,619 steps |

新旧の実行ファイルのパスを `old` と `new` に指定し、リポジトリの根から実行する。

```sh
unit=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r70/r70.e-fix2
python3 "$unit/compare.py" "$old" "$new" "$(mktemp -d)"
for bin in "$old" "$new"; do
  for steps in 25000 50000 100000 200000 250000 400000; do
    BENITOITE_DEV_PROOF_ATTEMPTS=1 "$bin" check --report=json --proof-steps="$steps" \
      "$unit/sources/character-transitive.bnt"
  done
done
```

## 局所の検査と時間

探索の退行試験は証明書の形と独立検査を、CLI の退行試験は表層から作った問い合わせが既定の上限で受理されることを検査する。試験用の公開 API は設けていない。[初回候補の記録](results-unrestricted.md#局所の検査と時間)のとおり、基準版では前者が不要な `Cases` 1,023 個で、後者が E0475 で失敗した。

| 検査 | 終了 | 結果・外側の時間 |
|---|---:|---|
| `cargo test -p benitoite --lib proof::search::tests` | 0 | 40 件成功、1 件無視。指定の既存 3 件は上限と期待を変えずに成功。定数と線形算術の矛盾を前後に置いた 4 行はいずれも `Cases` 0、必要な不等号は `Cases` 1 個、除くと `Open`。閉じた証明書は独立検査を通過。17.16 秒 |
| `cargo build -p benitoite --bin benitoite` | 0 | 10.77 秒 |
| 実 CLI の比較台本 | 0 | 1,205 対、29.40 秒 |
| `character-transitive` の実 CLI 比較 | 0・2 | 6 対、1 秒未満。判定・符号・主位置・使用数に差なし |
| `cargo build -p benitoite --all-targets` | 0 | 46.91 秒 |
| `cargo test -p benitoite --lib` | 101 | 2,191 件成功、34 件無視。失敗は既知の通信 6 件のみ。101.90 秒 |
| `cargo test -p benitoite --no-fail-fast --test golden --test cli_process --test random_programs -- --nocapture` | 101 | `cli_process` 72 件（追加の退行試験を含む）と `random_programs` 7 件は全件成功。ゴールデン 940 入力では既知の通信 10 入力に加え、E0481 の注記が 1 入力で不一致だった（当初の記録では見落とした。[追試と修正](#作業末の検査で落ちたゴールデン)）。参照インタプリタとの比較 296 件、check のコア IR 比較 83 件が一致。167.36 秒 |
| `cargo test -p benitoite --test refinement_domains` | 0 | 81 件成功。20.09 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 45.72 秒 |
| `cargo fmt --all -- --check` | 0 | 4.60 秒 |
| `scripts/check.sh --level work --base <B_WORK> --only source_rules,skill_generated,spec_tally` | 0 | 実装規約、同梱 Skill の生成物、仕様カバレッジの検査。0.86 秒 |

Cargo は `--offline --locked` で実行した（fmt を除く）。既定の `random_differential` は 300 件・反例 0 で 59.78 秒、試験の 180 秒制限内であった。基準版の記録は 77.82 秒だが、ビルドや他の試験と並行した実行なので、差をこの修正の速度向上とはみなさない。

全 lib のログは 204,342 バイト（SHA-256 `20836b27d5f8f8b689e06ebf9e80e1dc37613ace6d1f8ad3fd2e9af8d591d700`）、統合検査のログは 25,186 バイト（`1517c9500ed1cab54b54c37e2b0532941c830b287828458b6456f8fb79f8ed8f`）。

### sandbox の既知の失敗

[前の作業の記録](../r70.d-fix/results.md#sandbox-の通信制約による失敗)と入力・失敗理由が一致した。いずれもソケット操作が `Operation not permitted (os error 1)` で拒否された。試験の対象、期待、無視の指定は変えていない。

全 lib の `runtime::io::http::tests` の 6 件。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

ゴールデンの `testdata/network/` の 10 入力。いずれも Direct・Request の両方式で失敗した。

- `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`
- `status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`
- `todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`

## Lean の実入口での再検査

新規受理の [disequality-10](../r70.24/sources/disequality-10.bnt) を、Lean 4.34.1 で作った `surfaceCheck` に `formal-check` から渡した。終端応答は `rust.status = accepted`、`lean.status = accepted`、`result.ok = true`、終了 0 だった。交換は 1 ラウンドで、6 問い合わせへの応答はすべて `proved`（各 27,937 steps）。Lean 側の状態は `rechecked`、拒否された証明書は 0 件だった。[応答の集計と原本の SHA-256](formal-check-interval-summary.json)

| 検査 | 終了 | 外側の時間 |
|---|---:|---:|
| `lake build surfaceCheck`（前回中断時の生成物を再利用） | 0 | 1,029.00 秒 |
| `cargo build -p benitoite --lib --features formal-exchange` | 0 | 55.86 秒 |
| `cargo build -p benitoite --bin benitoite --features formal-exchange` | 0 | 0.97 秒 |
| `formal-check` 1 件 | 0 | 3.80 秒 |

Lean のビルドログは 254,709 バイト（SHA-256 `e8e41aa2d6be6df4ee46b18ef870d2f09ade12975e5dd3e54994cc36b9f61190`）。20 分を超えたコマンドはなかった。再実行はリポジトリの根から行う。

```sh
(cd formal && lake build surfaceCheck)
CARGO_INCREMENTAL=0 cargo build --offline --locked -p benitoite --bin benitoite --features formal-exchange
target/debug/benitoite formal-check \
  docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r70/r70.24/sources/disequality-10.bnt \
  --lean-bin formal/.lake/build/bin/surfaceCheck
```

## 処置の確認の後の新所見

2026-11-28。HEAD は `5fb84c75e2b8250b892b6e261f433ea625e49259`。処置の確認を記録した版であり、`8212f61a2` から HEAD までの差分はレビューの記録だけだった。比較には前回と同じ Rust 1.98.1・既定機能の非最適化ビルドを使った。修正前は `bffd6c7ccc6483b2fb55ab00419d892304c22d62`（実行ファイルの SHA-256 `f822a08039a03ba19aac856debfdad978b6addff526bdda1fe900ee8a01cb41c`）、修正後は `8212f61a20c97008e0eca6b7cf060b40eefb18c2` に入った処理系をその作業でビルドしたもの（`a25b246e243e3705a42b1327bea999563d8f0ce9f761f6e266b897f20c3efb2f`）。今回、処理系は変更していない。

| 所見 | 処置 |
|---|---|
| 新中2（手数） | 同じ 1,205 対で 15 対が増加、1 対が減少。最大増分は `opaque-wrapper-key` の全問い合わせ計 +150,368 steps（一問い合わせの最大は +6,499）。`character-transitive` は 6 点とも不変。R70.24 の実スクリプト 7 本の最大は 20,621 → 21,726 steps。下の表に新旧を示す。 |
| 新中1（P1） | [F4](../checks.md#k10-へ渡す比較への影響)と [K10 への申し送り](../r70.26/results.md#比較への影響と-c16)に、入力の線形の選言を捨てて上下端が矛盾する場合の新規受理を追加した。K10 の全比較で新規受理を列挙し、Lean の最終応答と照合する。 |
| 新軽1 | [R70.26 の O020](../r70.26/results.md#義務の段別判定)と [R70.24 の追記](../r70.24/results.md#取りまとめの本測定2026-11-28)を、R70.E-fix2 の修正・受理・Lean の再検査に合わせた。 |
| 新軽2 | [段末の反映一覧](../r70.25/design-updates.md)の 02-05 に、選言を捨てる試行、上下端の検査、`Cases` へ戻るときの計上を追加した。設計書本文は変更していない。 |

### 手数の新旧比較

[比較台本](compare_steps.py)で、既存の 1,205 対と `character-transitive` の 6 点を `BENITOITE_DEV_PROOF_ATTEMPTS=1` 付きの `check --report=json` に渡した。採用した葉の合計は `proofSteps.totalUsed`、全問い合わせの合計と件数は `proofSteps.work.totalUsed` と `queries` を使った。一問い合わせの最大は、採用しなかった経路も含む `conditionDetails[].attempts[].used` の最大である。複数の問い合わせを含む一つの義務の最大（`maxPerCondition`）とは区別した。問い合わせがなかった 797 対は最大の欄を `null` とし、会計の報告自体がなかった 351 対は全ての会計欄を `null` とした。[全 1,211 対](steps-all.tsv)、[差のある 16 対](steps-changed.tsv)

既存の 1,205 対では、手数が増えたのは 15 対（ゴールデン 10、R70.24 の目録 5）、減ったのは `disequality-10` の 1 対だけだった。目録の `coefficient` とゴールデンの E0481 のファイルは同じソースを別の入口指定で比べたため、増加は異なるソースで数えると 14 本である。ほかの 1,189 対と `character-transitive` の 6 点は手数・件数を含めて不変だった。終了状態、判定、診断の符号・主位置が変わったのは `disequality-10` の拒否から受理への変化だけだった。

表の増分は新−旧、倍率は新÷旧である。旧値が 0 か未取得のときは TSV の倍率を `null` とした。ゴールデンのパスは `testdata/` からの相対パスとした。問い合わせ件数は増加した全入力で差 0、1 倍だった。

| 入力 | 採用した葉の合計 steps | 全問い合わせの合計 steps | 問い合わせ件数 | 一問い合わせの最大 steps |
|---|---:|---:|---:|---:|
| `fmt/value-parameters.bnt` | 19,896 → 20,610（+714、1.0359 倍） | 31,065 → 32,115（+1,050、1.0338 倍） | 7 → 7 | 7,755 → 8,017（+262、1.0338 倍） |
| `stdlib/range.bnt` | 16,385 → 16,801（+416、1.0254 倍） | 同左 | 8 → 8 | 2,050 → 2,102（+52、1.0254 倍） |
| `syntax/f02_bindings.bnt` | 7,407 → 7,762（+355、1.0479 倍） | 同左 | 1 → 1 | 7,407 → 7,762（+355、1.0479 倍） |
| `syntax/refinement-syntax-s7-value-arguments-accepted.bnt` | 2,402 → 2,506（+104、1.0433 倍） | 同左 | 1 → 1 | 2,402 → 2,506（+104、1.0433 倍） |
| `test/opaque-wrapper-equality.bnt` | 26,816 → 28,094（+1,278、1.0477 倍） | 同左 | 6 → 6 | 9,705 → 10,238（+533、1.0549 倍） |
| `test/opaque-wrapper-key.bnt` | 1,713,938 → 1,864,306（+150,368、1.0877 倍） | 同左 | 55 → 55 | 70,382 → 76,881（+6,499、1.0923 倍） |
| `types/refinement-e0474-literal-display.bnt` | 113,091 → 113,157（+66、1.0006 倍） | 114,168 → 114,234（+66、1.0006 倍） | 12 → 12 | 47,914 → 47,947（+33、1.0007 倍） |
| `types/refinement-e0481-coefficient-representation.bnt` | 12,404 → 13,084（+680、1.0548 倍） | 26,128 → 27,102（+974、1.0373 倍） | 4 → 4 | 6,862 → 7,009（+147、1.0214 倍） |
| `types/width-constant-arithmetic.bnt` | 1,816 → 1,881（+65、1.0358 倍） | 同左 | 1 → 1 | 1,816 → 1,881（+65、1.0358 倍） |
| `warnings/width-arithmetic.bnt` | 2,654 → 2,774（+120、1.0452 倍） | 同左 | 1 → 1 | 2,654 → 2,774（+120、1.0452 倍） |
| `R70.24 bounded` | 240,234 → 241,886（+1,652、1.0069 倍） | 同左 | 43 → 43 | 20,621 → 21,726（+1,105、1.0536 倍） |
| `R70.24 range` | 6,150 → 6,306（+156、1.0254 倍） | 同左 | 3 → 3 | 2,050 → 2,102（+52、1.0254 倍） |
| `R70.24 doc-checked-lists` | 12,976 → 13,454（+478、1.0368 倍） | 同左 | 5 → 5 | 5,057 → 5,272（+215、1.0425 倍） |
| `R70.24 coefficient` | 12,404 → 13,084（+680、1.0548 倍） | 26,128 → 27,102（+974、1.0373 倍） | 4 → 4 | 6,862 → 7,009（+147、1.0214 倍） |
| `R70.24 width-bounds` | 9,913 → 10,225（+312、1.0315 倍） | 同左 | 8 → 8 | 1,288 → 1,327（+39、1.0303 倍） |

増加した全 15 対で、問い合わせごとの位置・経路・結果・上限・証明書節点数は一致した。採用した葉の枝数、生成した制約と追加した事実の数も一致した。差分のコードでは、捨てる試行で閉じなかった場合に、対象かを確かめる左右の節の読み取りを追加した。対象なら線形式を取り出して上下端を一巡し、そこで閉じられなくても、元の `Cases` に戻る際にその手数を戻さない。この追加分が増加の理由と判断した。たとえば `opaque-wrapper-key` では同じ 55 問い合わせ中、21 件で +6,499、17 件で +817、17 件で差 0 だった。一方、`bounded` には +1 だけの問い合わせが 1 件あり、対象を調べる際の読み取りだけで終わったと分かる。報告には試行ごとの操作の内訳がないため、各増分を上下端の検査だけの手数としては扱わない。

`disequality-10` は、採用した葉の合計と一問い合わせの最大が 100,000 → 27,942、全問い合わせの合計が 200,000 → 27,942、問い合わせの件数が 2 → 1 だった。残りの事実の上下端だけで閉じたため、従来の `Cases` の探索が不要になった。

### R70.24 の 5 点と U04

[既存の採取台本](../r70.24/collect.py)で、修正前後それぞれ 24 入力を 25,000・50,000・100,000・200,000・400,000 の全 5 点で採った。各版 120 回で、採取失敗・未実行は 0 件だった。[全点の手数と判定](u04-debug-points.tsv)

| 入力 | 問い合わせ件数（旧 → 新） | 一問い合わせの最大 steps（旧 → 新） | 判定 |
|---|---:|---:|---|
| `bounded` | 43 → 43 | 20,621 → 21,726（+1,105、1.0536 倍） | 新旧の全 5 点で受理 |
| `range` | 3 → 3 | 2,050 → 2,102（+52、1.0254 倍） | 新旧の全 5 点で受理 |
| `people`、`listget`、`lines`、`skill-csv`、`textkit` | 各 0 → 0 | 問い合わせなし | 新旧の全 5 点で受理 |

実スクリプト 7 本の最大は全 5 点とも 20,621 → 21,726 steps（+5.36%）だった。25,000 を最大使用数で割った余裕は 1.21 → 1.15 倍、既定の 100,000 では 4.85 → 4.60 倍になった。実スクリプトの受理は全点で不変だが、U04 の従来の最大値を修正後の値としては使えない。既定値は変えておらず、修正後の最適化ビルドでの本測定は取りまとめに渡す。

境界の対照では、修正後の `disequality-10` だけが 50,000 以上で新たに受理された。25,000 では新旧とも E0475 だった。修正前には各版内の 100,000 を基準にした受理差はなく、修正後には 25,000 の点だけでこの 1 本が 100,000 より少ない。修正前に受理した入力を、同じ上限の修正後が拒否した例はない。

### 再現と検査

リポジトリの根で `old` と `new` に新旧の実行ファイルを指定する。

```sh
unit=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r70
out=$(mktemp -d)
python3 -B "$unit/r70.e-fix2/compare_steps.py" "$old" "$new" "$out/steps"
python3 -B "$unit/r70.24/collect.py" --bin "$old" --out "$out/u04-old"
python3 -B "$unit/r70.24/collect.py" --bin "$new" --out "$out/u04-new"
```

| 検査 | 終了 | 結果・外側の時間 |
|---|---:|---|
| `compare_steps.py` | 0 | 1,211 対。25.28 秒、欠測を `null` と記す最終形式の再実行は 35.25 秒。変更入力の問い合わせ内訳の指紋は一致 |
| 従来の `compare.py` | 0 | 1,205 対。既存の `p1-interval-changed.json` とバイト単位で一致。35.00 秒 |
| `collect.py`（修正前・後） | 各 0 | 各 120 回。8.14 秒、8.10 秒 |
| `scripts/check.sh --level work --base <HEAD>`、Python の構文・相対リンク・`git diff --check` | 各 0 | 作業水準は dry-run・本実行とも文書だけと分類して自動選択なし。台本の構文と追加したリンクを別に確認 |

最初の比較では、使用法の誤りの JSON に `proofSteps` が存在しないため台本が終了 1 だった（11.05 秒）。会計未取得として扱うように直し、対象を除かずに再実行した。比較台本の変更前に提出した判定比較は、従来どおり不等号の対照 2 件だけで会計を保存する。

変更入力の問い合わせ内訳の JSON は 312,145 バイト（SHA-256 `a286dab051f6a8fc4ce6efbba808436a4abff6b01b94ed02d23d55729e6c2bd4`）。R70.24 の採取器の `summary.json` は修正前 455,601 バイト（`7dd1390b2134aa20fd8a72e0a91b79822d747063fea0f916631356b82740bec3`）、修正後 447,406 バイト（`da962fca14e8ac8a39117721afd6e48b298774345370dc11d02e97a58423ea04`）。これらは大きいため指紋のみを残した。

## 作業末の検査で落ちたゴールデン

基準の HEAD は `a93ed0f836c2ba203a6a82f5dfeddf9d6776552c`。取りまとめが試した `d4cbe43f6ae8b62ea4984edfff52e81cd7be42be` からこの HEAD まで、処理系、ゴールデン、Cargo の構成には差分がなかった。以下は前回と同じ Rust 1.98.1・既定機能の非最適化ビルドでの再現である。

### 診断は消えず、注記の手数が変わった

`refinement-e0481-coefficient-representation.bnt` を変更前の `bffd6c7cc` と取り込み時点の `d4cbe43f6` の実行ファイルに渡した。 `check --report=json` と `check --diagnostics=json` はどちらの版でも終了 2 で、次の 2 件が同じ順に出た。2 件とも診断の本文、符号、主位置、修正案は一致し、差は注記の使用数だけだった。今回の修正後は注記も含めてゴールデンの期待とバイト単位で一致した。[3 版の全診断と問い合わせ](e0481-regression.json)

| 順 | 符号・主位置（3 版共通） | 変更前の注記（使用数 / 上限） | 取り込み時点の注記 | 今回の修正後の注記 |
|---:|---|---:|---:|---:|
| 1 | E0481、4 行 10 列、バイト範囲 `[373, 374)` | 6,202 / 100,000 | 6,542 / 100,000 | 6,202 / 100,000 |
| 2 | E0481、8 行 10 列、バイト範囲 `[555, 556)` | 6,202 / 50,000 | 6,542 / 50,000 | 6,202 / 50,000 |

4 行目は受理されていない。どの版でも値の経路は `refuted`、型の経路は `representation` であり、後者が E0481 の根拠だった。実際、`x = 0, y = -1` は両方の前提を満たすが、結論の `y = 0` を満たさない。

修正前のゴールデンをフィルタ付きで再実行し、Direct の不一致を再現した。実行器は診断の全行を連結して表示するため、`+ actual:` は先頭行にだけ付き、その後には 8 行目の診断も続く。前回の担当の全件ログにもこの不一致があり、通信 10 入力以外の失敗がないとした当初の記録は誤りだった。報告表を訂正した。

### 探索の修正と比較台本

上下端の追加試行が、前提の選言だけでなく、結論 `v = 0` を否定して作った選言にもかかっていた。ここでは上下端の検査で閉じず、元の `Cases` に進むまでの 340 steps が、各 E0481 の注記に残った。追加試行の対象を前提の否定標準形にある線形の選言に絞った。正規化は根の連言の左（前提）をすべて配列に書いた後で右（結論の否定）を書くため、前提の根の番号を使って区別できる。補題から加わる選言も引き続き対象外である。矛盾が見つかったときの証明書、独立検査器、steps の数え方、係数の表現外の扱いは変えていない。F4・K10 の申し送りと 02-05 の反映案もこの範囲にそろえた。

`compare.py` は変更前から全診断の重大度・符号・主位置を配列の順のまま比較しており、件数や順の差を見落とす作りではなかった。 `compare_steps.py` も同じ取得処理を使う。一方、この比較は注記・本文・修正案を対象にしていなかった。両台本に `--full-diagnostics` を足し、診断の全項目を配列の順のまま比較できるようにした。

| 新旧の比較 | 項目 | 差のある対 |
|---|---|---|
| `bffd6c7cc` → 取り込み時点 | 従来の診断項目・判定、1,205 対 | `disequality-10` の受理 1 対 |
| `bffd6c7cc` → 取り込み時点 | 診断の全項目・判定、1,205 対 | 上の 1 対と、E0481 の注記だけが変わった 2 対（ゴールデンと R70.24 `coefficient` は同じ入力） |
| `bffd6c7cc` → 今回の修正後 | 従来の診断項目・判定、1,205 対 | `disequality-10` の受理 1 対 |
| `bffd6c7cc` → 今回の修正後 | 診断の全項目・判定と手数、1,205 対＋`character-transitive` 6 点 | 判定・診断の差は `disequality-10` のみ。他の 3 対は手数だけ増加、`character-transitive` は全点不変。[差のある 4 対](e0481-premise-only-changed.tsv) |

`disequality-10` は修正後も既定の上限で 1 問い合わせ・27,942 steps で受理された。この受理が今回増えたものではない。 `refinement-e0481-coefficient-representation.diag.json` などのゴールデンの期待は書き換えていない。

R70.24 の非最適化ビルドの 5 点も再採取した。実スクリプト 7 本は全点で受理、全 46 問い合わせの最大は各点 20,622 steps だった（初回の修正前 20,621、取り込み時点 21,726）。最適化ビルドの本測定は取りまとめに残す。

同じ Lean 4.34.1 の `surfaceCheck` を使い、修正後の `disequality-10` を `formal-check` で再検査した。終了 0、Rust・Lean とも `accepted`、Lean の交換の状態は `rechecked`。6 問い合わせとも `proved` で、証明書の拒否は 0 件だった。JSON の原本は 67,106 バイト（SHA-256 `4c9daf1d20ee4dd0781ce1cd7785f4b8881bb711819c0df656a72ba8630ad931`）。

比較はリポジトリの根で、`old` に `bffd6c7cc`、`new` に比較する版の実行ファイルを指定して再現する。

```sh
unit=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r70/r70.e-fix2
out=$(mktemp -d)
python3 -B "$unit/compare.py" --full-diagnostics "$old" "$new" "$out/diagnostics"
python3 -B "$unit/compare_steps.py" --full-diagnostics "$old" "$new" "$out/steps"
BENITOITE_GOLDEN_FILTER=refinement-e0481-coefficient-representation \
  cargo test -p benitoite --test golden golden_suite -- --nocapture
```

### 局所の検査

Cargo は `--offline --locked` で実行した（fmt を除く）。ゴールデンの全件はフィルタなしで実行した。

| 検査 | 終了 | 結果・外側の時間 |
|---|---:|---|
| `cargo test -p benitoite --test golden golden_suite -- --nocapture`（フィルタ付き、修正前 → 後） | 101 → 0 | 注記の不一致を再現し、修正後は同じ期待で成功。8.41 秒 → 10.92 秒 |
| `cargo build -p benitoite --all-targets` | 0 | 38.93 秒 |
| `cargo test -p benitoite --lib` | 101 | 2,191 件成功、34 件無視。失敗は上で挙げた既知の通信 6 件のみ。113.92 秒 |
| `cargo test -p benitoite --no-fail-fast --test golden --test cli_process --test random_programs -- --nocapture` | 101 | ゴールデン 940 入力のうち、失敗は上で挙げた既知の通信 10 入力のみ。通信以外の失敗は **0 件**。CLI 72 件、無作為の入力を含む統合試験 7 件は全件成功。全体で 141.43 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 8.11 秒 |
| `cargo fmt --all -- --check` | 0 | 4.35 秒 |
| `scripts/check.sh --level work --base <HEAD> --only source_rules,skill_generated,spec_tally` | 0 | 実装規約、同梱 Skill の生成物、仕様カバレッジ。0.89 秒 |
| `compare.py` の新旧比較、診断の全項目付き比較、`compare_steps.py --full-diagnostics` | 各 0 | 1,205 対または 1,211 対。最長 52.54 秒 |
| R70.24 の `collect.py` | 0 | 修正後 120 回、採取失敗・未実行 0 件。8.73 秒 |
| `disequality-10` の `formal-check` | 0 | 修正後も Lean の実入口で受理。6.37 秒 |

`random_differential` は 300 件・反例 0、55.39 秒で 180 秒の制限内だった。統合検査のログは 22,104 バイト（SHA-256 `0b5690e2d78dba8649677feb9fb8ae1b4a648b8c139a51b11d9dad4fc3c0e9ed`）、全 lib のログは 204,342 バイト（`2cd53f5a59843c66f052c137949f60284248beb0e26ac44b97c696ae3211f0b6`）。Python の構文、追加の相対リンク、`git diff --check`、ゴールデンの期待に差分がないことも確認した。20 分を超えたコマンドはなかった。

## 最終版の formal-check（取りまとめ、2026-11-28）

[再採取の手順](formal-check-interval-final-replay.md)に従い、mpgz690edgew で最終版 `53d7fb9338e92a717e44ed5c7b18cdc3179df5ba`（未コミットのソース差分なし）を採った。`lake build surfaceCheck` は終了 0（2,121 秒。最終版では差分が無く 0 秒）、`cargo build --offline --locked -p benitoite --bin benitoite --features formal-exchange` は終了 0、`benitoite formal-check disequality-10.bnt --lean-bin formal/.lake/build/bin/surfaceCheck` は終了 0（3 秒）。Rust・Lean とも `accepted`、終端の `result.ok: true`、交換の段は `rechecked`、6 問い合わせとも `proved`（各 27,937 operations、`productionLimit` 100,000、`comparisonLimit` 1,000,000）、証明書の拒否・製品の上限の超過・比較の上限の超過はいずれも 0 件。要約は [formal-check-interval-final-summary.json](formal-check-interval-final-summary.json)（原本 67,106 バイト、SHA-256 `497f960fd6d260762df6bd244f2114dcf08e072f07c49d6fa95b384400c6baf0`）に固定した。原本は別機の作業の置き場に置き、写していない。
