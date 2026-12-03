# R40 の側の枝の取り込みと群 X の書き出しの追随

2026-11-19。担当は Claude（Opus 5.5）である。作業場所は `<repo>` の worktree、枝は `m014/r40.sides`、基準の HEAD は `1140826b4fc89ef140d942eed1525427d025a7a2` である。git の書き込み操作はしていない（変更は作業木に未コミットで残す）。

取り込みの後に落ちた `desugar_export` の4件を直し、依頼の検査をすべて通した。処理系の本番の `src/`（受理・診断）、標準のソース、Lean は変えていない。変えたのは交換の書き出しの試験の道具（`tests/desugar_export/`）と試験の期待だけである。P1（Rust は Lean の実入口 `CheckAccept.checkProgramAccepted` より多くを受理しない）に関わる変更はない。

## 取り込んだ枝と衝突の解き方

群 X の本流 R40.34→.35a→.35b→.35c（`e63376c8f2316ce3a102f57d400d9c81ff0b0334`）の後に、取りまとめが次の順で側の枝を合流した。

| 合流のコミット | 枝（単位） | 衝突と解き方 |
|---|---|---|
| `ba81da1bca44520632d408f514129ca265007559` | `m014/r40.03`（R40.03。非公開の `Map.replaceValues`） | 衝突なし |
| `5bb3515f08048645c6e68b1cd03d07f100da1525` | `m014/r40.02b`（R40.02。`List.head`・`List.tail` の精密な Scheme を組込みの表から採る） | 衝突なし |
| `69a515778fe83c422c6e80e9a27d5b538e078b3c` | `m014/r40.17`（R40.17。述語の中の標準の判定関数の呼び出し、Float の分類） | builtin の数の表は両方の行を足した。`float_classification_results_follow_lean_rows` の期待を R40.38 の後の形（元の値 `TermVar::Local`）に直した |
| `1140826b4fc89ef140d942eed1525427d025a7a2` | `m014/r40.09`（R40.09。Map・Set・List の変換の精密な署名と J-R40-23） | 試験のファイルの衝突を、両方の試験を残す形で解いた |

各単位の内容は [r40.03](../r40.03/results.md)・[r40.02](../r40.02/results.md)・[r40.17](../r40.17/results.md)・[r40.09](../r40.09/results.md) と、群 X の [r40.34](../r40.34/results.md)〜[r40.35c](../r40.35c/results.md) の results.md にある。取り込みの直後は lib の全件（2103件）が通り、`desugar_export` の4件が落ちた。

## 4件の原因と直し方

### 1. `export_refined_positions_are_covered`: `.first` の `outside` に `dependent function type`

**原因**: R40.02 の後、型検査（`typeck/decls.rs` の `precise_builtin_signature`）は `List.head` の Scheme として組込みの表の精密な形（結果の述語が引数 `xs` の `List.length` を読む）を `decl_types` に入れる。固定の入力の `first` は `List.head(xs: xs)` を呼ぶので、区間の材料では頭の式の型が依存する関数型になり、`Surface::ty_mode` の `Ty::Fn` の分岐（`f.is_dependent()`）で版の外になる。依存する署名の `same` を頭に置く `localResult`・`nonvalueResult` と同じ理由である。

**扱い**: Lean の交換形式（`Exchange/Syntax.lean`）は `dependentFn` の型を持つが、群 X の範囲（[units-x.md](../units-x.md) の冒頭、[judgments.md](../judgments.md) の J-R40-15 の案 A）は依存する関数の型を R50 に残し、今の「版の外」の扱いを保つと決めている。R40.35c の results.md の「型付けできずに行から外した形と、版の外の理由」も、区間の材料で依存する署名の呼び出しを版の内にするのは R50 の扱いとしている。この単位はその境界を変えず、`first` を既存の理由の材料として期待に加えた。名前を持つ書き出し（`named_program_parts`）の側では `first` は今も `inScope` である。

### 2. `named::export_refined_stdlib_header_and_builtin`: `List.head` の述語が `and` で二重になる

**原因**: R40.35a の試験は、標準の宣言に篩がない前提で、`List.map`・`List.head` の `decl_types` に Lean の `mapJson`・`headJson` と同じ篩を `Ty::refined` で足した写しを作っていた。R40.02 の後は `List.head` の `decl_types` がすでに同じ一層の篩を持つので、足した層が `and` で重なり、`headJson` の一層の述語と食い違った。書き出しの側は正しく、試験の写しの作り方が古い前提のままだった。

**直し方**: `List.head` には篩を足さず、型検査が採った Scheme の結果が `headJson` の述語（`not (result is None) or List.length(xs) = 0`）と一致することを確かめ、そのまま組込みの表を書き出して `headJson` の prim の全文と照合する。`List.map` は標準の宣言に篩がないので、これまでどおり書き換えた写しで通す。1件目の試験の S・B の行も同じ形に直した。

### 3. `named::export_generated_record_property`: `MappingError("unknown refinement call")`

**原因**: R40.09 の後、`Map.fromList` の結果の篩は引数を参照する（`Map.size(r) <= List.length(pairs)`）。`tools/derive/examples/People.bnt` の `scores: [Map.fromList([Pair("math", 1.5)])]` では、リストの字面の要素の型がこの呼び出しの依存列（`ArgSlot`）を持つ。交換の書き出しはリストの要素の型を要素の式より先に出していたので、呼び出しの閉じ方（`prepare_refinement_call` が登録する `refinement_mapping.calls`）がまだ登録されていない `ArgSlot` を引いて止まった。R40.17 の述語の中の呼び出しが原因ではなかった（依頼の見立てを確かめて退けた）。

**同じ形の探り**: 一時的な探りの試験で、子の式より先に型を出す位置を確かめた。止まったのは、リストの字面の要素の型、名前付きの欄の record の構築の型引数、`expr_unlocated` の冒頭の型引数の確かめ（呼び出しの頭の型引数を含む）の三つである。`if`・`match`・lambda・record の更新は止まらなかった。`with` の束縛は opaque の型だけを読み、補間は基本の型の基だけを読むので対象外である。

**直し方**（`tests/desugar_export/exchange.rs`・`named_calls.rs`）: 子の式を書き出して呼び出しの閉じ方を登録した後に、外側の型を出す順にした。JSON の欄は名前で並ぶので出力の形は変わらない。順を変えた処理の副作用は版の外の理由の集合と注釈の件数だけで、順に依らない。

- リストの字面: 要素の型を要素と展開の式の後に出す。
- 名前付きの欄の record の構築: 型引数を元の値と欄の式の後に出す。
- `expr_at`: 式ごとの型引数の確かめを `expr_unlocated` の冒頭から `expr_at` の後処理へ移した（呼び出し元は `expr_at` だけ）。
- `named_call`: 引数の式を先に書き出し、その後に穴の型、穴のある結果の型と効果、頭（名前の型引数を含む）、構成子の型引数を出す。`return_ty` を穴のある結果の型にする区間は元と同じ（引数と頭の両方を含む）に保った。`call` は構成子の型引数を先に計算せず、名前と束縛を `named_call` へ渡す。

閉じた形は Lean の呼び出しの結果の閉じ方と同じである。値の引数（局所の変数）を読む層は元の局所の像を残す一層（`UserRefinedEntryExamples` の `localJson` の `-- E_CallDirectValues / B_Bind` の `#guard`、`lengthMapLocal`）、値でない引数を読む層は除く（`nonvalueJson` の `-- closeCallResult / outerType` の `#guard`、`lengthMapNonvalue`）。探りでは、局所の引数で bind の後の型引数が文脈の一つ増えた番号へ写ることも確かめた（`CheckOuterValues.slots` の既存の行と同じ）。`List.fold` の穴の形では、J-R40-23 のとおり未固定の `T` が頂上の篩を採らない。

**退行の試験**: 既存の `export_refined_call_results_follow_lean_closing` に、外側の型が内側の呼び出しの依存列を持つ6行を足した。利用者の `same(n: Integer) -> Integer{r | r = n}` をリストの要素・呼び出しの頭の型引数・record の型引数・構成子の型引数の位置に置き、値の引数は `localJson` の let の型と同じ字面（`{"refined":{"base":Integer,"predicate":{"eq":{var 0, var 1}}}}`）、値でない引数（`block`）は `nonvalueJson` と同じ基の `Integer` を期待にした。期待は Lean の guard の字面から書き、書き出しの出力から写していない。直す前の `exchange.rs`・`named_calls.rs`（HEAD の内容）へ一時的に戻すと、この試験は `MappingError("unknown refinement call")` で落ち、直した後に通ることを確かめた（戻しは作業木のファイルの写しで行い、git の書き込みはしていない）。

### 4. `export_interval_manifest`: 除外の件数が 19（期待は 16）

**原因**: 増えた3件は、`testdata/packages/json-wasm-same` の `.main`（`Map.fromList`）、`PureJson.Writer.writeFrom`（`Map.toList`）、`WasmJson.Nodes.flattenFrom`（`List.head`・`List.tail`・`Map.toList`）で、理由はいずれも `outsideDependentFunction` である。R40.02・R40.09 でこれらの標準の関数が引数を読む依存する署名になり、1件目と同じ既存の境界に当たった。`enumerationComplete` は真のままである（理由は決まった五つの一覧の中にある）。

**直し方**: 期待の件数を 19 にし、`json-wasm-same` の除外の5件の定義と理由を行で固定した（外部型の2件は従来の理由のまま）。

## 変えた期待と根拠

| 試験 | 行 | 前 → 後 | 理由と Lean の根拠 |
|---|---|---|---|
| `export_refined_positions_are_covered` | 区間の材料の `outside` | `.first` は `[]` → `["dependent function type"]` | R40.02 の精密な `List.head` は依存する関数型である。依存する関数の型を R50 まで版の外とする境界（J-R40-15 の案 A、units-x.md の「R50 に残すもの」）による既存の理由。Lean の `Exchange/Syntax.lean` は `dependentFn` を持つが、群 X の範囲はその書き出しを入れない |
| `export_refined_positions_are_covered` | S・B の写し | `List.head` に篩を足す → 足さずに既存の篩が一致することを確かめる | `Release/Refinement/StandardHeadTailBodies.lean` の `StandardHeadTail.builtins`（`StandardModelSignatures` の `source0`）の `List.head` の署名と `StandardRefinedEntryExamples.headJson` の `decodeTy` の `#guard`。B の行の期待（`headJson` の prim の全文）は変えていない |
| `named::export_refined_stdlib_header_and_builtin` | `List.head` の写し | 同上 | 同上。prim の全文の照合（`headJson`）は変えていない |
| `export_interval_manifest` | 除外の総数 | 16 → 19 | 1件目と同じ境界。増えた3件の定義と理由を行で固定した |
| `export_refined_call_results_follow_lean_closing` | 6行を追加 | なし → 追加 | `UserRefinedEntryExamples` の `localJson`（E_CallDirectValues / B_Bind）と `nonvalueJson`（closeCallResult / outerType）の `#guard` の字面 |

1件目と4件目は、依存する関数値の型の境界によって区間の材料と全比較の対象から外れる定義が増えたことを意味する（下の「残った問題」）。

## 変えたファイル

| ファイル | 内容 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange.rs` | リストの字面・record の構築・`expr_at` の型を出す順の修正。`call` が構成子の型引数を `named_call` に任せる |
| `crates/benitoite/tests/desugar_export/named_calls.rs` | `named_call` が引数を先に書き出し、その後に頭・穴・構成子の型引数を出す |
| `crates/benitoite/tests/desugar_export.rs` | 1件目の期待と S・B の写し、`export_refined_call_results_follow_lean_closing` の追加の6行 |
| `crates/benitoite/tests/desugar_export/named.rs` | 2件目の `List.head` の写し |
| `crates/benitoite/tests/desugar_export/interval.rs` | 4件目の件数と `json-wasm-same` の除外の行 |
| 本ファイル（新規） | 記録 |

## 走らせたコマンドと結果

最後の状態で一つの台本から順に実行した。時間は外側の時間である。

| コマンド | 終了 | 時間 | 結果の行 |
|---|---|---|---|
| `cargo test -p benitoite --test desugar_export` | 0 | 18秒 | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.02s` |
| `cargo test -p benitoite --lib` | 0 | 131秒 | `test result: ok. 2103 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 113.22s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 17秒 | 警告なし |
| `cargo fmt --all -- --check` | 0 | 4秒 | 差分なし |
| `cargo test -p benitoite --test refinement_domains --test spec_examples --test stdlib_doc_examples --test skill_examples --test reference_examples --test scoped_calls` | 0 | 31秒 | 下の6行 |

統合テストの結果の行:

- `reference_examples`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.16s`
- `refinement_domains`: `test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.56s`
- `scoped_calls`: `test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.63s`
- `skill_examples`: `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.88s`
- `spec_examples`: `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.09s`
- `stdlib_doc_examples`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.44s`

`desugar_export` の ignored の1件は既存の `export_desugar_corpus`（`scripts/check-formal.sh` が走らせる）である。途中では、4件の個別の再現、一時的な探りの試験（確かめた後に消した）、直す前の書き出しでの退行の試験の失敗の確認を直接実行した。`check.sh --level work`、Lean のビルド、形式化の全比較（`check-formal.sh`）は依頼の範囲外であり、実行していない。

## 残った問題と申し送り

- **依存する関数値の境界で区間の材料から外れる定義が増えた。** R40.02・R40.09 で `List.head`・`List.tail`・`Map.fromList`・`Map.toList`（R40.09 の `Set` の二つも同じ形）が引数を読む依存する署名になったので、これらを呼ぶ利用者の定義は、区間の材料で `dependent function type`（manifest では `outsideDependentFunction`）として版の外になる。既存の境界のとおりであり、`enumerationComplete` も保たれるが、`check-formal.sh` の区間の全比較で比べられる定義が減る。区間の材料で依存する署名の直接の呼び出しを版の内にするのは R50 の扱いであり、取りまとめに申し送る。全 corpus での件数の増え方はこの単位では測っていない。
- 外側の型を子の式より先に出す位置は、探りで止まった三つ（リストの字面、record の構築、式の型引数の確かめ）と `named_call` の頭・穴・構成子を直した。`if` の型（`if_expr` の冒頭の `node_ty`）も子の式より先に型を読むが、探りでは止まらなかったので順を変えていない。`return` の注釈（末尾でない位置の `annotation`）も子の式より先に型を出すが、その位置の形は探っていない。新しい依存する署名の標準の関数が増えたときは、同じ形の探り（外側の型が内側の呼び出しの依存列を持つ形）を名指しの交換試験で確かめること。
- 変更は作業木に未コミットで残している。コミットは取りまとめが行う。

## 取りまとめの work（2026-11-19）

基準は群 X の前に work を通した R40.34 `ed26c9d34505ceae50f4e86412d7fa5994184502`、HEAD は `20f41a6ad19912f1f980200137f9aca46aba1b41` である（R40.35a〜.35c と側の枝の取り込み、この追随をまとめて検査した）。check.sh は最初の失敗で止まるので二回に分けた。

| 回 | コマンド | 終了状態 | 外側の時間 |
|---|---|---|---|
| 1（m1macmini） | `scripts/check.sh --level work --base ed26c9d34…` | 1 | 677 秒 |
| 2（m1macmini） | `scripts/check.sh --level work --base ed26c9d34… --only tests_related,source_rules,skill_generated,spec_tally` に、`random_programs` より後の直下の統合テスト14件を `--test` で名指し | 0 | 212 秒 |

2026-11-25 に、上の表の機械の欄を、生の記録の 1 行目の `host=` に合わせて直した（それまでの符号は機械を取り違えていた）。

一回目は fmt・lint_default・lib_default を通り、tests_related の `random_differential` だけが失敗した（75 秒で 60 秒の予算を超えた。反例0件。別機での既知の予算超過）。二回目で残りの統合テストと source_rules・skill_generated・spec_tally が通った。生の記録は一回目 226412 バイト（SHA-256 `f5f01ed39b0beb2c84b3b52661928748e13302aa4514646430e00c8cde943dae`）、二回目 26600 バイト（SHA-256 `9aa29d0ad95dda6326652cb90ff8d2f05365869b18923d54756a8d3013799d80`）である。

