# R40.25 Codec と Property の往復の統合試験の結果

2026-11-20。基準 B_WORK は `9be268c59279a5d4c4761d1449be950aebf3f905`、ブランチは `m014/r40.d` である。コマンドの作業ディレクトリは `<repo>` である。git の書き込み操作は行っていない。

AGENTS.md の実装・再帰・テストの規約、test-audit・rtk・japanese-tech-writing の各 SKILL.md、07-03「テストの設計の原則」、units.md の共通指示と R40.25、detail.md 第2.3・2.4節、signatures.md 第2.6節、checks.md、judgments.md の回答表、先行する R40.05a・.05b・.20・.21・.22・.24 の結果を確認した。`private/AGENTS.md` は存在しなかった。依頼文の共通指示と R40.25 の写しに食い違いはなかった。作業末の work を取りまとめへ委ね、担当では局所の検査と最後の lib 全件を実行する補足を優先した。

開始版の確認結果は次のとおりである。開始時の `git status --short` は出力なしだった。

```text
git log -1 --format='%H %s'
9be268c59279a5d4c4761d1449be950aebf3f905 R40.24: regenerate the derive examples with refined Bounded targets
```

## 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/tests/property_library.rs` | `refined_roundtrip_holds_for_generated_values` を追加した。実際の生成器・縮小器・JSON 変換器を Property.check に接続する。往復の失敗と値の不一致が第1試行の反例になる対照も同じ比較関数で検査する。 |
| `crates/benitoite/tests/l21_json.rs` | `refined_decode_rejects_first_failing_field` を追加した。正常な両端と6つの拒否入力を生成した decode へ渡し、最初に違反した欄と ConversionError の四欄を検査する。 |
| `r40/r40.25/results.md` | 本記録。 |

準備は `tools/derive/examples/Bounded.bnt` を `include_str!` で直接読む。既存の実行用の補助を共有し、空の main の1箇所だけを追加の入口と比較関数へ差し替える。置換箇所が1箇所であることも準備時に確認する。生成した管理領域・欄の宣言・篩はそのままであり、本文を写して別の変換器を保守する形にはしていない。

Rust の本番のコードの増減は0行、試験は `l21_json.rs` が94行追加・0行削除、`property_library.rs` が65行追加・0行削除である。既存の試験の期待・除外・公開 API・型検査の受理と診断・標準のソース・生成物は変更していない。指定外の追随変更はない。

## 検査する契約と期待の根拠

往復の試験は、`(seed, size) = (0, 0), (17, 3), (-19, 3)` でそれぞれ16試行、計48試行を行う。生成された Sample に対し、実際の encodeSample と decodeSample を接続し、`Error` は Property の `Error`、`Ok(decoded)` は元の値との等値比較にする。試行の失敗を捨てて次へ進む分岐はない。

失敗の対照では、同じ encodeSample から得た JSON の count を2へ変更した入力と、3または4の元とは異なる有効値へ変更した入力を作る。同じ比較関数を通し、どちらも Property.check が `Falsified` を返すこと、trial が1であること、originalMessage と message がそれぞれ `conversion failed`・`roundtrip differs` であることを要求する。縮小の予算はこの対照だけ0に固定し、別の候補の結果で最初の試行の失敗を代用しない。公開の Codec と Property は本物を接続し、内部の処理を置き換えていない。

decode の試験は、各行でエラーの path・expected・found・reason の全てを比較する。正常な下端 `(count=3, items=[1,2], label="é😀")` と上端 `(count=12, items=[1,2,3], label="é😀a")` も同じ decode へ渡し、encode した結果が元の JSON と一致することを要求する。l21_json の既存の補助により、Direct と Request の二方式を回収の強制付きで実行する。

| 拒否入力の条件 | 最初の欄 | expected | found |
|---|---|---|---|
| count=2、items=[]、label="x" | count | `Integer{n \| and(3 <= n, n <= 12)}` | integer |
| count=13、他は正常 | count | 同上 | integer |
| count=3、items=[1]、label="x" | items | `List[Integer]{xs \| and(2 <= List.length(xs), List.length(xs) <= 3)}` | array |
| count=12、items=[1,2,3,4]、label="ok" | items | 同上 | array |
| count=3、items=[1,2]、label="😀" | label | `String{s \| and(2 <= String.characters(s), String.characters(s) <= 3)}` | string |
| count=3、items=[1,2]、label="é😀ab" | label | 同上 | string |

全行の path は `[Codec.PathPart.Field(最初の欄)]`、reason は `refinement not satisfied` である。最初と3行目は後の欄も違反させ、JSON の字面では label を最初に置く。最初の違反の選択を、入力の並びや最後の欄で代用できない。`"😀"` は4バイトでも1文字であり、文字数の下限2を満たさない。

宣言順の期待は `formal/Benitoite/Release/Refinement/StandardDecodeBodies.lean` の `checksBody`・`errorReturn`・`first_failure_steps`・`second_failure_steps`・`successful_steps` を読んで定めた。各表の行に対応する定義名のコメントを置いた。Lean の代表は二欄であり、第3欄は同じ宣言順の手順を Sample の三欄へ適用した実行試験である。expected の字面は `types/mod.rs` の `show_pred` と `text::measure`、path・found・reason は Codec と生成器の公開の契約から定めた。連言は `and(left, right)`、文字数の診断用の表示は `String.characters` である。

本単位の P1 は units.md の指定どおり「なし（実行の試験）」である。処理系の受理を広げておらず、新たな精密な署名も足していない。追加した Sample のプログラム全体と同じ Lean の #guard があるとは主張しない。checks.md 第10節に R40.25 固有の追加行はない。Lean の実行とビルドはしていない。

## 完全名の存在と完了条件

成功の確認より先に、次の一覧で完全名の存在を確認した。

```text
cargo test -p benitoite --test l21_json --test property_library -- --list
refined_decode_rejects_first_failing_field: test
7 tests, 0 benchmarks
refined_roundtrip_holds_for_generated_values: test
23 tests, 0 benchmarks
exit: 0
```

完了条件の二件を一件ずつ指定した最終の結果は次のとおりである。

```text
cargo test -p benitoite --test l21_json -- --exact refined_decode_rejects_first_failing_field
running 1 test
test refined_decode_rejects_first_failing_field ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.59s
exit: 0; elapsed: 2.007s
```

```text
cargo test -p benitoite --test property_library -- --exact refined_roundtrip_holds_for_generated_values
running 1 test
test refined_roundtrip_holds_for_generated_values ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 22 filtered out; finished in 0.61s
exit: 0; elapsed: 2.146s
```

## 途中の検査と局所の検査

```text
cargo test -p benitoite --test l21_json --test property_library
running 7 tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.49s
running 23 tests
test result: ok. 21 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 8.57s
exit: 0; elapsed: 10.172s
```

2件の除外は既存の長い試験であり、追加・変更していない。

```text
cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.98s
exit: 0; elapsed: 15.091s

cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.49s
exit: 0; elapsed: 7.578s

cargo fmt --all -- --check
exit: 0; elapsed: 3.916s
```

fmt の出力はなく、整形による書換えはしていない。最後の lib 全件とは別に、存在の一覧を確認した。

```text
cargo test -p benitoite --lib -- --list
2154 tests, 0 benchmarks
exit: 0; elapsed: 1.347s
```

局所の検査の最後に lib 全件を一度実行した。全2,154件の内訳は成功2,115件・sandbox の既知の失敗6件・既存の除外33件である。それ以外の失敗は0件だった。終了101を全件成功とは数えない。

```text
cargo test -p benitoite --lib
running 2154 tests
test result: FAILED. 2115 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 117.65s
exit: 101; elapsed: 117.766s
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

最初の4件は次の前者、最後の2件は後者であり、いずれもソケット操作を拒否された失敗である。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

## test-audit の四つの問い

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   生成した値の `decode(encode(x)) = Ok(x)`、その失敗を Property が試行の失敗として扱うこと、生成した decoder が篩の最初の違反を宣言順に報告することを守る。整数区間・List の長さ・Unicode の文字数について、生成物から実行結果までを観測する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   生成器が篩を満たさない値を作る、JSON の変換で欄や値を失う、decoder が篩を省く、後の違反で先の違反を上書きする、文字数をバイト数にする、Error や値の不一致を Property の成功に置き換える変更で失敗する。正常な両端を同じ decoder へ通すため、一律拒否の変更も捕まえる。既存の不具合の修正ではなく契約の統合試験を追加した。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   手書きの refined_record_decode_checks_in_order は、生成物の欄の接続には届かない。Bounded の既存の例の試験は正常な往復であり、壊した JSON に対して往復の検査自体が失敗を数えることを確認しない。生成器・Codec・Property の組合せを本物の型検査・脱糖・コード生成・実行の公開の入口へ接続する。Rust の既存の実行用の補助を共有し、生成した本体は同じ Bounded.bnt を読む。decode の類似した拒否入力は一つの表へ、複数の seed と size は同じ Property の行へまとめた。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。既存の公開関数と実行用の補助だけを使う。比較と JSON の変更は試験のスクリプトの通常の関数であり、処理系の公開 API や型検査に専用の差し込み口を追加していない。

新規の二試験はいずれも個別の実行が1秒未満である。List と String の最大長は3（拒否用の入力だけ4）で、深い入れ子・長いリストではない。長い試験への分類と gc-stress 用の大きさの切替えは不要と判断した。gc-stress の feature を付けた別の構成の実行は未実施である。l21_json の二方式は既存の HeapConfig.stress=true で実行済みである。監査による試験の削除と本番のコードの簡素化はない。

## 共通指示10の grep

```sh
git diff 9be268c59279a5d4c4761d1449be950aebf3f905 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

git diff の出力を同じ grep の引数へ渡して実行した。

```text
diff bytes: 0; grep exit: 1; grep lines: 0
```

対象の本番のソースと examples の差分自体が0であり、該当行も0行である。事実・義務を落とす変更はない。試験の往復の Error は失敗へ変換し、decode の拒否は完全な ConversionError と比較する。`unwrap_or`・`continue` 等で変換の失敗を飛ばす処理は追加していない。

## 途中の失敗と計画からのずれ

追加した試験入力の初回の型検査では、List.all の callback の引数名に text・setting を使った E0454、Map.set の欄名 v を使った E0451 とそれに伴う E0407 が出た。公開の契約の引数名 value に合わせて準備を修正した。

次の decode の個別実行は、追加した expected に表層の連言の字面を書いたために失敗した。`types/mod.rs` の `show_pred` が連言を `and(left, right)` と表示することを読み、追加した期待を診断用の表示へ修正した。既存の期待や処理系の受理規則の変更はない。最終の個別・ターゲット全件の証拠は、この修正後のソースに対する結果である。

計画の範囲からのずれと指定外の追随変更はない。標準のソースを変えていないため、gen_skill と標準本体の個別四件は対象外である。群 D 全体の検査（Python の生成器全件、declarations・desugar_export の全件、例の三コマンド）、checks.md 第2節の work、レビュー、取り込みと受け入れは本単位では未実施であり、取りまとめへ残す。Lean のビルド・check-formal.sh・golden の network の10入力も未実施である。コマンドは20分を超えていない。

最後の `git diff --check` は出力なし・終了0である。本記録に手元の絶対パスがないこと、変更が上の三ファイルだけであることも確認した。

## R40.27 の追記: Codec の失敗の expected の表示（RV-R40.DF 軽-5）

2026-11-20、R40.27 が追記した。表示と試験の期待は変えていない。

`l21_json: refined_decode_rejects_first_failing_field` の期待 `"String{s | and(2 <= String.characters(s), String.characters(s) <= 3)}"` は、`src/types/mod.rs` の `show_pred` が連言を `and(left, right)` と、文字数の measure（`Measure::StringCharacters`）を `String.characters` と表示する形をそのまま固定している。`String.characters` は `List[Character]` を返す実在の関数で、文字数の measure の表層の名前は `String.characterCount` である（`String.bytes` と `String.byteLength` も同じ）。表示は R40 より前からある（R10a.04）が、本単位で利用者向けの Codec の失敗の文として試験に固定された。診断の第一の読み手は LLM なので、この文を写すと型の誤りのスクリプトになる。表示を表層の構文（`String.characterCount(s)`、`p and q`）へ直すときに、この期待を合わせて直す。docs/todo への登録の候補として取りまとめへ返す（[inventory-final.md](../r40.27/inventory-final.md) 第7.1節）。
