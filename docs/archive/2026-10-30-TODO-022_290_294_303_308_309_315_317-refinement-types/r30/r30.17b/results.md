# R30.17b 式の中の At の値の射影の結果

2026-11-18。**実装と担当環境での指定の検査を完了した。** 式の中の At の値の直接射影・Top への拡大を受理し、未知の狭い値と起点の違う拡大を拒否する。lib 全件は sandbox の既知の HTTP 6件だけが失敗したため、失敗0の確認は担当環境では未達である。sandbox 外の確認と work は取りまとめに委ねる。

基準 B_WORK は `83ee9dc724586401c45dcac3fe6c5ae63c0172a1`、ブランチは `m014/r30.17b` である。作業場所は `<repo>` とする。git の書き込み操作は行っていない。

## 変更したファイルと判断

以下のパスの `src/` と `tests/` は `crates/benitoite/` の下を指す。

| ファイル | 変更と理由 |
|---|---|
| `src/typeck/scope/lower.rs` | 通常の文の由来解析に加え、式の中の直接の `pathInValue`・`widenPathIn` の読み取り位置を残す。構成子内の match は At の成功パターンだけを導入し、旧 API の事実や別名の転送を増やさない。文として辿らない式の走査には明示の作業列を使う。 |
| `src/typeck/scope/local.rs` | 式の読み取り位置では、At またはその明示拡大に由来する、同じ成功値番号の `Checked` だけを規則の引数へ渡す。未選択の添字は `Selected(NodeId)` のまま残し、既存の型制約による解決と被覆判定へ接続する。 |
| `src/typeck/scoped_calls_tests.rs` | 指定の型検査の表を追加し、受理・拒否・診断・At の選んだ添字を通常のソースから観測する。共通の補助は、標準宣言を取得できない場合に入力と診断を示すようにした。 |
| `tests/scoped_calls/at.rs` | 式内の射影で保存された絶対パスを読む実行試験を追加する。リテラルと期待型の各入力を、VM の Direct・Request の両方で実行する。R30.14 で bind へ移した構成子内の match とリスト内の三射影を、追加の行で元の式に戻す。既存の行は変更していない。 |
| `r30/r30.17b/results.md` | 本記録。 |

At のリテラルの添字を既定値の Top に変える方式は採用していない。既知の起点付き・secrets の添字を保ったまま、由来を読み取る位置を増やした。未知の値、別名、関数の戻り値、射影の戻り値には由来を作らない。文の記録のない旧 API の呼び出しは従来の `factFree` のままである。

Lean の `Typing.lean` の `AtCallAdmissible.mk`・`.text` は、添字の整形式性と種類を要求し、pattern と同じ添字への固定を要求しない。`RangeTyping.lean` の `AtCallAdmissibleR` は全ての合法な範囲の具体化でこの条件を要求する。本変更は既存の選択した添字・成功値の由来を保持し、既存の `scope_value_covers` と署名の被覆判定を通す。異なる起点への拡大を受ける規則は加えていない。

新しい公開の型・欄・構成子・関数、固定署名の変更、誤りの構成子の追加、後の単位まで `#[cfg(test)]` を付ける項目は無い。非公開の `Instruction`・`Work` だけを拡張した。読めない式・文と、対応する呼び出しが無い読み取りは `ScopeInputStop::MissingInput` で止め、成功扱いにしない。再帰の型検査・型変換の関数には局所や欄を追加していない。新しい式の走査は作業列を使い、大きな分岐の補助には `#[inline(never)]` を付けた。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   型検査の表は、At の成功値を式内で直接射影・Top へ拡大できること、選んだ起点付き・secrets の添字を保持すること、未知の狭い値と異なる起点への拡大を E0519 で断ることを守る。旧 API の同形の入力との受理・拒否の一致も観測する。実行試験は、式内の射影が、At に保存された解決済みの絶対パスを VM の両方式で返す契約を守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   構成子の引数内を読まない、構成子内の match の成功値を結び付けない、読み取りで添字を Top や絶対形へ置き換える、未知の狭い値を認定する、起点の名前を無視して拡大する、射影が相対パスを返す、脱糖・コード生成で式内の範囲の受け渡しを失う変更で失敗する。新しい二試験は基準の本番コードで E0401 によって失敗することを確認した。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の At の試験は、R30.14 の処置で射影を bind の右辺へ移しており、式内の読み取りを観測しない。指定された型検査の表を主とし、実行試験は型検査だけでは届かない脱糖・コード生成・格納した絶対パス・VM の二方式の接続だけを追加で観測する。実行の準備は既存の `at_support::run` を共有し、拒否の検査を実行層で重ねていない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。型検査の既存の公開境界と通常のソースを使う。実行試験も既存の pipeline と run の本番入口を使い、処理系内部を差し替えていない。

テストの削除、ignore の追加、既存の期待値の変更は無い。新しい試験に深い入れ子・長いリストは無く、通常の各試験は10秒未満である。長い試験への分類と gc-stress の大きさの調整は不要と判断した。gc-stress は今回の指定の検査に含まれず、未実施である。

## 表の行

`typeck::scoped_calls_tests::at_value_projected_inside_expression` は次の6入力と10操作の直積、計60行である。受理42行、拒否18行である。全行で内部の診断が無いことを確かめ、At の受理行では選択した添字も確かめる。

| 入力 | pattern と添字の決め方 | 拡大先の拒否の行 |
|---|---|---|
| legacy literal | 旧 API、リテラル `/data/a` | `/other/**` |
| At absolute literal | リテラル `/data/a` | `/other/**` |
| At absolute expected | 動的な pattern、注釈 `/data/a` | `/other/**` |
| At based literal | リテラル `{root}/data/a` | `{cwd}/data/**` |
| At based expected | 動的な pattern、注釈 `{root}/data/a` | `{cwd}/data/**` |
| At secrets literal | リテラル `{secrets}` | `{root}/**` |

| 操作 | 期待 |
|---|---|
| constructor argument | 構成子の引数内の直接射影を受理 |
| match inside constructor | 構成子の引数内の match の成功値の直接射影を受理 |
| function argument | 関数の引数内の直接射影を受理 |
| match arm | 式内の match の腕の直接射影を受理 |
| top widening | 式内の Top への直接拡大を受理 |
| unknown top projection | 未知の Top の引数の射影を受理 |
| partial application stays ordinary | プレースホルダ付きの部分適用を従来の Top の関数値として受理 |
| unknown narrow projection | 未知の狭い引数の射影を E0519 で拒否 |
| unknown narrow widening | 未知の狭い引数の拡大を E0519 で拒否 |
| different index widening | 異なる起点など、覆わない添字への拡大を E0519 で拒否 |

At の拒否行では、未知の二操作は `reason: unknownSource`、覆わない拡大先は `reason: notCovered` も確認する。旧 API は理由の細分を固定せず E0519 を確認する。同じ絶対形の受理・拒否は一致し、起点付きと secrets も同じ操作の組で確認する。

`at_expression_projection_returns_resolved_absolute_path` は、リテラルと期待型の2入力について、構成子内の射影、構成子内の match、リスト内の三射影の3行を実行する。各行を Direct・Request の両方で実行し、計12実行である。前二行は `/project/data/a`、三射影の行は `/project/data/a|/project/data/a|/project/data/a` を期待する。


## 修正前の再現と途中の確認

新しい二試験を置き、本番の lower.rs と local.rs を B_WORK の内容と組み合わせて実行した。基準の内容は読み取り専用の `git show` で取得し、実行後は作業版へ戻した。git の reset・checkout 等は使っていない。以下の抜粋は記録へ写しており、一時ログを根拠として参照していない。

```text
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_value_projected_inside_expression
At absolute literal/constructor argument:
E0401: expected `Scope.PathIn`, found `Scope.PathIn["/data/a"]`
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2083 filtered out; finished in 0.83s
```

終了状態101。コマンドの経過時間24.46秒。旧 API の行の後、At の構成子内の射影が意図した E0401 で失敗した。

```text
cargo test -p benitoite --test scoped_calls -- --exact at_expression_projection_returns_resolved_absolute_path
E0401: expected `Scope.PathIn`, found `Scope.PathIn["{root}/data/**"]`
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 53 filtered out; finished in 0.10s
```

終了状態101。コマンドの経過時間15.00秒。実行へ進む前の型検査で失敗した。

途中にスタックの試験を実行した。

```text
cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack_
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2074 filtered out; finished in 1.37s
```

終了状態0。ignored の5件は既存の長い試験であり、ignore を追加したものではない。

### 差分レビューで見つけた部分適用の入口

最初の局所検査と lib 全件の後、`ReadAt` を呼び出しの名前だけで作ると、ScopeCall として登録されないプレースホルダ付きの部分適用にも付くことを見つけた。次の通常のソースを CLI の check へ渡し、終了状態3と `scope input stopped before range selection` を再現した。

```text
import Benitoite.Unofficial.Scope
function main() -> Unit
 bind checked <- Scope.checkPathIn(pattern: "/**", path: "/x")
 bind project <- Scope.pathInValue(_)
 ()
end function
```

```text
<repo>/target/debug/benitoite check <input.bnt>
internal error: internal compiler error
   = note: the error occurred in the check stage
   = note: scope input stopped before range selection
```

同じ契約を指定の型検査の表の `partial application stays ordinary` の行に加えた。修正前にその行が内部の診断で失敗することを確かめてから、読み取り位置を作る条件を、引数が一つで通常の値引数または正しい名前付き引数である直接呼び出しに限定した。builder とプレースホルダは従来の経路に残す。

```text
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_value_projected_inside_expression
legacy literal/partial application stays ordinary: kind: Internal
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2083 filtered out; finished in 0.58s
```

終了状態101。この失敗に対する入口の修正後、build・clippy・fmt・完全名の試験・関係する試験・lib 全件を全て実行し直した。最終の結果だけを次節に記す。


## 最終の完全名と局所の検査

以下は部分適用の入口の修正後の最終ソースに対するコマンドと出力の行である。コマンドは `rtk proxy` 経由で実行し、生の cargo の出力を記録した。各コマンドに20分の上限を設け、超えたものは無かった。build・clippy・fmt の後、完全名の二試験、Scope 周辺、範囲呼び出しの型検査、scoped_calls 全件、lib 全件の順に実行した。

### build

```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 23.92s
```

終了状態0。コマンドの経過時間23.99秒。

### clippy

```text
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.33s
```

終了状態0。コマンドの経過時間7.46秒。

### fmt

```text
cargo fmt --all -- --check
（出力なし）
```

終了状態0。コマンドの経過時間3.74秒。

### final-exact-lib

```text
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_value_projected_inside_expression
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.15s
test typeck::scoped_calls_tests::at_value_projected_inside_expression ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2083 filtered out; finished in 4.80s
```

終了状態0。コマンドの経過時間6.23秒。

### final-exact-integration

```text
cargo test -p benitoite --test scoped_calls -- --exact at_expression_projection_returns_resolved_absolute_path
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test at_expression_projection_returns_resolved_absolute_path ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 53 filtered out; finished in 0.70s
```

終了状態0。コマンドの経過時間1.76秒。

### final-scope

```text
cargo test -p benitoite --lib typeck::scope
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 52 passed; 0 failed; 1 ignored; 0 measured; 2031 filtered out; finished in 6.58s
```

終了状態0。コマンドの経過時間6.74秒。

### final-typeck

```text
cargo test -p benitoite --lib typeck::scoped_calls_tests
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 2062 filtered out; finished in 5.28s
```

終了状態0。コマンドの経過時間5.40秒。

### final-scoped

```text
cargo test -p benitoite --test scoped_calls
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 54 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.22s
```

終了状態0。コマンドの経過時間4.38秒。

### final-lib

```text
cargo test -p benitoite --lib
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: FAILED. 2045 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 99.06s
```

終了状態101。コマンドの経過時間99.22秒。

## sandbox の既知の失敗とスタック

最終の lib 全件の失敗は以下の6件だけである。ソケット操作の `Operation not permitted (os error 1)` が4件、`Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` が2件だった。**sandbox の既知の失敗**とし、今回の変更の失敗と区別する。試験の削除・ignore の追加・期待値の変更は行っていない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

既知の6件を除く失敗は0である。ただし、「lib の全件の失敗0」は担当環境では未達であり、sandbox 外での実行を取りまとめに委ねる。通常実行する `pipeline::tests::stages_fit_the_measured_stack_*` の5件は、最終の lib 全件でも全て成功した。既存の長い同試験5件は既定の ignore のままで、未実施である。

## 共通の指示9の grep

```sh
git diff 83ee9dc724586401c45dcac3fe6c5ae63c0172a1 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は次の1行である。終了状態0。

```text
+                                    .unwrap(),
```

`src/typeck/scoped_calls_tests.rs` の試験内で、固定の範囲文字列を期待する添字へ読む箇所である。本番のコードの該当行は0であり、本番での unwrap・expect・数値の as の追加は無い。

## 行数、計画からの調整と申し送り

- 本番のコードは追加250行・削除32行（差し引き218行増）、試験は追加236行・削除2行（差し引き234行増）である。成功パターンの読み取りを共通の補助へまとめた。試験を削除したものは無く、既存の試験は残した。
- 計画の受理の範囲、固定署名、標準の署名は変えていない。静的な添字の選択を変える必要は無く、`scoped_calls.rs` と `scope/accept.rs` は変更していない。触ったファイルは全て単位の許可された範囲にある。
- 単位 .17b の節には「途中の検査」のコマンドが無いため、直前の .17a と同じ範囲呼び出しの型検査・scoped_calls 全件・lib 全件に、変更した由来解析の `typeck::scope` と途中のスタックの試験を加えた。差分レビューで見つけた部分適用は短い CLI 入力で再現し、同じ表の行で退行を防いだ。
- 新しい試験を最終のソースで完全名ごとに実行し、どちらも `test result: ok. 1 passed` を確認した。型検査の表は全60行を通過した。実行の表は、R30.14 の元の式へ戻した行を含め全12実行を通過した。
- Lean のビルド、gc-stress、測定、sandbox 外での lib 全件、work、群 B の再レビューと取り込みは未実施である。work と取り込みは依頼どおり取りまとめが行う。
- 一つのコマンドが20分を超えたものは無い。追加の署名の判断や受理規則の判断を要する停止事項は無い。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。式の中で直接使われる At の成功値だけを由来の解析へ接続し、旧 `checkPathIn` と同じ受理にした。由来の分からない値の射影・拡大は Top だけを受け、起点の違う範囲への拡大は断る。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base 83ee9dc724586401c45dcac3fe6c5ae63c0172a1`）を走らせ、終了 0、外側 582 秒だった。
