# R10b.28c 定数の連鎖の確保の退行 — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `a2ea3386e4fb7941292a9f6211b95179f1e89800`（枝 `m014/r10b.28c`）。
- 変更したファイル（`git diff --stat` は 3 ファイル、+75 / −14）:

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/consts.rs` | 定数の値の流れを、宣言の型と値の型のどちらにも篩が無いと確定しているときは義務を作らずに `Constraint::Flow` だけにする（`generate::flow_without_obligation`）。型変数が残る流れと、宣言の型が篩を持つ流れは従来どおり義務を作る。 |
| `crates/benitoite/src/typeck/context.rs` | `value_contexts` と `constraints` の最初の確保を 1 節にした（`reserve_exact(1)`）。義務の文脈を節の写しの列にせず、節への参照の列として絞る（`obligation_context_refs`）。 |
| `crates/benitoite/src/typeck/generate.rs` | `flow_without_obligation` を足した。`add_refine_obligation_value` が義務を `refine_obligations` だけに積み、解く段の制約の列へ写し（`Constraint::Refine`）を積まないようにした。 |

試験は変えていない。`tests/call_allocations.rs` の上限も変えていない。計測用に写した
`tmp_alloc_scale.rs` は作業の最後に `tests/` から消した（コミットの対象にしない）。

## 2. 実装の概要

1. **定数の値の流れ**（`consts.rs`）: a7fccee は定数ごとに値の文脈（`push_value_context`）と
   篩の義務を作った。解く段の後の選別（`finish_refine_obligations`）は、出どころと行き先の
   どちらにも篩が無い義務を判定せずに捨てる。宣言の型は `Ty` から作るので型変数を含まず、
   値の型も解けた後でなければ篩の有無が決まらない。両側が確定して篩を持たない流れは、
   値の項も義務も作らず、値の流れ（`Constraint::Flow`）だけを置く。行き先だけを理由に
   除かない（P4）。`const c: Integer{v | 0 < v} = 0` のような篩を持つ宣言の型は義務を残し、
   E0474 で断る（`typeck::tests::refine_check::refined_constant_is_decided` が通る）。
2. **義務の制約への写し**（`generate.rs`）: 解く段は `Constraint::Refine` を解かず、
   捨てずに持ち回るだけだった。義務は `refine_obligations` が持つので、制約の列への写しは
   判定に使われない。写しを積むと、解く段が制約の列を取り出して戻す巡ごとに、義務の数だけ
   大きい列を確保し直す。写しを積まないようにした（`records.rs` の同じ写しは触っていない）。
3. **文脈と制約の最初の確保**（`context.rs`）: 定数の値のように節・制約を一つだけ作る本体で、
   `Vec` の最初の確保が四つ分にならないようにした。受理は変えない。
4. **義務の文脈の絞り方**（`context.rs`）: 鎖の全体を `ValueCtxEntry` の写しにすると、
   本体の長さと義務の数の積になる。鎖を節への参照の列として辿り、残す節だけを写すように
   した。絞り方（残す節の条件と順序）は変えていない。

## 3. 完了条件の確かめ

### 3.1 `cargo test -p benitoite --test call_allocations` の 3 件（二回目で満たした）

二回目の作業（第8節）で 3 件とも通った。上限（`tests/call_allocations.rs` の
`256 * 1024 * 1024` = 268,435,456 バイト）は変えていない。

- 全体（`cargo test -p benitoite --test call_allocations -- --nocapture`）:
  `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 15.99s`。
- 出力の行:
  - `ordinary_calls_and_returns_allocate_only_for_capacity_growth`: `fib(18): 59 allocations; fib(22): 59 allocations` / `ok`
  - `long_constant_chain_has_bounded_check_allocations`: `20000 constants: 14.01752525s, 507611366 allocated bytes` / `ok`
  - `repeated_constant_diagnostics_share_bounded_origin_work`: `5000 constants, 1000 diagnostics: 1.404873709s, 267750008 allocated bytes` / `ok`。
    上限との差は 685,448 バイト。R10a の前の値（266,487,778 バイト）は 1,262,230 バイト上回る（目標には届いていない）。

一回目の状態（`02f917d83`）では、繰り返しの診断の試験が 353,789,842 バイトで上限を
85,354,386 バイト上回って落ちていた。原因の内訳と直し方は第8節に書く。この節の残りは
一回目の記録として残す。

| 試験（一回目の状態） | 出力の行 |
|---|---|
| `ordinary_calls_and_returns_allocate_only_for_capacity_growth` | `fib(18): 59 allocations; fib(22): 59 allocations` / `test result: ok` |
| `long_constant_chain_has_bounded_check_allocations` | `20000 constants: 8.849603125s, 526472793 allocated bytes` / `test result: ok` |
| `repeated_constant_diagnostics_share_bounded_origin_work` | `5000 constants, 1000 diagnostics: 1.451706917s, 353789842 allocated bytes` / `repeated origin traversal regression: 353789842` / `test result: FAILED` |

- 取り込み前（B_WORK `a2ea3386e`）の同じ試験の値: 繰り返しの診断 410,354,878 バイト、
  長い連鎖 740,896,049 バイト。

### 3.2 2,500・5,000・10,000・20,000 個の連鎖の確保と時間

`<repo>/docs/…/r10b/r10b.28c/tmp_alloc_scale.rs` を `crates/benitoite/tests/` に写し、
`SCALE_N` で一つの個数を選ぶようにして、それぞれ別のプロセスで計測した。取り込み前の値は
B_WORK の 3 ファイルを一時に戻して同じ試験で計測した。計測の後、一時の試験は消した。

| 定数の数 | 取り込み前の確保（バイト） | 一回目の確保（バイト） | 二回目の確保（バイト） | 取り込み前の時間 | 一回目の時間 | 二回目の時間 |
|---:|---:|---:|---:|---:|---:|---:|
| 2,500 | 142,047,057 | 115,293,801 | 111,412,374 | 1.235 s | 0.724 s | 0.669 s |
| 5,000 | 231,989,713 | 178,426,457 | 172,405,030 | 1.590 s | 1.206 s | 1.154 s |
| 10,000 | 412,047,753 | 304,864,497 | 294,563,070 | 3.281 s | 2.880 s | 2.799 s |
| 20,000 | 740,896,049 | 526,472,793 | 507,611,366 | 9.142 s | 8.911 s | 9.519 s |

確保は 4 点で取り込み前の 22〜31% 減、一回目からさらに 3〜4% 減った。時間は取り込み前と
同じ程度である（並行して走る R10b.30 の作業の負荷で計測のたびに動くので、同じ負荷の時に
取り込み前と各版を続けて測った値を載せた。二回目の 20,000 個は同じ負荷の時に測り直した
値で、他の 3 点は負荷の低い時に測った）。定数の数の二乗に近い時間の伸びは R10a より前から
ある別の問題で、この単位では扱わない（units.md R10b.28c の末尾）。

### 3.3 定数の篩型と探りの結果を変えないこと

| 対象 | 実行したコマンド | 出力の行 |
|---|---|---|
| R10b.23 の試験 | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::refined_constant_is_decided` | `test typeck::tests::refine_check::refined_constant_is_decided ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1939 filtered out; finished in 0.23s` |
| 篩の型検査の試験の全体 | `cargo test -p benitoite --lib typeck::tests::refine_check::` | `test result: ok. 124 passed; 0 failed; 0 ignored; 0 measured; 1816 filtered out; finished in 16.83s` |
| 既存の篩の試験 | `cargo test -p benitoite --lib typeck::tests::refinement::` | `test result: ok. 108 passed; 0 failed; 0 ignored; 0 measured; 1832 filtered out; finished in 12.77s` |
| lib の試験の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1908 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 146.10s` |
| 探り（`rv-c-probes`・`rv-c2-probes`・`rv-c3-probes`・`rv-d-probes`・`rv-d2-probes`・`r10b.24/probes`〜`r10b.29/probes`・`r10b.28a/probes`。`Lib/` の下を除く 1,136 本） | 取り込み前とこの版の debug の実行ファイルで `check` し、終了状態と最初の診断の符号を比べた（`<tmp>/compare_probes.sh`） | `count=1136 diffs=0` |
| 反例の台本 | `bash <repo>/docs/…/r10b/sweep/run.sh <repo>/target/debug/benitoite` | `column=now` / `misses=0` |

`r10b.28b/probes/` は存在しない（`ls` で確認）。探りは上のディレクトリだけで比べた。

## 4. test-audit の作成時の関門

試験は加えていない。この単位が守る既存の試験について四つに答える。

1. **守る観察可能な振る舞い**: `long_constant_chain_has_bounded_check_allocations` は、
   2 万個の定数の連鎖を型検査するときの確保の上限（性能の関門。設計書 07-02）を守る。
   `repeated_constant_diagnostics_share_bounded_origin_work` は、同じ由来を持つ 1,000 件の
   診断が連鎖全体の走査を繰り返さないことを総確保で守る。
   `typeck::tests::refine_check::refined_constant_is_decided` は、定数の宣言の型の篩を
   値について判定すること（受理・E0474・使う位置の型）を守る。
2. **どんな現実的な退行で落ちるか**: 宣言の型が篩を持たない定数にも義務と判定の仕組みを
   通す退行（a7fccee の形）で、長い連鎖の確保が上限を超える。篩を持つ定数の義務まで
   省く退行では、`= 0` の E0474 が消えて `refined_constant_is_decided` が落ちる。
   由来の走査を診断ごとに繰り返す退行では、繰り返しの診断の試験が落ちる。
3. **既存の試験がその失敗を捕まえない理由**: 型検査の確保を定数の連鎖の長さで測る試験は
   ほかに無い。意味の側（受理と E0474）は `refine_check` の試験が持ち、この単位の変更の
   前後で通ることを確かめた。
4. **本番のコードに要る差し込み口**: 無い。`flow_without_obligation` と
   `obligation_context_refs` は非公開で、公開の範囲を広げていない。試験のためだけの
   フラグ・引数・大域の値は足していない。

## 5. 共通の指示の 9 の grep

```text
$ git diff a2ea3386e4fb7941292a9f6211b95179f1e89800 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（一致なし。終了 1）
```

## 6. 局所の検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 25.05s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 11.67s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0。途中の差は `cargo fmt --all` で直した） |
| 途中の検査 | `cargo test -p benitoite --test call_allocations`（全体） | `test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.20s`（3.1 のとおり） |
| 途中の検査 | `cargo test -p benitoite --lib typeck::consts` | `test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 1928 filtered out; finished in 1.59s` |

## 7. 計画からのずれと申し送り

1. **完了条件 1 は二回目で満たした**。一回目は 353,789,842 バイトで未達だった。
   二回目は 267,750,008 バイトで上限を 685,448 バイト下回る（第8節）。R10a の前の
   266,487,778 バイトは 1,262,230 バイト上回る（目標には届いていない）。
2. **試して戻したこと**: 行き先に篩が無く、出どころの篩がスロットの関係 `R(a, t)` だけで
   芯が行き先と等しい義務の判定を省く案を試した。確保は 312,369,406 バイトまで下がったが、
   `typeck::tests::refine_check` の 5 件が、出力の義務の一覧から `CallArg` の判定が
   消えることで落ちた。出力を変えずに確保だけを減らせないので戻した。
3. **`Constraint::Refine` の写しを積まない変更**は、解く段がその制約を解かない（持ち回る
   だけ）ことを確かめて入れた。この試験の確保はほぼ変わらないが、義務の多い本体で解く段が
   制約の列を確保し直す費用を減らす。`records.rs` の同じ写しは触っていない（触るファイルの
   外）。取り込みの前に、`records.rs` の写しも同じ理由で外せるかを見てほしい。
4. **探りの範囲**: `r10b.28b/probes/` は無い。比べたのは 1,136 本で、`.28b` の結果が数えた
   711 本より多い（`Lib/` 以外の全ての `.bnt` を数えたため）。差は 0。
5. **時間**: 並行して走る R10b.30 の作業（`../Benitoite-r10b`）の負荷で、同じ版でも計測の
   時間が動く。確保は決定的なので、完了条件の判断は確保で行った。20,000 個の連鎖の時間は、
   同じ負荷の時に取り込み前と続けて測ると 9.14 秒と 8.91 秒で、退行は無い。
6. **二乗の時間**: 定数の連鎖の時間が定数の数に対して二乗に近く伸びることは R10a より前から
   ある別の問題で、この単位では扱っていない（units.md の指示どおり）。

## 8. 二回目: 繰り返しの診断の試験の確保

### 8.1 基準と変えたファイル

- 基準のコミット: `02f917d83d35ad5e9d4afde43f902cb5425dd9a4`（一回目。一回目の結果は第1〜7節）。
- 変更したファイル（`git diff --stat` は 7 ファイル、+274 / −61）:

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/calls.rs` | 署名に篩も依存も無く、引数が確定して篩を持たず、局所・構成子の値の候補も無い呼び出しでは、篩の検査だけのための値の文脈の節・スロットの関係・義務・結果の待ちを作らない（`refinement_free`）。呼び出しの引数ベクトルの確保を実際の数にし、名前の重複の検査・占有の表・`positions` の写しを小さくした。 |
| `crates/benitoite/src/typeck/solve/provenance.rs` | 由来の記録を、型変数も誤りも含まない組で省く。関数型どうしの組は、型変数を含む引数・結果・失敗型だけを辿る。`record_use` を写しではなく移動にした。 |
| `crates/benitoite/src/typeck/context.rs` | 標準ライブラリの本体の由来の記録を省く（`Solver::skip_provenance`）。`call_plans` を出力へ写すときに複製しない。 |
| `crates/benitoite/src/typeck/body_map.rs` | `BodyNodeMap::take_entries` を足した（出力へ写すときに値の複製を要さない）。 |
| `crates/benitoite/src/typeck/solve.rs` | `Solver::skip_provenance` の欄。`record_use` の呼び出しを所有の移動にした。 |
| `crates/benitoite/src/typeck/generate.rs` | 失敗の行も未確定の行も持たない効果を `source_effects` に積まない。`_` の束縛の `record_binding` を省く。 |
| `crates/benitoite/src/typeck/records.rs` | `Constraint::Refine` の写しを積まない（解く段は読まない）。 |

### 8.2 内訳の測定

`repeated_constant_diagnostics_share_bounded_origin_work` の確保を、経路を一時に止めて
測った。値はすべてバイト。状態が違う測定は、その状態を括弧に書く。

| 止めた経路 | 止める前 | 止めた後 | 差 |
|---|---:|---:|---:|
| 呼び出しの引数の義務（`calls.rs` の `argument_flow_value` が `refine_obligations` へ積む） | 353,789,842 | 280,702,678 | −73,087,164 |
| 上の状態で `record_use` を止める | 280,702,678 | 274,804,157 | −5,898,521 |
| 上の状態で `record_provenance` を止める | 280,702,678 | 275,120,265 | −5,582,413 |
| 上の状態で両方を止める | 280,702,678 | 269,221,744 | −11,480,934 |
| 標準ライブラリの本体の由来（`skip_provenance`。二回目の途中の状態） | 274,780,153 | 272,828,168 | −1,951,985 |
| `_` の束縛の `record_binding`（二回目の途中の状態） | 272,828,168 | 271,953,472 | −874,696 |
| 関数型の由来の外形の写し（`record_provenance` の初期化。途中の状態） | 269,724,896 | 268,778,896 | −946,000 |
| 引数の候補・待ちの節・名前の重複の表（途中の状態） | 268,778,896 | 268,508,224 | −270,672 |
| 占有の表・`call_plans` の写し（途中の状態） | 268,508,224 | 268,469,688 | −38,536 |
| `positions` の写し（途中の状態） | 268,469,688 | 268,461,824 | −7,864 |
| 署名に篩の無い呼び出しのリテラルの候補（途中の状態） | 268,461,824 | 268,445,824 | −16,000 |
| 引数と `positions` の最初の確保（途中の状態） | 268,445,824 | 267,750,008 | −695,816 |

このほか、呼び出しの値の文脈の節・`call_contexts`・`call_results` を止めると
272,779,873 バイトまで下がった（引数の義務を止めた状態で、値の文脈と結果の写しを
全部止めたとき）。内訳の主なものは、呼び出しの引数の義務（約 73 MB）と、由来の記録
（約 11.5 MB）である。

### 8.3 直し方と、判定の結果を変えないと言える理由

1. **篩を使わない呼び出し**（`calls.rs`）: 次のすべてを満たす呼び出しは
   `refinement_free` とする。(a) 呼ばれる側の署名（引数・結果・失敗型）に篩が無い
   （依存は引数の値を読む篩の中にだけ現れるので、篩の有無で判定できる）、(b) 部分適用・
   パイプの挿入・構成子の直接呼び出し・範囲の具体化でない、(c) すべての引数の型が解けて
   いて誤りを含まず篩を持たない、(d) 引数の値の候補が、関係 `R(a, t)` を他の義務が
   読む形（局所・構成子の値など）でない。
   (a)〜(c) で、引数の流れ（`Constraint::Flow`）は従来どおり積み、型の検査は変えない。
   義務・スロットの関係・値の文脈の節・結果の待ちだけを作らない。作らなかった義務は、
   解いた後の選別が「行き先に篩が無く、出どころの篩も無い」として判定せずに捨てる
   ものと同じで、受理と拒否は変わらない。(d) は `owner_constructor_order_is_preserved` が
   局所の引数の関係 `R(a, t)` を読むためで、局所・構成子の値の引数がある呼び出しは
   従来どおり関係と義務を作る。このため、**この版では篩を使わない呼び出しのうち、
   リテラルまたは値の無い引数だけのものの `refine_obligations` の `CallArg` の判定が
   出なくなる**（判定の受理・拒否と、利用者向けの診断は変わらない。`cargo test --lib` の
   全件と探り・ゴールデンで確かめた）。
2. **由来の記録**（`solve/provenance.rs`）: 型変数も誤りも含まない組は、`uses_marked` が
   偽になり `known_mismatch` も真にならないので、記録しても診断に使われない。関数型
   どうしの組は、型変数を含む引数・結果・失敗型だけを積む（関数型そのものは値を持たない
   ので、外形を写しても記録は増えない）。`record_use` は写しをやめて値を移動する。
   標準ライブラリの本体（prelude・stdlib）の由来は、その本体の中の診断にしか使わない
   ので記録しない（利用者の本体の `Solver` は別であり、影響しない）。`_` の束縛は
   利用者に見える名前を持たないので `record_binding` を省く。
3. **小さな確保**: 引数と `positions` の `Vec` を実際の個数で確保し、名前の重複の検査を
   少ない個数では集合を作らずに行い、占有の表を 4 個まで固定の配列に置き、`call_plans`
   と `positions` を出力へ複製せずに移す。どれも中身は同じである。
4. **`Constraint::Refine` の写し**（`records.rs`）: 解く段はこの制約を解かず、持ち回る
   だけである（`grep` で確かめた）。義務は `refine_obligations` が持つので、写しを
   積まない。
5. **`source_effects`**（`generate.rs`）: 失敗の行も未確定の行も持たない効果は、
   `check_single_failures` が読まない。定数の本体のような固定の空の効果で、式ごとの
   写しを積まない。
6. **一回目の `reserve_exact(1)`**（`context.rs`）: 効果を測った。二つを戻すと、
   繰り返しの診断の試験は 274,887,912 バイト（上限を超える）になり、20,000 個の連鎖は
   536,355,286 バイト（戻す前は 507,611,366）になった。効果が大きいので残した。
7. **変えないことの確認**: `cargo test -p benitoite --lib` の全 1,908 件（32 件は無視）、
   `typeck::tests::refine_check::` の 124 件、`typeck::tests::refinement::` の 108 件、
   `golden`・`desugar_export`・`coverage_export`・`scoped_calls` が通る。1,136 本の探りは
   `02f917d83` の実行ファイルと終了状態・最初の診断の符号がすべて同じ（`diffs=0`）。
   反例の台本は `misses=0`。

### 8.4 完了条件と検査

| 検査 | 実行したコマンド | 出力の行 |
|---|---|---|
| 完了条件（3 件） | `cargo test -p benitoite --test call_allocations -- --nocapture` | `20000 constants: 14.01752525s, 507611366 allocated bytes` / `5000 constants, 1000 diagnostics: 1.404873709s, 267750008 allocated bytes` / `fib(18): 59 allocations; fib(22): 59 allocations` / `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 15.99s` |
| lib の全件 | `cargo test -p benitoite --lib` | `test result: ok. 1908 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 91.45s` |
| 篩の型検査 | `cargo test -p benitoite --lib typeck::tests::refine_check::` | `test result: ok. 124 passed; 0 failed; 0 ignored; 0 measured; 1816 filtered out; finished in 7.55s` |
| 既存の篩 | `cargo test -p benitoite --lib typeck::tests::refinement::` | `test result: ok. 108 passed; 0 failed; 0 ignored; 0 measured; 1832 filtered out; finished in 5.34s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 67.45s` |
| 脱糖の交換 | `cargo test -p benitoite --test desugar_export` | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.88s` |
| 網羅性の交換 | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.09s` |
| scope の呼び出し | `cargo test -p benitoite --test scoped_calls` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.13s` |
| 探り | `<tmp>/compare_probes.sh`（`02f917d83` の実行ファイルとこの版） | `count=1136 diffs=0` |
| 反例の台本 | `bash <repo>/docs/…/r10b/sweep/run.sh <repo>/target/debug/benitoite` | `column=now` / `misses=0` |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 9.72s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.17s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0） |
| 共通の指示の 9 の grep | `git diff a2ea3386e4fb7941292a9f6211b95179f1e89800 -- crates/benitoite/src \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b\|equal\()'` | 一致なし（終了 1） |

### 8.5 計画からのずれと申し送り

1. **`refine_obligations` の出力が変わる場合がある**（8.3 の 1）。篩を使わない呼び出しの
   うち、リテラルまたは値の無い引数だけのものは、`CallArg` の義務を記録しない。
   受理・拒否と利用者向けの診断は変えず、`cargo test --lib` の全件・探り・ゴールデンで
   確かめた。局所・構成子の値の引数がある呼び出し（`owner_constructor_order_is_preserved`
   が読む形）は従来どおり記録する。出力の一覧を読む別の道具がこの差を気にするなら、
   取りまとめの判断が要る。
2. **標準ライブラリの本体の由来を記録しない**（8.3 の 2）。標準ライブラリの中で型の誤りが
   起きたときの「使う組」の回復の診断だけが変わり得る。標準ライブラリは固定で、いまの
   全検査（lib・ゴールデン・探り）は通る。
3. **R10a の前の値には届いていない**。二回目は 267,750,008 バイトで、上限
   268,435,456 バイトは 685,448 バイト下回るが、R10a の前の 266,487,778 バイトは
   1,262,230 バイト上回る。残りは呼び出しの型検査の基礎の費用（`solve` の約 24 MB/本体と
   生成・検査の確保）にあり、この単位の範囲ではこれ以上は減らしていない。
4. `r10b.28b/probes/` は無い。探りは 1,136 本（`Lib/` の下を除く）で比べた。
5. 時間は並行する R10b.30 の作業の負荷で動く。確保は決定的なので、判断は確保で行った。
   二回目の 20,000 個の連鎖の時間は 9.52 秒（取り込み前 9.14 秒、一回目 8.91 秒）で、
   ほぼ同じである。

## 取りまとめの確かめ（2026-11-16）

- 一回目の後、取りまとめは `repeated_constant_diagnostics_share_bounded_origin_work` の確保を、san_benito の取り込みの点ごとに測った。各点の試験の本文をそのまま使った。

| 点 | 内容 | 確保（バイト） |
|---|---|---:|
| `d45496400` | R10a の段末の処置の前 | 266,487,778（通る） |
| `e6d61133f` | R10a の段末の処置 | 315,688,194 |
| `cbab0bdff` | R10b.14 | 320,816,762 |
| `a32267da5` | R10b.23 | 323,216,786 |
| `a838ae6c6` | R10b.15（引数・要素・欄の値とスロットの関係） | 360,992,046 |
| `395af3fdf` | R10b.15L（注釈の無い束縛と値の関係） | 375,119,046 |
| `ece0e6fb0` | R10b.16b（篩付きの呼び出しの結果の待ち） | 385,215,462 |
| `517192433` | 群 C の終わり | 394,741,385 |
| `686979785` | R10b.20b | 405,452,578 |
| `b608dc095` | R10b.28b | 410,354,878 |
| `02f917d83` | この単位の一回目 | 353,789,842 |
| `652b70550` | この単位の二回目 | 267,750,008（通る） |

- この表をもとに、触ってよいファイルを `typeck/` の全体へ広げて、二回目を頼んだ（第8節）。この試験の入力は篩を一つも書かない。篩を書かないプログラムが篩の検査のために確保する分を、署名と引数に篩の無い呼び出しで作らないようにした。
- 受理を変えない単位である。探りは次の三つで確かめた。
  - 群 C・D のレビューの探りと .24〜.29・.28a の探り、計 1,136 本を .28b の版（`b608dc095`）とこの版で比べた。終了状態と最初の誤りの符号は全て同じである。
  - 総称の関数と篩の行き先を組み合わせた取りまとめの探り 11 本（[probes/](probes/) の `c-h*`）を比べた。全て同じ結果（E0474）である。
    - `idT(5)` を篩付きの行き先へ流す形、篩付きの引数の関数を総称の高階関数へ渡す形、篩付きのラムダを渡す形を含む。
    - `c-h01`・`c-h03`・`c-h04`（正のリテラルを `idT` に通して篩付きの行き先へ）は、Lean の実入口なら型引数を行き先から決めて受理すると見られる。.28b でも断っていたので、この単位の変化ではない。Lean より狭い点として .39 の一覧へ回す。
  - 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 第8.5節の 1（`refine_obligations` の出力の変化）を確かめた。型検査の出力の `refine_obligations` を読むのは型検査の中の試験だけで、交換の書き出し・道具・CLI は読まない。省いた義務は、行き先に篩が無く、出どころの篩が引数のスロットの関係だけのものである。判定は自明な証明になる。受理と診断は変わらない。
- 上限との差は 685,448 バイトで、R10a の前（約 1.9 MB）より小さい。確保は決定的なので試験は揺れない。ただし、後の単位が呼び出しの型検査の確保を少し増やすだけで落ちる。そのため、群 E 以降の各単位の work に `--test call_allocations` を加える。
- 定数の連鎖の時間が定数の数のほぼ二乗で伸びること（2 万個で約 9 秒）は、R10a より前からの別の問題で、この単位では扱っていない。docs/todo の TODO-028 の子にするかは、段の終わりに取りまとめが決める。
- 作業末の work（二回目の後）
  - コマンド: `scripts/check.sh --level work --base a2ea3386e4fb7941292a9f6211b95179f1e89800 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test` に `--test call_allocations` を加えたもの
  - 結果: 終了 0、約 8 分、lib 1,908 件（ignored 32）、`call_allocations` 3 件
