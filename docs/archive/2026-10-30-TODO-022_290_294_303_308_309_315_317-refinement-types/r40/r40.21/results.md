# R40.21 JSON の後処理の生成の結果

2026-11-19。B_WORK は `c00904139d5fb3b4f77f95ccbb5bbbb7bf3a31ad`。作業ディレクトリは `<repo>`、開始時の履歴は次のとおりで、`git diff --stat` は出力なしだった。git の書き込み操作は行っていない。

```text
c00904139d5fb3b4f77f95ccbb5bbbb7bf3a31ad R40.20: check refined field rows and alias edges in derive
```

R40.04 と R40.20 の results.md を先に読み、AGENTS.md の実装・テストの規約、units.md の共通指示と R40.21、detail.md 第2.3節、signatures.md 第3.4・3.5・4節、checks.md、judgments.md 冒頭の回答を確認した。`private/AGENTS.md` は存在しなかった。依頼文の写しと当該の単位の文書に食い違いはない。work を取りまとめへ委ね、局所の build・clippy・fmt と最後の lib 全件を担当が実行する、という依頼の補足を優先した。

| 変更したファイル | 内容 |
|---|---|
| `tools/derive/derive.py` | JSON だけを選ぶ対象について、外側の欄の篩・全体の述語・篩付きの別名を生成できるようにした。通常の欄変換を共用し、Raw の decode と検査済みの型の encode、宣言順の後処理を生成する。未対応の述語・項・内側の篩は明示に拒否する。 |
| `tools/derive/test_derive.py` | 生成物を本物の check・test へ渡す5件を追加した。従来の拒否2件は未対応の Property の拒否として残し、JSON の各拒否を新しい受理・失敗結果の試験へ置き換えた。 |
| `tools/derive/README.md` | JSON conversion contracts に後処理・検査順・四欄・対応範囲を記載した。在庫の節の一律拒否の説明も同じ変更に合わせた。 |
| 本ファイル | 完了条件、検査の出力、test-audit、試行と申し送り。 |

許可されたファイルの外の追随修正はない。処理系・標準のソース・在庫の形式・公開の署名・生成規則の版の定数は変更していない。差分は derive.py が198行追加・9行削除、test_derive.py が167行追加・2行削除、README.md が36行追加・7行削除である。本番のコードの純増は189行、試験の純増は165行である。既存試験の削除・除外の追加はない。

生成前の拒否を通す入口は `reject_refined_target`、通常の変換の共用は非公開の補助 `json_conversion_parts`、後処理は `generate_refined_json` に置いた。`generate_json(target, inventory, imports)` の引数と戻り値は変えていない。再帰する既存の Rust の関数には変更がない。

## 生成する順と P1

JSON の生成物は次の順に動く。

1. 外側の篩を外した同じ欄の並びの非公開 Raw record へ、全欄を通常の decode で読む。余分な鍵の拒否まで終える。
2. 通常の decode が失敗したら、同じ ConversionError を返す。
3. 各欄を宣言順に `Refinement.check` する。前の欄の検査済みの値に型注釈を付け、後の欄の述語が参照する値にする。篩の束縛名が生成した前の欄の局所名と重なる場合だけ、束縛名を変更して捕捉を避ける。
4. 基の record を構築し、在庫の `recordPredicate` があれば明示に検査する。欄から収集した全体の条件も省かない。
5. 別名を選んだ場合は、別名の型を期待型にした `Refinement.check` を最後に行う。

失敗側の結果型は非公開の補助関数で固定する。expected は `Refinement.CheckError.expected`、found は入力の JSON の種類、reason は `refinement not satisfied` とする。欄の path は JSON の改名後の鍵による Field、全体と別名は `[]` である。custom の decodeMissing が成功した後に篩に違反する場合に備え、元の鍵がなければ found は `missing` とする。JSON の欠落を既定の値で置き換えて篩を検査する処理はない。

P1 は生成物が通常の言語の本体で、篩を動的に確かめる組込みとして既存の `Refinement.check` だけを使うことによる。処理系の受理の規則は変更していない。読み取りで、`formal/Benitoite/Release/Refinement/Surface/CheckAccept.lean` の `checkProgramAccepted` が `checkProgram` と `acceptProgram` の両方を要求すること、`StandardModelSignatures.lean` の p392 の signature が `RefinementCheck.signature`、provider が `checkProvider` であることを確認した。`checkProvider` は `PublicNames.checkName` の同じ署名と `RefinementCheck.delta checkExpectedText` を使い、`PublicNames.checkAdmits` は基の型へ篩を付けた目標型を要求する。`RefinementCheck.run` は `accepts = true` のときだけ Ok を返す。標準表と公開名は変えていない。今回の具体的なプログラムを Lean の入口へ渡して実行した証拠ではない。

検査の順の根拠は `StandardDecodeBodies.lean` の `checksBody`・`postprocessBody` と `StandardDecodeConnection.lean` の `decodeThen_firstReturn` を読んだ結果である。checks.md 第10節に R40.21 固有の P3 の追加行はない。R40.04 の元の値へ事実を戻さない対照例は変更していない。

## 完了条件と独立した期待

| 完了条件 | 実行した完全名またはコマンド | 確認した結果 |
|---|---|---|
| test_derive.py の全件 | `python3 -B tools/derive/test_derive.py` | `Ran 62 tests in 106.765s`、`OK`、終了0 |
| 生成物の check、Window、6入力の結果と順 | `JsonGeneration.test_refined_alias_decode_checks_fields_then_whole` | 実際の preview・apply の後、CLI の check が終了0。CLI の test は `6 passed`。完全名の個別実行は `Ran 1 test in 1.435s`、`OK` |
| 最後の全体だけの失敗 | 同じ完全名の whole の行 | low = 0、high = 11 が path `[]` の Error となることを四欄すべてで確認 |
| 欄に篩のない別名 | `JsonGeneration.test_json_alias_without_refined_fields_checks_whole` | check・test・derive check が終了0。high = 10 の成功と high = 11 の全体の失敗。個別は `Ran 1 test in 1.369s`、`OK` |
| recordPredicate を生成で読む | `JsonGeneration.test_json_record_predicate_without_refined_fields_is_checked` | 欄の型は通常の Integer のまま、在庫の全体条件だけを加えた入力から生成し、check・test が終了0。個別は `Ran 1 test in 0.327s`、`OK` |
| 篩のない生成物の字面と意味構造の維持 | `Management.test_ordinary_generation_and_record_keep_baseline` | 既存の基準版の SHA-256 の2値を変更せずに成功。個別は `Ran 1 test in 0.172s`、`OK` |
| 未対応の述語を省かない | `JsonGeneration.test_json_unsupported_refinements_refuse_without_writes` | 内側の Integer の篩と Float.isNaN の述語を `derive.unsupported_refinement` で拒否。前後の全ファイルが同じ。個別は `Ran 1 test in 0.295s`、`OK` |
| 宣言順・前の欄・生成名の捕捉・長さ・改名 | `JsonGeneration.test_json_refined_containers_keys_and_preceding_binder_capture` | check・test・derive check が終了0。正常値の各欄と往復、high→text→items の失敗を四欄で検査。個別は `Ran 1 test in 1.479s`、`OK` |

6行は一つの decoder を共有する。期待の順は Lean の前記の定義から、エラーの内容は Codec の公開の本体と `types/mod.rs` の診断用表示から定めた。手書き decoder の実行結果や字面との比較を完了の判定に使っていない。

| 行 | JSON の入力 | 固定した期待 |
|---|---|---|
| valid | `{"low":0,"high":3}` | `Ok(Span(low: 0, high: 3))` |
| low | `{"low":-1,"high":-2}` | path `[Field("low")]`、expected `Integer{l \| 0 <= l}`、found `integer`、reason `refinement not satisfied` |
| high | `{"low":5,"high":3}` | `[Field("high")]`、`Integer`、`integer`、`refinement not satisfied` |
| whole | `{"low":0,"high":11}` | `[]`、`Span{s \| Span.high(s) + -Span.low(s) <= 10}`、`object`、`refinement not satisfied` |
| kind | `{"low":"secret-input","high":3}` | `[Field("low")]`、`integer`、`string`、`wrong JSON kind` |
| extra | `{"low":-1,"high":3,"extra":null}` | `[Key("extra")]`、`known field`、`extra key`、`unexpected object key` |

high の expected が Integer だけになる制約は R40.04 の申し送りどおりである。局所を参照する篩の検査自体は行う。全体の差は型表示の加算と負号の表現に従う。

## R40.20 の拒否から置き換えた試験

別名の target は JSON の生成で扱う。明示拒否のままにはしていない。

| 置き換え前 | 置き換え後 | 理由 |
|---|---|---|
| `Management.test_whole_record_and_alias_refusals_without_refined_fields` の JSON の全体条件と別名の拒否 | `JsonGeneration.test_json_record_predicate_without_refined_fields_is_checked` と `JsonGeneration.test_json_alias_without_refined_fields_checks_whole` | 対応した二つの入口で、成功と条件違反の結果を実行で確認する。全体条件を省く変更は後者の Error の期待で失敗する。 |
| 同じ旧試験の未対応の用途に対する拒否 | `Management.test_property_whole_record_and_alias_refusals_without_refined_fields` | Property はこの単位の外である。全体だけの義務、依存先の義務、欄に篩のない別名の拒否とファイルの不変を残した。 |
| `Management.test_refined_target_refusal_precedes_generation_and_leaves_files` の JSON の外側の篩の一律拒否 | `JsonGeneration.test_refined_alias_decode_checks_fields_then_whole`、`JsonGeneration.test_json_refined_containers_keys_and_preceding_binder_capture`、`JsonGeneration.test_json_unsupported_refinements_refuse_without_writes` | 対応する外側の篩は生成して失敗結果まで確かめ、未対応の内側の篩は拒否する。 |
| 同じ旧試験の未対応の用途に対する拒否 | `Management.test_property_refined_target_refusal_precedes_generation_and_leaves_files` | Property の直接の欄・容器の内側・依存先の欄の拒否を残した。 |

Property の2件の完全名の個別実行も、どちらも `Ran 1 test`、`OK` だった。試験名を変えて残した2件と新しい5件により、総数は前単位の57件から62件になった。拒否の期待を実装の都合に合わせて緩めた変更ではなく、この単位で生成を実装した JSON の契約へ置き換えた変更である。

## 完全名の存在と個別実行

Rust の試験は追加していない。存在の確認は Python の unittest の読込みで行い、成功の確認はその後の完全名の個別実行で行った。存在の確認は個別実行とは別に再確認した。

```text
test_derive.JsonGeneration.test_refined_alias_decode_checks_fields_then_whole
test_derive.JsonGeneration.test_json_alias_without_refined_fields_checks_whole
test_derive.JsonGeneration.test_json_record_predicate_without_refined_fields_is_checked
test_derive.JsonGeneration.test_json_refined_containers_keys_and_preceding_binder_capture
test_derive.JsonGeneration.test_json_unsupported_refinements_refuse_without_writes
test_derive.Management.test_property_whole_record_and_alias_refusals_without_refined_fields
test_derive.Management.test_property_refined_target_refusal_precedes_generation_and_leaves_files
test_derive.Management.test_ordinary_generation_and_record_keep_baseline
selected tests: 8
all tests: 62
```

個別実行のコマンドと出力は末尾に記載する。

## 試行で修正した点

基準版を `git show c00904139d5fb3b4f77f95ccbb5bbbb7bf3a31ad:tools/derive/derive.py` で読み、別の Python モジュールとしてメモリ上でロードし、新しい受理側の3試験へ渡した。基準の作業木は変更していない。結果は `Ran 3 tests in 0.438s`、`FAILED (errors=3)` だった。2件は `derive.unsupported_refinement: alias target requires checked generation`、全体だけの1件は `derive.unsupported_refinement: record predicate requires checked generation` により、意図した未対応の入口で失敗した。

最初の局所実行は、在庫に Refinement の import がない入力、独立した生成の試験で import を重ねた入力、存在しない Float.isFinite を書いた拒否用の入力で失敗した。試験の準備を実在する import と Float.isNaN に直した。次に、長さの条件を持つ record の期待値を String/List のリテラルで直接構築する準備が E0474 になったため、正常な decode の Ok の値の各欄を独立した期待のリテラルと比較し、その値の往復を確かめる形にした。処理系の受理規則は変更していない。

String の長さ違反を加えた試行では、expected に標準関数の名前 String.characterCount を書いた期待が失敗した。`crates/benitoite/src/types/mod.rs` の Measure の表示定義（StringCharacters は String.characters、ListLength は List.length）を読み、追加した試験の期待をその診断用の契約へ直した。既存試験の期待は変更していない。

最初の derive 全件は `Ran 62 tests in 106.004s`、`FAILED (errors=1)` だった。私が検査中に derive.py を追修正したため、`TraitGeneration.test_independent_selections_and_combined_json_property` が `input hash mismatch: <repo>/tools/derive/derive.py` を検出した。入力ハッシュの保護は変更せず、ソースを固定して全件をやり直した。最終の全件は62件成功であり、この初回の失敗を最終の証拠には数えていない。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   生成した通常のプログラムが check を通り、通常の decode→欄の宣言順→全体の順と ConversionError の四欄を守ることを確かめる。全体だけの在庫・欄に篩のない別名は、欄の検出の副作用に頼らず義務を読むことを守る。未対応の形は生成の前に拒否する。篩のない対象の本文と意味構造は既存の基準値を保つ。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   篩や別名の最後の検査を省く、recordPredicate を読むのを忘れる、low の前に high を検査する、余分な鍵の拒否より先に篩を検査する、失敗を Ok にする、検査前の欄を後の欄の述語へ渡す、生成名で前の欄を捕捉する、JSON の改名をエラーの経路へ反映しない、String/List の測度の写しを誤る、未対応の述語や内側の篩を捨てて生成する変更で失敗する。基準版でも受理側の3試験が未対応の入口で失敗することを確かめた。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   R40.04 の手書きの試験は生成器が検査を出し忘れる問題へ届かない。R40.20 の拒否の試験は実行する生成物を持たない。このため生成器の preview/apply から本物の CLI の check/test までを主な境界とし、6入力を同じ decoder の表へまとめた。準備は既存の Project、install、normal を共有する。全体だけの在庫は JSON の読者の独立した入力として生成関数へ渡し、その出力を本物の check/test へ接続する。手書きの本体との字面の比較、段の置き換え、呼び出し回数の検査は追加していない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。既存の在庫・生成関数・Manager・CLI を使う。生成した Raw と型を固定するエラー関数は生成物自身が必要とする非公開の宣言であり、処理系の公開 API やテスト専用の機能は追加していない。

追加した試験の個別実行は最長1.479秒である。深い入れ子や長いリストは追加しておらず、10秒を超える試験や gc-stress で大きさを下げる対象はない。監査による試験の削除や本番の簡素化は行っていない。通常の欄変換は Raw と encode で共用し、生成した字面の置換で鍵や文字列を変えてしまう形は残していない。

## 共通指示10の grep

```sh
git diff c00904139d5fb3b4f77f95ccbb5bbbb7bf3a31ad -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```text
diff exit: 0 diff bytes: 0 grep exit: 1 grep lines: 0
```

出力は0行であり、Rust の対象の差分自体が0である。試験のモジュールの外の該当行も0行だった。Raw のために外側の型を外す処理は、保存した元の型を各欄の check の期待型に使い、さらに recordPredicate と別名を検査する。事実や義務を落として受理する処理ではない。写せない述語を真・Top・空へ置き換える処理はない。

`git diff --check` は出力なし・終了0である。

## 計画からのずれと申し送り

計画した JSON の欄・全体・別名の生成を実装した。署名・受理規則を変える必要や、単位外の実装はなかった。README の JSON conversion contracts と矛盾する一律拒否の説明を在庫の節でも直した。

未対応の用途（Property・Show・Order を含む生成）は従来の明示拒否を保つ。JSON でも、容器・関数の内側の篩、写せない述語と項、別名の制約は `derive.unsupported_refinement` で断る。これらの欄を落として生成することはない。high の expected の表示制約は残る。新しい生成物を作る利用者は、通常どおり apply 後の check/test と derive check を行う必要がある。

標準のソースを変更していないため、gen_skill・標準の本体の個別4件・標準の宣言を変える単位の desugar_export は対象外である。Lean のビルド、check-formal.sh、長い検査、golden の network の10入力は未実施である。局所の lib 全件の sandbox の既知の失敗は別に記す。レビューと取り込み・受け入れは取りまとめが行う。

## 取りまとめの work

担当では未実施であり、[r40/results.md](../results.md) の群の締めの行を正とする。

## 個別実行のコマンドと出力

以下は最終のソースで一件ずつ実行した。各コマンドに20分の上限（`subprocess.run(..., timeout=1200)`）を付け、上限に達したコマンドはなかった。存在の確認は、別の `python3 -B -` で unittest の `loadTestsFromNames` と `loadTestsFromModule` を読み、前節の完全名と件数を列挙した。Rust の新しい試験はないため、新規の Cargo の `--exact` は対象外である。

```text
python3 -B tools/derive/test_derive.py -v JsonGeneration.test_refined_alias_decode_checks_fields_then_whole
test_refined_alias_decode_checks_fields_then_whole (__main__.JsonGeneration) ... ok

----------------------------------------------------------------------
Ran 1 test in 1.435s

OK
```

終了0、外側1.539秒。

```text
python3 -B tools/derive/test_derive.py -v JsonGeneration.test_json_alias_without_refined_fields_checks_whole
test_json_alias_without_refined_fields_checks_whole (__main__.JsonGeneration) ... ok

----------------------------------------------------------------------
Ran 1 test in 1.369s

OK
```

終了0、外側1.498秒。

```text
python3 -B tools/derive/test_derive.py -v JsonGeneration.test_json_record_predicate_without_refined_fields_is_checked
test_json_record_predicate_without_refined_fields_is_checked (__main__.JsonGeneration) ... ok

----------------------------------------------------------------------
Ran 1 test in 0.327s

OK
```

終了0、外側0.432秒。

```text
python3 -B tools/derive/test_derive.py -v JsonGeneration.test_json_refined_containers_keys_and_preceding_binder_capture
test_json_refined_containers_keys_and_preceding_binder_capture (__main__.JsonGeneration) ... ok

----------------------------------------------------------------------
Ran 1 test in 1.479s

OK
```

終了0、外側1.588秒。

```text
python3 -B tools/derive/test_derive.py -v JsonGeneration.test_json_unsupported_refinements_refuse_without_writes
test_json_unsupported_refinements_refuse_without_writes (__main__.JsonGeneration) ... ok

----------------------------------------------------------------------
Ran 1 test in 0.295s

OK
```

終了0、外側0.381秒。

```text
python3 -B tools/derive/test_derive.py -v Management.test_property_whole_record_and_alias_refusals_without_refined_fields
test_property_whole_record_and_alias_refusals_without_refined_fields (__main__.Management) ... ok

----------------------------------------------------------------------
Ran 1 test in 0.545s

OK
```

終了0、外側0.619秒。

```text
python3 -B tools/derive/test_derive.py -v Management.test_property_refined_target_refusal_precedes_generation_and_leaves_files
test_property_refined_target_refusal_precedes_generation_and_leaves_files (__main__.Management) ... ok

----------------------------------------------------------------------
Ran 1 test in 0.898s

OK
```

終了0、外側0.980秒。

```text
python3 -B tools/derive/test_derive.py -v Management.test_ordinary_generation_and_record_keep_baseline
test_ordinary_generation_and_record_keep_baseline (__main__.Management) ... ok

----------------------------------------------------------------------
Ran 1 test in 0.172s

OK
```

終了0、外側0.265秒。

## 局所の検査と最後の lib 全件

```text
cargo build -p benitoite --all-targets
Compiling benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.97s
exit: 0; 外側 19.062秒
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
Compiling benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.11s
exit: 0; 外側 9.243秒
```

```text
cargo fmt --all -- --check

exit: 0; 外側 3.781秒
```

```text
cargo test -p benitoite --lib -- --list
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.15s
2119 tests, 0 benchmarks
exit: 0; 外側 1.866秒
```

fmt は出力なし・終了0であり、整形による変更は発生していない。lib の存在の確認は成功の確認から分け、2,119件を数えた。

局所の検査の最後に lib 全件を一度実行した。前の R40.20 と総数・成功・失敗・既存の除外の件数がすべて同じであり、その他の失敗は0件である。終了101を全件成功とは数えていない。

```text
cargo test -p benitoite --lib
running 2119 tests
test result: FAILED. 2080 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 112.22s
exit: 101; 外側 112.389秒
```

**sandbox の既知の失敗**は次の6件だけである。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

最初の4件は次の前者、最後の2件は後者の理由で失敗した。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```
