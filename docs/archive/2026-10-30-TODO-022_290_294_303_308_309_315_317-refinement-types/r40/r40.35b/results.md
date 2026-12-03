# R40.35b 利用者の型の位置の篩型の出力

2026-11-19。基準 B_WORK は `1cfd900e147728db2fa2c479361c437c5dbb6366` である。作業場所は `<repo>` と表記する。git の書き込み操作は行っていない。

実装と指定された担当の検査を完了した。work・Lean のビルド・形式化の全比較・取り込み前の独立レビューと受け入れは、取りまとめの担当であり未実施である。lib 全件の sandbox の既知の失敗は、後述のとおり通常の成功と区別する。

## 変更したファイル

| ファイル | 内容・理由 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange.rs` | 利用者の header・式の型・型引数・区間の材料からも、R40.35a の `signature_ty`・`signature_header`・`eff_mode` と同じ篩型の出力を使う。局所文脈を渡し、通常の呼び出しの sort・構成子列・元の値の項・位置の対応を R40.34 の `refinement_call` へ供給する。比較の精密名と、基の型による分解を実装した。 |
| `crates/benitoite/tests/desugar_export.rs` | 旧拒否試験の置き換え、型の位置・六つの分解・閉じ方・比較と clamp の照合。Lean の例の JSON を直接読み、名前の対応と、下記の明示した投影だけを行う。 |
| `crates/benitoite/tests/desugar_export/interval.rs` | 許可された既存期待の変更。対象外理由から篩型だけの理由を除き、依存する関数型と生成判定関数の理由は残す。 |
| `crates/benitoite/tests/desugar_export/refined.rs` | 触るファイルの外の追随。`ty_in` を同じ署名のまま `exchange.rs` へ移した。元の局所の像を読む時に既知の局所が文脈を出ていれば層を除く。不明な局所・残った別の ArgSlot は引き続き不具合として止める。末尾の旧期待の変更は取りまとめが許可した。 |
| `crates/benitoite/tests/desugar_export/named_calls.rs` | 触るファイルの外の追随。callee と穴付きの呼び出しの関数型の分解2か所を `base()` で読む。dictionary の頭に篩を置く試験で、この分割先にも同じ分解が残っていると再現したためである。型検査の受理・診断・公開 API・既存の試験の期待は変えていない。 |
| 本ファイル | 検査の根拠と結果、既存期待の変更の理由、申し送り。 |

処理系の本番の `src/`・`examples/`、標準のソース、Lean の変更はない。P1 の処理系の受理は変わらない。標準のソースを変えていないため、`gen_skill` と標準の本体の検査の四件は対象外である。

## 実装の要点と Lean との対応

`Surface::ty` は篩を出どころで分けずに出力する。署名は閉じた Bound の文脈を使い、式と型引数はその位置の局所文脈を使う。文脈の保存と出力のための表は補助の関数と Box の中に置き、式を辿る再帰の本体に大きな局所を増やしていない。`Local` は最後にその位置で番号へ写す。呼び出しの像も Local のまま保持するため、let の後の型引数で局所が一つ増えた場合も正しい番号になる。

呼び出しは `CheckOuterValues.eligible`・`retainableLayer`・`Slot.retainable`・`bindingRelationEnabled` に従う。値でない引数を読む層と、文脈を出る既知の束縛を読む層は除く。写しの失敗を成功や Dropped へ変えない。呼び出しの位置の長さを照合し、未知の型の分類や構成子の不正は止める。構築器の擬似呼び出しは通常の引数型を持たないため、通常の呼び出しの材料の供給へ渡さない。

六つの分解は dictionary の頭、List の式、lambda、文字列補間、record の更新元、try の return の型である。試験は `Pred::False` の層を型表の写しに加え、元の型と異なることを明示的に確認してから出力を照合する。`Ty::refined` が真の層を消すため、True を使って試験が空振りする形は採らない。補間の変換器を選ぶ材料は `Exchange.Convert.InterpPart.toSurface` が base だけを読むため基の型を使う。元の値の式と区間の起点の型の出力は篩を保持する。record の欄の篩の取り出し・RefineCheck・依存する関数値の型の境界は維持した。

依存する署名を持つ関数の直接の頭は `funName` と型引数を出し、依存列は宣言の header に出す。`UserRefinedEntryExamples.localJson` と同じ直接呼び出しを、関数値の型と混同して対象外にしない。関数値の型そのものと、型を明示する区間の材料の依存する関数型は、従来の境界のままである。

### 演算子の例外の前後

旧 `is_operator_refinement` は、算術と比較の結果の関係を述語の形で認識し、利用者の位置では基の型を出していた。変更後は、比較48行（12の型×lt/le/gt/ge）を `StandardOperatorPrecision.Entry.name` の `.refined` の名前で出し、比較の結果の層を保持する。`StandardModelSignatures.Primitive` の p405・p406・p408 は、それぞれ `%Integer.less.refined`・`%Integer.lessOrEqual.refined`・`%Integer.greaterOrEqual.refined` であり、provider が `StandardOperatorPrecision.table` であることまで読んだ。精密名に対応する型は `UserRefinedEntryExamples.operatorType clampRefinedJson` の guard と照合した。

算術の名前は既存のままであり、その通常名の署名は結果に関係を持たない。Lean の `CheckInfer.inferExprFuel.binary` / `neg` は `headInfo` が引いたその署名の結果を閉じる。したがって、生成された算術結果を基の型で読む既存の例外は保つ。ただし述語の形だけでは、利用者が書いた `v = x + 1` も巻き込むため、生成した演算子の式とそれを受ける注釈のない束縛・局所を表で追う形に限定した。利用者の同じ形の篩は header・明示の let・型引数で保持することを試験で確認した。

### 正の字面と投影

期待は `formal/Benitoite/Exchange/UserRefinedEntryExamples.lean` の `summaryJson`・`localJson`・`nonvalueJson`・`escapingJson`・`clampRefinedJson` を直接読む。header と型の字面、名前付きの位置はそのまま照合する。関数の束縛番号は、宣言順の同じ関数へ名前だけを対応させる。

summary/local/nonvalue/escaping の guard は末尾の値を直接書いているが、Rust の利用者のソースでは return が必要である。その四入力では、元の型が Unit であることを確認した returnE の構文の包みだけを投影し、型と呼び出しと束縛の字面を照合する。clamp の guard は returnE 自体を持つので、この投影は行わず、非末尾の returnE の Unit の注釈を含む本体全体を照合した。

clamp は、実際の交換器が以前から補う未使用の拡張可能な標準 data のため、coverageView に5件の名前を持つ。Lean の最小入力はこれらの宣言を持たず coverageView が空である。試験はこの既存メタデータの欄だけを投影して surface の全体を照合する。実際の標準表の未使用の data と実装も最小入力より多いが、出力は変更していない。core は guard が明記するとおり必須欄を埋める値であり、その placeholder の字面を実際の脱糖結果の期待としては使わない。

比較の名前と5件の `logicCertificates` は JSON の全文を照合する。証明書は Lean の `clampRefinedJson` で実入口が再検査済みの有限な入力を呼出側が明示して既存欄へ供給し、交換のシリアライズがその欄を空で上書きしないことを確認する。一般の証明書の探索や生成の実装を追加したとは主張しない。根拠は `accepted clampRefinedJson` と、証明書なし・不正な証明書・不正な return・通常名の比較に対する拒否の各 guard である。今回 Lean を実行し直してはいない。

## 既存の期待を変えた行と理由

最初の手番では、明示された (a) 以外にも旧期待との衝突が出たため、補足の停止条件に従って停止した。取りまとめが本会話で2か所と同じ理由の追随を許可したため再開した。

| 変更した行 | 旧期待 → 新期待 | Lean の根拠 |
|---|---|---|
| `desugar_export.rs` の試験名と本体 | `export_rejects_refined_type` → `export_accepts_refined_type_in_user_positions`。一般の篩型を対象外とする試験を、利用者の header・let・型引数で保持する試験へ置き換えた。 | `UserRefinedEntryExamples.summaryJson` の decodeTy / Header / Expr.call の guard と `accepted summaryJson`、`RefinedJson.encodeTy`。交換が扱う型の範囲が変わったためである。 |
| `refined.rs` の `predicates_match_lean_json` 末尾の型の期待 | `unit` → `Integer{r \| 0 <= r}` の `refined` JSON。 | `RefinedJson.encodeTy` と `RefinedExamples.predicateJsonExamples` の le の guard。外側の型も同じ構成子で出す。 |
| 同末尾の対象外理由の期待 | `refinement type` を含む → `outside` が空。 | 同じ encodeTy に篩型の行があるため、型を書けた入力へ対象外の理由を付けない。 |
| `interval.rs`、`.show` の対象外理由の行 | `outsideRefinement` を除く。`outsideDependentFunction`・`outsideGeneratedTester` は維持。 | `RefinedJson.encodeTy` と `UserRefinedEntryExamples.summaryJson` の篩型を読めること。残した二者は群 X の R50 の境界である。 |
| `interval.rs`、`.main` の対象外理由の行 | 同上。 | 同上。既存の excludedDefinitions の件数2も変更していない。 |

ほかの既存の試験の期待、拒否の行、ignore は変更していない。

## test-audit の作成時の関門

以下の四問は SKILL.md の文をそのまま示す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 利用者の型の位置で篩を保持すること、Lean の閉じ方と同じ層だけを除くこと、基の型の分解で panic しないこと、比較の精密名と clamp の本体・証明書の字面を守る。期待は Lean の guard と定義から書いた。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 篩を unit 又は対象外へ戻す、局所の増減を番号に反映しない、非値の引数の層を残す、六つの分解で外側の篩を直接分解する、通常の比較名へ戻す、証明書を空で補う、利用者の算術の述語も生成結果として消す退行で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** R40.34 は述語・項の写し、R40.35a は標準の署名を調べるが、利用者の局所文脈から各型の位置への接続は調べていない。交換の境界に4試験を置き、分解・閉じ方・比較はそれぞれ表にした。JSON の読込みと利用者入力の準備は共有する。受理の入力には、summaryBeyond・localBeyond・clampBadReturn に対応する E0474 の拒否も置いた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。実際の pipeline と、依頼が許可した検査済みの型表の写しを使う。標準の写しや、本番の API・フラグは追加しない。

新しい試験は約0.3〜0.9秒であり、深い入れ子・長い列を追加していない。gc-stress のためのサイズの分岐は不要である。既存の interval_manifest は単独で10.89秒だったが、新しく長い入力を足したものではないため、既存の指定を変更していない。

## 完全名の存在の確認

`cargo test -p benitoite --test desugar_export -- --list` は終了0で、以下の行を出した。成功の確認とは分けて記録する。

```text
export_accepts_refined_type_in_user_positions: test
export_refined_call_results_follow_lean_closing: test
export_refined_comparisons_match_lean_json: test
export_refined_types_in_destructured_positions: test
export_rejects_dependent_function_type: test
export_rejects_refined_record_field: test
68 tests, 0 benchmarks
```

`cargo test -p benitoite --lib -- --list` は終了0で、`exchange_tests::refinement_exchange_contracts_match_lean: test` と `2120 tests, 0 benchmarks` を出した。

## 完了条件と個別の成功の確認

次の各コマンドは終了0である。表のコマンド欄の完全名を、`cargo test -p benitoite --test desugar_export -- --exact <完全名>` へ一件ずつ渡した。

| 条件 | 完全名 | 出力の行 |
|---|---|---|
| (a) H・E・T、区間の材料 | `export_accepts_refined_type_in_user_positions` | `test export_accepts_refined_type_in_user_positions ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.31s` |
| (b) 依存する関数値の拒否 | `export_rejects_dependent_function_type` | `test export_rejects_dependent_function_type - should panic ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.06s` |
| (b) record の欄の篩の拒否 | `export_rejects_refined_record_field` | `test export_rejects_refined_record_field - should panic ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.07s` |
| (d) 六つの分解 | `export_refined_types_in_destructured_positions` | `test export_refined_types_in_destructured_positions ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.86s` |
| (e) 閉じ方と層数 | `export_refined_call_results_follow_lean_closing` | `test export_refined_call_results_follow_lean_closing ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.34s` |
| (f) 比較48行・clamp・比較の事実による H/E/T | `export_refined_comparisons_match_lean_json` | `test export_refined_comparisons_match_lean_json ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.58s` |
| 許可された旧期待の変更 | `export_refinement_predicates_match_lean_json` | `test export_refinement_predicates_match_lean_json ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.06s` |
| (e) 旧分岐の表と保持・除去 | `export_refinement_variables_follow_lean_closing` | `test export_refinement_variables_follow_lean_closing ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.06s` |
| 写しの失敗を隠さない | `export_refinement_mapping_failure_stops` | `test export_refinement_mapping_failure_stops ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.06s` |
| 不正な構成子を隠さない | `export_refinement_unwritable_constructor_stops` | `test export_refinement_unwritable_constructor_stops ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.06s` |
| 許可された区間の旧期待の変更 | `export_interval_manifest` | `test export_interval_manifest ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 10.89s` |
| batch3 の失敗の修正 | `batch3::export_batch3_builders` | `test batch3::export_batch3_builders ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 3.25s` |
| batch3 の失敗の修正 | `batch3::export_batch4_blocks` | `test batch3::export_batch4_blocks ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.48s` |

(c) の `cargo test -p benitoite --test desugar_export` は終了0である。

```text
test result: ok. 67 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 18.38s
```

(e) の実入力での層数は次のとおりであり、`UserRefinedEntryExamples` と signatures.md 第3.6.3節の表に一致した。

| 入力・段 | 元の層 | 保持又は置換 | 除去 |
|---|---:|---:|---:|
| summary の header・let・型引数 | 1 | 1 | 0 |
| local の直接呼び出し | 1 | 1 | 0 |
| nonvalue の呼び出し | 1 | 0 | 1 |
| escaping の内側の呼び出し | 1 | 1 | 0 |
| escaping が束縛の文脈を出る時 | 1 | 0 | 1 |
| 値と非値が混ざる呼び出しで、元の局所だけを読む層 | 1 | 1 | 0 |
| clamp の精密な比較の各結果 | 1 | 1 | 0 |

旧分岐の sort ごとの18行、List の表層のリテラルと listValue の相違、eligible が偽の場合、欄の下の参照、名前付きの位置などは R40.34 の表の完全名でも再実行した。失敗を層の除去へ変える行はない。

## 局所の検査

| コマンド | 最終の出力・終了 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.21s`、終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.62s`、終了0 |
| `cargo fmt --all -- --check` | cargo の出力0行、終了0 |
| `cargo test -p benitoite --lib -- --exact exchange_tests::refinement_exchange_contracts_match_lean` | `Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2119 filtered out; finished in 0.26s`、終了0 |

fmt の最初の確認では整形差があり、`cargo fmt --all` で整形した。clippy の最初の確認では新しい match の wildcard_enum_match_arm が7か所で出たため、既知の構成子の列挙へ直した。新しい lint の許可は足していない。最終の build・clippy・fmt は、これらの修正と試験の最終変更の後の結果である。

最後に `cargo test -p benitoite --lib` を一度実行した。

```text
running 2120 tests
test result: FAILED. 2081 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 97.02s
```

終了101。次の6件はソケット操作の `Operation not permitted (os error 1)` 又は `PermissionDenied` による **sandbox の既知の失敗** である。それ以外の失敗は0件である。33件の ignore は既存の指定であり、今回追加したものではない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

## 途中の失敗と処置

初回の交換試験は `59 passed; 5 failed; 1 ignored` だった。旧期待の二件と置き換え前の旧拒否試験のほか、構築器の呼び出しを通常の引数型として読んだ batch3 の二件が落ちた。前者は明示の許可を得て変更し、後者は構築器の独立した型表へ合わせて処置した。

新しい試験の構築中には、文字列と Decimal の scale の Rust の型の不一致、テストの `%eq` の名前の誤記、Rust の関数で必要な return の欠落、直接の依存する頭を関数値と混同する処置の漏れが出た。それぞれ正しい型・一次の名前の表・実際のソースの形・Lean の直接呼び出しの形へ直した。分解の表を False の層で実行して、named_calls の分割先と補間の変換器の材料の二つの漏れも修正した。

clamp の比較を surface 全体と標準表全体に広げる途中の確認では、最小の Lean 入力に無い既存の coverageView と未使用の標準実装の差も出た。これは篩型や検査の規則の相違ではなく、以前からの環境の大きさの差である。実際の出力は変えず、上述の比較対象と投影を明示した。型・本体・比較名・証明書の字面の相違を期待の変更で吸収する処置はしていない。

## 差分の監査と申し送り

共通の指示10のコマンドは次のとおりである。

```sh
git diff 1cfd900e147728db2fa2c479361c437c5dbb6366 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了1であった。`src/` と `examples/` に差分はない。試験の側の None は Lean の valueOf? が値として扱わない式又は sort を持たない型を表す。Dropped は同じ閉じ方が除く事実の層であり、処理系の篩の検査の義務を落とさない。表を読む filter_map は固定した試験入力から AST の宣言・束縛を取り出すためだけであり、義務を選別する経路にはない。新しい未知の構成子や型は既定の成功で通さない。

`git diff --check` は終了0、出力0行だった。処理系の本番のコードは追加0・削除0行である。試験のコードの最終の行数の差は次のとおりである。

```text
462	15	crates/benitoite/tests/desugar_export.rs
407	90	crates/benitoite/tests/desugar_export/exchange.rs
2	10	crates/benitoite/tests/desugar_export/interval.rs
2	2	crates/benitoite/tests/desugar_export/named_calls.rs
15	17	crates/benitoite/tests/desugar_export/refined.rs
```

計画の群 X は `units.md` から `units-x.md` に分かれている。依頼文との実質的な相違はなく、計画了承と J-R40-21 の案Aに従った。署名の欄・構成子・引数・戻り値を変えていない。未取り込みの R40.02・.03・.09・.17 を前提にしていない。

R40.35c は今回の H/E/T と区間の材料の接続を利用できる。比較の枝で結果の篩を示す入力も通してある。直接呼び出しと依存する関数値の境界、標準表の既存の補充と最小の Lean 入力の比較の投影、証明書を明示して供給する条件は上記のとおり引き継ぐ。標準の宣言を精密にする後続単位は、依頼どおり実際の標準の作業木で既存の交換試験を名指しして確かめること。

Lean のビルド、長い形式化の検査、work は実行していない。20分を超えたコマンドはない。取りまとめによる work・独立レビュー・受け入れが残る。
