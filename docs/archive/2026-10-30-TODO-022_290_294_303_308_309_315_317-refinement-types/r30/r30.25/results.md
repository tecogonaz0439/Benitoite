# R30.25 実装の結果

## 基準と範囲

基準 B_WORK は `430ef3d74aa7dad48f0678e2b19145f43f35dd4b`。開始時の HEAD と一致し、差分は無かった。作業場所は `<repo>`。git の書き込み操作とネットワークへの接続は行っていない。新しい改造や依存の更新を行わず、了承済みの単位を実装した。

依頼文が指す R30.25 の節は、現在 [units-de.md](../units-de.md#r3025-refinementcheck-の-δ参照インタプリタと-vm-との照合) に分割されている。節の内容と依頼文の写しに食い違いは無かった。`detail.md` 第5.0節、`units.md` の冒頭、`signatures.md` 第8.0・8.1・8.3・8.4節、Lean の `RefinementCheck.accepts`・`run`・`delta`・`ok`・`errorValue` と `Val.toTerm?`、R30.24 の実装と試験を読んだ。

参照インタプリタは `CompKind::App` の `ValKind::RefineCheck` から IR の計画を借りる。引数の先頭を検査対象、それに続く値を計画の環境とし、計画を作り直さずに実行する。関数値は既存の脱糖が作るラムダを使い、通常の自由変数の捕捉で環境を保持する。裸の `RefineCheck` を値として返す形は内部の誤りとする。

参照側の値から項への変換は、独自の `Value` を直接読み、明示の `Vec` で走査する。スカラー・List・Map・Set・宣言された data/record・対象の値を扱う。構成子のタグと欄数、宣言と節点の番号、環境の件数と出どころを検査する。観測しない型パラメータの位置は `None` のまま残す。Set・Map の Counted の鍵は、既に重複を除いた実行時の要素ごとに異なる番号とする。sort の無い層は自己変数を観測せず、環境だけで評価する。外側の層は内側から評価し、偽・評価不能は `CheckError` とする。読めない形や計画の不整合は `Stop::Internal` とする。

固定署名、型検査の受理規則、At と範囲値の受理規則、VM の呼び出しの枠は変更していない。再帰する `Machine::value` には局所や欄を追加していない。App の追加処理は `#[inline(never)]` の補助へ分けた。`index.rs` は既に計画を葉として扱い、隠れた引数を通常の App の引数として走査するため、変更不要だった。

## 変えたファイルと共有する部分

以下のパスは `crates/benitoite/` からの相対パスである。

| ファイル | 理由 |
|---|---|
| `src/refinterp/convert.rs` | 独自の値を直接観測し、IR の計画で外側の篩を検査する処理を追加 |
| `src/refinterp/eval.rs` | RefineCheck の App を実行へ接続。辞書の付いた呼び出しと裸の値は明示の内部の誤り |
| `src/refinterp/tests.rs` | 完了条件の比較表、壊れた IR と評価不能の表、深い値と長いリストの比較。既存の準備をまとめ、同じコア IR から VM のコードを生成する形へ変更 |
| `src/runtime/refine_check.rs` | 読者の追随と共通化。値を含まない Cursor・Scopes・keys_view をクレート内で共有し、閉じた評価を evaluate_layer へ抽出 |
| `src/builtins/funcs/refinement.rs` | 読者の追随と共通化。計画と環境の検証を validate_plan へ抽出。Result と CheckError の構築手順・長さの検査を check_result へ抽出 |

本書も新規に作成した。指定外の二つのファイルは、依頼文の「読者の追随の許可」と「VM と参照インタプリタの共通部分を共有する」に従って変更した。これらの補助はクレート内のもので、固定した公開署名は変えていない。

共有するのは、計画の具体化と鍵の観測方法の判定、計画と隠れた引数の契約、閉じた述語の評価、結果の構成子のタグと構築順序である。`check_result` は文字列と一欄の構成子の確保を各実行器の関数に委ねる。参照側は Rc の文字列と独自の構成子を直接作り、VM のヒープや値の表現を経由しない。値の項への変換も各実行器が独立に行うため、この境界の照合を保つ。

## 試験の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   `refinement_check_matches_vm` は、同じコア IR の計画から、参照側と VM の direct/request が同じ終了結果・出力・expected を返す契約を守る。`refinement_check_invalid_ir_and_unevaluable_predicate` は、評価不能を成功にせず、読めない IR を内部の誤りとして止める契約を守る。`refinement_check_deep_and_long_values_match_vm` は、深い data と長いリストを観測・解放する際に Rust の再帰へ依存せず、両実行経路が同じ結果になることを守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   参照側への計画の未接続、隠れた環境の順序や関数値の捕捉の誤り、多相の data のタグの取り違え、Counted の鍵の欠落による大きさの誤り、sort の無い目標を観測する誤り、expected の表示や構成子の変更で比較表が失敗する。評価不能を真にする変更、件数・出どころ・タグ・欄数の検査の削除で不正 IR の表が失敗する。値の走査や解放を再帰で書き換えると深い値の表が失敗し得る。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   R30.24 の試験は VM の接続を守るが、参照側独自の観測・捕捉・環境の読み出しに届かない。既存の値変換の試験も、この RefineCheck の接続を実行しない。主な比較は一つの表にまとめ、既存の run_range_comparison の準備を再利用した。壊れた IR と深い値も参照実行の入口で検査し、非公開の変換関数だけを呼ぶ試験は作っていない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。ソースの検査・脱糖・コード生成・参照実行・VM は本物を使う。不正 IR の表だけ、脱糖済みの呼び出しを意図的に壊して run の入口へ渡す。本番の補助の共有は両実行器の本番コードが利用し、試験専用の公開範囲・フラグ・注入引数は追加していない。

テストの削除・ignore の追加・既存の期待の弱化は行っていない。追加した試験は3件である。比較表は実装前に実行し、`Internal("refinement check execution is not implemented")` で失敗することを確認した。

## 完了条件の比較表

`refinterp::tests::refinement_check_matches_vm` の最初の13行は R30.24 の入力である。各行の成功と拒否を同じ表で照合し、全行で参照側と direct/request の出力と終了結果を比較する。

| 行 | 観測する結果 |
|---|---|
| scalar | 443 を持つ Ok、0 の Error、正確な `Integer{x \| 0 < x}` の expected |
| list length | 非空リストの成功、空リストの拒否 |
| record | low <= high の成功、逆順の拒否 |
| evaluated once | 成功・失敗で一度ずつ値を評価し、出力は `value\nvalue\n` |
| runtime environment | 同じ値4を n=5/3 で検査し成功・拒否 |
| captured environment | n=5/3 を捕えた検査関数を別の閉包から呼んで成功・拒否 |
| none sort target | T=Integer・関数型・Pos、具体的な関数型の目標で成功・拒否 |
| polymorphic set and map | Integer・Shape の鍵。重複を除いた Set.size=2・Map.size=1 に対し n=1/2/3 の結果を比較 |
| polymorphic function values | 多相関数内の局所の検査関数値、高階関数への引数、List[T] を捕えて返す閉包の三変種 |
| two data types | タグ0を持つ Shape・Color を同じ多相関数へ渡し、直接呼び出しと返された関数値で成功・拒否 |
| data collection environment | 具体的な List[Shape] の環境を直接の検査と検査関数値で読む |
| recursive data | Forest の Tree の構成子の判定と size。成功、違う構成子、size=0 |
| recursive record | Tree の value と children。成功、value=0、空の children |
| expected: list | Error の expected を main の Error として返し、`List[Integer]{xs \| 0 < List.length(xs)}` と照合 |
| expected: record | 同様に `Span{s \| Span.low(s) <= Span.high(s)}` と照合 |

追加した不正 IR の表は16行である。accepted は元の443を持つ Ok、false と unevaluable は正確な expected を持つ Error である。wrong value、missing value、extra value、missing node、bare root、all layers、missing environment、wrong source、wrong hidden index、unobserved environment、wrong data tag、wrong data arity、cyclic layers の13行は内部の誤りとする。各行に対応する Lean の定義名をコメントに書いた。

深い値の表は、Tree.Branch の受理と Leaf の拒否、非空リストの受理と空リストの拒否を含む。通常構成では深さ256・リスト長1024、gc-stress では深さ32・リスト長64である。先に深さ32・長さ64を通常構成で試行し、0.33秒で成功した。この規模から、最終規模も数秒以内と見積もって実行した。10秒を超える試験は追加しておらず、長い試験にはしない。

## 実行の記録

以下のコマンドは `<repo>` で実行した。出力の手元のパスは `<repo>` に置き換える。実行には出力を保持する `rtk proxy` を使用した。

### 完全名での確認

済み。コマンド全体の所要時間は 21.35 秒。

```text
cargo test -p benitoite --lib -- --exact refinterp::tests::refinement_check_matches_vm
test refinterp::tests::refinement_check_matches_vm ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2099 filtered out; finished in 3.49s
```

済み。コマンド全体の所要時間は 0.37 秒。

```text
cargo test -p benitoite --lib -- --exact refinterp::tests::refinement_check_invalid_ir_and_unevaluable_predicate
test refinterp::tests::refinement_check_invalid_ir_and_unevaluable_predicate ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2099 filtered out; finished in 0.20s
```

済み。コマンド全体の所要時間は 0.83 秒。

```text
cargo test -p benitoite --lib -- --exact refinterp::tests::refinement_check_deep_and_long_values_match_vm
test refinterp::tests::refinement_check_deep_and_long_values_match_vm ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2099 filtered out; finished in 0.71s
```

済み。コマンド全体の所要時間は 18.57 秒。

```text
cargo test -p benitoite --features gc-stress --lib -- --exact refinterp::tests::refinement_check_deep_and_long_values_match_vm
test refinterp::tests::refinement_check_deep_and_long_values_match_vm ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2099 filtered out; finished in 0.27s
```

済み。コマンド全体の所要時間は 3.45 秒。

```text
cargo test -p benitoite --features gc-stress --lib -- --exact refinterp::tests::refinement_check_matches_vm
test refinterp::tests::refinement_check_matches_vm ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2099 filtered out; finished in 3.32s
```

通常構成の深い値の最終試験は0.71秒、gc-stress の最終試験は0.27秒であった。比較表の試験も通常構成とgc-stressで10秒以内だった。コンパイル時間は上のコマンド全体の所要時間に含め、試験本体の時間と区別する。

### 実装前の失敗

比較表の最初の13入力を実装前に実行した。

```text
cargo test -p benitoite --lib -- --exact refinterp::tests::refinement_check_matches_vm
left: Stopped { stop: Internal("refinement check execution is not implemented"), ... }
right: Finished(Ok)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2097 filtered out; finished in 0.26s
```

途中の新しい試験のコンパイルでは Const のモジュールの指定を修正した。深い値の入力は、複数引数の関数に名前を付ける規則（E0449）に合わせて修正した。clippy の初回は `chunks_exact_to_as_chunks` と試験の `wildcard_enum_match_arm` を指摘したため、Map の端数の検査を保って `as_chunks::<2>()` へ変更し、試験の CompKind の残りを列挙した。期待値や拒否の行は変更していない。

### 局所の静的な検査

済み。コマンド全体の所要時間は 20.34 秒。

```text
cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.23s
exit 0
```

済み。コマンド全体の所要時間は 22.68 秒。

```text
cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 22.53s
exit 0
```

済み。コマンド全体の所要時間は 3.74 秒。

```text
cargo fmt --all -- --check
exit 0
```

`cargo fmt --all -- --check` は標準出力・標準エラー出力ともに整形差分を報告しなかった。先に `cargo fmt --all` を実行して整形した。

### 最後の lib 全件と途中の検査

sandbox の既知の失敗。2061件成功・6件失敗・33件無視であり、下の6件以外の失敗は無かった。コマンド全体の所要時間は 100.9 秒。

```text
cargo test -p benitoite --lib
running 2100 tests
test result: FAILED. 2061 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 100.68s
exit 101
```

済み。45件成功・0件失敗・1件無視。コマンド全体の所要時間は 4.77 秒。

```text
cargo test -p benitoite --lib refinterp::
running 46 tests
test result: ok. 45 passed; 0 failed; 1 ignored; 0 measured; 2054 filtered out; finished in 4.64s
exit 0
```

lib の6件は、いずれもソケット操作で次の誤りとなった。

```text
Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

既定の lib で実行する `pipeline::tests::stages_fit_the_measured_stack_*` の5件は成功した。もともと ignore の5件は追加で実行していない。参照インタプリタの1件の無視は、既存の `refinterp::convert::tests::million_element_lists_and_million_deep_constructors_round_trip_and_drop` である。本単位で無視を追加したものではない。

## 差分の監査

共通の指示9のコマンドを実行した。

```sh
git diff 430ef3d74aa7dad48f0678e2b19145f43f35dd4b -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は次の2行である。

```diff
+            .unwrap();
+        let def = core.defs.iter_mut().find(|def| def.name == "main").unwrap();
```

両方とも `src/refinterp/tests.rs` の試験のモジュール内である。前者は共有するパイプラインの準備で compile の結果を開く行、後者は不正 IR の試験で main の定義を引く行である。本番のコードの該当行は0行である。新しい unsafe・todo!()・作業IDの本番コードへの記載も無い。

`git diff --check` は終了0、出力なしだった。変更した本番のソースは406行追加・56行削除（差し引き350行追加）、試験は573行追加・2行削除（差し引き571行追加）である。既存のテストの削除は無い。試験の準備は別のパイプラインの二度目のコンパイルをやめ、同じコア IR から一度コードを生成する形にまとめた。

## 計画からのずれと申し送り

- R30.25 の節の場所が `units.md` から `units-de.md` へ分かれていた。指示の内容に食い違いは無かった。
- 依頼文の許可に従い、指定の参照側のファイルに加え、共有処理のために `runtime/refine_check.rs` と `builtins/funcs/refinement.rs` を変更した。値の表現を介する変換は共有していない。
- 必須の比較表に加え、expected を明示の結果として返す2行、不正 IR と評価不能の16行、深い値と長いリストの試験を追加した。型検査の受理規則を変える必要は無かった。
- 参照側の未実装の停止は実行へ差し替えた。裸の RefineCheck、辞書の付いた呼び出し、読めない値や計画は明示の内部の誤りにする。
- `tests/desugar_export/exchange.rs` の unsupported は変更していない。`rg -n 'unsupported\("refinement check"\)' crates/benitoite/tests/desugar_export` は2345行と2541行の2箇所を報告した。Lean 側の対応は別の担当へ残る。
- 作業末の `scripts/check.sh --level work` は未実施である。取りまとめからの補足に従い、取りまとめが実行する。本単位は、指定された局所の build・clippy・fmt、完了条件の完全名、lib 全件、参照インタプリタ全件を実行した。
- sandbox の外での HTTP 6件の再確認と取り込みは取りまとめへ申し送る。各コマンドは20分以内に終わり、時間による中断は無かった。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。共有したのは計画の具体化と閉じた述語の評価（`runtime/refine_check.rs`）と、計画の検証と結果の構築の手順であり、参照インタプリタの値を VM の値へ変換する処理は無い。work は別機で走らせた: `scripts/check.sh --level work --base 430ef3d74aa7dad48f0678e2b19145f43f35dd4b`（自動の選択、統合テストの全て）、外側 626 秒、終了 1。失敗は `random_programs::random_differential` の 60 秒の予算の超過一件だけで、反例は 0 件（300 本、72.8 秒。同じ別機の R30.23 の前は 71.4 秒）だった。lib は 2,067 件が成功した。
