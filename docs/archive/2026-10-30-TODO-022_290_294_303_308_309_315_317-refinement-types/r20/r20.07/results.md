# R20.07 計上する項の操作

2026-11-13。基準のコミット B_WORK は `0067e994f048a50c5d9eb0bdc1e2536649ba98db`、ブランチは `m014/r20.07`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/term.rs`（新規 3148 行。テストのモジュールは 1733 行目から） | 署名の第9.0節の八つの関数（`term_eq`・`pred_eq`・`term_hash`・`clone_term`・`clone_pred`・`pred_size`・`open`・`check_sorts`）と、その非公開の補助。完了条件の 3 件のテスト |
| `crates/benitoite/src/proof/mod.rs`（1 行を追加） | `pub mod term;` を足した |

触ったファイルはこの 2 ファイルだけである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。公開の項目は署名の第9.0節にある八つの関数だけで、署名にない公開の追加は無い。テストのための差し込み口も足していない。

## 実装の概要

- 計上の種類は、節の訪問を `Operation::Node`、節と位置の生成を `Operation::Element`、文字列・バイト列・構成子の字面の byte の読取りを `Operation::ReadByte`（二つの byte を読む比較では二回）、二つの byte の比較を `Operation::CompareByte` とした。
- `term_eq`・`pred_eq` は、節の組を一つの待ちとして明示の積み重ねで下りる。構成子が違えば偽を返し、欄は宣言の順に比べる。位置（`None` を含む）も一つの待ちとして `Node` を数える。文字列とバイト列は長さを O(1) で比べ、一致する長さの byte だけを数えながら比べる。`CharactersIn` の下端・上端、`Member` の範囲、`ConstructorIs` の構成子は、Lean の `&&` の順に合わせて項の走査の後に確かめる。
- `term_hash` は FNV-1a の 64 ビットで、節の印と欄の値、文字列・バイト列の byte を書く。等しい項が等しい値を返すことだけを保ち、値は鍵の表の区分けにだけ使う。項の同一性は構造の一致（`term_eq`）で決めるので、衝突してよい。
- `clone_term`・`clone_pred` は、葉と節を一つ作るごとに `Element` を、元の節を訪ねるごとに `Node` を数える。位置の並びは、確保の前に位置の数の分の `Element` を数える。文字列とバイト列は不変の領域を共有する（導出の `Clone` と同じ結果）。
- `open` は `Pred::bind` を呼ばず、番号 0 を開く項の複製へ、1 以上を一つ下げる組み直しを `clone_pred` と同じ積み重ねで行う。番号 0 の位置では `clone_term` と同じ数え方で開く項を複製する。
- `pred_size` は述語の節・項の節・位置の数を返す（`None` の位置も一つ）。`check_sorts` は `Pred::check_sorts` と同じ規則を同じ順に確かめ、項の sort と位置の中の参照の検査も計上しながら行う。
- `scope::Target`・`scope::Range` はこの単位では葉として扱い、内部の要素と byte を数えない。理由と申し送りは末尾の 1 に書く。構成子の名前は、宣言された名前は束縛の番号、字面を持つ名前は byte ごとの `ReadByte` を数える。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。外側の時間は `/usr/bin/time -p` の `real` である。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 1 | `proof::term::tests::counted_ops_match_uncounted` | `cargo test -p benitoite --lib -- --exact proof::term::tests::counted_ops_match_uncounted` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1590 filtered out; finished in 0.00s` | 0 | 0.10 秒 |
| 2 | `proof::term::tests::counted_ops_stop_before_work` | `cargo test -p benitoite --lib -- --exact proof::term::tests::counted_ops_stop_before_work` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1590 filtered out; finished in 0.00s` | 0 | 0.10 秒 |
| 3 | `proof::term::tests::deep_terms_are_walked_without_recursion` | `cargo test -p benitoite --lib -- --ignored --exact proof::term::tests::deep_terms_are_walked_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1590 filtered out; finished in 1.87s` | 0 | 1.97 秒 |
| 3' | `proof::term::tests::deep_terms_are_walked_without_recursion`（gc-stress、10,000 段） | `cargo test -p benitoite --lib --features gc-stress -- --ignored --exact proof::term::tests::deep_terms_are_walked_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1590 filtered out; finished in 0.02s` | 0 | 0.11 秒（直前の 6.13 秒の再コンパイルを含まない） |
| 4 | `grep -nE '\.clone\(\)\|== ' src/proof/term.rs` のテストの外の行 | 下の「完了条件 4 の grep」 | 7 行（すべて理由あり） | 0 | — |

長いテストは 1 件である。`#[ignore = "long: 1,000,000 段の計上する項の操作"]` を作るときに付け、上の二つの構成を一度ずつ走らせた。1,000,000 段では `cfg!(feature = "gc-stress")` が偽なので 1,000,000 段、gc-stress では 10,000 段になる。長いテストは上限 `u64::MAX` で走らせ、各操作の使用数が入力の節の数（段の数）以上であることと、期待の結果を確かめた。入口で止まった実行を成功としないため、すべての操作が `Ok` を返し、深い `Not` では `pred_size` が `size + 3` を返すことまで確かめた。

### 完了条件 1 の表の行

`counted_ops_match_uncounted` は、計上する操作の結果が計上しない版と一致することを、次の表で確かめる。各行は名前と期待を持ち、項の等号は `==`、述語の等号は `==`、`open` は `Pred::bind` に `ValueEnv { images: vec![Some(term)], shift_rest: 0 }` を渡した結果、sort の検査は `Pred::check_sorts`、大きさは実装と別の走査で数えた節と位置の数と比べる。

- 項の等号の 32 行: `equal_add`・`different_integer`・`different_constructor`・`equal_var`・`different_var`・`equal_string`・`different_string`・`string_prefix`・`equal_bytes`・`different_bytes`・`equal_list`・`different_list_none`・`different_list_length`・`equal_map`・`equal_set`・`equal_declared_data`・`different_declared_data`・`equal_text_data`・`different_text_and_declared_data`・`equal_empty_name_data`・`equal_float_bits`・`different_zero_signs`・`equal_decimal`・`different_decimal_scale`・`equal_field`・`different_field`・`equal_measure`・`different_measure`・`equal_neg_scale`・`different_scale`・`equal_target`・`different_target`。
- 述語の等号の 23 行: `equal_true`・`different_truth`・`equal_eq`・`different_eq`・`equal_le`・`equal_lt`・`equal_compare`・`different_compare_op`・`different_compare_sort`・`equal_float_class`・`different_float_class`・`equal_decimal_represented`・`equal_characters_in`・`different_characters_in_bounds`・`equal_member`・`different_member_kind`・`equal_constructor_is`・`different_constructor_is`・`equal_and`・`different_and`・`equal_or`・`equal_not`・`different_not`。
- hash の 8 行と 3 対: `add`・`string`・`bytes`・`list`・`map`・`data`・`field`・`target` で、複製の前後と二度の計算で値が一致することを確かめた。異なる項の 3 対（`"abc"`/`"abd"`、`1`/`2`、`1+2`/`1+3`）は値が違うことを確かめた。
- 述語の複製の 4 行: `true`・`eq`・`chain`・`member`。複製が元と等しく、複製と元の `pred_eq` が真になることを確かめた。
- `open` の 13 行: `bound_zero`・`bound_two`・`list_slot`・`nested_not`・`data_field`・`string_bytes`・`field`・`measure`・`add_neg_scale`・`map`・`set`・`local_var`・`opening_contains_bound_zero`。最後の行は、開く項自身が番号 0 を含む場合に、像を再帰的に置換しない（Lean の `termBind` と同じ）ことを確かめる。
- sort の検査の 17 行: `eq_ok`・`eq_unbound`・`eq_bool_mismatch`・`le_ok`・`lt_ok`・`compare_allowed`・`compare_not_allowed`・`float_class`・`decimal_represented`・`characters_in`・`member_path_string`・`member_endpoint_string`・`constructor_is`・`constructor_is_bool`・`nested_chain`・`list_reference_ok`・`list_reference_unbound`。
- 大きさの 6 行: `true`・`eq`・`add`・`list`・`map`・`deep_not`。各行で `pred_size` の使用数が、別の走査で数えた節と位置の数と等しいことも確かめた。

### 完了条件 2 の確かめ方

`counted_ops_stop_before_work` は、手で書いた 5 段の操作列（`term_eq`・`clone_term`・`pred_size`・`open`・`check_sorts`）を、上限 0 から 28 まで一つずつ増やして走らせる。操作列の前には `create(Cleanup::StackEntry)` を一つ置き、予約が `work` の余地を減らすことと、`create` が残り 2 を要することを確かめる。操作列の仕事の数は 27（`create` の 1 と `work` の 26）で、予約が上限を一つ占めるので、すべてが成功する上限は 28 である。

各回で、使用数・予約数・残り・停止の理由を、テストの中に書いた Lean の `execute` の写しを同じ操作列に当てた結果と比べる。成功した操作の接頭辞（記録の先頭 `consumed` 個）が Lean の消費した操作列と一致すること、記録の長さが `consumed + 予約数` であること、成功した関数の数が段の終わりの位置以下の数と一致すること（停止した関数の結果を返さないこと）を確かめる。使用数と上限の単純な等号は条件にしていない。上限 1 では `create` が残り 2 を要して一操作も数えず、残りが 1 のままであること、上限 2 では予約が一つ残って最初の `work` が止まることを別に確かめる。

### 完了条件 3 の確かめ方

`deep_terms_are_walked_without_recursion` は、左へ入れ子にした `Add` の項と、`Not` を入れ子にした `Eq(Bound(0), 1)` の述語を作り、`term_eq`・`term_hash`・`clone_term`・`pred_size`・`pred_eq`・`clone_pred`・`open`・`check_sorts` をそれぞれ上限 `u64::MAX` で走らせる。深い `Add` は複製と等号、深い `Not` は大きさ・等号・複製・`open`・sort の検査を通す。各操作の使用数が段の数以上であること、`pred_size` が `size + 3`（`Not` の段と `Eq` と二つの項）であること、`open` の結果の `Not` の段数と本体、`check_sorts` が `Ok(Ok(()))` を返すことを確かめた。

### 完了条件 4 の grep

指定されたコマンドの `src/proof/term.rs` は `<repo>` の `crates/benitoite/src/proof/term.rs` を指す。作業ディレクトリの根から同じファイルへ当てた出力は次である。テストのモジュールは 1733 行目から始まる。7 行はすべてテストの外で、それぞれ理由がある。

```text
$ grep -nE '\.clone\(\)|== ' crates/benitoite/src/proof/term.rs
275:                        && found == Sort::String)
556:                        tasks.push(EqTask::Scalar(left_lo == right_lo && left_hi == right_hi));
650:        (Some(left), Some(right)) => Ok(left == right),
885:                        work = TermWork::Deliver(Term::TargetValue(value.clone()));
1159:            constructor: constructor.clone(),
1274:                            range: range.clone(),
1283:                            constructor: constructor.clone(),
```

| 行 | 行の内容 | 理由 |
|---:|---|---|
| 275 | `found == Sort::String` | `Sort` は固定幅の欄だけを持つので、導出の等号をそのまま使う。`Term`・`Pred` の等号ではない |
| 556 | `left_lo == right_lo && left_hi == right_hi` | 文字の下端・上端は固定幅の欄なので、O(1) の等号で比べる。結果の確認だけを項の走査の後に回す（Lean の順） |
| 650 | `Ok(left == right)` | `ConName::binding()` が返す `BindingId` は固定幅の番号なので、O(1) の等号で比べる |
| 885 | `Term::TargetValue(value.clone())` | `scope::Target` はこの単位では葉として写す。内部の可変長の仕事は数えない（末尾の 1） |
| 1159 | `constructor.clone()` | 構成子の名前は不変の字面を共有するので、写しは O(1) である |
| 1274 | `range.clone()` | `scope::Range` はこの単位では葉として写す。内部の可変長の仕事は数えない（末尾の 1） |
| 1283 | `constructor.clone()` | 構成子の名前は不変の字面を共有するので、写しは O(1) である |

## test-audit の作成時の関門

問いは `SKILL.md` の文のまま写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

| テスト | 問1 | 問2 | 問3 | 問4 |
|---|---|---|---|---|
| `counted_ops_match_uncounted` | 計上する等号・hash・複製・`open`・大きさ・sort の検査が、計上しない版（`==`・`Pred::bind`・`Pred::check_sorts`）と結果が一致するという契約（署名の第9.0節） | 欄の比較の順を変える、位置の `None` を飛ばす、番号 0 の像を再帰的に置換する、構成子の名前の区別を崩す、sort の比較の可否を落とす、`Pred::check_sorts` と違う最初の誤りを返す | この単位の前に `proof::term` が無く、計上する八つの関数を確かめるテストは存在しない。`types::refine` のテストは計上しない `Term`・`Pred` の trait と `bind`・`check_sorts` を見るだけで、計上する版を通らない | なし。公開の八つの関数と `types` の既存の型だけを使う |
| `counted_ops_stop_before_work` | 上限が尽きたとき、成功した操作の接頭辞と予約の状態が Lean の `execute` と一致し、停止した関数の結果を返さないという契約（署名の第1.3節・第9.0節） | 仕事を数えてから行う、`create` の残り 2 を見ない、予約を使用数として数えない、上限を越えて進む、停止した関数の途中の結果を返す、記録を Lean の接頭辞と違う順にする | `proof::steps` のテストは計上器そのものの状態遷移を見るが、項と述語の関数が計上器をどう使うかは見ない。この単位の前に計上する項の関数が無い | なし。公開の関数と `with_meter`・`ActionLog` だけを使う |
| `deep_terms_are_walked_without_recursion` | 1,000,000 段の項と述語を、計上する八つの関数が再帰せずに辿り、上限 `u64::MAX` で期待の結果を返し、使用数が段の数以上になるという契約（所見4、署名の第1.4節） | 節の走査を再帰にする（スタックのあふれ）、深い位置で数を落とす、入口で止まった実行を成功として返す、`open` の深い本体を置換しない、深い `Not` の sort の検査を途中で止める | `types::refine` の長いテストは計上しない `Clone`・`PartialEq`・`Hash`・`bind`・`check_sorts` を見るが、`proof::term` の八つの関数は見ない | なし。公開の関数と既存の型だけを使う |

3 件はそれぞれ独立した契約を一つ持ち、似た契約を分けて足していない。本番のコードが必要としない差し込み口も足していない。

## 共通の指示 9 の grep

指定されたコマンドは次である。**0 行**で、終了は 1 だった。この単位の新しいファイル `term.rs` はまだ追跡されていないので `git diff` の出力に現れない。そこで、同じ正規表現を新しいファイルへ直接当てた結果も写す。

```text
$ git diff 0067e994f048a50c5d9eb0bdc1e2536649ba98db -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
$ echo $?
1
```

```text
$ grep -nE '\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\)' crates/benitoite/src/proof/term.rs
884:                        work = TermWork::Deliver(Term::TargetValue(value.clone()));
1158:            constructor: constructor.clone(),
1273:                            range: range.clone(),
1282:                            constructor: constructor.clone(),
```

4 行はすべてテストのモジュール（1733 行目から）の外である。理由は「完了条件 4 の grep」の表の 885・1159・1274・1283 と同じである。`unwrap`・`expect`・`as` の数値変換は、テストのモジュールの外にも中にも無い。テストの中の `unwrap` と `clone` は、期待する `Ok` の取り出しと、表の行の組み立てに使う。

## 局所の検査

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 17.02s`（最終の再コンパイル。cache での再実行は `in 0.08s`） | 0 | 17.02 秒（cargo の計測） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 9.20s`（最終の再コンパイル。cache での再実行は `in 0.07s`） | 0 | 9.20 秒（cargo の計測） |
| `cargo fmt --all -- --check` | （出力なし） | 0 | — |

`cargo fmt --all` は実装の途中で一度実行し、最後に `--check` で差が無いことを確かめた。lint の許可はテストのモジュールの `#![allow(...)]` だけで、本番のコードには置いていない。

## 途中の検査

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| `cargo test -p benitoite --lib proof::term` | `test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 1588 filtered out; finished in 0.00s` | 0 | 0.06 秒 |
| `cargo test -p benitoite --lib -- --list` | `1591 tests, 0 benchmarks` | 0 | — |

lib のテストの件数は、前単位の 1588 件から 3 件増えて 1591 件になった。増えた 3 件は完了条件の 3 件と一致する。`proof::term::tests::` の 3 件が一覧に現れることも確かめた。

## 計画からのずれと申し送り

1. **`scope::Target`・`scope::Range` の内部の仕事を数えていない。** この単位の署名と「触るファイル」は `proof/term.rs` と `proof/mod.rs` に限られ、`scope` の値を作り直す公開の入口（部品からの構築）が `types/scope.rs` に無い。そのため、`Term::TargetValue` と `Pred::Member` の範囲は、`==`・`clone()`・導出の `Hash` を一つの葉として使い、内部の要素と byte を数えない。`types/scope.rs` を触れば数えられるが、単位の触るファイルの外なので進めずに報告する。数える必要があるなら、`scope::Target`・`scope::Range` の構築と走査の入口を `types/scope.rs` に足す単位を別に置くのがよい。
2. **構成子の名前の等号を導出の等号に合わせた。** `ConName` は内部の形（宣言された名前は束縛の番号、他は字面）が違えば等しくない。字面を持つ名前どうしは byte ごとに比べ、宣言された名前どうしは束縛の番号を O(1) で比べる。`from_text` が正規の `#<n>` を宣言された名前にするので、字面が `#<n>` の `Text` は作れず、この扱いは `ConName` の導出の等号と同じになる。hash も宣言された名前は番号、字面は byte 列で区別する。
3. **`term_hash` は導出の `Hash` と同じ値ではない。** FNV-1a の 64 ビットで、等しい項が等しい値を返すことだけを保つ。署名の注記（「処理系の中で決まる関数で計算し、値を外へ出さない」）と、鍵の同一性は構造の一致で決めるという O072 の扱いに合わせた。値の一致を外部の契約にしない。
4. **計上の数え方を次の単位へ引き継ぐ。** 等号は節の組一つを `Node`、位置の組一つを `Node`、文字列・バイト列は比較する byte ごとに `ReadByte` 二回と `CompareByte` 一回。複製と `open` は元の節一つを `Node`、作る節と位置一つを `Element`。大きさと hash は節と位置一つを `Node`。この規則を `proof::keys`・`proof::nnf`・`proof::kernel` が同じように使えるように、公開の関数の doc コメントに書いた。
5. **`git diff` の grep の限界。** 共通の指示 9 のコマンドは、追跡されていない `term.rs` を見ない（0 行、終了 1）。新しいファイルへの直接の grep の結果も上の節に写した。取り込みの前に同じコマンドを再実行するときは、`git add -N` などで新しいファイルを diff に含めるか、ファイルへ直接 grep してほしい。
6. **未実施。** 作業末の `scripts/check.sh --level work`（取りまとめが行う）、`check-heap.sh`、形式化の検査は実行していない。変更は項と述語の走査の追加だけで、ヒープの確保・回収・ポインタの生存の不変条件は変えていない。`unsafe`・大域の可変状態・`todo!()`・`as` の数値変換は本番のコードに無い。
7. **長いテストの見込み。** 1,000,000 段の実行は 1.87 秒（外側 1.97 秒）で、gc-stress の 10,000 段は 0.02 秒だった。見込みの範囲に収まった。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（DeepSeek Harness、新しいセッション）。外側の時間 1,008 秒。
- 点検: テストの外の `==`・`.clone()` の 7 行は、固定幅の欄（`Sort`・文字の端・束縛の番号）の比較と、不変の字面を共有する `ConName` の写し（O(1)）と、`scope::Target`・`scope::Range` の葉としての写しで、各行に理由のコメントがある。
- 取りまとめの判断（ずれの 1、設計者の不在中の委任に従い推す案で決めた）: `scope::Target`・`scope::Range` の内部（パスの字面など）の比較と複製を数えない形を受け入れる。値は利用者のソースの型・述語の字面から来て、大きさは入力の走査（.08 以降の入力の節の計上）に抑えられる。ただし、計上の外の可変長の仕事として .43 の照合表の付表に載せ、`types::scope` に数える走査の入口を足すかを .43 で決める（signatures.md 第1.3節の注に書いた）。
- 完了条件の 3 件（長いテストは `--ignored` と gc-stress の二つ）を取りまとめが実行し直し、各 `test result: ok. 1 passed`（長いテストは 1.86 秒と 0.02 秒）。
- work: `scripts/check.sh --level work --base 0067e994f048a50c5d9eb0bdc1e2536649ba98db --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 104.21 秒。lib は `1565 passed; 0 failed; 26 ignored`。`tests_related` は detail.md 第7.1節の理由で外した。
