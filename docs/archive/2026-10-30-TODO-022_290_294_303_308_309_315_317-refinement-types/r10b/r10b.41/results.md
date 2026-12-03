# R10b.41 の実装と局所の検査の結果

2026-11-17。実装担当は Codex。基準 B_WORK は `f12affe0070040fac6d5a9b5834359a5afe2218d`。開始時の HEAD がこの ID であることを `git log -1 --format='%H %s'` で確認した。git の書き込み操作、ネットワークへのアクセス、依存の取得は行っていない。`<repo>` はリポジトリの根、`<tmp>` はこの作業の一時の採取先である。以下の `r10b/` 内の入力名は、本書の親の親のディレクトリを基準にする。

## 変更したファイルと範囲

| ファイル（リポジトリの根から） | 変更 |
|---|---|
| `crates/benitoite/examples/stack_probe/support.rs` | 篩型の深い分解、篩付きの名前付き引数列、相互再帰する data の変性伝播の3形を追加 |
| `crates/benitoite/src/typeck/generate.rs` | 空リストも既存の `list_elements` に記録し、第二相の候補へ渡す |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | `destination_rule_follows_lean` に受理3行・拒否2行を追加 |
| 改造の `r10b/sweep/expected.tsv` | `final_diagnostic` の5行を E0401へ修正、未定8行のうち3行を確定、空リストの `now` を受理へ更新 |
| 改造の `r10b/r10b.41/results.md` | 本書を新規作成 |

`stack_probe.rs` の既存の入口は変更せず、新しい形も同じ `run`・`measure`・`max`・`all` で扱う。署名、Lean、組み込みの表、設計書、`r10b.39/correspondence.md` は変更していない。

## 空リストの原因と Lean との対応

原因は `generate::list` が要素の義務を1件以上持つリストだけを `list_elements` に登録していたことである。`solve/layers.rs` の `collect_lists` はこの表と `spread_lists` から要素型の類を集めるため、空リストの類は `attach_checked_destinations` の対象にならなかった。変更は登録条件だけであり、第二相の規則自体は変えていない。

Lean の `Surface/CheckInfer.lean` と `CheckOpenInfer.lean` の `.list t es` は、明示した要素型 `t` への `valTysInfo` を作り、`E_List` の案内を返す。空の `es` では要素の検査は0件である。篩付きの要素型も明示できる。空リストに入力の値の流れは無いので条件(a)は空で満たされる。登録後も、固定の類・`Pattern` の `Equal` / `Base` と共有する類を除き、入力の辺がすべて `checked` であること、出どころと行き先がともに正の位置であること、行き先の層がすべて一致することを、従来の `attach_checked_destinations` と `reject_conflicting_destinations` で検査する。義務を除く変更は無い。

注釈の無い束縛を経る行は拒否を期待する。Lean の型付き表層の `B_Bind` は束縛型 `t` を明示する。今回の Rust の選択は `xs: List[Integer]` であり、`E_Local` が返すこの型を後の行き先から `List[Integer{v | 0 < v}]` へ強めない。`Integer ≤ Integer{v | 0 < v}` の葉は証明できない。Lean がすべての注釈の選び方を拒否するという意味ではなく、合成した束縛の型を固定した後の規則に従うという意味である（P3、設計案3.4）。

| 追加した行 | 明示する要素型／束縛型 | 期待 | Lean の根拠 |
|---|---|---|---|
| `return []` | `Integer{v \| 0 < v}` | 受理 | `E_List` / `E_ReturnTail` / `coerceExpr`。要素0件 |
| `need(xs: [])` | `Integer{v \| 0 < v}` | 受理 | `E_List` / `E_CallDirect` / `valTelInfo`。要素0件 |
| `Option.Some([])` の内側 | `Integer{v \| 0 < v}` | 受理 | `E_List` / `E_ConCall` / `TypeArgsLe.covariant_cons` |
| `bind xs <- []` の後の `need(xs: xs)` | 束縛型 `List[Integer]` | E0474 | `B_Bind` / `E_Local`。束縛を後の行き先から強めない |
| `return [0]` | 行き先の正の要素型 | E0474 | `E_List` / `valTysInfo`。要素0は正でない |

この空リストは **対応表の N 番号の外で閉じた狭さ** である。`r10b.39/correspondence.md` 第3節の N の行は増減させていない。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 型検査の公開の入口の受理・拒否・診断を通じ、空リストが明示する要素型を選べることと、合成した束縛を後から強めないことを守る。新しい stack_probe の形は、成功する型検査からコード生成と結果の破棄までを含めたスタックの測定入力である。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 空リストの記録の欠落なら受理3行が失敗する。行き先を合成した束縛へ逆流させるなら束縛経由の拒否行が失敗する。要素の義務を捨てれば `[0]` の拒否行が失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の行き先の表には、要素の義務が0件のリストが無かった。同じ公開の型検査の表へ5行を追加し、別のテスト関数や準備の補助は増やしていない。stack_probe は既存の測定入口を共用する。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の `check_files` と stack_probe の入口を使う。本番の公開範囲・引数・フラグを変えていない。

テストの削除は0件。本番のソースは3行追加・1行削除、テストは30行追加・削除0行。測定入力の `support.rs` は43行追加・削除0行である。非公開の補助やテスト専用の差し込み口を本番に追加していない。

## 完全名による表の検査

変更前の本番コードへ追加5行を載せた状態と、修正後に次を一度ずつ実行した。

```sh
cargo test --offline -p benitoite --lib -- --exact typeck::tests::refine_check::destination_rule_follows_lean
```

変更前は受理3行（`empty list return`・`empty list argument`・`empty list inside Some`）がE0474となって失敗し、拒否2行は期待どおりであった。

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 1.95s
```

修正後:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 1.89s
```

表の全28行は次のとおりである。各行の Lean の定義名はテストのコメントにある。

| 行 | 期待 |
|---|---|
| `empty list return` | 受理 |
| `empty list argument` | 受理 |
| `empty list inside Some` | 受理 |
| `empty list unannotated binding` | E0474 |
| `nonempty list return zero` | E0474 |
| `rv-e-probes/p/q12.bnt` | 受理 |
| `rv-e-probes/p/q13.bnt` | 受理 |
| `rv-e-probes/p/q14.bnt` | 受理 |
| `r10b.28c/probes/c-h01.bnt` | 受理 |
| `r10b.28c/probes/c-h03.bnt` | 受理 |
| `r10b.28c/probes/c-h04.bnt` | 受理 |
| `r10b.28c/probes/c-h02.bnt` | E0474 |
| `r10b.30/probes/c5-k04.bnt` | 受理 |
| `boolean argument obligation` | E0474 |
| `unannotated binding` | E0474 |
| `inferred pattern binding` | E0474 |
| `slot contravariant weaker` | 受理 |
| `slot contravariant stronger` | E0474 |
| `local contravariant weaker` | 受理 |
| `local contravariant stronger` | E0474 |
| `invariant reference` | E0401 |
| `p3/c01` | 受理 |
| `p3/c01f` | 受理 |
| `p3/d01` | E0474 |
| `p3/d02` | E0474 |
| `p3/r04` | E0474 |
| `p3/d04-one` | E0474 |
| `p3/d05-one` | E0474 |

## sweep の期待と実行

基準の `run.sh`・`expected.tsv` を一時のディレクトリへ写し、入力のディレクトリを元のものへ結んで、基準の実行ファイルで `final` を走らせた。結果は依頼のとおりであった。

```text
column=final
undecided=8
misses=6
```

期待の変更は次のとおりである。拒否の行を減らしていない。

| 行 | 変更 | 根拠 |
|---|---|---|
| `a08_ref_set`・`a09_ref_set_lit`・`c01_unwrapor`・`e05_ref_update`・`g04_neg_top_generic_pick` | `final_diagnostic`: E0474 → E0401 | .38c2 の第二相の固定の層の衝突。Lean の `E_CallDirect` と `rawTyEq` に従う拒否。各理由の欄にこの根拠を追記 |
| `b03_trait_neg` | 未定 → E0474 | J-R10b-7 により T=Integer。`CheckArguments.dict` / `rawTyEq` に合う辞書はあるが、基の結果型は正の篩を満たさない |
| `b04_trait_neg_ref` | 未定 → E0401 | T=Integer の辞書が一致し、結果と Reference の不変の要素型の固定の層が衝突する |
| `c12_try` | 未定 → E0442 | `E_TryResult` が要求する同じ誤り型 e′ を入力と戻り先で選べない |
| `b05_semigroup`・`b06_monoid` | 未定を維持 | `CheckArguments.dict` に必要な Integer の辞書が標準に無く拒否は確定するが、Lean は診断符号と複数の不成立前提の報告順を規定しない |
| `d02_try_option_tester`・`d03_return_none_tester`・`d04_try_result_tester` | 未定を維持 | 表層の `Option.isSome` / `Result.isOk` の関数呼出しを `Pred.constructorIs` へ写す解析規則は Lean の型付き表層の外であり、その写像を確認できない |
| `i03_impl_ret_same` | `now`: reject E0474 → accept。`final` は既存の accept を維持 | 空の `E_List` を宣言の要素型で型付けられる |

修正後のコマンドと出力:

```sh
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh <repo>/target/debug/benitoite final
# column=final
# undecided=5
# misses=0
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh <repo>/target/debug/benitoite now
# column=now
# misses=0
```

## 探りの全比較

`r10b.38c2/capture.py` を基準と変更後の debug の実行ファイルに一度ずつ適用した。基準は変更前に `cargo build --offline -p benitoite --bin benitoite` でビルドして別に保存した。変更後は後述の all-targets のビルドで作った。同じ入力集合の2,863本であり、`r10b.38c5/probes/` の182本も含む。testdataは960本、性能の生成済みの入力は114本である。

```sh
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <基準のdebug実行ファイル> <tmp>/base-capture.json
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <repo>/target/debug/benitoite <tmp>/current-capture.json
```

```text
{"total": 2863, "timeout": 0, "elapsed": 80.221328333}
{"total": 2863, "timeout": 0, "elapsed": 74.46669645899999}
```

終了状態・標準出力・標準エラーの全文の差は5本。**受理から拒否は0本、拒否から受理は3本、拒否のまま診断が変わるものが2本**である。testdata・性能の入力・追加182本には全文の差が無い。標準出力の差も0本である。

| 拒否から受理へ移る入力 | 基準 → 変更後 | Lean の根拠 |
|---|---|---|
| [rv-c2-probes/i01.bnt](../rv-c2-probes/i01.bnt) | 終了2 E0474 → 終了0 | `mk(n)` の `return []`。`E_List` の要素型を `Integer{v \| n < v}` と明示でき、要素0件。`E_ReturnTail` / `coerceExpr` の型と一致する |
| [rv-c2-probes/j01.bnt](../rv-c2-probes/j01.bnt) | 終了2 E0474 → 終了0 | `mk(n: 5, d: [])`。`E_CallDirect` / `valTelInfo` が全引数を束縛した文脈で、空の `E_List` の明示要素型を `Integer{v \| n < v}` とする。要素0件なので入力の義務は無い |
| [rv-c2-probes/j02.bnt](../rv-c2-probes/j02.bnt) | 終了2 E0474 → 終了0 | 同じ呼出しで要素型は `Integer{v \| v = n}`。空の `E_List` / `valTelInfo` で型付ける。戻るリストを `List[Integer]` へ渡す適合は `Ty.LeQ.list` と篩の除去である |
| [sweep/cases/i03_impl_ret_same.bnt](../sweep/cases/i03_impl_ret_same.bnt)（全比較とは別の sweep） | 終了2 E0474 → 終了0 | implement のメソッドの `return []`。`E_List` / `E_ReturnTail`。宣言の要素型をそのまま使い、検査する要素が無い |

| 拒否を保つ全文の差 | 変更 |
|---|---|
| [rv-c2-probes/j05.bnt](../rv-c2-probes/j05.bnt) | 空リストの引数のE0474が消える。入れ子の呼出しの依存する結果の推論位置に対するE0474と注記は残る。終了2を維持 |
| [rv-e-probes/p/l06.bnt](../rv-e-probes/p/l06.bnt) | 注釈付きの空リスト `ys` のE0474が消える。負の欄の要素と、その値の取り出しのE0474はともに残る。終了2を維持 |

## スタックの測り直し

新しい3形は次を実行する。検査だけでなく、脱糖・lower・コード生成と結果の破棄までを既存の `all` の入口で行う。深さが足りずに入口で止まる診断を成功にはしない。

| 形 | 入力と通る処理 |
|---|---|
| `refinement-decomposition` | 深さ n の List の内側の `Integer{0 < v}` を `Integer{0 <= v}` へ流す。構造の分解と葉の証明を行う。深さ式は n+5 |
| `named-refinement-arguments` | n個の名前付き引数を持つ `need` の各引数型は正のInteger。正の局所 `x` をすべての位置へ渡し、全引数の文脈の下で各義務を検査する。値は局所名なので二項演算の子を含まず、深さ式はn+3 |
| `mutual-data-variance` | n個の `D_i[T]` を環にして次のdataを欄に持ち、先頭だけに `Leaf(T)` を置く。変性の情報を全周へ伝播し、`D0[Pos] ≤ D0[Nat]` も検査する。構文の深さは一定で、maxは環の長さ1000を表す |

追加形の上限も `run <shape> <深さ> 67108864 all` で確認した。`refinement-decomposition` は995で成功し、996ではE0208で終了2。`named-refinement-arguments` は996・997で終了0、998ではE0208で終了2だった。これに合わせ、後者の深さ式を既存のargumentsから仮に置いたn+5からn+3へ直した。

短い試行は release の `stack_probe run <shape> <20または100> 67108864 all` で各形を2回行い、全6回が終了0だった。短い試行の1回は0.018〜0.553秒である。その後、次のビルドと7コマンドを実行した。

```sh
cargo build --offline --release -p benitoite --bin benitoite --example stack_probe
cargo run --offline --release -p benitoite --example stack_probe -- measure list-type max all
cargo run --offline --release -p benitoite --example stack_probe -- measure function-type max all
cargo run --offline --release -p benitoite --example stack_probe -- measure refined-type max all
cargo run --offline --release -p benitoite --example stack_probe -- measure refinement-predicate max all
cargo run --offline --release -p benitoite --example stack_probe -- measure refinement-decomposition max all
cargo run --offline --release -p benitoite --example stack_probe -- measure named-refinement-arguments max all
cargo run --offline --release -p benitoite --example stack_probe -- measure mutual-data-variance max all
```

上の7コマンドは detail.md 第7.3節の既存4形と追加3形を、取得済みの依存だけで実行したものである。出力は深さ、半分の深さでの最小バイト数、全深さでの最小バイト数、1段当たりの増分の順である。最小は既存の16 KiB単位の二分探索である。7回とも終了0で、出力は次のとおりであった。

```text
list-type,all,997,770048,1523712,1510
function-type,all,997,491520,966656,952
refined-type,all,499,622592,1245184,2490
refinement-predicate,all,993,65536,81920,32
refinement-decomposition,all,995,983040,1966080,1973
named-refinement-arguments,all,997,65536,65536,0
mutual-data-variance,all,1000,131072,262144,262
```

R20末の値は `r20/r20.43/results.md`「既存の四つの形（付随の確認）」を引く。新しい3形にはR20の同一入力の値が無いので、新規の測定値として記録する。

| 形 | R20末の全深さの最小バイト数 | 今回 | 結果 |
|---|---:|---:|---|
| `list-type` | 1540096 | 1523712 | 同じか小さい |
| `function-type` | 983040 | 966656 | 同じか小さい |
| `refined-type` | 737280 | 1245184 | 増加（下記） |
| `refinement-predicate` | 81920 | 81920 | 同じか小さい |
| `refinement-decomposition` | 同一入力の記録なし | 1966080 | 新規形 |
| `named-refinement-arguments` | 同一入力の記録なし | 65536 | 新規形 |
| `mutual-data-variance` | 同一入力の記録なし | 262144 | 新規形 |

`refined-type` の増加は型検査の段で発生する。`measure refined-type max parse/check/desugar/lower/codegen` を追加で実行し、parseは180,224バイト、check以後はすべて1,245,184バイトだった。空リストの修正前後のこのworktreeで同じ深さを比べた測定値も、全7形で同じだったため、この単位の登録条件の変更に起因する増加ではない。

R20末から基準版への `decls.rs` の差分には、`ty_inner` の篩型の腕で空の `ValueContext` を用意する変更と、`refined_type` の文脈の受け取り方の変更がある。現在のreleaseの逆アセンブル（`nm` と `otool -tvV`）では、`Decls::ty_inner` の枠は0x400=1,024バイト、`ty_with_values` は0x130=304バイト、`refined_type` は0x340=832バイトである。型の構文を再帰で変換する経路にこれらの枠が積まれる。半深さから全深さへの増分は今回2,490バイト/段、R20末1,441バイト/段であり、型変換の再帰枠が増えたことと整合する。R20末の実行ファイルの逆アセンブルによる枠ごとの差の切り分けまでは行っていない。この増加を記録して引き継ぎ、上限・深さ・期待は変えていない。

## 局所の検査と確保量

最終の本番コードに対して実行したコマンドと出力の行は次のとおりである。途中に本番の変更前のビルド・静的検査・統合試験も行ったが、下表は変更後の実行を示す。

| コマンド | 出力の行／終了状態 |
|---|---|
| `cargo build --offline -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.61s``。終了0 |
| `cargo clippy --offline -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.40s``。終了0 |
| `cargo fmt --all -- --check` | `差分の出力なし。終了0`。終了0 |
| `cargo test --offline -p benitoite --test call_allocations -- --nocapture` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.22s``<br>`test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 34.44s`。終了0 |
| `cargo test --offline -p benitoite --test refinement_domains` | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s``<br>`test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.59s`。終了0 |

fmt の最初の確認では追加した `checked_rem` の式の折り返しに差があったため、`cargo fmt --all` で修正し、最終の `--check` が終了0であることを確認した。

確保量の実際の出力:

```text
5000 constants, 1000 diagnostics: 2.611548583s, 253711548 allocated bytes
20000 constants: 31.20290275s, 479637567 allocated bytes
fib(18): 59 allocations; fib(22): 59 allocations
```

指定の479,637,567バイト・253,711,548バイトと両方とも一致する。確保量を数える統合試験の経過時間は他の検査の負荷を含むため、性能の比較には使わない。

## 指定の性能6入力

基準と変更後を `cargo build --offline --release -p benitoite --bin benitoite` 相当でビルドし、段5のresultsと同じ方法で `check <入力>` を測った。最初に各版・各入力を一度起動し、終了0と標準出力・標準エラーの一致を確認した。その後、入力ごとに基準→変更後を交互に7回実行した。時間は `time.perf_counter_ns` で子プロセスの開始から終了までを測り、中央値を取った。各子プロセスには90秒の上限を付けた。この測定中はほかのビルド・検査・エージェント作業を重ねていない。専用の入力生成器は作らず、既存のcompareの生成物を使った。

| 入力 | 基準の中央値ms | 変更後の中央値ms | 比 |
|---|---:|---:|---:|
| `functions-args-1000-0` | 29.982 | 29.872 | 0.9963 |
| `interval-flow-256` | 19.437 | 19.431 | 0.9997 |
| `higher-0-300` | 33.353 | 33.385 | 1.0010 |
| `classes-300` | 45.665 | 45.211 | 0.9901 |
| `interval-http-256` | 42.172 | 42.240 | 1.0016 |
| `interval-range-256` | 47.197 | 47.755 | 1.0118 |

6入力とも10%を超える遅れは無い。今回の0.9901〜1.0118の比の差を、ばらつきと区別した改善や退行とは判断しない。shortは取りまとめの担当であり、この局所の6入力で代用したとは扱わない。

| 入力 | 基準の7標本ms | 変更後の7標本ms |
|---|---|---|
| `functions-args-1000-0` | 30.095, 30.481, 29.602, 30.260, 29.961, 29.982, 29.770 | 30.174, 29.872, 29.471, 30.099, 29.709, 29.691, 30.008 |
| `interval-flow-256` | 19.454, 19.539, 19.261, 18.977, 19.437, 19.518, 19.292 | 19.025, 19.311, 19.532, 19.607, 19.420, 19.555, 19.431 |
| `higher-0-300` | 33.046, 33.163, 33.555, 33.277, 33.827, 33.549, 33.353 | 33.198, 33.413, 33.109, 33.408, 33.299, 33.385, 33.427 |
| `classes-300` | 45.665, 45.584, 45.856, 45.573, 46.251, 45.853, 45.400 | 44.909, 45.086, 44.855, 45.211, 45.264, 45.437, 46.132 |
| `interval-http-256` | 42.943, 42.440, 43.129, 42.172, 42.147, 41.926, 41.830 | 42.728, 42.240, 42.412, 42.139, 42.043, 41.971, 42.586 |
| `interval-range-256` | 47.446, 47.003, 47.091, 47.197, 47.297, 46.981, 47.289 | 46.925, 48.638, 46.914, 47.755, 47.879, 47.484, 47.958 |

測定機は `macOS-27.2.1-arm64-arm-64bit`、`arm64`。基準のreleaseのSHA-256は `36d83912b1ca11b27e16a9ed0cfd5607c52d483ddc8d699267467fd9390ca4b3`、変更後は `683f3deeaaa6c7ecb85e24f990a9dacd56e88c04115693ac8cedb49280778880`。

| 入力の相対パス | SHA-256 |
|---|---|
| `target/bench/compare/inputs/functions-args-1000-0/shared-f4444ab0d83c3f9f/main.bnt` | `958efba8d73b73ee8eef7caa8f93dda2c1f33282416345ebcea11a4a3654b060` |
| `target/bench/compare/inputs/interval-flow-256/shared-510c93f64387f81f/main.bnt` | `96794840f36412a8905937464d1027372db7a7b7a49c73727de4054ed528d5ae` |
| `target/bench/compare/inputs/higher-0-300/shared-42b85f8fd9c14cf4/main.bnt` | `687cdb723237bb12672abb6379b7f3fb7b701ff9b26186c2c520d5885987e0d9` |
| `target/bench/compare/inputs/classes-300/shared-f0984801a3f71e10/main.bnt` | `34289c37c68bd1a610a60b5e7447ae92d621a672ba6ac0fc19b6ebceab92d355` |
| `target/bench/compare/inputs/interval-http-256/shared-20b72703f9fffd54/main.bnt` | `ca11bf64634998a99954d967de7ea655b22ea89bcc449a9f29ed4122e139f294` |
| `target/bench/compare/inputs/interval-range-256/shared-a53ae0b3aef46ecf/main.bnt` | `e3563b1d4a41ef4576e03be8a9ef507f7445a4eefc3417db50f8bf09448d2611` |

再実行する測定の手順は次のとおりである。`inputs` は上表の6本、`base` と `current` は各版のreleaseの実行ファイルである。

```python
for name in inputs:
    for state in (base, current):
        run([state, "check", inputs[name]])  # 出力・終了状態を照合し、一度起動する
for name in inputs:
    for _ in range(7):
        for state in (base, current):
            started = time.perf_counter_ns()
            run([state, "check", inputs[name]], capture_output=True, timeout=90)
            samples[name][state].append((time.perf_counter_ns() - started) / 1e6)
# 各7標本のstatistics.medianを取る。
```

## 共通指示9の grep と差分の検査

```sh
git diff f12affe0070040fac6d5a9b5834359a5afe2218d -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

一致は **0行**（grepは終了1）。試験のモジュールの内外とも、記載対象の追加行は無い。`git diff --check` も差分の出力なし、終了0であった。

## 完了条件の処分と申し送り

| 完了条件 | 今回の結果 |
|---|---|
| detail.md第7.3節の既存4形と新規3形をreleaseで測る | 全7形が終了0。既存4形のうち3形はR20末と同じか小さい。`refined-type` の増加は測定値・段の切り分け・再帰枠の説明を上に記録。新規3形にはR20の同一入力の値が無い |
| work に最適化したビルドでの深い再帰のテスト10件（release_stack）を足して終了0 | **未実施**。依頼の優先する補足に従い、取りまとめがsandboxの外で実行する |
| S-T の終了0 | **未実施**。依頼の補足に従い取りまとめが実行する |
| `r10b/sweep` の `final` の外れ0 | `column=final`・`undecided=5`・`misses=0`。`now` も `misses=0` |
| 全比較の受理から拒否0と、受理へ移る全入力のLeanの根拠 | 2,863本ずつ・timeout両側0。受理から拒否0、拒否から受理3。3本と別のsweepの1本の根拠を上表に記録 |
| 局所のビルド・clippy・fmt・call_allocations・refinement_domains | すべて終了0。確保量2値は基準と一致 |
| 指定の6入力の性能 | 暖機の出力・終了状態が一致。交互に各7標本を測り、中央値の比0.9901〜1.0118 |

計画の写しとの食い違いは無い。元のunitsの対象ファイルはstack_probeの2ファイルだけだが、依頼の補足が空リストの修正と期待表の更新を追加しているため、その実装に必要な `generate.rs` の条件変更・指定されたテスト表・期待表を対象に加えた。一度、対象外のファイルとして確認を出したが、補足の明示的な追加指示を再確認し、追加の許可を待つ必要は無いと訂正して作業を続けた。署名の変更や、行き先の規則の条件の緩和は行っていない。

取りまとめに残す手順と見込みは次のとおりである。

| 手順 | 内容 | 見込み時間 |
|---|---|---|
| work と release_stack | 計画で指定した通常のlib・関係する統合試験・静的検査、および最適化したビルドでの深い再帰の10件 | 不明（取りまとめがsandboxの外で実施） |
| S-T | declarations・named_arguments・checked_args・vm_handlers・scoped_calls の5統合ターゲット | 不明 |
| 段末の short | R10b開始版との比較とB0との比較の2回 | 各15分を目安、両版のビルドは別（所要不明） |
| 段末のレビューと受け入れ | 取りまとめによる完全名・grep・台本・証拠の再照合と段末のレビュー | 不明 |

取りまとめへは、work（release_stackを含む）、S-T、short、最終の受け入れを引き継ぐ。HTTPのlib6件とgoldenのnetwork/10入力のsandbox制約については依頼の既知の条件を引き継ぐ。今回、それらを個別に実行して新しく確認したとは扱わない。どのコマンドも20分を超えていない。

## 生の記録の大きさと SHA-256

大きい採取結果は本書へ全体を写さず、大きさとSHA-256を残す。受理・診断の差の全5本、測定値、実行したコマンドと成功の行は上に記録した。次の名前は採取時のファイル名であり、永続する出どころへのリンクではない。

| 採取結果 | バイト数 | SHA-256 |
|---|---:|---|
| `base-capture.json` | 3152942 | `675b7cd63f43b32e8daa141bdac8c79a46602b39973fea99b46dcbedbcf6d77e` |
| `current-capture.json` | 3150871 | `e0f15aa7821dab614a1051d82236d8e92699603dd90c852556015dc2b763ba78` |
| `comparison.json` | 6709 | `a7f6788590a56dcdb89efabfb99b50a47534e313faf1823d9a50cd2fab16be99` |
| `stack-measure-final.json` | 1188 | `688fff05569bf99604f4483c442d7b31b8767dc3dcf7efcf02c8974a6439e0c5` |
| `refined-stages.json` | 778 | `fd8dfc8778917407735e3f0d1b8e6c50e1e839039c8528df5d3e3bbdd2ee1598` |
| `refined-assembly.log` | 1839 | `8e7bd198bfdfd441d3a3036fcfc69fbefae03a5f92cc2d0798cdd490780f4422` |
| `performance.json` | 3634 | `4f71a0716b669f539e4c111c998cac71c12ff6b9257cb9634ff50640073e3016` |
| `before-destination-test.log` | 3243 | `a694bcfc7408223c78fa512d1a59ef77afb827a9969f838c7833c705a2b1ffa0` |
| `after-destination-test.log` | 504 | `e45f9d694180573c1d5a32e153812231b8d9a886a590c1b1f03228c8f49c0206` |
| `alloc-tests-final.log` | 741 | `08e71b78b50f67c864722cee0db1aeacade52e7c322178e2cba0670a82009b0b` |
| `refinement-domains-final.log` | 1312 | `a15d9c977afa9aea3efa2456089623e8b79cc6568f7a9aa4a86e4659814f8b1c` |
| `base-sweep.log` | 7659 | `9f9a680751c04fa1e2de7d6ba2ec2dcf78b11fdd65c15130a0807831eee64850` |
| `final-sweep.log` | 7740 | `4e44e2d75c45c57295bde2c6f9b47724dc212c1e37cf117d8e73f4e29b72270b` |
| `now-sweep.log` | 8030 | `db83709a78e354e2b81201e7dae7b7cf5158e6d792d27e1e35203fbe986a1b29` |
| `build-all-targets-final.log` | 236 | `77a827fa6d877e2b7878108d0e571102ff80528bb0b87aada90df9fde42b44cb` |
| `clippy-final.log` | 236 | `69bb7b5feee65ca07ffb0f4a3ec0d676c17df05e2a9f3fd3b46ba83c3e95061a` |
| `fmt-final.log` | 78 | `d2993bc68ad9a63f711c8f5473155e2ba00fdcd461220cc3849185f2f9ad93e6` |
| `source-grep.log` | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `stack-cargo-final.json` | 3110 | `38068b963afcaee0998f9e0a94dc360b54dfb9b0d93282643b1b580f222beb42` |
| `named-final.log` | 369 | `71e43e82e98a6c7cd44298d13b658b2f6ab4e4d627dec54ea7c7334ab96d8e94` |
| `new-shape-boundaries.json` | 1120 | `f523b6c25cbec7041ce5ca3d0314679a448f2c956df4500474ed9c69f74a4f81` |

## 取りまとめの段の最後の確かめ（2026-11-17）

### スタックの退行の直し

担当の測定で `refined-type` が R20 の段の終わりの 737,280 バイトから 1,245,184 バイトへ増えていた。取りまとめが release の `stack_probe` を版ごとに測った（`measure refined-type max all`）。

| 版 | 最小のスタック |
|---|---:|
| `35f7b097b`（R10b の開始） | 737,280 |
| `bc50e9f18`（群 B の終わり）・`686979785`（群 C の後の性能の直し）・`bc222de89`（.25）・`ffbb72e98`（.26） | 737,280 |
| `762efeedd`（.27） | 1,458,176 |
| `fc158a011`（群 D の終わり）・`4000f331e`（群 E の終わり）・`f3efc0c83`（.38c4b） | 1,245,184 |

原因は .27（`06339d3f3`）が `Decls::ty_inner`（型の入れ子の一段ごとに再帰する）の篩型の腕に、破棄を伴う空の値の文脈を置いたことである。設計者の指示（性能の対策と退行の防止は取りまとめが実装し Codex がレビュー）により、取りまとめが空の文脈を `#[inline(never)]` の `refined_type` の中へ移した（`364f03cdc`）。直した後の 7 形は次のとおりで、既存の 4 形はどれも R20 の段の終わりと同じか小さい。

| 形 | 最小のスタック |
|---|---:|
| list-type | 1,523,712 |
| function-type | 966,656 |
| refined-type | 737,280 |
| refinement-predicate | 81,920 |
| refinement-decomposition | 1,982,464 |
| named-refinement-arguments | 65,536 |
| mutual-data-variance | 262,144 |

Codex のレビュー（[依頼](../../reviews/RV-R10b.41-stack-request.md)・[報告](../../reviews/RV-R10b.41-stack-report.md)・[処置](../../reviews/RV-R10b.41-stack-handling.md)）は要修正 0 件。補足の `emit_node` の属性を戻し、測定の形が通らない経路の候補は docs/todo の TODO-339 に回した。

### 段の最後の work と S-T

- work（sandbox の外）: 基準 `f12affe0070040fac6d5a9b5834359a5afe2218d`、`--only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack` に 13 の `--test`。一回目は `random_programs` の `random_differential` が時間の上限（60 秒）を 69.6 秒で超えて終了 1（反例 0。並べて走らせた版ごとのビルドと CPU を取り合った）。tests_related 以降をやり直して終了 0（外側 4 分 57 秒、最大常駐量 5.74 GB、release_stack 10 件成功）。一回目の fmt・lint・lib（1,941 件）は成功していた。
- スタックの直しの後: `--only lib_default,tests_related,release_stack --test golden --test declarations --test call_allocations --test refinement_domains` は終了 0（外側 5 分 13 秒）。`emit_node` の直しの後: `--only lint_default,lib_default,tests_related,release_stack --test golden --test desugar_export --test coverage_export` は終了 0（外側 4 分 37 秒）。fmt は両方の後に終了 0。
- S-T: `scripts/check.sh --level stage --base 97f6d1dfed72462185e534f446496f7c5116894b --only tests_related --test declarations --test named_arguments --test checked_args --test vm_handlers --test scoped_calls` は終了 0（外側 58 秒）。B_STAGE は R10a の段の開始（R10a.01 の基準、`4813995a0` の第一の親）である。
- 反例の台本: `final` の列で misses=0（undecided=5）、`now` の列で misses=0（担当の記録）。
