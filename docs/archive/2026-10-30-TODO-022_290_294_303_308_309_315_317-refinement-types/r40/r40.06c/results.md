# R40.06c の実装結果

2026-11-19。R40.06b と同じ作業木で続けた。基準 B_WORK は `bfa2b4137f121601e070af19156c93663e5962ff`。git の書き込み操作は行っていない。

## 現在の状態

欄の元の型・欄の依存・record 全体の述語の読出しと、PathBases の欄の拒否を実装した。取りまとめが2026-11-19に追加2ファイルを許可したため、既存の展開済みの別名の型を宣言収集の出力へ移し、別名 target に接続した。新規試験は Window と汎用・具体化した Box の別名まで成功した。R40.06c の完了条件と R40.06b の (c) の成功を確認した。最後の lib 全件の失敗は sandbox の既知の6件のみであり、詳細を末尾に記す。

## 変更したファイル

| ファイル | この単位の変更 |
|---|---|
| `crates/benitoite/examples/derive_inventory/mod.rs` | record の元の欄を `record_field_types` から読み、構成子とASTの欄数を照合する。非自明な `record_refinements` を `recordPredicate` へ書く。別名の展開済みの型の読出し・行の組立て・型引数の置換を接続した。 |
| `crates/benitoite/examples/derive_inventory/schema.rs` | 全体の述語の出力の利用、PathBases の欄の走査と拒否、別名のクラス制約の出力。 |
| `crates/benitoite/examples/derive_inventory/README.md` | 元の欄の型・全体の述語・別名の行・PathBasesの拒否の契約。 |
| `crates/benitoite/tests/declarations.rs` | `inventory_reads_refined_fields_and_aliases` の追加。R40.06b の試験の独立した読者を共有し、欄の射影・加算・符号反転・論理結合も読み戻す。 |
| `crates/benitoite/src/typeck/mod.rs` | 追加の許可に基づき、宣言収集の出力に別名の展開済みの型の表を追加。 |
| `crates/benitoite/src/typeck/decls.rs` | 追加の許可に基づき、非再帰の宣言収集の末尾で既存の別名のキャッシュを出力へ移す。 |
| `tools/derive/README.md` | R40.06b の説明から、直下の欄の篩が失われるという解消済みの制限を除き、現在の拒否を記載した。R40.06b の許可済みの文書の更新として扱った。 |
| `r40/r40.06b/results.md`・`r40/r40.06c/results.md` | 続きの結果の追記と本記録。 |

試験用の4ファイル（`map.rs`・`table.rs`・`Map.bnt`・`refinement.rs`）は編集していない。標準のソースと生成の Skill は変更していない。

## 読出しと出力

record の元の欄の型は `TypeckOutput::record_field_types[binding].types` を読む。AST・元の型・構成子の欄数が異なる場合は `INVALID_SCHEMA` とし、`zip` による切り詰めで成功させない。欄の自己の束縛は `self`、前の欄は `argument` の相対番号として保持する。全体の述語は `record_refinements[binding]` を読み、その自己は record 全体を表す。各欄は、record・構成子・位置・sort・自己への射影を持つ `field` の項として書く。

`recordPredicate` は、収集した述語が `Pred::True` である場合だけ省略する。省略の判定は表示や評価の結果から推測せず、収集した構成子で決める。元の欄の型には篩を残す。条件のない record に新しい欄を常に追加する変更は行っていない。

PathBases の型は、容器・関数・篩の基まで明示の積み重ねで走査して拒否する。通常の関数の署名に PathBases が出ることは、この欄の拒否の対象ではない。既存の Python の試験が要求する `unsupported JSON field type: PathBases` または `unsupported Property field type: PathBases` を保ち、処理系による発行が必要な理由を添える。英語の文言は schema.rs の `field_text` にまとめた。

## 別名の出力の追加と範囲の確認

当初、`typeck/decls.rs` の `Decls::alias_types` は、型引数と値引数の束縛を含む展開済みの別名の型を保持していたが、`Item::Alias` の宣言の検査はこの型を検査するだけで、`TypeckOutput::decl_types` には挿入していなかった。`TypeckOutput` にも別名の型の表がなかったため、在庫の当初の許可済みのファイルだけから、未使用の Window の展開済みの述語を取得する入口がなかった。

これを、別名を使う関数の署名の検索や、型のASTからの独自の再変換で代用しない。前者は未使用の別名を扱えず、後者は別名の展開と述語の型付けを在庫の側へ重ねて実装することになる。

取りまとめが2026-11-19に次の2ファイルの追加を明示に許可したため、既存の結果を出力へ移す変更を実装した。

| ファイル | 必要な追加 |
|---|---|
| `crates/benitoite/src/typeck/mod.rs` | 宣言収集用の出力へ `pub alias_types: BindingMap<Ty>` を保持する。 |
| `crates/benitoite/src/typeck/decls.rs` | 非再帰の `declarations` の末尾で、検査済みの既存のキャッシュを `d.out.alias_types = d.alias_types` と移す。 |

再帰する別名の展開・型とエフェクトの規則・受理の判定は変更していない。値を作り直したり述語を推測したりせず、既存の結果を移すだけである。共通指示2の「他のファイルを直す必要が生じたら、直さずに報告する」に従って一度止め、追加の許可を得てから変更した。

別名の行は、`type` に設定上の別名の識別名、`baseRecord` に基の record の識別名、`aliasType` に篩の全体を持つ既存の型の木を保持する。元の欄と record 全体の述語は別々に残し、型引数は元の欄へ置換する。名目の型を作ったように見せないため、別名の型の記述は `kind: "alias"` とする。型クラスの制約がある場合は `aliasConstraints` に署名の制約と同じ行を残す。R40.20 の読者と意味ハッシュにはこれらの欄を申し送る。現在のPythonの読者は未知の `alias` の種類を拒否するため、別名の生成へ黙って進むことはない。

## 署名の変更

`crates/benitoite/src/typeck/mod.rs` の公開の `TypeckOutput` に次の欄を追加した。実コードの `///` コメントと宣言は次のとおりである。

```rust
/// 宣言だけの収集で残す、別名の束縛ごとの展開済みの型。
/// 在庫が未使用の別名の篩も読めるよう、宣言の検査で作ったキャッシュを移す。
/// 型引数・値引数の束縛は宣言の番号のまま保持し、使用箇所への置換は行わない。
pub alias_types: BindingMap<Ty>,
```

欄の完全修飾した型は `crate::base::BindingMap<crate::types::Ty>` である。キーは別名の宣言の `crate::base::BindingId`、値は既存のキャッシュの展開済みの `crate::types::Ty` である。値引数のない未使用の別名にも結果が残る。値引数を持つ別名についても宣言の束縛のまま保持し、在庫で既定の値へ置換しない。

`crates/benitoite/src/typeck/decls.rs` の変更は、非再帰の `declarations` で既存の `d` を可変にし、返す直前に `d.out.alias_types = d.alias_types` を加えた2行だけである。`declaration_context` の呼出しと引数、診断を返す式 `(d.out, d.diagnostics)` は同じである。再帰の関数の局所・型・述語の構成子・受理の分岐は変更していない。`signatures.md` への転記は取りまとめへ委ねる。

## 途中の検査

欄の読出しを切り替えた後、既存の declarations 全件は通った。この時点では新規の試験をまだ加えていない。

```text
cargo test -p benitoite --test declarations
test result: ok. 35 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.66s
```

独立した読者を共有した後、R40.06b の署名の試験を個別に確認した。

```text
cargo test -p benitoite --test declarations -- --exact inventory_writes_refined_signatures
test inventory_writes_refined_signatures ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.21s
```

新規試験では Span の元の欄の型との一致、自己と前の欄の番号、全体へ移した述語との一致、欄の射影が構造で読めること、条件のない record の行の不変、PathBases の3行の拒否まで実行した。その後の Window の収集で、展開済みの型が出力にないため止まる。

```text
cargo test -p benitoite --test declarations -- --exact inventory_reads_refined_fields_and_aliases
test inventory_reads_refined_fields_and_aliases ... FAILED
called `Result::unwrap()` on an `Err` value: "invalid declaration inventory type, kind, or signature"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.98s
```

最初の新規試験の読者は、同じ公開名のモジュールを型として選んだため失敗した。型・record・構成子・別名の束縛だけを選ぶように試験の読者を修正した。PathBases の別名の拒否の入力は、公開の record が非公開の Bases を使って E0329 になったため、Bases を公開にした。いずれも、確認したい拒否を別の理由の拒否で代用しないための入力と観測の修正である。

## R40.06b (c) の再確認と追加許可前の全件

PathBases の拒否を先に在庫へ移した最初の実行では、説明を汎用の `derive.opaque_target` にしたことで、既存のPythonのJSON/Propertyの説明の契約2行が失敗した。既存の期待は変えず、在庫の拒否の説明を既存の `unsupported JSON/Property field type` と PathBases の型名を保つ形へ修正した。新規のRustの試験も、設定で選んだJSONの既存の説明を要求する形にした。

元の欄を読む修正とこの拒否を含む example をビルドし、Python全件は成功した。R40.06b の最初の失敗2行は解消した。

```text
cargo build -p benitoite --example derive_inventory
Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.98s
python3 -B tools/derive/test_derive.py
Ran 53 tests in 150.212s
OK
```

新規の完全名の存在を、成功の確認とは別に確認した。

```text
cargo test -p benitoite --test declarations -- --list
inventory_reads_refined_fields_and_aliases: test
37 tests, 0 benchmarks
```

追加2ファイルの許可前の差分で declarations 全件と新規の完全名を再実行した時点では、どちらも終了101であり、新規の別名の試験1件で止まった。既存35件は成功し、1件は既存の除外であった。この実行を全件の成功とは数えない。接続後の成功は末尾に分けて記す。

```text
cargo test -p benitoite --test declarations
test result: FAILED. 35 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 19.95s
cargo test -p benitoite --test declarations -- --exact inventory_reads_refined_fields_and_aliases
test inventory_reads_refined_fields_and_aliases ... FAILED
called `Result::unwrap()` on an `Err` value: "invalid declaration inventory type, kind, or signature"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.79s
```

## test-audit の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 在庫の公開JSONが、元の欄の篩・前の欄の参照・record 全体の述語・別名の全体の述語を構造として保つこと、篩のない行を変えないこと、PathBases の欄から生成へ進めないことを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 元の欄の代わりに消去済みの構成子の型を読む、前の欄の番号を自己にする、全体の述語を落とす、別名の型を基だけにする、型引数の置換を落とす、PathBases を容器や別名で包むと拒否を免れる変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** R40.06b の署名の試験は record の読出し元を通らない。既存の record の試験は篩を持たない。元の型とJSONを持つ在庫の境界へ1件を追加し、署名の読者と Project・config の準備を共有した。拒否は同じ試験に直接の PathBases・容器内・別名の3行を置いた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 試験のための差し込み口は不要である。別名の展開結果の出力は、未使用の別名を在庫が読むという本番の用途そのものに必要であり、取りまとめの追加の許可に基づいて実装した。

新しい試験のデータは2欄の Span と Window と1欄の拒否の例であり、深い入れ子や長いリストは加えていない。10秒を超える新規試験は加えていない。既存の試験を削除したり、拒否の行を減らしたり、ignore を付け足したりしていない。

Window の後には、Box[T] に対する型引数の置換の2行（WindowBox[A] と IntegerBox）も置いた。許可前には別名の取得で止まって未実行だったが、接続後はこの2行も実行して成功した。追加許可前の R40.06b と R40.06c を合わせた B_WORK との差分では、本番のコードは mod.rs が225行追加・12行削除、schema.rs が316行追加・3行削除、derive.py が191行追加・16行削除（計732行追加・31行削除）であった。試験は declarations.rs が361行追加・2行削除、test_derive.py が86行追加・6行削除（計447行追加・8行削除）であった。最終の件数は末尾に記す。試験用のR40.03の写しはこの件数に含めていない。

## 共通指示10の grep

```sh
git diff bfa2b4137f121601e070af19156c93663e5962ff -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は次の6行・終了値0であり、R40.06bの記録と同じである。

```diff
+                    m = map::map_insert(ctx, m, key(ctx, kind, n), Value::Int(-n), "test").unwrap();
+                let values = list::from_values(ctx, &values, "test").unwrap();
+                        let result = result.unwrap();
+                                .unwrap()
+                                .map(|(k, _)| ctx.decimal(k).unwrap().to_text())
+                        let longer = list::from_values(ctx, &[Value::Int(1); 4], "test").unwrap();
```

6行すべて試験用の写しの試験モジュールに属する。R40.06b・R40.06cの本番の追加に該当する行は0である。事実や義務を捨てる処理は追加していない。PathBasesの走査はどの対象を生成するかによらず拒否し、対象の設定は拒否の説明の選択にだけ使う。条件が空または評価できないから成功にする処理はない。`git diff --check` は出力なし・終了0であった。

## 最終の検査（追加の許可と別名の接続の後）

実装を終えたソースで完了条件の6件をそれぞれ完全名で実行し、declarations 全件、example と全ターゲットの build、clippy、fmt を確認した。Python全件も接続後のバイナリで実行した。最後に lib 全件を一度実行した。Cargo の実行は `rtk proxy` 経由で出力を加工せず、各コマンドに1200秒の上限を設けた。上限に達したコマンドはない。

最初の接続後の clippy は、共有した試験用の読者の `u32` の `+ 1` を `clippy::arithmetic_side_effects` として検出した。これを `checked_add(1).unwrap()` とし、範囲外の入力は試験の失敗になる形へ修正した。値の既定化は行っていない。試験の読者の修正後、関係する完全名と全件、および局所の検査を確認し直した。以下はこの修正後の結果であり、途中の clippy の失敗を成功として数えていない。

```text
cargo test -p benitoite --test declarations -- --exact inventory_json_keeps_user_key_mappings_as_strings
test inventory_json_keeps_user_key_mappings_as_strings ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.36s
```

```text
cargo test -p benitoite --test declarations -- --exact inventory_json_preserves_resolved_types_order_spans_and_input_hashes
test inventory_json_preserves_resolved_types_order_spans_and_input_hashes ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.26s
```

```text
cargo test -p benitoite --test declarations -- --exact inventory_preserves_ranges_and_standard_signature_relationships
test inventory_preserves_ranges_and_standard_signature_relationships ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.17s
```

```text
cargo test -p benitoite --test declarations -- --exact inventory_v2_preserves_kinds_anonymous_implementations_and_opaque_boundaries
test inventory_v2_preserves_kinds_anonymous_implementations_and_opaque_boundaries ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.13s
```

```text
cargo test -p benitoite --test declarations -- --exact inventory_writes_refined_signatures
test inventory_writes_refined_signatures ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 0.21s
```

```text
cargo test -p benitoite --test declarations -- --exact inventory_reads_refined_fields_and_aliases
test inventory_reads_refined_fields_and_aliases ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 36 filtered out; finished in 1.15s
```

```text
cargo test -p benitoite --test declarations
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: ok. 36 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 21.83s
```

```text
cargo build -p benitoite --example derive_inventory
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s
```

```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.61s
```

```text
cargo fmt --all -- --check
```

```text
cargo test -p benitoite --lib
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.13s
running 2122 tests
test result: FAILED. 2083 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 101.01s
```

```text
python3 -B tools/derive/test_derive.py
Ran 53 tests in 114.820s
OK
```

fmt の確認は出力なし・終了値0であった。最後の lib 全件は終了101で、sandbox の既知の失敗が次の6件であった。前の4件は `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、後の2件は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` でソケットの操作を拒否された。他の失敗はなかった。33件の除外は既存の `#[ignore]` である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

P1について、処理系の受理の規則は変更していない。型検査側の差分は「署名の変更」の公開の欄と既存のキャッシュの移動のみであり、型とエフェクトの検査・診断の構築・標準の本体を検査する範囲は同じである。新規のJSONの行の利用は在庫だけである。再帰する関数に局所や欄を追加していない。

最終の B_WORK との差分では、本番のコードは mod.rs が220行追加・12行削除、schema.rs が316行追加・3行削除、typeck/decls.rs が2行追加・1行削除、typeck/mod.rs が4行追加・0行削除、derive.py が191行追加・16行削除（計733行追加・32行削除）である。試験は declarations.rs が372行追加・2行削除、test_derive.py が86行追加・6行削除（計458行追加・8行削除）である。R40.06bとの合計であり、試験用のR40.03の写しは含めていない。最終の共通指示10のgrepは上記と同じ6行・終了値0であり、この二単位の本番の追加に該当する行は0である。

## 未実施と申し送り

取りまとめの work、Lean のビルド、check-formal.sh、長い検査は実行していない。標準のソースは変更していないため、生成のSkillの再生成と標準の本体の個別4件も担当では未実施である。試験用の写しを除いた状態の declarations 全件は、取りまとめが写しを除いた後に確認する。新規試験は試験用の Map.replaceValues の存在に依存せず、実際の写しを含む標準の状態でも成功したが、写しを除いた状態の実行の代用としては数えない。

取りまとめには、公開の欄を signatures.md へ転記すること、R40.20 で `kind: "alias"`・`baseRecord`・`aliasType`・`aliasConstraints`・`recordPredicate` を読者と意味ハッシュへ含めることを申し送る。R40.06b の最初の失敗の記録は消していない。単位の実装と担当の検査は完了し、レビュー・取り込み・受け入れは取りまとめが行う。
