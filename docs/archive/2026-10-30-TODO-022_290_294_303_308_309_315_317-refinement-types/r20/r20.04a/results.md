# R20.04a 構成子の名前（J-R20-1 の決定の案 B）

2026-11-13。基準 B_WORK は `45b5047d438acfb31b2edc80c00129d5dddc57f6`、ブランチは `m014/r20.04a`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作はしておらず、コミット・checkout・branch・stash・reset を行っていない。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/types/refine.rs` | `ConName`（`ConNameRepr`・`canonical_constructor_binding`・6 つの公開の関数・`Ord`/`PartialOrd`）を足し、`Pred::ConstructorIs` と `Term::DataValue` の構成子の欄を `BindingId` から `ConName` へ変えた。`Term` の手書きの trait と `shift`・`bind`、`Pred` の手書きの trait と `shift`・`bind` の構成子の腕、既存テストの構成、5 件のテスト（`types::refine::tests`） |
| `crates/benitoite/src/typeck/refine_lower.rs` | `Pred::ConstructorIs` を作る箇所で `ConName::declared(constructor)` を作る |
| `crates/benitoite/src/typeck/decls.rs` | 生成判定関数の結果の述語で `ConName::declared(constructor)` を作る |
| `crates/benitoite/src/types/mod.rs` | 述語と項の表示を `constructor.text()` に変えた（宣言された名前の字面は今と同じ `#<n>`） |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 試験の構成の二箇所で `ConName::declared` を作る |

触ったファイルはこの 5 ファイルだけである。署名の変更は単位の節が指定した `ConName` と二つの欄だけで、他の公開の型・構成子・関数の引数と戻り値は変えていない。`..` で読む腕（`src/ir/decision/arena.rs` など）は、コンパイラが示した箇所が無かったので触っていない。

## 実装の概要

- `ConName` を signatures.md 第1.2節の形で置いた。内部は `Declared(BindingId)` と `Text(Arc<str>)` の二つである。`from_text` は正規の `#<n>`（先頭の 0 が無い十進で `u32` に収まる）だけを `Declared` にし、それ以外は字面のまま `Text` に持つ。`Text` が正規の `#<n>` を持つ経路は無いので、導出した等号は Lean の `String` と同じく字面の一致になる。空の名前は `Text("")` で、空の名前どうしは一致し、宣言された名前とは一致しない。
- `Ord` は、宣言された名前どうしは束縛の番号の数の順、宣言された名前は他の字面より前、他の字面どうしは字面の byte の順にした。型検査が作る名前はすべて宣言された名前なので、述語・型の順序、`EffectSet::insert_failure` の保存の順、`Failure.Fail[...]` の表示の順は書き換えの前と同じになる。
- 束縛の番号から名前を作るのは `ConName::declared` だけにした。`refine_lower.rs` の `isC` の写しと `decls.rs` の `tester_pred` は `ConName::declared` を使う。受け手の名目型の検査（`constructor_receiver_ok`）と生成判定関数の情報（`TesterInfo`）は束縛の番号のままである。
- 表示は `types/mod.rs` の二箇所で `constructor.text()` を使う。宣言された名前の字面は `#<n>` のままである。
- `ConName` は `Copy` ではないので、`Term` の手書きの `Clone`/`shift`/`bind` と `Pred` の手書きの `Clone`/`shift`/`bind` では名前を `clone` する。`Text` は `Arc<str>` を共有するので、この複製は字面の写しを作らない。
- この単位の関数は計上器を受け取らないので、steps の使用数は条件にしていない（signatures.md 第1.4節、所見17の②）。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test ... ok` も出力された。次の表は `test result` の行を写したものである。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 1 | `types::refine::tests::con_name_identity_is_text` | `cargo test -p benitoite --lib -- --exact types::refine::tests::con_name_identity_is_text` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 0.00s` | 0 | 0.15 秒 |
| 2 | `types::refine::tests::con_name_order_keeps_binding_order` | `cargo test -p benitoite --lib -- --exact types::refine::tests::con_name_order_keeps_binding_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 0.00s` | 0 | 0.09 秒 |
| 3 | `types::refine::tests::failure_types_keep_order_and_display` | `cargo test -p benitoite --lib -- --exact types::refine::tests::failure_types_keep_order_and_display` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 0.00s` | 0 | 0.09 秒 |
| 4 | `types::refine::tests::constructor_fields_use_con_name` | `cargo test -p benitoite --lib -- --exact types::refine::tests::constructor_fields_use_con_name` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 0.00s` | 0 | 0.09 秒 |
| 5 | `types::refine::tests::constructor_is_and_data_value_keep_lean_shape` | `cargo test -p benitoite --lib -- --exact types::refine::tests::constructor_is_and_data_value_keep_lean_shape` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 0.00s` | 0 | 0.09 秒 |

`failure_types_keep_order_and_display` の期待は、書き換えの前に今のソース（`constructor: BindingId` の形）で同じテストを走らせ、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1573 filtered out; finished in 0.00s` を得て記録した。保存の順は `#9`・`#10`・`#99`・`#100` で、表示は `Failure.Fail[Integer{v | constructor_is(v, #9)}]` などの文字列である。書き換えの後も同じ期待で通った。

「既存の `types::refine::tests` と `typeck::tests::refinement` の全件が通る」は次のとおりである。取り込みの前の件数も同じコマンドで測った。

| 実行 | 取り込みの前の出力の行 | 取り込みの後の出力の行 | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| `cargo test -p benitoite --lib types::refine` | `test result: ok. 17 passed; 0 failed; 2 ignored; 0 measured; 1554 filtered out; finished in 1.77s` | `test result: ok. 22 passed; 0 failed; 2 ignored; 0 measured; 1554 filtered out; finished in 1.63s` | 0 | 1.74 秒 |
| `cargo test -p benitoite --lib typeck::tests::refinement` | `test result: ok. 73 passed; 0 failed; 0 ignored; 0 measured; 1500 filtered out; finished in 3.17s` | `test result: ok. 73 passed; 0 failed; 0 ignored; 0 measured; 1505 filtered out; finished in 2.92s` | 0 | 3.01 秒 |

`types::refine` は 5 件増えた（足した 5 件）。`typeck::tests::refinement` は件数が変わらない。どちらも失敗は 0 件である。

取りまとめが行う反例の台本 87 件（`r10a/r10a-stage-fix/sweep/run.sh`）は、この単位では実行していない（未実施。取りまとめの担当）。

## test-audit の作成時の関門

問いは `SKILL.md` の文のまま写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。

| テスト | 問1 | 問2 | 問3 | 問4 |
|---|---|---|---|---|
| `con_name_identity_is_text` | 構成子の名前の等号が字面の一致であり、正規の `#<n>` だけが束縛の番号に戻ること（`from_text("#12") = declared(12)`、`#012` は別の字面、空の名前どうしは一致） | `from_text` の正規化を崩す（`#012` を宣言された名前にする、`#0` を字面にする、`u32` の外を受理する）、空の名前を特別な値にする、`text` と `binding` の戻しを入れ替える | `handwritten_traits_agree_with_structural_order` と `term_impls_match_derived` は宣言された名前の等号・順序だけを見て、字面から作った名前、空の名前、正規の形の判定を通らない | なし。公開の `ConName` の関数だけを使う |
| `con_name_order_keeps_binding_order` | 宣言された名前どうしが束縛の番号の数の順に並び、宣言された名前が他の字面より前、他の字面どうしが字面の byte の順になること | 順序を字面の順にする（`#10 < #9`、`#100 < #99`）、宣言された名前と他の字面の順を逆にする、`Text` の比較を番号の比較にする | 既存の順序のテストは `declared(1)` と `declared(2)` だけで、番号の順と字面の順が一致する。99 と 100 の対照が無い | なし。`Ord` の公開の契約だけを使う |
| `failure_types_keep_order_and_display` | 構成子だけが違う失敗型を `EffectSet::insert_failure` に入れたとき、保存の順と `Failure.Fail[...]` の表示が書き換えの前と同じであること（9/10 と 99/100） | 順序を字面の順にする、表示の字面を変える、`insert_failure` の整列を外す | 失敗型の列の順と表示を、構成子の番号の対照で確かめるテストは無い。`handwritten_traits_agree_with_structural_order` は `Pred` の順序だけを見る | なし。`EffectSet`・`Ty`・`TyNames` の公開の API だけを使う |
| `constructor_fields_use_con_name` | 二つの欄が `ConName` を持ち、`FieldRef` の構成子は `BindingId` のままであること（型が違えばコンパイルの誤りになる） | 欄の型を `BindingId` へ戻す、`FieldRef` の欄を `ConName` にする、`text` と `binding` の対応を崩す | `FieldRef` と `TesterInfo` が束縛の番号のままであることを、型の上で確かめるテストは無い | なし。テストの中で値を組み立てるだけである |
| `constructor_is_and_data_value_keep_lean_shape` | 空の名前の原子と任意の字面の `DataValue` が Lean の観測の原子と同じ形で `shift`・`bind`・`check_sorts` を通り、名前が値の移動で変わらないこと | 空の名前を断る、任意の字面を断る、`shift`・`bind` で名前を落とす・`BindingId` に戻す、`check_sorts` が位置の中の変数を見ない | `shift_then_bind_matches_lean_predbind_examples` は宣言された名前の `DataValue` と `ConstructorIs` だけを通り、空の名前と任意の字面を通らない | なし。公開の `Pred`・`Term`・`ConName` と `TestCtx` を使う |

5 件は独立した契約を一つずつ持つ。本番のコードが必要としない差し込み口は足していない。`TestCtx` は既存のテストの補助をそのまま使った。

## 共通の指示 9 の grep

指定されたコマンドは次である。18 行が一致し、終了 0 だった。

```text
$ git diff 45b5047d438acfb31b2edc80c00129d5dddc57f6 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+                        tasks.push(TermBuildTask::Data(constructor.clone(), fields.len()));
+                    constructor: constructor.clone(),
+                        tasks.push(TermBuildTask::Data(constructor.clone(), fields.len()));
+                        tasks.push(Task::Data(constructor.clone(), fields.len()));
+                            constructor: constructor.clone(),
+                            constructor: constructor.clone(),
+                constructor: constructor.clone(),
+                    constructor: constructor.clone(),
+                    constructor: constructor.clone(),
+                    constructor: constructor.clone(),
+                    constructor: constructor.clone(),
+                    constructor: constructor.clone(),
+                    constructor: constructor.clone(),
+                constructor: constructor.clone(),
+            constructor: constructor.clone(),
+                constructor: empty.clone(),
+            constructor: declared.clone(),
+                constructor: constructor.clone(),
```

テストのモジュールの外の行（`types/refine.rs` の 442・1341・2024・2201・2556・2655 行）の理由は次のとおりである。テストのモジュールの中の行（3040・3244・3248・3254・3258・3357・3361・3517・3520・4539・4542・4585 行）は、テストの準備と期待のための複製である。

| 行 | 行の内容 | 理由 |
|---:|---|---|
| 442 | `tasks.push(TermBuildTask::Data(constructor.clone(), fields.len()));` | `Term::Clone` が名前を組み直しの待ちへ渡すためである。`ConName` は `Copy` ではなく、`Text` の `Arc<str>` を共有する |
| 1341 | `constructor: constructor.clone(),` | `Pred::Clone` が `ConstructorIs` の名前を写すためである |
| 2024 | `tasks.push(TermBuildTask::Data(constructor.clone(), fields.len()));` | `Term::shift` が名前を変えずに組み直すためである |
| 2201 | `tasks.push(Task::Data(constructor.clone(), fields.len()));` | `Term::bind`（`bind_opt`）が名前を変えずに組み直すためである |
| 2556 | `constructor: constructor.clone(),` | `Pred::shift` が `ConstructorIs` の名前を変えずに組み直すためである |
| 2655 | `constructor: constructor.clone(),` | `Pred::bind` が `ConstructorIs` の名前を変えずに組み直すためである |

`.unwrap()`・`.expect(`・`as` の数値変換は、テストのモジュールの外にも中にも無い。

## 局所の検査

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---:|---:|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.14s` | 0 | 0.20 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.13s` | 0 | 0.21 秒 |
| `cargo fmt --all -- --check` | （出力なし） | 0 | 3.12 秒 |

`cargo fmt --all -- --check` は、途中で `cargo fmt --all` を一度実行して整形した後に実行した。

## 計画からのずれと申し送り

1. 単位の節の手順と完了条件はそのまま満たした。署名の変更は `ConName` と二つの欄だけで、`ConName` の内部の形と 6 つの関数は signatures.md 第1.2節のとおりである。非公開の補助は `ConNameRepr` と `canonical_constructor_binding` だけを足した。
2. `ConName::empty` は `from_text("")` を呼ばずに `Text("")` を直接作る。どちらも同じ値になるが、空の名前は正規の `#<n>` ではないので、字面の解析を通さない形にした。等号は字面の一致のままである。
3. 共通の指示の 10 の作業末の work（`scripts/check.sh --level work`）は取りまとめが行う。この単位では実行していない。取り込みの前に、上の 5 件の完全名、`cargo test -p benitoite --lib types::refine`、`cargo test -p benitoite --lib typeck::tests::refinement`、`cargo build`・`cargo clippy`・`cargo fmt --check` を再実行してほしい。
4. 申し送り（群 A の後の単位へ）: 型検査が作る構成子の名前はすべて `ConName::declared` である。Lean の交換の構成子の名前（任意の字面）と `constructorApart` の引数の `Term::String` から名前を作るのは、.41 の対応表と、判定の手続きの単位（.07 以降）の `ConName::from_text` である。`ConName::binding` は束縛の番号が要る箇所（`constructor_receiver_ok`・`TesterInfo` との照合）で使う。
5. 申し送り: 表示は宣言された名前について今と同じ `#<n>` の字面を保つ。任意の字面の `DataValue` は字面をそのまま表示する（`#` を付けない）。これは Lean の `ConName` の字面をそのまま見せる形で、R50 の交換の書き出しが字面の対応を決める。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（DeepSeek Harness、新しいセッション）。外側の時間 431 秒。
- 点検: `from_text` は正規の `#<n>` だけを宣言された名前にするので、内部の形が一意になり、導出した等号と hash は字面の一致と同じになる。順序は宣言された名前どうしが束縛の番号の順、宣言された名前が他の字面より前で、等号と矛盾しない。型検査の側の変更は欄の型の追随と表示の二箇所（`constructor.text()`）だけで、`constructor_receiver_ok` と `TesterInfo` は束縛の番号のままである。`failure_types_keep_order_and_display` の期待は書き換えの前のソースで作った記録がある。
- 完了条件の 5 件を取りまとめが実行し直し、各 `test result: ok. 1 passed` を得た。`types::refine` は `22 passed; 0 failed; 2 ignored`（前 17）、`typeck::tests::refinement` は `73 passed`（前と同じ）。
- work: `scripts/check.sh --level work --base 45b5047d438acfb31b2edc80c00129d5dddc57f6 --test golden --test random_programs --test desugar_export --test coverage_export --test declarations`（dry-run の選んだ単位のまま）。終了 0、外側の時間 257.07 秒。lib は `1554 passed; 0 failed; 24 ignored`、統合テスト 5 本は全て通過。
- 反例の台本（`r10a/r10a-stage-fix/sweep/run.sh`、87 件）: `misses=0`（診断の符号まで）。
