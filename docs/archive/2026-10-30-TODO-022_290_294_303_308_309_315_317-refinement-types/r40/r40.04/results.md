# R40.04 の実装と検査の結果

2026-11-19。欄の条件・欄の依存・record 全体の条件を持つ `Window` の手書き decode を、型検査と実行の試験に置いた。通常の decode（余分な鍵の拒否を含む）、`low`、`high`、全体の順に検査する。完了条件の2件と、checks.md 第10節の P3 の対照例（行3・4）の完全名による実行は成功した。局所の検査と最後の lib 全件の結果は下に記す。

## 基準と変更したファイル

作業場所は `<repo>`、B_WORK は `3df6b0b13f2f24ed7f3e3e9e32fc1eb9fbc97f43` である。開始時の `git log -1 --format='%H %s'` は次の出力で、`git diff --stat` は出力なしであった。`private/AGENTS.md` は存在しなかった。

```text
3df6b0b13f2f24ed7f3e3e9e32fc1eb9fbc97f43 R40.01a: test the Checked record predicates against Lean
```

先に `../r40.01a/results.md` と、そこで参照する `../r40.01/results.md`・`../r40.02/results.md`・`../r40.03/results.md`・`../r40.06a/results.md` を読んだ。R40.03 の実装はこの枝に入っていない。依頼文の写しと units.md の共通指示・R40.04 の節に食い違いはなかった。work を取りまとめが行うという依頼の補足を優先した。

| ファイル（リポジトリの根から） | 変更 |
|---|---|
| `crates/benitoite/src/typeck/tests/trust_boundary.rs` | `refined_record_decode_postprocess_checks` を追加し、手書き decode の型検査で診断が無いことを確認する |
| `crates/benitoite/tests/l21_json.rs` | `refined_record_decode_checks_in_order` の6行と、`refinement_check_does_not_refine_source_before_match` の受理・拒否の2行を追加した |
| 本ファイル | 根拠、試行、検査、test-audit、申し送りを記録した |

Rust の差分は型検査の試験が追加59行・削除0行、統合試験が追加169行・削除0行である。本番のコードの増減は0行で、既存の試験の削除・変更はない。git の書き込み操作は行っていない。

## 代表の本体と期待の根拠

`Span` の欄は署名どおり `low: Integer{l | 0 <= l}`・`high: Integer{h | low <= h}`、別名は `Window = Span{s | Span.high(s) - Span.low(s) <= 10}` とした。`SpanRaw` は同じ欄の並びで両欄とも `Integer` とする非公開の record である。

`decodeSpanRaw` は `Codec.decodeObject`、宣言順の2回の `Codec.decodeField`、`Codec.rejectExtra` を終えて `SpanRaw` を返す。`decodeWindow` はその `Result` を一度受け取り、通常の decode が失敗したら同じエラーを返す。成功時だけ `Refinement.check` を `low`、検査済みの `low` に依存する `high`、構築後の `Span` の全体の順に呼ぶ。最後の `Ok` には検査済みの `Window` を渡す。

期待の順は `formal/Benitoite/Release/Refinement/StandardDecodeBodies.lean` の `checksBody`・`postprocessBody`（`errorArm`）と、`StandardDecodeConnection.lean` の `decodeThen_firstReturn` を読んで決めた。各行のコメントに定義名を書いた。L40 の内部代表は `lo >= 0`・`hi >= 0`・`lo <= hi` であり、その述語や文言を今回の三条件へそのまま流用してはいない。R40.04 が定める三条件へ検査の順を対応させた。

J-R40-6 は judgments.md で未回答なので、依頼の補足どおり推す案 A を使った。後処理のエラーは expected を `Refinement.CheckError.expected(error)`、found を入力の種類、reason を `"refinement not satisfied"` とする。欄は通常の decode で整数と確認済みなので found は `"integer"`、全体は `Codec.kind(value)` とした。期待値は実装の実行結果から作らず、次の根拠を読んで固定の値として書いた。

- `RefinementCheck.signature`・`run`・`errorValue` は、結果だけに目標型を与え、拒否時は目標型の表示を保持する。Lean の表示器は不透明であるため、具体的な診断の書式は現在の Rust の `Ty::show`・`refinement_is_displayable`・`show_term` に従った。
- 局所変数 `a` を含む `high` の篩は `refinement_is_displayable` が表示しない。したがって expected は `"Integer"` である。これは篩の検査を省くことではなく、現在の診断用表示の制約である。
- 全体の差は `Term::Add` と `Term::Neg` に写り、expected は `"Span{s | Span.high(s) + -Span.low(s) <= 10}"` となる。
- 通常の decode のエラー四欄は、現在の `Json/Codec.bnt` の `decodeInteger`・`decodeField`・`rejectExtraFrom` から決めた。

| 行 | 入力 | 固定した結果（失敗では四欄をすべて比較） |
|---|---|---|
| (a) | `low = 0, high = 3` | `Ok(Span(low: 0, high: 3))` |
| (b) | `low = -1, high = -2` | path は `[Field("low")]`、expected は `Integer{l \| 0 <= l}`、found は `integer`、reason は `refinement not satisfied`。両欄が違反しても先の欄を返す |
| (c) | `low = 5, high = 3` | `[Field("high")]`、`Integer`、`integer`、`refinement not satisfied` |
| (d) | `low = 0, high = 11` | `[]`、`Span{s \| Span.high(s) + -Span.low(s) <= 10}`、`object`、`refinement not satisfied` |
| (e) | `low` が文字列、`high = 3` | `[Field("low")]`、`integer`、`string`、`wrong JSON kind` |
| (f) | `low = -1, high = 3` と余分な鍵 `extra` | `[Key("extra")]`、`known field`、`extra key`、`unexpected object key`。通常の decode の失敗を先に返す |

6行は同じ decoder を共有し、既存の `run_script` で本物の型検査・脱糖・コード生成・VM を通す。各行を `ExecMode::Direct` と `ExecMode::Request` で実行し、両方で `HeapConfig { stress: true, .. }` を用いる。期待は `Result` 全体の等値で比較するので、経路以外の三欄の欠落や変更も検出する。

## P1 と P3

P1 は新しい組込みや受理の規則を足さず、通常の言語の本体と既存の `Refinement.check`（p392）で実現した。Lean の実入口 `Surface/CheckAccept.lean` の `checkProgramAccepted` が `checkProgram` の後に `acceptProgram` を呼ぶことを確認した。標準表の p392 は `Primitive.signature = RefinementCheck.signature`、`Primitive.provider = checkProvider` で、`checkProvider` は `PublicNames.checkName` に対する同じ署名と `RefinementCheck.delta checkExpectedText` を使う。`PublicNames.checkAdmits` は目標が元の型へ篩を付けた型であることを要求する。今回、この対応と標準表を変更していない。Lean の入口を実行して今回の具体的なプログラムを受理させた結果ではない。

P3 の対照例は checks.md 第10節の行3・4を `l21_json` の同じ表に置いた。`Refinement.check` の入力型 T は元の `Integer` のままで、結果の U だけが `Integer{v | 0 <= v}` になる。`Surface/CheckInfer.lean` の `matchE`・`inferArmsFuel` は、照合する Result の型から欄の型を作る。このため、分岐前の元の `x` を `need(value: x)` へ渡す行は E0474 で拒否され、`Ok(y)` の `y` を渡す行は受理されることを確認した。拒否行は診断が空でなく、すべて E0474 であることを検査する。

## 完全名の存在の確認と完了条件の実行

以下の Cargo コマンドは `rtk proxy` 経由で実行した。Cargo の長くなり得る各実行には Python の `subprocess.run(..., timeout=1200)` で20分の上限を付けた。上限に達したコマンドはない。

存在の確認は成功の確認と分けて行った。次の両コマンドは終了0だった。

```text
cargo test -p benitoite --lib -- --list
typeck::tests::trust_boundary::refined_record_decode_postprocess_checks: test
2115 tests, 0 benchmarks

cargo test -p benitoite --test l21_json -- --list
refined_record_decode_checks_in_order: test
refinement_check_does_not_refine_source_before_match: test
6 tests, 0 benchmarks
```

その後、各完全名を実行し、いずれも終了0だった。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::trust_boundary::refined_record_decode_postprocess_checks
test typeck::tests::trust_boundary::refined_record_decode_postprocess_checks ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2114 filtered out; finished in 0.18s

cargo test -p benitoite --test l21_json -- --exact refined_record_decode_checks_in_order
test refined_record_decode_checks_in_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 1.29s

cargo test -p benitoite --test l21_json -- --exact refinement_check_does_not_refine_source_before_match
test refinement_check_does_not_refine_source_before_match ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.22s
```

| 完了条件の項目 | 実行したコマンドと出力の行 |
|---|---|
| 手書きの生成物の型検査が通る | 上記 `cargo test ... --exact typeck::tests::trust_boundary::refined_record_decode_postprocess_checks`。`test result: ok. 1 passed` |
| (a) 正常な Window | 上記 `cargo test ... --test l21_json -- --exact refined_record_decode_checks_in_order` の6行の表。`test result: ok. 1 passed` |
| (b) low の失敗が先 | 同じ完全名の実行。`test result: ok. 1 passed` |
| (c) 依存する high の失敗 | 同じ完全名の実行。`test result: ok. 1 passed` |
| (d) 全体だけの失敗 | 同じ完全名の実行。`test result: ok. 1 passed` |
| (e) 通常の decode の型違いを保持 | 同じ完全名の実行。`test result: ok. 1 passed` |
| (f) 余分な鍵の失敗を欄の篩より先に返す | 同じ完全名の実行。`test result: ok. 1 passed` |
| P3 の行3の拒否・行4の受理 | 上記 `cargo test ... --test l21_json -- --exact refinement_check_does_not_refine_source_before_match`。`test result: ok. 1 passed` |

6行を Rust の別々の試験名として数えたものではない。上記の一つの完全名の実行で6行すべてを確認した。

## 途中の検査と試行で直した点

最初の `cargo test -p benitoite --lib -- typeck::tests::trust_boundary` は `FAILED. 0 passed; 1 failed` だった。`Ok(a)` のパターン変数を直接 `Integer{h | a <= h}` の述語に置くと、a の位置に E0469（`a value that is not a predicate`）が出て、後続に `IllSorted(Mismatch { expected: Data, found: Unit })` の内部診断が出た。`Ok(checkedLow)` の後に `bind a: Integer{l | 0 <= l} <- checkedLow` と明示したら E0469 と内部診断は消えた。

この時点では `match` の失敗の枝に E0474 が4件残った。総称の `conversionFailed[T](error) -> Result[T, Codec.ConversionError]` を試しても同じ4件が残り、型検査の公開出力 `refine_obligations` を試験の失敗時に一時的に表示して、`MatchArms` で `Result[Span, ...]` から `Result[Window, ...]` への義務になっていることを確認した。この一時的な表示は残していない。失敗の値を返す非公開の `windowError(error) -> Result[Window, Codec.ConversionError]` として結果型を固定すると通った。`windowError` の本体は `return Result.Error(error)` のみで、同じエラー値を保持する。署名第4節で固定した公開形・Raw・三条件は変更していない。

型検査の途中のコマンドは計6回で、最初の3回と公開出力を表示した1回が失敗、`windowError` で型を固定した1回と最終の1回が成功した。最後の出力は次のとおりで、終了0だった。

```text
cargo test -p benitoite --lib -- typeck::tests::trust_boundary
test typeck::tests::trust_boundary::refined_record_decode_postprocess_checks ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2114 filtered out; finished in 0.25s
```

既存の trust_boundary の2件は親モジュールのラッパーの名前で登録されているため、このフィルタの実行件数は新しい1件だけである。既存の2件は最後の lib 全件の対象となる。

最初の `cargo test -p benitoite --test l21_json` では decode の6行の試験は成功したが、P3 の受理行を一行で書いたため E0201（`expected a newline or the end of the block, found case`）となり、`FAILED. 5 passed; 1 failed` だった。`case` の間に改行を入れた。同じコマンドの再実行は次の出力で、終了0だった。期待・拒否の符号・decoder の本体はこの修正で変えていない。

```text
cargo test -p benitoite --test l21_json
test refinement_check_does_not_refine_source_before_match ... ok
test refined_record_decode_checks_in_order ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.46s
```

最初の `cargo fmt --all -- --check` は追加した Rust の表と呼び出しの折り返しを指摘して終了1だった。`cargo fmt --all`（終了0）で整え、その後に上記の存在確認・完全名の実行と局所の検査を行った。既存の期待を実装の結果に合わせる変更、拒否行の削減、試験の削除や ignore の追加は行っていない。

## 局所の検査と最後の lib 全件

指定の局所の検査を次の順で実行した。三つとも終了0である。

| コマンド | 出力の行 | 外側の時間 |
|---|---|---:|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.99s`` | 13.10秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.58s`` | 7.71秒 |
| `cargo fmt --all -- --check` | 出力なし | 3.82秒 |

局所の検査の最後に `cargo test -p benitoite --lib` を一度実行した。終了101、外側114.65秒で、出力は次のとおりだった。

```text
running 2115 tests
test result: FAILED. 2076 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 114.41s
error: test failed, to rerun pass `-p benitoite --lib`
```

失敗は次の6件だけで、すべて **sandbox の既知の失敗** である。それ以外の失敗は0件だった。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

原因の出力は次の二種類である。前者は最初の4件、後者は最後の2件に出た。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

前の単位 R40.01a の2,075件成功・6件失敗・33件 ignored に対し、新しい lib の試験1件を加えた分だけ成功件数が増えた。33件の ignored は既存の指定である。lib 全件の結果を全件成功とは扱わない。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   型検査は手書き decode が欄の篩・欄の依存・別名の全体の篩を満たす型を返せることを守る。実行は通常の decode、欄の宣言順、全体の順と、失敗時の ConversionError の四欄を守る。P3 は検査の期待型を元の値へ戻さず、Ok の値だけに篩を与える契約を守る。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   篩の検査結果や捕捉した low の取り違え、後処理の失敗を Ok にする変更、全体の検査の脱落、通常の decode の余分な鍵より先に欄の篩を検査する変更、エラーの経路・expected・found・reason の変更、期待型から元の x に事実を逆流させる変更で失敗する。今回は処理系の不具合の修正ではなく、後の生成器が写す代表の本体の確定である。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の l21_json の試験は通常の Codec の変換と相対経路を守るが、篩付きの欄・前の欄に依存する篩・別名の全体の条件を組み合わせた後処理は持たない。型検査だけでは VM の検査の実行や捕捉、最初の失敗の順は分からない。そこで実行の6行を一つの表にまとめて decoder と既存の run_script を共有し、P3 の対照も一つの表にまとめた。型検査用と実行用のファイルには同じ代表の本体を置いた。新しい共有の入力ファイルは許可された編集範囲の外になるため作らず、各境界の中では準備を重ねていない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。既存の check・pipeline::check_text・run_script を使い、本番の公開範囲・フラグ・引数・型は増やしていない。SpanRaw・windowError は生成する通常の言語の本体の非公開の宣言として試験入力の中だけに置いた。

新しい試験の個別実行は最長1.29秒で、10秒を超えない。深い入れ子や長いリストは追加していない。長い試験の指定や gc-stress による大きさの調整は不要と判断した。実行は既存の run_script の回収を強制する設定で確認した。削除した試験、候補として監査した試験、本番の簡素化はいずれもない。

## 共通指示10の grep と差分の確認

次を実行した。生の diff を得るため `git diff` は `rtk proxy` 経由で呼んだ。

```sh
git diff 3df6b0b13f2f24ed7f3e3e9e32fc1eb9fbc97f43 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は0行、grep の終了状態は1（一致なし）だった。試験のモジュールの外の該当行は0行である。事実や義務を落とす変更はない。結果を無視する `bind _ <- try Codec.rejectExtra(...)` は try によって失敗を返し、成功時の Unit だけを捨てる。

`git diff --check` は出力なし・終了0であった。`git diff --numstat` は次の2行だった。本ファイルは新規ファイルなので、通常の diff の集計には含まれない。

```text
59	0	crates/benitoite/src/typeck/tests/trust_boundary.rs
169	0	crates/benitoite/tests/l21_json.rs
```

## 計画からのずれと申し送り

編集範囲・固定された署名・三条件・検査の順・受理の規則の変更はない。型注釈と非公開の windowError は、上記の失敗を受けて現在の言語で型を保つために必要になった具体的な生成の形である。R40.21 はこの二点も含めて本体を写す必要がある。J-R40-6 の順は推す案で実装したので、設計者の回答が違えば取りまとめが直す。

J-R40-6 の案 A は現在の CheckError.expected と同じ書式という条件を満たすが、high の expected は Integer のみになる。依存する篩の述語そのものを表示することも求めるなら、現在の表示の範囲では満たせないため、別に判断する必要がある。この単位で表示器や受理の規則は変えていない。

標準のソースは変えていない。生成 Skill の再生成、標準を変えた場合の4件の個別実行、desugar_export、feature としての gc-stress、Lean のビルド、形式化の全比較、長い検査、性能測定は未実施である。golden の network/ の10入力も実行していない。`scripts/check.sh --level work`・独立レビュー・取り込みの受け入れは取りまとめが行う。

## 取りまとめの work（2026-11-19）

別機で `scripts/check.sh --level work --base 3df6b0b13f2f24ed7f3e3e9e32fc1eb9fbc97f43`（版 `db60fa377`、自動の選択）を走らせ、外側 571 秒、終了 1 だった。fmt・lint_default・lib_default は成功し、tests_related の失敗は `random_programs::random_differential` の予算の超過だけだった（反例 0 件、71.6 秒）。`random_programs` より後の統合テストと三つの単位は、R40.11 の版で名指しして走らせる（`r40/r40.11/results.md` の「取りまとめの work」）。
