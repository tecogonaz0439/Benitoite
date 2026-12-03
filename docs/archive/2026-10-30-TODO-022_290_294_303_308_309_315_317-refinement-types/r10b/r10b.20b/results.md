# R10b.20b 群 C の後の性能の退行を直す — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `eb484439be2b0607f48af1eb1207beb0038af883`
  （`m014/r10b.20b` の出発点。R10b.20a の取り込み後）。
- 変更したファイル:

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/records.rs` | record の欄の `Arg` を、欄の義務の文脈（record より前の文脈とその欄自身の `Arg`）だけに積み、欄の評価の後と record の後に文脈を record より前へ戻す（+10 行）。 |
| `crates/benitoite/src/typeck/context.rs` | 義務ごとに文脈全体の `Binding` 集合を作る処理を、義務の型・値の項が参照する局所だけを探す形にした。`finish_slot_values` の「文脈の型が確定したか」を文脈 id ごとに覚え、`close_call_results` の閉じた型の線形探索を位置の表にした（+147・-24 行）。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | `record_fields_do_not_grow_later_contexts` を足した（+28 行）。 |

`src/typeck/generate.rs` は変えていない。リストの要素は .15 の差し戻しで既に文脈を戻しており、原因は record と義務ごとの文脈走査にあった。

## 2. 実装の概要

1. **record の欄の文脈**（`records.rs`）: 欄の義務の文脈を、record の式より前の文脈とその欄自身の `Arg` の節だけにした。欄の評価の後と record の後に `ctx.value_context` を record より前へ戻す。修正前は、record を書くたびに欄の数だけ `Arg` が後の文脈へ残り、後の全ての義務の前提が育っていた（`interval-http-256` の主な原因）。前提を減らすのは受理を狭める側にだけ働く（lean/plan.md 第7.2.3節、signatures.md 第2節）。
2. **義務ごとの `Binding` 集合**（`context.rs`）: `context_bindings` は値の文脈の鎖を辿って全ての局所の `HashSet` を作っていた。義務ごとに鎖の長さの集合を作るので、義務数 × 束縛数になる。義務の型・値の項が参照する局所だけを近い側から探す `present_locals` に置き換えた。義務の文脈の各節の型が参照する局所は、`note_type_locals_present`・`note_pred_locals_present` で必要な分だけ `present` に足す（意味は従来と同じで、参照する局所の集合だけを対象にする）。
3. **文脈の型の確定の記憶**（`context.rs`）: `finish_slot_values` の `context_types_resolved` がスロットごとに鎖を根まで辿っていた。文脈 id ごとの `HashMap` に確定したかを覚え、既に辿った接頭辞を再利用する。解く段が終わった後は型の確定の状態が変わらないので、この記憶は同じ結果を与える。
4. **閉じた型の位置の表**（`context.rs`）: `close_call_results` が直接の位置の義務ごとに `closings` を先頭から線形に探していた。位置（`Span`）から最初の閉じた型の位置を引く表を作り、`find` と同じ最初の一致を使う。
5. **直さなかった処理**: `obligation_context` は今も義務ごとに鎖を辿る。残す `bind`・`shadow` の節が義務ごとに参照する局所へ依存するので、一つの表にはできない。残る費用は、直した後の探り（`classes3000.bnt` と `range2560.bnt`）で `obligation_context` が約 15〜20% であり、これ以上の変更は受理を左右する参照の閉包の判定に触れるため、測った値と理由をここに残して直さない。`expand_join_obligations` は既に `join_index`・`incoming`・`cache` の表で合流ごとに一度だけ展開しており、変えていない。

## 3. 完了条件の確かめ

### 3.1 record の欄が後の文脈を育てないこと

`cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::record_fields_do_not_grow_later_contexts` の出力:

```text
test typeck::tests::refine_check::record_fields_do_not_grow_later_contexts ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1913 filtered out; finished in 0.07s
```

試験は、`Pair(first: p, second: 1)` の後の `bind y: Integer{v | 0 < v} <- 3` の義務の文脈に `Arg` の節が無いことを確かめる。修正前の `records.rs`（`git show HEAD:...` で戻した版）では、同じ試験が次のように意図した理由で失敗することを確かめた。

```text
thread 'typeck::tests::refine_check::record_fields_do_not_grow_later_contexts' panicked at crates/benitoite/src/typeck/tests/refine_check.rs:2794:5:
a record field argument remained in the later context: RefineOutcome {
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1913 filtered out; finished in 0.09s
```

### 3.2 4 本の入力の検査の時間（debug の版）

取りまとめの置き場の参照用の実行ファイル `benitoite-23`（群 C の前）・`benitoite-20a`（この単位の基準）と、この版を `benitoite-20b` として写した実行ファイルで測った。入力は取りまとめの置き場に写した `http64.bnt`・`http256.bnt`・`classes300.bnt`・`range256.bnt` である。各版・各入力で一度温めた後、`/usr/bin/time -l <実行ファイル> check <入力>.bnt >/dev/null` を 3 回実行し、時間は 3 回の中央値、RSS は 3 回の最大を並べた。

| 入力 | `23`（群 C の前） | `20a`（基準） | `20b`（この版） | `20b / 23` |
|---|---|---|---|---:|
| `http64` | 0.15 秒・46 MB | 0.92 秒・85 MB | 0.16 秒・47 MB | 1.07 倍 |
| `http256` | 0.22 秒・54 MB | 12.28〜15.86 秒・641 MB | 0.29 秒・59 MB | 1.32 倍 |
| `classes300` | 0.26 秒・60 MB | 0.80 秒・62 MB | 0.34 秒・62 MB | 1.31 倍 |
| `range256` | 0.25 秒・58 MB | 0.65 秒・64 MB | 0.33 秒・64 MB | 1.32 倍 |

`http256` の `20b` の 1 回の出力の行は、`0.29 real` と `59097088  maximum resident set size` である。4 本とも群 C の前の版の数倍以内（最大 1.32 倍）に収まった。`http256` の RSS は 641 MB から 59 MB に戻った。`http64`・`http256` は record の欄の文脈、`classes300`・`range256` は義務ごとの `Binding` 集合と文脈の型の確定の走査が主な原因だった。`classes3000.bnt`（`classes300` の本体を 10 個の関数に写したもの）は 7.02 秒から約 2.5 秒になった。`range2560.bnt`（`range256` の本体を 10 個の関数に写したもの）は約 2.4 秒で終わる。

### 3.3 群 C の各単位の完了条件と反例の台本

群 C の各単位の完了条件の試験は lib の全件で保つ。加えて、単位の指示で別に一度ずつ実行した。

| 検査 | コマンド | 出力の行 |
|---|---|---|
| lib の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1882 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 101.12s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 68.22s` |
| ハンドラの VM 試験 | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 15.20s` |
| 交換の書き出し | `cargo test -p benitoite --test desugar_export` | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.46s` |
| 網羅の書き出し | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.09s` |
| 反例の台本 | `bash docs/…/r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0` |

診断は変えていない。ゴールデンの `.diag.json` も書き換えていない。交換の書き出しと網羅の書き出しは、型検査の外へ出す `expr_types` を読む従来の経路のままで通った。

### 3.4 群 C のレビューの探り 425 本

`BIN_DIR=<探りの実行ファイルの置き場> VERS="20a 20b" bash rv-c-probes/run.sh <各ディレクトリ>/*.bnt` を、`rv-c-probes`（292 本）・`rv-c2-probes`（97 本）・`rv-c3-probes`（36 本）に実行した。照合は台本と同じく終了状態と最初の診断の符号で、`20a` と `20b` の列を並べた。

| ディレクトリ | 本数 | `20a` と `20b` で違う件 |
|---|---:|---:|
| `rv-c-probes` | 292 | 0 |
| `rv-c2-probes` | 97 | 0 |
| `rv-c3-probes` | 36 | 0 |

425 本の受理・拒否・最初の診断は基準の版から変わっていない。

## 4. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**: record の欄の `Arg` は record の式の内側だけのスロットであり、record の後の文の義務の文脈に残らないこと。これは、後の義務の前提が欄の数で育たないという不変条件であり、リストの要素・呼び出しの引数について既に確かめている契約の record 版である。受理・拒否そのものは変えない（欄の義務の文脈を record より前と自分の `Arg` に限るのは前提を減らす側）。
2. **失敗する現実的な退行**: 欄の評価の後と record の後に `ctx.value_context` を戻さない変更（この単位の修正前の形）で、試験は「a record field argument remained in the later context」で失敗する。修正前のコードで実際に失敗することを確かめた。
3. **既存のテストがその失敗を捕まえない理由**: `record_field_literals_are_related` は欄の義務の受理・拒否と関係の型を確かめるが、後の文脈を見ない。`list_and_call_args_do_not_remain_in_later_contexts` はリストと引数について同じ契約を確かめるが、record を通らない。`record_fields_do_not_grow_later_contexts` が record の欄について独立に守る。
4. **本番のコードが必要としない差し込み口**: 無い。足したのは非公開の `present_locals`・`note_type_locals_present`・`note_pred_locals_present`・`local_in_context`・`closing_at` と、`context_types_resolved` の非公開の引数だけで、公開の範囲を広げていない。試験は既存の `check_files`・`TypeckOutput`・`OutCtxEntry` だけを使う。

## 5. 共通の指示の 9 の grep

```text
$ git diff eb484439be2b0607f48af1eb1207beb0038af883 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
```

試験のモジュールの外にも、この形の行は無い。新しい本番のコードは `usize::try_from`・`HashMap`・`Vec` の `get` と `?` を使っている。

## 6. 局所の検査

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 34.00s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished dev profile [unoptimized + debuginfo] target(s) in 8.30s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0。`cargo fmt --all` で直した後に再実行） |
| 単位の途中の検査 | `cargo test -p benitoite --lib typeck::tests::refine_check` | `test result: ok. 101 passed; 0 failed; 0 ignored; 0 measured; 1813 filtered out; finished in 3.36s` |

## 7. 追加の探り（逆変・効果の不変の位置、引数と入れ子の前提）

### 7.1 逆変と効果の失敗型の不変の位置

群 C のレビューの申し送りに従い、次の入力を `23`・`20a`・`20b` で並べた。

| 入力 | 内容 | `23` | `20a` | `20b` |
|---|---|---|---|---|
| `lambda_contravariant_reject.bnt` | `function(x: Integer)` を期待する呼び出しへ、`x: Integer{v \| 0 < v}` を要求するラムダを渡す（`apply` は `0` を渡す） | E0474 | E0474 | E0474 |
| `lambda_contravariant_accept.bnt` | `x: Integer{v \| 0 < v}` を期待する呼び出しへ、`x: Integer` のラムダを渡す（対照。逆変で受理） | E0474 | 受理 | 受理 |
| `effect_failure_invariant.bnt` | `Failure.Fail[Integer{v \| 0 < v}]` の関数を、`Failure.Fail[Integer{v \| 100 < v}]` を期待する位置へ渡す（失敗型は不変） | E0514 | E0514 | E0514 |

`lambda_contravariant_accept` の `23` と `20a` の差は群 C の .13・.21 が入れた受理であり、この単位の変更ではない。この単位の版は `20a` と同じで、逆変の位置の篩と効果の失敗型の不変の位置の受理・拒否を変えていない。

### 7.2 呼び出しの引数の数と入れ子の深さ

取りまとめの補足 (a) に従い、引数の数と入れ子の深さで前提が育たないかを、`20a`（取り込み前）と `20b` で測った。入力は、20 引数の依存する篩付きの呼び出しを 100 回、2 引数の対照を 100 回、50 段の入れ子の呼び出しを 100 回、10 段の対照を 100 回置いたものである。`/usr/bin/time -l` を 3 回実行した中央値と最大 RSS を並べる。

| 入力 | `20a` | `20b` |
|---|---|---|
| 20 引数 × 100（`arity20_refined.bnt`） | 0.71 秒・67 MB | 0.69 秒・67 MB |
| 2 引数 × 100（`arity2_refined.bnt`） | 0.10 秒・38 MB | 0.10 秒・38 MB |
| 50 段 × 100（`nest50_refined.bnt`） | 0.93 秒・137 MB | 0.81 秒・137 MB |
| 10 段 × 100（`nest10_refined.bnt`） | 0.25 秒・55 MB | 0.22 秒・55 MB |

引数を 10 倍にすると時間は約 7 倍、入れ子を 5 倍にすると約 3.7 倍であり、引数の数・深さの二乗では育っていない。RSS も 20 引数の方が 2 引数より大きいが、深さ 50 の 137 MB は深さ 10 の 55 MB に対して約 2.5 倍で、義務の総数にほぼ比例する。`20b` は `20a` より同じか少し速い。

## 8. 計画からのずれと申し送り

1. **触るファイルの範囲**: 単位の「触るファイル」は `records.rs`・`context.rs`・`generate.rs`・`tests/refine_check.rs` と「原因が他にあれば、そのファイル」である。`context.rs` の義務ごとの集合・確定の記憶・閉じた型の位置の表は、性能 short の原因が record だけではなく `.15L`・`.20a` の義務ごとの走査にもあったため、同じ単位で直した。`generate.rs` は変えていない。
2. **単位の指示に無い最適化**: `close_call_results` の `closings` の線形探索を位置の表にした。これは単位の手順 (2) の「義務ごとに全ての閉じた型を辿る処理を表から引く形にする」に対応する。意味は変えていない（同じ位置では先に積んだ対応を使う）。
3. **直さなかった処理**: `obligation_context` は義務ごとに値の文脈の鎖を辿る。残す `bind`・`shadow` の節が義務ごとの参照する局所に依存するため、単一の表にできない。直した後の探りでは約 15〜20% で、これ以上の変更は参照の閉包の判定（受理を左右する）に触れるので、測った値を第 2 節に残して直さない。
4. **測った入力**: 8 件の退行の疑いのうち、時間を測ったのは取りまとめが渡した 4 本（`http64`・`http256`・`classes300`・`range256`）である。`interval-flow-256`・`higher-0-300`・`higher-1-300`・`interval-range-64` は、同じ record と義務の文脈の経路を通るが、入力が手元に無いため個別には測っていない。取り込みの前に、取りまとめが性能 short の 8 件で確かめる。
5. **記録の場所**: 参照用の実行ファイルと入力は取りまとめの置き場のものを用い、この版は `target/debug/benitoite` を `benitoite-20b` として写して測った。`<repo>` の外の絶対パスはこの文書に書かない。

## 取りまとめの確かめ（2026-11-15）

- 第8節のずれを読み、どれも受け入れる。
  - `context.rs` の義務ごとの走査を表から引く形にしたのは、単位の手順 (2) の範囲である。
  - `obligation_context` を直さなかった理由（受理を左右する参照の閉包の判定に触れる）も妥当と判断した。
- 取りまとめは、この単位の枝へ san_benito（R10b.22 の取り込み `294984e94`）を合わせた（`00909b43e`）。`context.rs` は自動で合わさり、衝突は無かった。以下はその合わせた版で確かめた。
  - 退行した 4 本の入力の時間（debug の版、ビルドの直後の一回目を除く）
    - `http256`: 群 C の前 0.41 秒、.22 の版 13.90 秒、この版 0.29〜0.30 秒
    - `http64`: 0.15 秒、0.90 秒、0.16 秒
    - `classes300`: 0.27 秒、0.79 秒、0.34 秒
    - `range256`: 0.26 秒、0.64 秒、0.34 秒
  - 群 C のレビューの探り 425 本（`rv-c-probes`・`rv-c2-probes`・`rv-c3-probes`）の終了状態と最初の診断の符号は、.22 の版と一つも違わない。
  - 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
  - 作業末の work
    - コマンド: `scripts/check.sh --level work --base 294984e94678cd9ec0699dae9e62b88cdb099ec2 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test`
    - 結果: 終了 0、約 6 分、lib 1,885 件（ignored 32）
- 性能 short の 8 件全体の確かめは、群 D の後の性能 short（R10b の開始 `35f7b097b` との比較）で行う。
