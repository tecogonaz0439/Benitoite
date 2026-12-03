# R30.17a の実装結果

2026-11-18。**実装と担当環境での指定の検査を完了した。** 範囲変数を添字に持つ At の成功値の射影・同じ添字への拡大・Top への拡大を受理し、別の範囲変数や固定の狭い範囲への拡大を E0519 で断る。旧 checkPathIn の PathIn[R] は E0519 で断り、内部の診断にしない。lib 全件は sandbox の既知の HTTP 6件だけが失敗したため、「lib の全件の失敗0」は担当環境では未達である。sandbox 外での確認と work は取りまとめに委ねる。

## 基準と変更ファイル

- B_WORK: `1dc5685a933c2600bab2c0107be63ce5643413ee`。開始時の HEAD は一致し、開始時の差分は空だった。
- `private/AGENTS.md` は存在しなかった。依頼文の写しと detail.md 第5.0節、units.md の冒頭・R30.17a、signatures.md の関係する固定署名に、この作業に関わる食い違いは見つからなかった。
- git の書き込み操作、ネットワーク、依存の取得、work の実行は行っていない。
- 以下のソースのパスは `<repo>/crates/benitoite/` からの相対パスである。

| 変えたファイル | 内容と理由 |
|---|---|
| `src/typeck/scope/accept.rs` | 既知の必要範囲、選択した添字の接続、選択列、最終の被覆を RangeIndex で扱う。未確定の添字を PendingIndex として止める規則を保ち、既知の範囲変数を Top に置き換えない。値の被覆でだけ Top が全ての具体化を覆うことを認める。 |
| `src/typeck/scope/local.rs` | selected_indices の保存を RangeIndex にする。At とその明示拡大にだけ由来を与える既存の規則は変えない。 |
| `src/typeck/scoped_calls.rs` | At の範囲変数の添字も由来へ保存する。射影・拡大・旧検査の候補と列を添字のまま読む。個数・種類・番号の検査を保ち、値の拡大を全ての具体化について判定する。旧検査の既知の起点付き・secrets の拒否を保ち、変数の添字は必須の被覆判定で E0519 にする。 |
| `src/typeck/scoped_calls_tests.rs` | 指定された二つの完全名を追加した。At の表は6行を範囲パラメータと節の剛な変数の二文脈で検査し、旧入口の表は4行を検査する。 |
| `tests/scoped_calls/at.rs` | 指定の実行試験を追加した。範囲パラメータの関数内で射影した結果と、静的添字の外の値の StaticIndex を Direct・Request の両方式で確かめる。準備は既存の at_support を使う。 |
| `src/typeck/text.rs` | 診断の読者の追随。閉じた範囲の表示を保ち、開いた添字も添字の表示で扱う。 |
| `src/typeck/scope/accept_tests.rs` | 受理判定の読者の追随。既存の範囲の期待を RangeIndex に包むだけで、受理・拒否の期待や入力は変えない。 |
| `src/typeck/scope/measure.rs` | 測定用の読者の追随。既存の拒否候補の絶対範囲を RangeIndex に包む。測定は未実施である。 |
| `tests/desugar_export/range_budget.rs` | 交換用試験の読者の追随。閉じた範囲を明示に読み、開いた添字や想定外の形は試験を失敗させる。JSON の期待は変えない。 |
| `tests/desugar_export/range_sources.rs` | 交換用試験の読者の追随。新しい添字を重ねて包まない。開いた添字を JSON の null に落とさず、明示に試験を失敗させる。JSON の期待は変えない。 |
| `r30/r30.17a/results.md`（改造を基準とする。本ファイル） | 実装、再現、完了条件、検査、grep、申し送りの記録。 |

単位の節に無い五つの読者（text.rs、accept_tests.rs、measure.rs、range_budget.rs、range_sources.rs）は、依頼の「読者の追随の許可」で変更した。起点付き・secrets を Top や絶対形へ落としていない。固定署名、組込みの公開署名、効果原子の被覆、由来の認定する位置は変えていない。固定署名の誤りの構成子の追加と、後の単位まで cfg(test) を付けて置いた項目はない。allow(dead_code)、unsafe、大域の可変状態、todo! は追加していない。

## 判定と Lean の対応

AtCallAdmissibleR とその instR は、全ての種類の適合する範囲の具体化で AtCallAdmissible が成り立つことを要求する。既知の添字の射影は同じ添字を使う。範囲変数どうしの被覆は同じ変数だけを認め、Top への明示拡大は RangeExpr.top_covers が全ての具体化について成り立つことを使う。通常の効果原子の RangeIndex::covers（Top は宣言の変数を覆わない）は変更していない。

未確定の添字は PendingIndex のまま保ち、解決前の受理に到達したら MissingInput で止める。At の添字の種類・範囲変数の番号は従来の admits_indices で検査し、最終の受理でも個数・種類・番号を検査する。旧 checkPathIn の既知の起点付き・secrets は従来どおり E0520、PathIn[R] は既知の絶対範囲又は未知の必要範囲を R が覆えないため E0519 で断る。

再帰の式・型の走査へ大きな局所や欄を追加していない。Pending の fallback は RangeExpr から共有表現の RangeIndex へ変えた。新しい許容判定は独立の非再帰の補助で行う。通常実行するスタック上限の5件は途中と最後の lib 全件で成功した。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   型検査の二つの表は、範囲変数の添字を持つ At の値の射影・拡大の受理、拡大先が覆わない場合と由来不明の引数の拒否、旧 checkPathIn の範囲変数の添字の拒否を、利用者の診断と公開の型検査の call_ranges で守る。内部の診断を0件とし、At と拡大元の添字が元の変数を保つことも確認する。実行試験は範囲の具体化を VM へ渡し、射影の結果と静的添字の所属検査を両方式で守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   At の変数の添字を select_index へ渡さない、fixed_index へ戻す、R を Top へ置き換える、異なる R・S を同一視する、引数の型だけから由来を認定する、実行時の静的添字の検査を省く退行である。変更前の本体に新しい試験を加えて、二つの型検査試験と実行試験が unresolved range reached fixed scope analysis の内部の診断で失敗することを確かめた。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の At の期待型の表は範囲変数の添字そのものを選ぶが、その成功値の射影・拡大へ続かない。既存の由来の表は閉じた添字だけであり、旧入口の表にも R が無かった。新しい行は指定された完全名の二表にまとめ、at_call_indices を再利用した。節にはソース上の範囲変数名が無いため、実際の節引数を普通の多相関数の入力へ渡して At と拡大先の添字を制約し、元の Result を match して由来を保った。VM の試験は型検査だけでは確認できない範囲の受け渡し・実行時の所属検査を担当し、既存の at_support を使う。既存の試験の削除と重複する準備の追加はない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の公開の型検査の入口、pipeline と実行の入口を使った。本番のコードに試験専用の公開・引数・フラグ・ラッパーを追加していない。

新しい試験に深い入れ子や長いリストは無い。各試験は10秒未満で、長い試験への分類と gc-stress 向けの大きさの調整は不要である。gc-stress の実行は今回の指定された検査に含まれず、未実施である。

## 表の行の一覧

At の表の各行は、範囲パラメータと節の剛な変数の両方で実行する（計12行）。拒否の行も内部の診断は0件である。

| 行 | 期待 | Lean の定義 |
|---|---|---|
| projection | 受理。元の R を保持 | AtCallAdmissibleR.instR、RangeIx.Covers の同じ変数 |
| same variable widening | 受理。拡大元と拡大先は同じ R | AtCallAdmissibleR.instR、RangeIx.Covers の反射 |
| top widening | 受理。拡大元は R、拡大先だけが Top | AtCallAdmissibleR.instR、RangeExpr.top_covers |
| different variable widening | E0519、notCovered | AtCallAdmissibleR.instR、異なる変数を RangeIx.Covers は認めない |
| fixed narrow widening | E0519、notCovered | AtCallAdmissibleR.instR、固定の非 Top は全ての R を覆わない |
| unknown projection | E0519 | projectRule、Required.unknown。型の添字だけから由来を認定しない |

旧 checkPathIn の表は次の4行であり、全て E0519、内部の診断0件である。

| pattern | 注釈の位置 | Lean の定義 |
|---|---|---|
| literal（/data/**） | 関数の結果 Result[PathIn[R], ScopeError] | ScopeLegacyContracts.checkPathIn、RangeIx.Covers |
| literal（/data/**） | try の束縛 PathIn[R] | 同上 |
| dynamic（引数 pattern） | 関数の結果 Result[PathIn[R], ScopeError] | checkPathInRule、Required.unknown |
| dynamic（引数 pattern） | try の束縛 PathIn[R] | 同上 |

実行の表は次の2行を Direct・Request の両方式で実行する。関数の入力の witness から R を具体化し、関数内の At の成功値を射影して返す。動的な pattern は両行とも /**、R は {root}/data/** である。

| 対象 | 期待する結果 | Lean の定義 |
|---|---|---|
| a | /project/data/a | AtCallAdmissibleR.instR、checkAt |
| /other/a | static-index | checkAt、AtFailure.staticIndex |

## 修正前の再現と途中の検査

本番のコードを変える前に次の3コマンドを実行した。全て、内部の診断 unresolved range reached fixed scope analysis で失敗した。

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_range_variable_index_projection_and_widening
```
```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2082 filtered out; finished in 0.11s
```

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::legacy_check_path_in_range_variable_index
```
```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2082 filtered out; finished in 0.08s
```

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_range_parameter_projection_runs_in_both_vm_modes
```
```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 52 filtered out; finished in 0.10s
```


試験の作成中、節引数の名前の衝突と、節の範囲変数をソース上の R で注釈しようとする入力を修正した。範囲変数に名前を導入する規則は足さず、多相関数の入力制約から実際の剛な添字を決める入力にした。また、由来不明の範囲変数の行は最終の Required の判定より前の既存の許容判定で E0519 になるため、新しい試験の unknownSource という詳細理由の要求を、単位の契約である E0519 と内部の診断0件に合わせて訂正した。行は保持し、受理・拒否の区別は変えていない。既存の試験の期待は変更していない。

途中の最初の局所試験は読者の型の追随漏れでコンパイルに失敗し、修正後の型検査の表は20件成功・1件失敗だった。上の試験の入力・診断の契約の訂正後、次の途中の検査が通った。途中の build も range_sources.rs の古い容器の読者で一度コンパイルに失敗し、明示の読み取りへ追随させた後、最後の build は成功した。fmt は最初の --check で差分を検出したため、cargo fmt --all で直してから最後に確認した。

```sh
cargo test -p benitoite --lib typeck::scoped_calls_tests
```
```text
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 2062 filtered out; finished in 2.03s
```

```sh
cargo test -p benitoite --test scoped_calls
```
```text
test result: ok. 53 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.02s
```

```sh
cargo test -p benitoite --lib
```
```text
test result: FAILED. 2044 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 108.03s
```


途中の lib 全件の失敗も、最後と同じ HTTP の sandbox の既知の6件だけだった。

## 最後の完全名と局所の検査

以下は最終のソースに対して実行したコマンドと出力の行である。コマンドは rtk proxy 経由で実行し、生の cargo の結果を記録した。各コマンドに20分の停止の上限を設け、超えたものは無かった。build・clippy・fmt の後、完全名の3件、型検査の局所全件、scoped_calls 全件、lib 全件の順に実行した。

### build
```sh
cargo build -p benitoite --all-targets
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.98s
```

終了状態: 0。コマンドの経過時間: 2.07秒。

### clippy
```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.14s
```

終了状態: 0。コマンドの経過時間: 8.26秒。

### fmt
```sh
cargo fmt --all -- --check
```

```text
標準出力・標準エラー出力は空（rtk 自身の案内を除く）。
```

終了状態: 0。コマンドの経過時間: 3.73秒。

### exact-at
```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_range_variable_index_projection_and_widening
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.12s
test typeck::scoped_calls_tests::at_range_variable_index_projection_and_widening ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2082 filtered out; finished in 1.30s
```

終了状態: 0。コマンドの経過時間: 2.64秒。

### exact-legacy
```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::legacy_check_path_in_range_variable_index
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test typeck::scoped_calls_tests::legacy_check_path_in_range_variable_index ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2082 filtered out; finished in 0.31s
```

終了状態: 0。コマンドの経過時間: 0.44秒。

### exact-vm
```sh
cargo test -p benitoite --test scoped_calls -- --exact at_range_parameter_projection_runs_in_both_vm_modes
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test at_range_parameter_projection_runs_in_both_vm_modes ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 52 filtered out; finished in 0.26s
```

終了状態: 0。コマンドの経過時間: 1.26秒。

### final-typeck
```sh
cargo test -p benitoite --lib typeck::scoped_calls_tests
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 2062 filtered out; finished in 2.03s
```

終了状態: 0。コマンドの経過時間: 2.16秒。

### final-scoped
```sh
cargo test -p benitoite --test scoped_calls
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 53 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.02s
```

終了状態: 0。コマンドの経過時間: 4.15秒。

### final-lib
```sh
cargo test -p benitoite --lib
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: FAILED. 2044 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 98.14s
```

終了状態: 101。コマンドの経過時間: 98.27秒。

失敗6件は、次節に列挙する sandbox の既知の失敗である。その他の失敗は0件である。


## sandbox の既知の失敗とスタック

最後の lib 全件の失敗は次の6件だけであり、全てソケット操作の Operation not permitted（os error 1）だった。試験の削除、ignore の追加、期待値の変更による回避は行っていない。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```


通常実行されるスタック上限の5件は全て成功した。既存の長い5件は ignored のままであり、今回新たに ignore を付けた試験は無い。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
```


## 共通の指示9の grep

```sh
git diff 1dc5685a933c2600bab2c0107be63ce5643413ee -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```text
+    RangeIndex::fixed(Range::Path(PathPattern::parse(pattern).unwrap()))
+        analysis.selected_ranges(unknown).unwrap(),
+            assert_eq!(result.selected_ranges(call).unwrap(), [RangeIndex::TOP]);
+                let index = indices.first().unwrap();
```


該当は4行で、accept_tests.rs の3行と scoped_calls_tests.rs の1行だけである。全て試験のモジュール内であり、本番の行は0、expect と as の数値変換は0である。読者の容器の変更や fmt によって追加行になった既存の unwrap も列挙した。

## 行数、計画からの調整と申し送り

B_WORK との差分（本ファイルを除く）は、本番のコードが追加105行・削除64行（差引き+41行）、試験が追加259行・削除17行（差引き+242行）である。measure.rs は試験に数えた。

- 指定されたファイルの外の変更は、上で列挙した五つの読者だけであり、「読者の追随の許可」に従う。受理の追加は範囲変数の添字の At の成功値の射影・拡大に限る。旧検査の R の添字は E0519 として拒否を保つ。
- 既存の表の範囲、拒否の行、JSON の期待は変更していない。新しい表の節の入力と、由来不明の行で確認する診断の詳細を作成中に訂正した経緯は上記のとおりである。試験の削除は無い。
- 本体・試験に後の単位を待つ仮の本体や cfg(test) の項目は追加していない。固定署名の変更と誤りの構成子の追加は無い。
- Lean のビルド、交換用試験の実行、測定、gc-stress は未実施である。交換用試験は全ターゲットの build・clippy でコンパイルを確認した。
- sandbox 外での lib 全件の失敗0、取りまとめが行う work、群 B の再レビューと取り込みは未実施である。この担当では既知の6件以外の失敗は無かった。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。範囲変数の添字は `RangeIndex` のまま由来の解析へ渡し、At の値の射影と、同じ添字・Top への拡大を受ける。別の範囲変数・固定の狭い範囲への拡大と、旧 `checkPathIn` の `PathIn[R]` は E0519 で断る。内部の診断は 0 件である。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base 1dc5685a933c2600bab2c0107be63ce5643413ee`）を走らせ、終了 0、外側 589 秒だった。
