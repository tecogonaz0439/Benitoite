# R10b.34b 演算の結果を束縛した値の退行の処置

## 1. 基準と変えたファイル

- 基準（`B_WORK`）: `8b25defd9da55e28a8a8fcd0a0a6709906129b8f`（R10b.34a の取り込みの後）。
- 変えたファイル:
  - `crates/benitoite/src/typeck/solve.rs`（本体）
  - `crates/benitoite/src/typeck/tests/refine_check.rs`（完了条件の試験）
  - `crates/benitoite/testdata/types/operator_result_bindings_run.bnt`（新規）
  - `crates/benitoite/testdata/types/operator_result_bindings_run.exit`（新規）
  - `crates/benitoite/testdata/types/operator_result_bindings_run.mode`（新規）
  - `crates/benitoite/testdata/types/operator_result_bindings_run.stdout`（新規）
- `src/typeck/generate.rs` は変えていない。原因は生成された型ではなく、解く段が宣言の流れを束縛の等号より先に解いていたことであった。
- 公開の signature・構成子・関数の引数と戻り値は変えていない。`expected.tsv` は変えていない。

## 2. 原因と直し

### 2.1 原因

`.30` で `x + 1`・`x < 1`・`-x` の結果に L-R10b.b の関係の篩が付くようになった。注釈の無い `bind y <- x + 1` では、束縛の変数の型を右辺の型と結ぶ等号（`ReasonKind::Pattern`）が通常の制約として積まれ、その後に `return y`・`bind z: Integer <- y` などの宣言の流れが積まれる。

解く段は、宣言の流れ（`Priority::Declared`）を通常の制約より先に解いていた。`return y` が先に `y` を `Integer`（基の型）へ結び、その後の束縛の等号が `Integer{value | value = x + 1}` と `Integer` を比べて E0401 になっていた。両側とも表示は `Integer` なので、診断は `expected Integer, found Integer` と注記 `the refinement of this value depends on a call argument and is not shown` になった。`if y > 0` の E0405 は、この束縛の等号の失敗が `y` を誤りの型にした連鎖である。

Lean の `S/Rules.lean` の `E_Let` は、右辺の型で名前を文脈へ足してから本体を型付ける。束縛の等号が宣言の流れより後になる順序は Lean と逆であった。

### 2.2 直し

型を生成する時点では変えない（比較の関係を付ける条件と、既存の合流・呼び出しの順序を動かさない）。解く段の分類で、次を行う。

- 名前のパターンの等号（`ReasonKind::Pattern`）のうち、照合する型の頂上が生成の時点で篩型（`ITy::Refined`）のものを集め、束縛する変数（`found` の側）を `pattern_bindings` にする。
- 宣言の優先度の `Flow`・`Equal` がその変数を直接持つときは、`declared` ではなく `awaiting_calls` へ回す。これで束縛の等号と通常の制約を先に解き、`return`・注釈の流れを後に解く。
- 合流や呼び出しの結果に篩が埋まっている形（`List[?]` の要素、名前付きの呼び出しの結果など）は、この印の対象にしない。既存の `pending_join`・`awaiting_calls` の順序に任せる。これにより `.30` の `c5` と `.28` の探りの結果を変えない。
- 篩型の束縛が一つも無い本体では表を作らない。`BTreeSet` は最初の挿入まで確保しない。篩を書かないプログラムの確保を増やさない。

## 3. 完了条件の確かめ

各コマンドは `<repo>` の根で実行した。

### 3.1 `typeck::tests::refine_check::operator_result_bindings_flow_to_base_types`

```
cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_result_bindings_flow_to_base_types
```

```
test typeck::tests::refine_check::operator_result_bindings_flow_to_base_types ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1964 filtered out; finished in 1.24s
```

試験の行は次のとおりである。Lean の `E_Let`・`E_Binary`・`E_Neg`・`E_ReturnTail`・`Ty.LeQ` と `.20a` の位置ごとの規則で期待を決めた。

| 行 | 入力 | 期待 |
|---|---|---|
| add return | `bind y <- x + 1` の後 `return y`（戻り値 `Integer`） | 受理 |
| literal return | `bind y <- 1 + 2` の後 `return y` | 受理 |
| annotated bind | `bind y <- x + 1` の後 `bind z: Integer <- y` | 受理 |
| if condition | `bind y <- x + 1` の後 `if y > 0 then return y` | 受理 |
| comparison return | `bind y <- x < 1` の後 `return y`（`Boolean`） | 受理 |
| negate return | `bind y <- -x` の後 `return y` | 受理 |
| two operands | `bind y <- x + z` の後 `return y` | 受理 |
| named argument | `return g(n: y)` | 受理 |
| list element | `return [y]` | 受理 |
| record field | `return P(a: y)` | 受理 |
| multiply | `bind w <- y * 2` の後 `return w` | 受理 |
| direct result | `return x + 1` | 受理 |
| logic | 比較の `Boolean` を `and`・`or`・`not` へ渡す形 | 受理 |
| interpolation | `"${y}"` | 受理 |
| pipe left | `y \|> g(n: _)` | 受理 |
| match subject | `match y with case 0 -> 0 case _ -> y` | 受理 |
| contravariant parameter | `function(x: Integer{v \| 0 < v}) -> Integer` を `function(x: Integer) -> Integer` の引数の位置へ渡す | E0474 |
| invariant argument | `Reference[Integer{v \| v = y}]` を `Reference[Integer]` へ渡す | E0401 |

この試験は基準のコミットでは不合格になることを確かめた。基準のソースを `git archive` で `<tmp>/base` へ取り、同じ試験を足して実行すると、`accept add return` が E0401（注記 `the refinement of this value depends on a call argument and is not shown`）で失敗した。直した後の `<repo>` では通る。

### 3.2 新しい golden

```
cargo test -p benitoite --test golden
```

```
test testdata_components_match_their_text ... ok
test golden_suite ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 65.58s
```

新しいケースが選ばれることも確かめた。

```
BENITOITE_GOLDEN_FILTER=operator_result_bindings_run cargo test -p benitoite --test golden -- --nocapture
```

```
BENITOITE_GOLDEN_FILTER="operator_result_bindings_run"
golden: 1 cases; differential (golden run and bench): 1 matched
check mode core IR: 0 matched
gc-stress excluded: 0
formatter properties: 1 checked, 0 excluded
test golden_suite ... ok
```

`crates/benitoite/testdata/types/operator_result_bindings_run.bnt` は、篩を書かない演算の束縛の形（加算・リテラルの加算・注釈付きの束縛・比較と `and`・負号・二被演算子・名前付き引数・リスト・record・パイプ・補間・match の対象）を並べ、`run` の標準出力を `.stdout` に持つ。出力は `2, 3, 5, -2, 2, 0, 3, 4, 1, 7, 8, 9, 10, 1` である。

### 3.3 c-r01〜c-r12

`crates/benitoite/testdata` ではなく `<変更>/r10b/r10b.34b/probes/` の 12 本を、直した `<repo>` の `target/debug/benitoite check` で実行した。

| 入力 | 終了状態 | 符号 | .29 の版との関係 |
|---|---|---|---|
| c-r01 | 0 | - | 受理に戻った |
| c-r02 | 0 | - | 受理のまま |
| c-r03 | 0 | - | 受理に戻った |
| c-r04 | 0 | - | 受理のまま |
| c-r05 | 0 | - | 受理に戻った |
| c-r06 | 0 | - | 受理に戻った |
| c-r07 | 0 | - | 受理に戻った |
| c-r08 | 0 | - | 受理に戻った |
| c-r09 | 0 | - | 受理のまま |
| c-r10 | 0 | - | 受理のまま |
| c-r11 | 2 | E0416 | .29 の版と同じ（診断を変えない） |
| c-r12 | 0 | - | 受理に戻った |

### 3.4 取り込み前の版との探りの比較

基準のソースを `git archive 8b25def...` で `<tmp>/base` へ取り、基準の実行ファイルを作った。

```
git archive 8b25defd9da55e28a8a8fcd0a0a6709906129b8f | tar -x -C <tmp>/base
cd <tmp>/base && CARGO_TARGET_DIR=<tmp>/base-target cargo build -p benitoite
```

`r10b/r10b.*/probes/*.bnt` と `r10b/rv-*-probes/*.bnt` の全 1311 入力を、基準の実行ファイルと直した `<repo>` の `target/debug/benitoite` の両方で `check` し、終了状態と最初の誤りの符号を比べた。依頼の `.24`〜`.34a` と `rv-c`〜`rv-e` はこの範囲に含まれる。変わった入力は次の 7 本だけで、いずれも `.34b` の探りである。

| 入力 | 基準 | 直した後 | 理由 |
|---|---|---|---|
| `r10b.34b/probes/c-r01.bnt` | E0401 | 受理 | `bind y <- x + 1` の束縛を先に解き、`return y` は `Ty.LeQ.forget` で層を除く（Lean の `E_Let`・`E_ReturnTail`） |
| `r10b.34b/probes/c-r03.bnt` | E0401 | 受理 | 注釈付きの束縛の流れも共変の位置であり、層を除いて基の型を比べる |
| `r10b.34b/probes/c-r05.bnt` | E0401 | 受理 | `x < 1` の結果 `Boolean{...}` を束縛し、`return y` は層を除く |
| `r10b.34b/probes/c-r06.bnt` | E0401 | 受理 | `-x` の結果の関係を保ったまま `return y` へ流す |
| `r10b.34b/probes/c-r07.bnt` | E0401 | 受理 | `1 + 2` の結果の関係を保ったまま `return y` へ流す |
| `r10b.34b/probes/c-r08.bnt` | E0401 | 受理 | `x + z` の結果の関係を保ったまま `return y` へ流す |
| `r10b.34b/probes/c-r12.bnt` | E0405 | 受理 | 束縛の E0401 の連鎖が無くなり、`y > 0` が `Integer` の演算として型付く |

受理が広がった 7 本は、いずれも Lean の実入口が受理する形である。`E_Let` が右辺の型（関係の篩を含む）で名前を文脈へ足し、`E_ReturnTail` の流れは行き先の型が篩を持たないので `Ty.LeQ.forget` で層を除く。`bind z: Integer <- y` も同じ forget である。`if y > 0` は `Integer` の比較であり、束縛の型の篩は演算子の適用を妨げない（`E_Binary` と演算子の署名）。逆変・不変の位置では層を除かないので、`contravariant parameter` は E0474、`invariant argument` は E0401 で拒否する。

変更した 7 本以外の 1304 本は、終了状態と最初の符号が変わらない。`.30` の `c5` の探り（`c5-*.bnt`）と、`.28` の探り（`r10b.28/probes/c-r12.bnt`）も変わらない。`c-e02`・`c-e08`（注釈の無い束縛とパターンの変数を比べた条件の事実が使えない点）も E0474 のままである。これらは `.39` へ回した狭さであり、この単位では直していない。

反例の台本:

```
bash <変更>/r10b/sweep/run.sh target/debug/benitoite
```

```
column=now
misses=0
```

### 3.5 `call_allocations`

```
cargo test -p benitoite --test call_allocations -- --nocapture
```

```
20000 constants: 8.843758333s, 507867670 allocated bytes
test long_constant_chain_has_bounded_check_allocations ... ok
test ordinary_calls_and_returns_allocate_only_for_capacity_growth ... ok
test repeated_constant_diagnostics_share_bounded_origin_work ... ok
5000 constants, 1000 diagnostics: 1.347403875s, 267836731 allocated bytes
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.73s
```

繰り返しの診断の確保は 267,836,731 バイトである。基準のソースでも同じ `cargo test -p benitoite --test call_allocations -- --nocapture` を実行し、267,836,731 バイトであった。増えていない。

## 4. 局所の検査

- `cargo build -p benitoite --all-targets`: `Finished dev profile [unoptimized + debuginfo] target(s) in 17.45s`
- `cargo clippy -p benitoite --all-targets -- -D warnings`: `Finished dev profile [unoptimized + debuginfo] target(s) in 7.75s`
- `cargo fmt --all -- --check`: 差なし（終了状態 0。`cargo fmt --all` は実行していない）。
- `cargo test -p benitoite --lib typeck::tests::refine_check`: `test result: ok. 143 passed; 0 failed; 0 ignored; 0 measured; 1822 filtered out; finished in 7.61s`
- `cargo test -p benitoite --test refinement_domains`: `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.04s`
- `cargo test -p benitoite --lib`: `test result: ok. 1933 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 106.55s`
- `cargo test -p benitoite --test golden`: 3.2 のとおり。
- `cargo test -p benitoite --test call_allocations`: 3.5 のとおり。
- `cargo test -p benitoite --test desugar_export`: `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 28.21s`
- `cargo test -p benitoite --test declarations`: `test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 31.00s`
- `cargo test -p benitoite --test spec_examples`: `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.69s`
- `cargo test -p benitoite --test reference_examples`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.42s`
- `cargo test -p benitoite --test random_programs`: 単独の実行では `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 52.20s`（二回）。`cargo test -p benitoite --lib` と同時に走らせた最初の一回は、全体が 63.01 秒で 1 件不合格になった。この試験は 60 秒の予算を持つ `random_differential` を含み、単独では 52.20 秒で収まる。実装の差ではなく負荷による時間の超過と見ている。

`tools/bench/compare/run.py --tier short` は取りまとめが走らせる。`tools/bench/programs` の入力は golden の差分比較に含まれ、全件通っている。

## 5. test-audit の四つの問い

1. **どの観察可能な振る舞い・不変条件・独立した契約を守るか**: 演算の結果を注釈なしで束縛した値の型が、右辺の関係の篩を保つこと。共変の位置（戻り値・注釈）では `Ty.LeQ.forget` で層を除いて基の型への適合を確かめ、逆変・不変の位置では層を除かずに拒否すること。
2. **どんな現実的な退行で失敗するか**: `.30` の結果の篩と、宣言の流れを先に解く順序が組み合わさると、束縛の変数が基の型に決まり、同じ表示の E0401（又は `if` の E0405 の連鎖）になる。基準のコミットでこの試験は `accept add return` が E0401（hidden refinement の注記付き）で失敗することを確かめた。
3. **既存の試験がその失敗を捕まえないのはなぜか**: 既存の `operator_results_carry_precise_relations` は式の型だけを見て、束縛した値を後続の流れで使う形を見ない。golden・各単位の探りに、演算の結果を注釈なしで束縛してから流す形が無かった（性能の比較の short の入力 `functions-args-1000-0` で見つかった）。新しい試験は型検査の境界でその契約を持ち、golden は `run` の出力まで確かめる。重ねる試験は足していない。
4. **本番のコードにテスト専用の差し込み口を要するか**: 要しない。公開の signature・フラグ・注入の引数を足していない。試験は既存の `check_files` を使う。

## 6. 共通の指示 9 の grep

```
git diff 8b25defd9da55e28a8a8fcd0a0a6709906129b8f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力は 0 行である（終了状態 1）。試験のモジュールの外の行は無い。

## 7. 計画からのずれと申し送り

- 直しは `solve.rs` の解く段の分類だけで足りた。`generate.rs` は変えていない。型を生成する時点の形を変えないので、比較の関係を付ける条件（`.31` の `.39` へ回した狭さ）と、`.30` の `pending_join`・`decide_joins` の順序を触らない。
- 印の対象を「照合する型の頂上が `ITy::Refined` の束縛」に限った。これで `.30` の `c5-f10`、`.28` の `c-r12`、`.31` の `c-e02`・`c-e08`、`rv-c2` の `n03` の結果を変えない。名前付きの呼び出しの結果や合流に篩が埋まる形は、既存の待ちに任せる。
- 基準のソースで同じ試験を走らせ、直す前の失敗（E0401 と hidden refinement の注記）を確かめた。
- `tools/bench/compare/run.py --tier short` は取りまとめの担当である。この単位の変更で `tools/bench/programs` の golden は全件通る。
- `typeck::tests::refine_check` の既存の `bound_dependent_result_flows_to_expected_type`（呼び出しの結果を束縛した狭い表示）と `join_of_*` は変わらず通る。前者の狭さは、照合する型が生成の時点で型変数のため、この単位の印の対象にしない（`.39` へ回した狭さ）。
- `.39` へ回したままの狭さ（注釈の無い束縛とパターンの変数を比べた条件の事実、`match` の名前のパターンの一部、`[n, idT(n)]` のリストの形など）は、この単位では変えていない。`r10b.28/probes/c-r12.bnt` は E0401 のままである。

## 取りまとめの確かめ（2026-11-16）

- 取り込む版は、一回目の結果である。差し戻しは無い。
- この退行は、群 E の後の性能の比較（`tools/bench/compare/run.py --tier short`）の入力 `functions-args-1000-0` で見つかった。.30 から入り、.30〜.34a の取りまとめの探り・群 E のレビューの探り・golden・統合試験のどれにも、篩を書かずに演算の結果を束縛して戻り値へ流す形が無かった。以後の単位では、ベンチマークの入力と [probes/](probes/) の `c-r*`・`c-s*` を取りまとめの探りに入れる。
- 直し方（篩付きの型に束縛した名前の変数の宣言の流れを、束縛の等号の後に解く待ち）は、待ちの集合を一つ足す形である。三相化（.38c）の段4で、ほかの待ちと一緒に消す対象にする。
- 取りまとめの探り（`c-r01`〜`c-r12` と、同じ原因の形を広げた `c-s01`〜`c-s13`。match の対象・名前付き引数・補間・`and`・`not`・ラムダ・Float・`Option.Some`・パイプ・注釈付きの束縛）を、.29・.34a・この版で比べた。この版の結果は、全て .29 の版と同じだった。ただし `c-s11`（正の引数に 1 を足した値を正の引数へ渡す）は .30 から受理していて、受理のままである。Lean も受理する（`E_Binary` の関係）。
- 探り 1,584 本（群 C〜E のレビューの探り、.24〜.34a の探り、ベンチマークの入力 94 本）を .34a の取り込みの後の版と比べた。変わったのは `functions-args-1000-0`（E0401 から受理）だけだった。反例の台本は `misses=0` である。
- work は `scripts/check.sh --level work --base 8b25defd9da55e28a8a8fcd0a0a6709906129b8f --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` に 13 の `--test` を付けて実行し、終了 0（外側の時間 331 秒、lib 1,933 件）だった。
