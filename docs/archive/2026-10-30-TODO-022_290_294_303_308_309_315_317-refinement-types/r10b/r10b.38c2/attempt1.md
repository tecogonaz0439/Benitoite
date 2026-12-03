# R10b.38c2 の一回目の中止の記録

2026-11-16。**未完了。実験のソース変更は残していない。**

## 1. 基準と最終状態

基準 B_WORK は `550566c72fede34ed63572d6c6e2fa2f12d81cbe` である。最終的な変更はこの `results.md` の追加だけである。次の8ファイルで段2の切り替えを実験したが、辞書と型引数の不一致が判明したため、自分の変更をすべて基準版へ戻した。

- `crates/benitoite/src/typeck/solve.rs`
- `crates/benitoite/src/typeck/solve/layers.rs`
- `crates/benitoite/src/typeck/generate.rs`
- `crates/benitoite/src/typeck/calls.rs`
- `crates/benitoite/src/typeck/context.rs`
- `crates/benitoite/src/typeck/effects/mod.rs`
- `crates/benitoite/src/typeck/effects/special.rs`
- `crates/benitoite/src/typeck/tests/refine_check.rs`

復元には `git show <B_WORK>:<ファイル>` の読み取り結果をファイルへ書き戻した。git の commit・checkout・branch・stash・reset・add は行っていない。開始時のソース差分は無かった。固定署名、組み込みの表、Lean、反例の台本の期待は変更していない。

## 2. 中止の理由: 型引数の層と辞書の対象型

設計案3.2は `Class` を含む制約を芯だけで解き、3.3は `traits::solve_classes` の後で層を書き戻すとしている。しかし、第一相で具体の芯に対する辞書を選んだ後、第二相がその型変数の層を戻すと、型引数と選んだ辞書の対象型が一致しなくなる。

既存の `typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7` の拒否の行で再現した。元の試験の入力は次の形である。

```text
trait Show[T]
  function show(x: T) -> String
end trait
implement Show[Integer]
  function show(x: Integer) -> String
    return Integer.toString(x)
  end function
end implement
function describe[T: Show](x: T) -> String
  return Show.show(x)
end function
function f(v: Integer{x | 0 < x}) -> String
  return describe(v)
end function
function main() -> Unit
  ()
end function
```

基準版は E0705 を出す。途中版では診断が空になり、型検査の公開入口が受理した。同じ既存試験の出力に観測を一時的に足し、受理した呼び出しの `TypeckOutput.type_args` と `dicts` を同じノードで読むと、次の組だった。

```text
class probe node=NodeId(37)
  type_args=TypeArgs {
    tys: [Ty(Refined(RefinedTy {
      base: Con(Builtin(BuiltinTypeId(0)), [], RangeIndex(None)),
      binder: BinderName("x"),
      pred: Lt(Integer(0), Var(Bound(0)))
    }))],
    effects: []
  }
  dicts=Some([Impl {
    impl_decl: NodeId(18), type_args: [], args: []
  }])
```

`BuiltinTypeId(0)` は Integer、`NodeId(18)` は入力の `implement Show[Integer]` である。呼び出しの型引数は `Integer{x | 0 < x}`、選んだ辞書の対象は `Integer` であり、一致しない。観測の追加も復元済みである。

Lean の根拠は以下である。Lean の実入口をこの入力で実行したのではなく、実入口が使う辞書検査の規則を読んで照合した。

- [CheckArguments.lean の `dict`](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckArguments.lean) は、`.impl` の対象に `Ty.dict d.cls (substTy ... d.target)` を作り、要求された辞書の型 `a` と `rawTyEq` で一致させる（95〜105行）。`Show[Integer]` の実装は `Show[Integer{x | 0 < x}]` の辞書を与えない。
- [Rules.lean の `DictEv.HasType.impl`](../../../../../formal/Benitoite/Release/Refinement/Surface/Rules.lean) も、実装の対象型を代入した辞書型を結論とする（23〜29行）。

したがって、この途中版の受理を完了とすることは P1 に反する。既存の拒否の期待を受理へ変えて通す処置はしていない。

## 3. 再開に必要な判断

候補は次の二つであり、まだ実装していない。

| 候補 | 必要な規則 | 既存の拒否との関係 |
|---|---|---|
| 第二相の後で辞書を検査し直す（推奨） | 辞書の要求を生の型変数のまま保持し、書き出す型引数と同じ層を持つ型で対象の一致を検査する。第一相で選んだ辞書を無条件に採用しない | 上の入力の E0705 を保つ方向である |
| 第一相の辞書選択で型引数の層を固定する | 辞書の対象型を固定の層として第二相へ渡す。その固定が使う側の要求を出どころへ移さない条件も定める | 上の入力を `T = Integer` として受理する可能性があり、受理範囲を改めて判断する必要がある |

前者は辞書解決の持ち主である `crates/benitoite/src/typeck/traits/solve.rs` と `traits/mod.rs` を含めて検討するのが適切と判断した。これらは、この単位の「触るファイル」に無い。現在の [設計案](../r10b.38c/design.md) には、辞書と第二相の層の整合を取り直す規則も、辞書による層の固定も書かれていない。

このため、共通の指示2（範囲外のファイルを直さず報告する）と、止める条件(4)（名指しされていない新しい規則が必要な場合）に当たると判断し、中止した。この判断は担当の解釈であり、設計案が明示的に「辞書を第二相後に再検査してはならない」と書いているわけではない。取りまとめが、必要な規則と実装の範囲を確定する必要がある。

設計案には L1・L2・L3・L5・L6 の表示を見つけたが、L4 の定義は見つからなかった。再開時には L4 の内容も確定する必要がある。

## 4. 実験した範囲と実行結果

途中版では、生成時の影の材料と独立した芯の再計算を除き、芯の束縛・固定の注釈の記録・層の決定・書き戻しを本番の経路へ移した。演算子は生成時の選択を保持して結果の変数へ付け、パターンを Base に揃え、try の成功型の射影、注釈の無い戻り値の除去、リストの材料を扱った。待ちの集合を新しく足す処置と、段3の演算子の選択時期の変更はしていない。

以下の成功は**途中版の実験結果**であり、現在のソースに残した実装の完了を意味しない。

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::operator_result_bindings_flow_to_base_types
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1965 filtered out; finished in 1.28s
```

段1の文字列8行を使って、一時的に追加した `three_phase_invariants_hold` は以下の結果だった。L1〜L6の全てを破る変更で失敗することまでは確かめていない。

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::three_phase_invariants_hold
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1966 filtered out; finished in 0.58s
```

8行は `pattern source`・`list identity`・`unchecked integer`・`operator binding`・`fixed annotation`・`destination cannot refine source`・`inferred lambda return`・`branch join` である。試験の追加は復元済みである。重点35入力を試験中の文字列へ移す作業は未実施である。

```sh
cargo test -p benitoite --lib typeck::tests::refine_check
```

途中の複数版で実行し、最後の実行結果は次である。

```text
test result: FAILED. 133 passed; 11 failed; 0 ignored; 0 measured; 1822 filtered out; finished in 5.74s
```

この実行の後にも、辞書の出力を観測する一時的な変更をしたが、試験群全体は再実行していない。未解決の失敗は次の完全名だった。

```text
typeck::tests::refine_check::alias_chain_into_generic_constructor_is_not_exhausted
typeck::tests::refine_check::bound_dependent_result_flows_to_expected_type
typeck::tests::refine_check::equal_sites_are_classified
typeck::tests::refine_check::function_value_call_is_decided
typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7
typeck::tests::refine_check::list_spread_is_not_specialized
typeck::tests::refine_check::partial_application_fixed_argument_is_checked
typeck::tests::refine_check::partial_hole_refinement_reading_fixed_argument_is_checked
typeck::tests::refine_check::record_field_literals_are_related
typeck::tests::refine_check::record_update_keeps_the_base_type_arguments
typeck::tests::refine_check::try_expected_types_follow_o068
```

`equal_sites_are_classified` のパターンの行は、その後に実際に削除した Equal の生成箇所に合わせて更新したが、単独の再検査は未実施である。既存の受理・拒否の期待を実装の出力に合わせて書き換えていない。

中止の根拠にした完全名は、観測の追加後に単独で実行した。

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7 --nocapture
```

```text
[]
test typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7 ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1966 filtered out; finished in 0.37s
```

基準のソースへ戻した後は、同じ完全名を観測なしで再実行し、次の結果だった。

```sh
cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7
```

```text
test typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7 ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1966 filtered out; finished in 0.37s
```

## 5. 全入力の途中版の比較

基準のソースを読み取り専用の `git archive` から一時ディレクトリへ展開し、release でビルドした。

```sh
git archive 550566c72fede34ed63572d6c6e2fa2f12d81cbe
cargo build --offline --manifest-path <tmp>/base/Cargo.toml -p benitoite --bin benitoite --release
```

`r10b/` の全 `probes/`・`rv-*-probes/`、`crates/benitoite/testdata/`、`target/bench/compare/inputs/` の `.bnt` を列挙し、両版の `check --diagnostics=json <入力>` の終了状態・最初の符号・標準出力・標準エラーを比較した。入力は2,649本だった。これは停止前の途中版の比較であり、以下の差の調査とLeanによる受理の根拠づけは完了していない。

| 終了状態の変化 | 件数 |
|---|---:|
| 2 → 2（診断の差を含む） | 89 |
| 2 → 0 | 26 |
| 0 → 2 | 25 |
| 0 → 0（警告等の差） | 5 |
| 3 → 3（診断の差） | 3 |
| 2 → 3 | 1 |
| 0 → 3 | 1 |
| 差の合計 | 150 |

受理から拒否・内部エラーへの26件を受け入れる判断はしていない。全150件の一覧は末尾に置く。後の途中版との比較は未実施である。最終のソースは基準と同一に戻したので、結果の変化を伴う完成版は無い。`sweep/expected.tsv` は変更していない。


大きい生の記録はリポジトリへ置かず、大きさとSHA-256を残す。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| 基準版の全出力 | 3,295,349 | `42ec570707ff018887693951f613bfe8dbf0fdb8a1e5b7d12448dc5db32fb6c8` |
| 途中版の全出力 | 3,309,444 | `92f3798e2546421bf35c5308799d13a6073ec376b09678535b274d0bbd745590` |

## 6. 確保量と性能

```sh
cargo test -p benitoite --test call_allocations -- --nocapture
```

| 途中版 | 20,000定数の確保 | 5,000定数・1,000診断の確保 | 結果 |
|---|---:|---:|---|
| 初期の切り替え | 507,871,296 | 268,439,402 | 2 passed; 1 failed |
| 関門で保持前の複製を避けた後の途中版 | 507,871,296 | 268,804,099 | 2 passed; 1 failed |
| 依頼文の基準値 | 507,867,670 | 267,836,731 | 引用 |

後の途中版には呼び出しの対応の変更も入り、確保は改善していない。上限268,435,456バイトを超えたままであり、関門L6の完了とは扱わない。fib(18)・fib(22)の実行時の確保回数は59・59だった。途中版のソースは全て復元済みである。

`functions-args-1000-0/shared-f4444ab0d83c3f9f/main.bnt` は、基準のrelease実行ファイルで `check` を5回だけ実行した。秒の列は `0.735340625, 0.052277041, 0.051768041, 0.057312791, 0.077372667`、中央値は **0.057312791秒**、終了状態は全て0だった。他のビルドと負荷が重なった準備時の値であり、正式な比較の基準には使わない。途中版のreleaseビルドと5回の比較は未実施である。性能の改善・退行の結論は出していない。

## 7. 完了条件の状態

| 項目 | 状態 |
|---|---|
| L1〜L6の本番assert・各々を破る試験 | 未完了。途中版の8行だけ実行。追加は復元済み |
| `layers_follow_sources_after_cores` の完全名の検査 | 未実施・試験未追加 |
| 段1の8行と重点35入力を文字列の表へ移す | 8行だけ実験、35入力は未実施。最終の試験は変更なし |
| .30の受理と断るべき既存の形を保つ | 未達。途中版で既存試験に失敗 |
| 同じ表示の型を並べるE0401を増やさない | 未達。部分適用等の途中の失敗で発生 |
| 篩の記法のない入力を.29と比較する | 未実施 |
| `call_allocations`を増やさない | 未達。上記の途中版で失敗 |
| 全入力の終了状態・符号・全文の比較 | 途中版だけ実施。差の根拠づけは未完了 |
| `sweep/run.sh`の`misses=0` | 未実施 |
| スタックの`stages_fit_the_measured_stack_`各完全名 | 未実施 |
| `m01`・`c-k04`・`perf_bpar16`の第三相の前後 | 未実施 |
| release版の時間の比較 | 未実施。基準の準備測定のみ |
| `declarations`・`golden`・`refinement_domains` | 中止前には未実施 |
| lib全件（HTTPの6件を除く） | 未実施 |
| 取りまとめのwork・レビュー・受け入れ | 未実施。担当はworkを実行していない |

## 8. 局所の検査

途中版で `cargo build -p benitoite --all-targets` は二度通り、出力はそれぞれ `Finished dev profile [unoptimized + debuginfo] target(s) in 1m 03s`、`in 30.64s` だった。初期に `cargo check -p benitoite --all-targets` も一度使った。これは指定された局所のコマンドからのずれであり、成功の代用にはしていない。未使用の警告を修正した後はbuildを使った。

基準へ復元した後の最終確認は、下に追記する。これらは復元状態の検査であり、段2の実装の完了の証拠ではない。

### 復元後の最終確認

```sh
cargo build -p benitoite --all-targets
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
cargo test -p benitoite --test call_allocations --test refinement_domains -- --nocapture
```

```text
build: Finished dev profile [unoptimized + debuginfo] target(s) in 50.11s
clippy: Finished dev profile [unoptimized + debuginfo] target(s) in 20.47s
fmt: 終了0、差なし
```

`call_allocations` と `refinement_domains` の出力は、次のとおりである。

```text
20000 constants: 8.668093792s, 507867670 allocated bytes
5000 constants, 1000 diagnostics: 1.30095375s, 267836731 allocated bytes
fib(18): 59 allocations; fib(22): 59 allocations
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.50s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.95s
```

これらは基準のソースへ復元した後の結果である。実験した段2の確保量や回帰の成功として引用してはならない。

## 9. test-auditの四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   段1の8行を使った実験は、パターンと合流が出どころの篩を保つこと、行き先が出どころを強めないこと、固定の注釈、演算子の関係、注釈の無い戻り値の除去を対象にした。辞書の問題は既存の型検査の公開入口の試験が守る、辞書の対象型の一致である。L1〜L6全てを検査済みとは扱わない。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   層の消失や逆流で8行が失敗する。今回実際に起きた、芯で選んだ辞書を層の復元後にそのまま使う退行は、既存の `implement_target_refinement_follows_j_r10b_7` のE0705の期待で失敗した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   辞書の失敗は既存の試験が捕まえたため、新しい重複の試験は追加していない。8行は既存の影の表を本番の解く段へ移す実験であり、別の影の計算で期待を作るものではなかった。実装の中止とともに試験の追加も復元した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   新しい公開の差し込み口は作っていない。辞書の観測は既存の `check_files` が返す `TypeckOutput` を試験内で読むだけだった。型検査の代わりをするテストダブルは使っていない。最終の本番・試験の追加削除行はどちらも0である。

## 10. 共通の指示9のgrep

基準へ復元した後に次を実行した。

```sh
git diff 550566c72fede34ed63572d6c6e2fa2f12d81cbe -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力は0行、grepの終了状態は1だった。ソースの差分自体が無いため、試験の外の追加行の説明は無い。

## 11. 計画からのずれと申し送り

- 単位を完了していない。辞書の対象型と層の整合を取り直す規則を取りまとめが決める必要がある。既存の辞書解決を変更する場合は、`traits/solve.rs`・`traits/mod.rs`を対象へ加える必要がある。
- この問題を、篩を捨てる、義務を飛ばす、辞書の型を部分型で格上げする、E0705の拒否を受理へ変更する処置で避けていない。途中版の変更を全て戻した。
- 探りの差150件、既存の試験11件の失敗、確保量の超過は未解決である。完成版の差や許容済みの差と混同しないこと。
- 型クラス以外にも、関数値の署名・ラムダの注釈・recordの更新・try・部分適用が、生成中のzonkの層に依存している。再開時はこれらの実際の生の型変数の対応を保つ必要がある。途中版の試験の失敗は、その確認が十分でなかったことを示す。
- 一つのコマンドが20分を超えた実行は無い。6〜12時間の見込みの2倍を理由に中止したのではない。
- 利用したスキルは `test-audit`・`japanese-tech-writing`・`rtk` である。性能の記録時に `benchmark` の規約も確認したが、停止前に行った一入力の準備測定は正式なshort等の測定ではない。ネットワーク操作・gitの書き込み操作・サブエージェントの起動はしていない。
- 次の最初の検査は、この記録の入力に対し、書き出す型引数と辞書の対象型が一致すること、および既存の完全名が再び通ることである。その後、8行と35入力、全入力の比較、確保・スタック・時間、局所の検査、取りまとめのwork・レビュー・受け入れをやり直す。

## 12. 途中版の差150件の一覧

この表の「原因・規則の照合未完了」は未完了を意味する。拒否から受理への変化について、Leanの実入口の受理を確認済みという意味ではない。

| 入力（途中版の比較） | 基準 | 途中版 | 状態 |
|---|---|---|---|
| `crates/benitoite/testdata/eval/int_overflow_add.bnt` | 0/W0402 | 0/W0402 | 診断全文のみの差 |
| `crates/benitoite/testdata/eval/int_overflow_neg.bnt` | 0/W0402 | 0/W0402 | 診断全文のみの差 |
| `crates/benitoite/testdata/eval/int_overflow_sub.bnt` | 0/W0402 | 0/W0402 | 診断全文のみの差 |
| `crates/benitoite/testdata/handlers/f1-join-function-value.bnt` | 2/E0514 | 2/E0401 | 原因・規則の照合未完了 |
| `crates/benitoite/testdata/handlers/f1-join-result-type.bnt` | 2/E0514 | 2/E0401 | 原因・規則の照合未完了 |
| `crates/benitoite/testdata/handlers/f1-mixed.bnt` | 2/E0518 | 2/E0518 | 診断全文のみの差 |
| `crates/benitoite/testdata/handlers/f1-nofail-call.bnt` | 2/E0515 | 2/E0401 | 原因・規則の照合未完了 |
| `crates/benitoite/testdata/handlers/f1-nofail-instantiation.bnt` | 2/E0514 | 2/E0401 | 原因・規則の照合未完了 |
| `crates/benitoite/testdata/handlers/f1-resume.bnt` | 2/E0516 | 2/E0401 | 原因・規則の照合未完了 |
| `crates/benitoite/testdata/handlers/f1-typed-failure.bnt` | 0/- | 2/E0401 | 原因・規則の照合未完了 |
| `crates/benitoite/testdata/handlers/f2-result-conversion.bnt` | 0/- | 2/E0401 | 原因・規則の照合未完了 |
| `crates/benitoite/testdata/handlers/secf1-closure.bnt` | 2/E0401 | 2/E0401 | 診断全文のみの差 |
| `crates/benitoite/testdata/types/prelude_shadowed_type.bnt` | 2/E0401 | 2/E0401 | 診断全文のみの差 |
| `crates/benitoite/testdata/types/todo178-const-budget.bnt` | 2/E0435 | 2/E0435 | 診断全文のみの差 |
| `crates/benitoite/testdata/types/todo178-placeholder-return-error.bnt` | 2/E0401 | 2/E0401 | 診断全文のみの差 |
| `crates/benitoite/testdata/warnings/c11-arithmetic.bnt` | 0/W0401 | 0/W0401 | 診断全文のみの差 |
| `crates/benitoite/testdata/warnings/width-arithmetic.bnt` | 0/W0402 | 0/W0402 | 診断全文のみの差 |
| `r10b.24/probes/r03.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.24/probes/r05.bnt` | 2/E0501 | 2/E0501 | 診断全文のみの差 |
| `r10b.24/probes/r06.bnt` | 0/- | 2/E0474 | 原因・規則の照合未完了 |
| `r10b.25/probes/c-t05.bnt` | 2/E0442 | 2/E0401 | 原因・規則の照合未完了 |
| `r10b.25/probes/c-t14.bnt` | 0/- | 2/E0401 | 原因・規則の照合未完了 |
| `r10b.25/probes/c2-d01.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.25/probes/c2-d02.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `r10b.25/probes/c2-d03.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.25/probes/c2-d04.bnt` | 2/E0401 | 2/E0401 | 診断全文のみの差 |
| `r10b.25/probes/c2-d06.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.25/probes/c2-d07.bnt` | 2/E0401 | 2/E0401 | 診断全文のみの差 |
| `r10b.25/probes/c2-d11.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.25/probes/c3-e01.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.25/probes/c3-e02.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.25/probes/c3-e03.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.25/probes/c3-e04.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.25/probes/probe_named_refined_try.bnt` | 0/- | 2/E0401 | 原因・規則の照合未完了 |
| `r10b.26/probes/c-k02.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `r10b.26/probes/c-k14.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `r10b.26/probes/c-k16.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `r10b.26/probes/phantom_param.bnt` | 3/- | 3/- | 診断全文のみの差 |
| `r10b.26/probes/pos_effect.bnt` | 2/E0514 | 2/E0401 | 原因・規則の照合未完了 |
| `r10b.27/probes/c-q03.bnt` | 2/E0454 | 2/E0454 | 診断全文のみの差 |
| `r10b.27/probes/c-s05.bnt` | 2/E0474 | 0/- | 原因・規則の照合未完了 |
| `r10b.27/probes/c-s09.bnt` | 2/E0705 | 0/- | 原因・規則の照合未完了 |
| `r10b.27/probes/impl_select.bnt` | 2/E0705 | 0/- | 原因・規則の照合未完了 |
| `r10b.28/probes/c-r12.bnt` | 2/E0401 | 0/- | 原因・規則の照合未完了 |
| `r10b.28/probes/c-r14.bnt` | 2/E0401 | 2/E0401 | 診断全文のみの差 |
| `r10b.28c/probes/c-h09.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.28c/probes/c-h10.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.29/probes/c-g01.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `r10b.29/probes/c-g02.bnt` | 2/E0401 | 0/- | 原因・規則の照合未完了 |
| `r10b.29/probes/c-g03.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `r10b.29/probes/c-g04.bnt` | 2/E0401 | 0/- | 原因・規則の照合未完了 |
| `r10b.29/probes/c-g05.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `r10b.30/probes/c5-f02.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.30/probes/c5-f10.bnt` | 2/E0474 | 0/- | 原因・規則の照合未完了 |
| `r10b.30/probes/c5-f12.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `r10b.30/probes/c5-g03.bnt` | 2/E0474 | 0/- | 原因・規則の照合未完了 |
| `r10b.30/probes/c5-k02.bnt` | 2/E0474 | 0/- | 原因・規則の照合未完了 |
| `r10b.30/probes/c5-k03.bnt` | 2/E0474 | 0/- | 原因・規則の照合未完了 |
| `r10b.31/probes/c-d26-pending-type-var.bnt` | 0/- | 2/E0474 | 原因・規則の照合未完了 |
| `r10b.31/probes/c-f02-arm-join-contra.bnt` | 2/E0401 | 2/E0401 | 診断全文のみの差 |
| `r10b.32/probes/c-h02-nested-option.bnt` | 2/E0401 | 2/E0601 | 原因・規則の照合未完了 |
| `r10b.32/probes/c-h11-reference-run.bnt` | 2/E0401 | 2/E0401 | 診断全文のみの差 |
| `r10b.34b/probes/c-r11.bnt` | 2/E0416 | 2/E0416 | 診断全文のみの差 |
| `rv-c-probes/a16.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c-probes/b15.bnt` | 0/- | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c-probes/d27.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c-probes/d28.bnt` | 0/- | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c-probes/k02.bnt` | 2/E0474 | 0/- | 原因・規則の照合未完了 |
| `rv-c-probes/l18.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `rv-c-probes/n03.bnt` | 2/E0474 | 0/- | 原因・規則の照合未完了 |
| `rv-c-probes/q01.bnt` | 2/E0401 | 0/- | 原因・規則の照合未完了 |
| `rv-c-probes/q08.bnt` | 2/E0401 | 0/- | 原因・規則の照合未完了 |
| `rv-c-probes/w07.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `rv-c-probes/w08.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `rv-c-probes/w11.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `rv-c2-probes/c04.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `rv-c2-probes/c07b.bnt` | 3/- | 3/- | 診断全文のみの差 |
| `rv-c2-probes/c07c.bnt` | 3/- | 3/- | 診断全文のみの差 |
| `rv-c2-probes/c11c.bnt` | 2/E0474 | 3/- | 原因・規則の照合未完了 |
| `rv-c2-probes/c11d.bnt` | 0/- | 3/- | 原因・規則の照合未完了 |
| `rv-c2-probes/h06.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c2-probes/h07.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c2-probes/i02.bnt` | 2/E0416 | 2/E0416 | 診断全文のみの差 |
| `rv-c2-probes/k09.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c2-probes/n03.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `rv-c2-probes/p05.bnt` | 2/E0416 | 2/E0416 | 診断全文のみの差 |
| `rv-c3-probes/b03.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c3-probes/d02.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c3-probes/d07.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c3-probes/e05.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c3-probes/e06.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c3-probes/e10.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `rv-c3-probes/e11.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `rv-c3-probes/e12.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-c3-probes/e14.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `rv-d-probes/i16.bnt` | 2/E0705 | 0/- | 原因・規則の照合未完了 |
| `rv-d-probes/l10.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `rv-d-probes/l14.bnt` | 2/E0474 | 0/- | 原因・規則の照合未完了 |
| `rv-d-probes/l16.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `rv-d-probes/l20.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `rv-d-probes/l23.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `rv-d-probes/perf_apar100.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_apar200.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_apar400.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_apar800.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_atry100.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_atry200.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_atry400.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_atry800.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_bpar16.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_bpar17.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_bpar30.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_list16.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_list30.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_opt16.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/perf_opt30.bnt` | 0/- | 2/E0475 | 原因・規則の照合未完了 |
| `rv-d-probes/u01.bnt` | 2/E0401 | 0/- | 原因・規則の照合未完了 |
| `rv-d-probes/u05.bnt` | 2/E0401 | 0/- | 原因・規則の照合未完了 |
| `rv-d-probes/u09.bnt` | 2/E0401 | 0/- | 原因・規則の照合未完了 |
| `rv-d-probes/v01.bnt` | 2/E0401 | 0/- | 原因・規則の照合未完了 |
| `rv-d-probes/v03.bnt` | 2/E0401 | 0/- | 原因・規則の照合未完了 |
| `rv-d-probes/v04.bnt` | 2/E0401 | 0/- | 原因・規則の照合未完了 |
| `rv-d-probes/y01.bnt` | 2/E0442 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-d-probes/y01b.bnt` | 2/E0442 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-d-probes/y02.bnt` | 2/E0442 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-d-probes/y11.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-d-probes/y11b.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-d2-probes/d04.bnt` | 2/E0401 | 0/- | 原因・規則の照合未完了 |
| `rv-d2-probes/f13.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `rv-d2-probes/g23.bnt` | 2/E0474 | 0/- | 原因・規則の照合未完了 |
| `rv-d2-probes/h09.bnt` | 2/E0474 | 2/E0401 | 原因・規則の照合未完了 |
| `rv-e-probes/p/a07.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `rv-e-probes/p/a12.bnt` | 2/E0401 | 2/E0401 | 診断全文のみの差 |
| `rv-e-probes/p/a22.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `rv-e-probes/p/a24.bnt` | 2/E0454 | 2/E0454 | 診断全文のみの差 |
| `rv-e-probes/p/c45.bnt` | 2/E0454 | 2/E0454 | 診断全文のみの差 |
| `rv-e-probes/p/d10.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `rv-e-probes/p/e12.bnt` | 2/E0705 | 2/E0474 | 原因・規則の照合未完了 |
| `rv-e-probes/p/e17.bnt` | 2/E0474 | 2/E0474 | 診断全文のみの差 |
| `rv-e-probes/p/e43.bnt` | 2/E0821 | 2/E0821 | 診断全文のみの差 |
| `rv-e-probes/p/g01.bnt` | 2/E0401 | 2/E0401 | 診断全文のみの差 |
| `rv-e-probes/p/g02.bnt` | 2/E0401 | 2/E0401 | 診断全文のみの差 |
| `rv-e-probes/p/j04.bnt` | 2/E0474 | 0/- | 原因・規則の照合未完了 |
| `rv-e-probes/p/j07.bnt` | 2/E0474 | 0/- | 原因・規則の照合未完了 |
| `rv-e-probes/p/j09.bnt` | 2/E0454 | 2/E0454 | 診断全文のみの差 |
| `rv-e-probes/p/k04.bnt` | 2/E0401 | 2/E0474 | 原因・規則の照合未完了 |
| `rv-e-probes/p/s01.bnt` | 2/E0401 | 2/E0401 | 診断全文のみの差 |
| `target/bench/compare/inputs/depth-0-8/shared-c3eb817f76be3dd2/main.bnt` | 0/- | 2/E0401 | 原因・規則の照合未完了 |
| `target/bench/compare/inputs/depth-1-8/shared-536a211e64c4e3d8/main.bnt` | 0/- | 2/E0401 | 原因・規則の照合未完了 |
| `target/bench/compare/inputs/f1-nofail-call/shared-08c3a971718fd73d/main.bnt` | 2/E0515 | 2/E0401 | 原因・規則の照合未完了 |
