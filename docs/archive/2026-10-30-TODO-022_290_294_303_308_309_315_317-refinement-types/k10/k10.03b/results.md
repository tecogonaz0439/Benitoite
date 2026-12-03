# K10.03b の検査と書き出しの調査結果

2026-11-28。作業の基準は `5ec3b6c208ad11594a861686ada7a4e35b33e3a6`（`m014/k10.03b`）。比較した K10.02 取り込み前の基準は `3756acd4928b56c837fbdc48f1c929271a8fb203`（`d168f593608039c159f023fe8e8284d0a94dad3d` の第一親）である。

## 定数を書き出せない原因

最適化した `export_desugar_corpus` で最初に失敗した入力は [testdata/types/refinement-e0475-steps-exhausted-constant.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0475-steps-exhausted-constant.bnt)、定数は `positive` である。一時のソースの写しで、等号の条件をそのままに入力名・定数名・双方の型を失敗時の表示に加えて再現した。型検査の `decl_types` にある `ret` は `Integer{v | 0 < v}`、脱糖後の定義の `d.ty` は `Integer` だった。後者は、`ir/desugar/decls.rs` の `const_def` が `erase_scheme` を適用して格納した型であり、宣言の型とノードの型を篩のない芯で持つという [02-06「コア IR」](../../../../design/02-impl/02-06-ir-and-lowering.md#コア-ir) の規則に合う。

この入力のゴールデン検査は `.options` の `--proof-steps=1` で E0475 を出す。一方、全件書き出しの `check_golden_for_export` は `.options` を読まず、`pipeline::check` を呼ぶ。この入口は CLI の上書きなしで検査するため、この入力は既定の上限で受理され、定数が書き出しの照合に達する。現行の `benitoite check --diagnostics=json` に同じ入力を与えると、上限指定なしでは終了 0・診断なし、`--proof-steps=1` では終了 2・E0475・主位置は 2 行 38〜39 列（バイト 134〜135）だった。

K10.02 による退行ではない。等号と篩の消去は K10 より前の `29993a89b394c3edf32800c955cb148331a04139` に既に存在する。今回の入力は K10.11 の `9cf9c1f35` で加わり、K10.02 前の基準にも同じソースと `.options` がある。`git show` で、その版にも同じ書き出し用の検査入口、型検査の型とコアの型を直接比較する `constant_table_recorded`、および `const_def` の篩の消去があることを確認した。基準から現行までの処理系側の差分は証明上限の設定表を受け取ったかを記録・参照する変更であり、定数の型検査と脱糖は変わっていない。同じ入力を与えれば K10.02 前でも同じ等号が失敗すると、入力とコードの比較から判定した。旧版のビルドは行っていない。

## 変更と変更しなかった照合

- `scripts/check/test_policy.py` の `test_comparison_stop_disposition` の二つの呼び出しに、`body_limits` として `([7], 0)` を渡した。引数だけを加えた段階では、以前の照会位置 `[0]` が `invalid proof body path` で拒否された。そこで、上限 7 の最初の関数本体を指す現行の位置 `[0, 0, 1, 0]` に揃えた。上限超過・証明書・未完了に関する 11 ケースの期待は変えていない。`git grep -n -F '_verify_proof_run(' -- '*.py'` で定義と全 8 呼び出しを調べ、古い引数の呼び出しが残っていないことを確認した。
- 定数の書き出し側は変更していない。現在の等号は、束縛番号で引いた宣言の結果型と、同じ定数のコア定義の型が食い違う場合に書き出しを中断する。別の型の定数へ取り違えたり、脱糖が基の型を変えたりした場合を検出する。ただし、篩付きの宣言では正しい脱糖でも二つの型の表現が異なる。生の等号を成立させるために型検査側から篩を消すと宣言の契約を失い、コア側に篩を残すと 02-06 の規則に反する。このため、修正には照合する型の取り方の変更が必要と判断し、その変更の手前で止めた。
- Rust・Lean・ゴールデン入力・比較の期待値に差分はない。定義の除外、照合の省略、上限の変更は行っていない。一時のソースに加えた失敗時の表示は再現後に元へ戻し、作業木のファイルと `cmp` で照合した。

## 検査

Cargo は `CARGO_TARGET_DIR=<tmp>/target`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` で実行した。書き出し先を制限する既存の検査を保つため、全件書き出しの起動と同じ `_copy_worktree_sources` で `<tmp>` の下にソースを写し、その内側の `target/formal-desugar-export` を指定した。表の時間は外側の時間である。最大常駐量はこの作業の割り当て外のため未取得である。

| コマンド | 結果 | 所要 |
|---|---|---:|
| `python3 -I scripts/check/test_policy.py`（引数だけを修正した段階） | 終了 1。該当 11 ケースは `invalid proof body path` で失敗。別に `PolicyTests.test_formal_plan_self_test` が失敗。 | 約 107 秒 |
| `python3 -I scripts/check/test_policy.py FormalProofReadbackTests.test_comparison_stop_disposition` | 終了 0。現行形式の位置と上限を渡して全 11 ケースが通過。 | 約 0.4 秒 |
| `python3 -I scripts/check/test_policy.py`（修正後） | 終了 1。40 件中 39 件成功。残る `PolicyTests.test_formal_plan_self_test` は `timeout exit lost`。同じ RSS 監視を短い子プロセスで確認し、`ps` の起動が `Operation not permitted` で拒否され、時間切れの前に子が停止することを確認した。 | 約 84 秒 |
| `CARGO_PROFILE_TEST_OPT_LEVEL=1 cargo test -p benitoite --test desugar_export export_desugar_corpus -- --exact --ignored --nocapture` | 終了 101。失敗時の表示を加えた写しで `positive` の篩付きの型と芯の不一致を再現。試験本体は 30.38 秒。 | 約 170 秒 |
| `cargo test -p benitoite --test desugar_export` | 終了 0。110 件成功、4 件は既定の無視指定。 | 約 74 秒 |
| `cargo build -p benitoite --all-targets` | 終了 0。 | 約 51 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0。 | 約 20 秒 |
| `cargo fmt --all -- --check` | 終了 0。 | 約 12 秒 |

## 申し送り

取りまとめには、関数の `core_definition` と同様に、型検査で得た宣言型の芯とコア定義の型を厳密に比較し、元の篩付きの型は交換資料の宣言型として保持する案を返す。実装に進む場合は、同じ `positive` を既定上限で書き出して篩が残ることと、芯が異なる定数定義を引き続き拒否することを、定数の交換境界で確かめる。`.options` を新たに適用して当該定数を書き出しから外す方法では、この不一致を解消できない。

全件書き出しが完了するまで、この試行の部分的な生成物を `p1_scope.py` の入力に使わない。照合の扱いが決まり、書き出しが成功した後に、取りまとめが P1 の入力範囲と Rust/Lean の全比較を再検査する。方針の自己検査全体は `ps` を利用できる環境で再実行する。

## 篩型の定数の書き出し（K10.03c）

2026-11-28。作業の基準は `9045084622604f3e81bc9b9ac5f7149e57d98518`（`m014/k10.03b`）。設計者の決定に従い、篩型の定数を比較へ渡せるよう、定数表の照合と書き出しを分けた。

### 変更と対照

[`exchange.rs` の `constant_table_recorded`](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) は、型検査で得た宣言の結果型を、脱糖の `erase_scheme` と同じ `Ty::erase_refinements` で芯にし、コア定義の `d.ty` と完全に一致することを確かめる。コア側の型は変換しない。定数表の `constants[].ty` には、比較に用いた芯ではなく、元の宣言型を閉じた署名として書く。交換の欄と版は変えていない。

[`desugar_export.rs` の試験](../../../../../crates/benitoite/tests/desugar_export.rs) は、[篩型の定数を参照する入力](../../../../../crates/benitoite/tests/desugar_export/refined-constant.bnt) を通常の定数表の書き出しに渡し、`threshold` の基の型と述語 `1 < v` が残ることを固定の JSON で確かめる。負例は、型の異なる二つの定数の束縛番号を入れ替えたコアと、`threshold` のコアの型だけを `Integer` から `String` にしたコアである。前者は束縛番号を重複させないため、別の定数の宣言型を引いた場合の不一致を、重複の拒否と区別できる。後者は同じ束縛で脱糖後の型を違えた場合を確かめる。どちらも型の照合で拒否された。試験には既存の交換の入口を使い、テスト専用の入口や設定を追加していない。

型検査器と脱糖器、既存のゴールデン入力・期待、Lean のソースは変更していない。照合以外の拒否条件を外さず、定義の除外も加えていない。実 CLI の `benitoite check --diagnostics=json` でも、両入力は既定の上限で終了 0・診断なしであり、既存の `positive` に `--proof-steps=1` を付けると、従来どおり終了 2・E0475・主位置はバイト 134〜135 だった。

### Lean の読み手

[`Version.lean`](../../../../../formal/Benitoite/Exchange/Version.lean) の `V19.readCorpus` は `Input` の定数表を復号する。[`Syntax.lean`](../../../../../formal/Benitoite/Exchange/Syntax.lean) の `ConstantEntry.ty` は `Ty` で、`decodeTy` は `refined` の `base` と `predicate` を復号する。交換名の入口では [`Convert.lean`](../../../../../formal/Benitoite/Exchange/Convert.lean) の `expandConstant` が `Ty.toRelease` で篩を保ち、宣言型を `Expr.constE` の第一引数に入れる。正規名の入口でも、[`BodyFormation.lean`](../../../../../formal/Benitoite/Exchange/BodyFormation.lean) の `expandConstant` と [`FormationTypes.lean`](../../../../../formal/Benitoite/Exchange/FormationTypes.lean) の `formedTy` が同じ形を作る。[`CheckInfer.lean`](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean) は `constE` の本体をその型へ照合する。既存の欄と構成子で定数の篩を保持できると、Lean のソースから確認した。実行での Rust/Lean の照合は後述の申し送りに残す。

### 検査

Cargo の設定は K10.03b と同じである。全件書き出しには一時のソースの写しを使い、その内側の新しい `target/k10.03c-formal-desugar-export` に出力した。表の時間は外側の時間である。最大常駐量は割り当て外のため未取得である。

| コマンド | 結果 | 所要 |
|---|---|---:|
| `cargo test -p benitoite --test desugar_export export_refined_constant_with_matching_core_type -- --exact`（修正前） | 終了 101。受理した `threshold` の宣言型とコアの型の照合で、定数表の書き出しが失敗した。 | 外側は未取得。試験本体 0.08 秒 |
| 同上（修正後） | 終了 0。正例で篩が残り、負例 2 件を型の照合で拒否した。 | 約 7 秒 |
| `python3 -I scripts/check/test_policy.py` | 終了 1。40 件中 39 件成功。K10.03b と同じく `PolicyTests.test_formal_plan_self_test` が `timeout exit lost` で失敗した。sandbox が RSS 監視用の `ps` の起動を拒否するためである。 | 約 57 秒 |
| `CARGO_PROFILE_TEST_OPT_LEVEL=1 cargo test -p benitoite --test desugar_export export_desugar_corpus -- --exact --ignored --nocapture` | 終了 0。全 1,927 入力。書き出し 1,431、対象外 0、検査エラーによる除外 496。試験本体 352.05 秒。 | 約 366 秒 |
| `cargo test -p benitoite --test desugar_export` | 終了 0。111 件成功、4 件は既定の無視指定。 | 約 50 秒 |
| `cargo build -p benitoite --all-targets` | 終了 0。 | 約 44 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0。 | 約 18 秒 |
| `cargo fmt --all -- --check` | 試験の行折り返しを調整した後、終了 0。 | 約 5 秒 |
| `cargo check -p benitoite --features formal-exchange --bin benitoite` | 終了 0。変更した書き出しを共有する実 CLI の構成でもコンパイル時の検査を通過した。 | 約 9 秒 |

`named-programs-corpus.json` の 1,927 入力について `constants[].ty` の内側も辿って数え、篩を含む定数は 1 件だった。入力は `golden / testdata/types/refinement-e0475-steps-exhausted-constant.bnt`、定数は `positive`（交換名 `const:43`）で、`Integer` に述語 `0 < v` を付けた型が残っていた。新しい `refined-constant.bnt` は局所試験用であり、この全件の集計には含めない。集計対象の文書は 358,472,006 バイト、SHA-256 は `7ae966e2fe6684802e33167a533929b74b40148efdc8352fb61faf39482ceb9c` だった。

### mpgz690edgew への申し送り

取りまとめによる二つの篩型定数の実入口の照合結果と、設定上限の対照の残りは [群 B のレビューの処置](../k10.b-fix/results.md#篩型の定数の実入口) を参照する。

`formal-exchange` を有効にしてビルドした `benitoite` と、現行の Lean の `surfaceCheck` で、リポジトリの根から次の二つを実行する。既存の入力には `.options` の `--proof-steps=1` を適用せず、既定の上限を使う。両方とも `rust.status = "accepted"`、`lean.status = "accepted"`、終了 0 を期待する。

```sh
benitoite formal-check crates/benitoite/testdata/types/refinement-e0475-steps-exhausted-constant.bnt --lean-bin formal/.lake/build/bin/surfaceCheck
benitoite formal-check crates/benitoite/tests/desugar_export/refined-constant.bnt --lean-bin formal/.lake/build/bin/surfaceCheck
```

ここで確認したのは Rust の受理、書き出し、Lean の読者の実装までである。上の実 CLI での Rust/Lean の照合、P1 の入力範囲の照合、Rust/Lean の全比較は実行していない。
