前回は List.at の受理に対応する Lean の実入口の例が見つからず、P1 の停止条件に従って実装前に停止した。
今回は R40-L.15g（e97a530fe50475ceabb462fff4269b6c36fccce9）の実入口の例を読んで再開した。前回の記録は取りまとめが別に保管した。

# R40.15 の実装結果

2026-11-20。指定された B_WORK は `59346f1b9251ff3af547dbfb186241e81d539a38`、再開時の HEAD は `0aaa0153ab95a4d2908fe205007037d5886b347b`（`m014/r40.15`）である。作業場所は `<repo>`。`git log` で R40.01b・.15a・.10・.14・.12・.13・.16 を含む履歴を確認し、R40.12a を含む R40.12 の続きの結果も読んだ。git の書き込み操作は行っていない。

単位の完了条件を確認した。最終の lib 全件と golden の失敗は sandbox の既知の範囲だけである。検査の件数と出力は以下に記録する。取りまとめが担当する work と、Lean のビルド・check-formal は実行していない。

## 1. 実装した内容

`List.at(xs, i)` と `Range.getFrom(checked, ys)` を公開した。どちらも R40.15a の非公開の組込み `List.getFront` を呼ぶ通常の本体である。List の既存の非公開の宣言を使い、Range には同じ組込みを指す非公開の宣言を置いた。公開の関数から非公開の List の名前を参照できるように可視性を広げる変更はしていない。

`List.at` の添字は `0 <= i and i < List.length(xs)`、`Range.getFrom` の第二引数は保存した List との長さの等号を要求する。getFrom の取り出す位置は `CheckedIndex.index(checked)` である。既存の getFront の本体の負数・大き過ぎる添字・要素が無い場合の実行時の検査と停止をそのまま使い、既定値は返さない。標準の本体の `skip_provenance` や到達の検査方式は変えていない。

リテラルの長さの事実は、通常の式の推論型（`expr_types`）へ置いていない。束縛の注釈と return で式を期待型へ検査する位置には、`E_ListRefined` に対応する ListValue の項を義務へ渡す。要素の値の関係は導入せず、位置の数を保つ観測のないスロットを使う。一般の `value_candidate` は List を値として返さず、注釈のないリテラルの束縛にも値の束縛の関係を追加しない。

呼び出しの引数の位置には、別の `argument_candidate` を設けた。直接の頭を持つ呼び出しに限り、全ての要素が一般の値の式であるリテラルを値として渡す。空のリストと外側の括弧も扱い、入れ子のリスト・展開・計算を含むものはこの経路へ入れない。List の値の項を作る際は期待する引数の List の要素型で各項の幅を決め、List の形でない期待や項を作れない要素を既定の値へ変換しない。要素とリスト自体の型の流れ・篩の義務は既存の検査へ残す。

長さの等号は `refine_query` が問い合わせの文脈へ加える。対象は ListValue の位置数との等号だけであり、Lean の `BuiltinSchema.listValueLength_sound_at` が示す事実と同じである。要素が観測できることを仮定せず、Set や Map の大きさへ一般化しない。Rust の証明書の公開の型に新しい構成子は足していない。Lean 側の同じ入力の受理は、listValueLength の葉を含む証明書付きの実入口で確認されたものを使った。交換へ証明書を載せる作業は R50 に残る。

脱糖でも引数の値の範囲を揃えた。値だけのリストを引数に渡すときは各値を一度ずつ値へ写して、そのリストを直接渡す。通常のリストの式の要素の束縛は保つ。括弧は中の値と同じにし、値と判定した式が Return の形へ脱糖されなければ InternalError で止める。大きな処理は `#[inline(never)]` の補助の関数へ分け、Body の欄や公開の Rust の型は増やしていない。

## 2. 変更したファイル

以下の処理系のパスは `crates/benitoite/` からの相対パスである。

| ファイル | 変更と理由 |
|---|---|
| `src/prelude/stdlib/List.bnt` | 公開の at の契約と本体を追加。既存の宣言の位置を変えないよう末尾に置いた |
| `src/prelude/stdlib/Range.bnt` | 非公開の getFront と公開の getFrom の契約・本体を追加し、異なる List を扱う説明を更新 |
| `src/typeck/refine_value.rs` | 一般の値の候補と分けた、引数のリストの値の候補と項の具体化 |
| `src/typeck/calls.rs` | 引数の準備・直接の頭・期待する List の要素型による項の具体化を対応させた |
| `src/typeck/generate.rs` | E_ListRefined の位置で長さの義務の項を渡す。芯の流れや通常の式の型に篩を足さない |
| `src/typeck/refine_query.rs` | ListValue の位置数との等号を問い合わせの前提へ追加。事実の生成に失敗したときは問い合わせの誤りとする |
| `src/ir/desugar/tests.rs` | 旧規則の括弧を使った非値の入力をブロックへ置換し、括弧は既存の全値の入力へ移した。12行の期待 IR とアサーションは変更していない |
| `src/prelude/tests.rs` | 登録名の固定表に List.at・Range.getFrom・Range.getFront の3名を追加。集合の全比較と拒否の対照を保つ |
| `src/resolve/tests.rs` | 同じ組込み List.getFront を指す標準の宣言の固定件数を1から2へ追随。他の件数・引数数・権限の検査は保つ |
| `src/resolve/renames.rs` | 新しい公開名として存在する List.at を、見つからない名前の旧別名 at→get の表から除いた。存在する名前の解決の前に置き換える規則は加えていない |
| `src/ir/desugar/exprs.rs` | 値だけのリストの引数と括弧の脱糖。R40-L.07c・R40.41 の申し送りにより、当初の触るファイルの外だが明示された担当範囲 |
| `tests/refinement_domains.rs` | 実入口に対応する受理・拒否、R40.12 の移管5行、両 VM 実行方式での取り出しの結果を確認。既存の狭さ2行を今回の長さの受理へ更新 |
| `skill/references/stdlib/List.md`・`Range.md` | gen_skill による再生成。手では編集していない |

このほか、このディレクトリに本書・検査の台本 [verify.py](verify.py)・機械可読の検査の記録を置く。台本は今回使ったものの写しであり、検査のコマンドを順に実行し、各コマンドを20分で停止する。実際の実行のコマンドと出力は本書でも示す。

標準の文書の例の数は変えていないため、`tests/stdlib_doc_examples.rs` の固定値は変更していない。生成の bundle も再生成したが差分はなかった。既存の golden の期待、試験の無視指定、組込みの番号・組込み自体の登録数は変更していない。固定表の追随と IR の試験の入力の追随は、当初の触るファイルの外であり、共通の補足の許可に従って行った。

## 3. 文書の食い違いと検査入力の対応

`signatures.md:103` の getFrom の `value`・`values` は古い。最新の依頼と Lean の `sameLengthGet` の `checked`・`ys` を採った。

既存の `Range.indexValues` の公開の引数名は `value` であり、Lean の契約と今回の依頼の例の `checked` と食い違う。この変更は依頼された二つの公開入口の追加とは分け、既存の署名を保った。試験では `Range.indexValues(c)` と位置指定で対応させている。公開の引数名を変更してよいかは非同期の質問で確認したが、回答を変更の許可として仮定していない。

R40.12 から移された Unit の getFrom の行では、Lean の `.lastDiscard` と明示された型引数 `[int, int]` に合わせ、`bind _: Integer <- Range.getFrom(...)` とした。BNT の呼び出しでは型引数を書けない。空リストの要素型と破棄する結果型を未確定のままにせず、同じ Integer の行として比べるための注釈である。

単位の元の完了条件の連言の受理は採っていない。R40-L.15g と最新の依頼が定めたとおり、連言と、入れ子でも比較の右辺が直接の length の呼び出しである形は拒否の行にした。受理は長さを局所へ束縛する入れ子の式と文で確認した。

元の注意書きの「値でない要素のときにもリテラルの事実を足す」という点は、束縛と引数で区別した。現行の Lean の `ListLiteralEntryExamples` は `[1, block 2 end block]` を長さ2の束縛へ受理し、同じリテラルを長さの篩付きの引数へ直接渡す形は拒否する。処理系の表もこの受理・拒否に揃えている。

## 4. P1 の実入口の根拠

R40-L.15g の入力と結果は、Lean の作業木のコミット `e97a530fe50475ceabb462fff4269b6c36fccce9` から読むだけで確認した。

```sh
git -C <lean-repo> show e97a530fe:formal/Benitoite/Release/Refinement/Surface/SafeGetEntryExamples.lean
git -C <lean-repo> show e97a530fe:docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.15g/results.md
```

同モジュールの `standardDecl` は安全な入口を公開名の合成側から引き、`entry` は `CheckAccept.checkProgramAccepted` を呼ぶ。434〜435行の #guard が List.at と Range.getFrom の依存列を照合する。契約の定義と、実入口が使う標準表・公開名・本体の参照を区別した。

内部の取り出しは R40.15a の結果を引き継ぐ。`StandardModelSignatures` の p377 は `StandardSafe.frontSig` と `source25 = StandardSafe.builtins` を使う。`PublicNames.safeEntries` は at を Internal.safeGet、getFrom を Internal.sameLengthGet へ対応させる。`StandardModelDeclarations` の b086・b088 は `StandardSafe.getRow.definition`・`sameRow.definition` を使い、両本体は `%List.getFront` を呼ぶ。今回の本体も同じ非公開の取り出しを呼ぶ。

### 4.1 SafeGetEntryExamples の #guard と処理系の行

下表の #guard は `#guard safe_get%` に続く判定式を示す。受理の行は `accepted true`（証明書付き）を正とした。`obligationRejected` の true/false の対と `proofRejected` は、証明書付きでも拒否することを確認するものである。

| Lean の定義・行 | #guard の判定式 | 処理系の行と期待 |
|---|---|---|
| atNestedBoundDef、456行 | `accepted true [("probe", atNestedBoundDef)]` | `list_at_calls_follow_lean_entry` の nested bound、受理 |
| atStatementDef、458行 | `accepted true [("use", atStatementDef)]` | 同 statements、受理 |
| atAndDef、446〜447行 | `obligationRejected false/true [("probe", atAndDef)]` | 同 conjunction、拒否 |
| atAndBoundDef、448〜449行 | `obligationRejected false/true [("probe", atAndBoundDef)]` | 同 bound conjunction、拒否 |
| atNestedDef、452〜453行 | `obligationRejected false/true [("probe", atNestedDef)]` | 同 nested direct length、拒否 |
| atUncheckedDef、464行 | `proofRejected [("probe", atUncheckedDef)]` | 同 unchecked、拒否 |
| atLowerOnlyDef、465行 | `proofRejected [("probe", atLowerOnlyDef)]` | 同 lower only、拒否 |
| atNegativeDef、467行 | `proofRejected [("probe", atNegativeDef)]` | 同 negative、拒否 |
| atNegativeCheckedDef、468行 | `proofRejected [("probe", atNegativeCheckedDef)]` | 同 checked negative、拒否 |
| contraPlainDef、471〜472行 | `accepted false [("take", takeDef), ("plain", plainDef), ("probe", contraPlainDef)]` | 同 plain function control、受理 |
| contraDef、473〜474行 | `proofRejected [("take", takeDef), ("probe", contraDef)]` | 同 contravariant index、拒否。checks.md の P3 行10 |
| getFromMappedDef、483行 | `accepted true [("probe", getFromMappedDef)]` | `range_get_from_calls_follow_lean_entry` の mapped local、受理 |
| getFromMappedDirectDef、490〜491行 | `obligationRejected false/true [("probe", getFromMappedDirectDef)]` | 同 mapped direct、拒否 |
| getFromEmptyDef、493行 | `proofRejected [("probe", getFromEmptyDef)]` | 同 empty、拒否 |
| getFromOriginalDef、495行 | `proofRejected [("probe", getFromOriginalDef)]` | 同 original（f2）、拒否 |

長さを局所へ束縛した比較と map の長さの推移は線形の証明書を要する。証明書なしの Lean の拒否を期待にはしていない。処理系の交換の書き出しがこの証明書を載せない点は、依頼どおり R50 の申し送りである。連言や直接の入れ子を受理して回避する変更はしていない。

### 4.2 この作業木の既存の #guard

`formal/Benitoite/Release/Refinement/Surface/` の現行のファイルを読んだ。Lean のビルドは行っていない。

| ファイル・#guard | 対応する試験と内容 |
|---|---|
| `CheckedRangeEntryExamples.lean:361` の `accepted [("index", indexDef)]` | getFrom の直接の indexValues の受理 |
| 同364行の `accepted [("index", indexBoundDef)]` | indexValues を局所へ束縛した受理 |
| 同365行の `!(accepted [("index", indexWrongDef)])` | 長さ0の局所の拒否 |
| 同369行の `!(accepted [("index", indexOtherCheckedDef)])` | 別の成功値の List の拒否 |
| 同370行の `!(accepted [("index", indexWrongDirectDef)])` | 直接の空リストの拒否 |
| 同368行の lengthOtherCheckedDef の拒否 | 既存の `range_checked_annotations_follow_lean_entry` の別の検査の長さの行も完全名で実行 |
| `ListLiteralEntryExamples.lean:297` 以降の `literalDef` | `[1, 2]` の長さ2の受理・3の拒否、非値の要素の束縛、局所の要素、空の長さ0・1の対照 |
| 同 `literalArgumentDef`・`literalArgumentWith` | 引数の値のリテラル、括弧、局所の要素、過剰な長さと非値の要素の拒否 |
| 同 `takesCallDef`・`literalLocalArgumentDef` | 単一の篩付きの引数と、明示の長さの注釈を置いた局所の対照 |
| 同 `appendLiteralDef` | 総称の List.append へ直接リテラルを渡す形の結果の長さ3の受理・4の拒否 |
| `ParenValueEntryExamples.lean` の (a)〜(d) | 括弧付きの k を含む依存する引数の受理・拒否 |
| `LetBindingCases.lean` の paren_value_rhs / non_value_rhs | `(5)`・`((5))` の束縛の関係の受理と、ブロックの値の束縛の拒否 |

R40.12 の5行は `range_get_from_projection_rows_follow_lean_entry` の一つの表へまとめた。実行の結果だけを確認する `safe_list_access_returns_the_selected_element` は、同じ受理の関数の形を使い、Direct・Request の両方式で元のリストと map 後のリストの先頭・末尾を確認する。期待の出力は `10\n20\n110\n120\n` である。

## 5. test-audit の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   公開の at の添字の上下限、getFrom の長さの等号、関数型の引数の反変、リテラルと括弧の値の範囲を、Lean の実入口の受理・拒否と照合する。実行の試験は、型の契約に含まれない格納要素と取り出した位置の一致を守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   添字の一方の限界を落とす、i と -1 を取り違える、篩の無い関数型の位置へ at を渡せるようにする、別の検査や元の xs との関係を勝手に足す、値でない入れ子を値として扱う、長さを誤って数える、括弧で関係を失う、または本体が元の保存要素を返して別の List を読まない場合に失敗する。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   R40.15a は非公開の取り出しの署名・停止・可視性を確認し、今回の公開の契約と引数のリテラルを対象にしない。型検査は既存の pipeline の `run_rows` の境界に表を置き、実行は既存の `run_refinement` を使う。VM の試験を重ねず、一つの実行の試験で両方式の値の結果を確かめた。golden が捕まえた不正な型別名の診断の退行には、新しい重複した試験を足さず既存の入力を使った。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。本物の標準の宣言・pipeline・VM を使い、試験専用の公開 API、標準の写し、検査を弱めるフラグは追加していない。

新しい試験は7件で、受理の行には拒否の対照を同じ表に置いた。深い入れ子や大きなリストを新しく生成する試験はない。新しい7件は完全名で各1秒以内であり、長い試験へ指定する必要はない。新しい ignore、試験の削除、拒否の行の削減はない。

## 6. 途中の失敗と計画からのずれ

- getFrom の Unit の行を単に式の文で書いた最初の入力は E0416 になった。`bind _ <- ...` へ直し、空リストの未確定の要素型は `bind _: Integer <- ...` で Lean の明示された型と揃えた。途中の注釈のない破棄と空リストの入力では `refine obligation has an unresolved type` の InternalError も出た。最終形で同じ未確定入力を再実行しておらず、この入力の診断の扱いは取りまとめへ申し送る。今回の移管行は Lean が Integer の型引数を明示した行なので、Integer の注釈を使う。途中で関数の型引数を BNT の呼び出しに書く試行は E0201 になり、採っていない。期待を誤りの診断へ合わせたのではなく、比較する入力を正した。
- 最初の長さの実装は芯の流れへ長さの篩を足し、`todo178-alias-annotation.bnt` に既存の E0410 に加えて E0401 を出した。型の準備の時点で行き先の篩を調べる案も、篩が第二相まで別に保持されるため正しいリテラルを拒否した。最終形では芯と推論型を変えず、E_ListRefined の義務の項と問い合わせの文脈で扱う。既存の golden の期待は変更していない。
- 同じ過程で `refinement_check_none_sort_target` が失敗する試行もあった。最終形の refinement_domains 全件でこの既存の試験を含めて確認する。
- `o131_list_length` と `list_map_filter_bodies_check_as_user_definitions` の各1行は、リテラルの長さの事実が無いことだけを理由とした Narrow だった。今回の目的どおり Accept にした。前者は literalDef 2 の実入口の #guard、後者は publicBody と空リテラルの長さ0の事実が根拠である。拒否の対照の期待は保った。
- 指定された途中の検査のほかに、実装初期に `cargo check -p benitoite --lib` を2回実行した。最初は終了0、次は借用した Expr のパターンの書き方による E0308 で終了101だった。これは指定外の追加の検査であり、完了条件の成功には数えていない。誤りは参照を束縛し直す形へ直した。
- 初回の lib 全件は `test result: FAILED. 2108 passed; 10 failed; 33 ignored; 0 measured; 0 filtered out; finished in 116.22s` だった。10件のうち HTTP の6件が sandbox の既知の失敗であり、他の4件は `direct_calls_keep_value_arguments_and_bind_the_others_in_source_order`・`composed_names_cover_standard_registrations`・`rename_targets_resolve_in_the_current_standard_library`・`stdlib_source_and_table_contracts` である。古い括弧の入力、登録名の固定表、公開名になった at の旧別名案内、getFront の固定宣言数へ追随した。期待 IR・名前の集合の全比較・各組込みの型と権限の検査を保ち、失敗を無視していない。修正後の4件を完全名で実行した上で、最後の lib 全件を再実行した。
- 生成物は `cargo run -p benitoite --example gen_skill` で作り直した。標準のソース・試験の検査に加え、全件の検査で見つかった退行の修正後は、古くなった検査をやり直した。初回の lib 全件で追随漏れが分かったため、最後の lib 全件はその修正と関係する検査の後に再実行した。初回と最終の件数を分けて示す。

## 7. 完了条件の検査のコマンドと実際の出力

全て `<repo>` で実行した。台本は `rtk proxy` 経由で実行したが、下表は実際の cargo の引数を示す。検査の全履歴（途中の一括検査、初回の lib 全件、最終の検査）は [verification.json](verification.json) にある。以下は各コマンドの最終の実行である。台本の最終版は、失敗を自身の終了にも反映する。golden と lib の終了101を成功扱いせず、以下で内訳を分けている。

### 7.1 完全名の存在の確認

| コマンド | 一覧の出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --list` | `2151 tests, 0 benchmarks` |
| `cargo test -p benitoite --test refinement_domains -- --list` | `64 tests, 0 benchmarks` |
| `cargo test -p benitoite --test desugar_export -- --list` | `69 tests, 0 benchmarks` |
| `cargo test -p benitoite --test stdlib_doc_examples -- --list` | `1 test, 0 benchmarks` |
| `cargo test -p benitoite --test golden -- --list` | `2 tests, 0 benchmarks` |

台本の `validate` を別に実行して、各完全名が該当する一覧へ一度だけ出ることと、各実行が成功1件であることを確認した。

```text
完全名の存在確認と成功確認: 22 件（各一覧に1回、各1 passed）
```

### 7.2 各完全名の成功の確認

型検査の受理・拒否・実行の各表、標準の全本体の必須4件、R40.12 の別の検査の長さの拒否、既存の交換4件、追随した lib の4件を、それぞれ完全名で実行した。

| 実行したコマンド | 終了 | 出力の行 |
|---|---:|---|
| `cargo test -p benitoite --test refinement_domains -- --exact list_at_calls_follow_lean_entry` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.69s` |
| `cargo test -p benitoite --test refinement_domains -- --exact range_get_from_calls_follow_lean_entry` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.55s` |
| `cargo test -p benitoite --test refinement_domains -- --exact list_literal_lengths_follow_lean_entry` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.61s` |
| `cargo test -p benitoite --test refinement_domains -- --exact list_literal_arguments_follow_lean_entry` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.91s` |
| `cargo test -p benitoite --test refinement_domains -- --exact parenthesized_values_follow_lean_entry` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.43s` |
| `cargo test -p benitoite --test refinement_domains -- --exact range_get_from_projection_rows_follow_lean_entry` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.69s` |
| `cargo test -p benitoite --test refinement_domains -- --exact safe_list_access_returns_the_selected_element` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.20s` |
| `cargo test -p benitoite --test refinement_domains -- --exact o131_list_length` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.18s` |
| `cargo test -p benitoite --test refinement_domains -- --exact list_map_filter_bodies_check_as_user_definitions` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.42s` |
| `cargo test -p benitoite --test refinement_domains -- --exact range_checked_annotations_follow_lean_entry` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.69s` |
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.35s` |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.38s` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.06s` |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.10s` |
| `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch3_range` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.53s` |
| `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch4_checked_lists` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 1.04s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_identity` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 5.81s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 10.10s` |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::direct_calls_keep_value_arguments_and_bind_the_others_in_source_order` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.18s` |
| `cargo test -p benitoite --lib -- --exact prelude::tests::composed_names_cover_standard_registrations` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.06s` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::rename_targets_resolve_in_the_current_standard_library` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.03s` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::stdlib_source_and_table_contracts` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.14s` |

### 7.3 最後の統合試験全件と局所の検査

| 実行したコマンド | 終了 | 出力の行 |
|---|---:|---|
| `cargo test -p benitoite --test refinement_domains` | 0 | `test result: ok. 64 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.79s` |
| `cargo test -p benitoite --test desugar_export` | 0 | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.06s` |
| `cargo test -p benitoite --test stdlib_doc_examples` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.46s` |
| `cargo test -p benitoite --test golden` | 101 | `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 67.23s` |
| `cargo build -p benitoite --all-targets` | 0 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.94s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.96s`` |
| `cargo fmt --all -- --check` | 0 | `出力なし（rtk の案内を除く）` |
| `cargo test -p benitoite --lib` | 101 | `test result: FAILED. 2112 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 116.58s` |

生成物のコマンドも終了0だった。

```sh
cargo run -p benitoite --example gen_skill
```

```text
wrote <repo>/crates/benitoite/skill/references/stdlib/List.md
wrote <repo>/crates/benitoite/skill/references/stdlib/Range.md
```

不正な型別名の退行の修正は、既存の入力を名指ししても確認した。

```sh
BENITOITE_GOLDEN_FILTER=todo178-alias-annotation cargo test -p benitoite --test golden -- --exact golden_suite
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.20s
```

### 7.4 sandbox の既知の失敗

最終の lib 全件の6失敗は以下である。全て `Operation not permitted (os error 1)` によるソケット操作の拒否であり、他の lib の失敗はない。初回の10失敗と混同していない。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`。
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`。
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`。
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`。
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`。
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`。

golden の `golden_suite` は1失敗だが、入力は次の10件である。Direct・Request の差分が同じ試験へ集まるため、1入力の失敗とは数えない。

- `testdata/network/address-in-use.bnt` — sandbox の既知の失敗。
- `testdata/network/redirect.bnt` — sandbox の既知の失敗。
- `testdata/network/respond-twice.bnt` — sandbox の既知の失敗。
- `testdata/network/routes-and-post.bnt` — sandbox の既知の失敗。
- `testdata/network/status-above-range.bnt` — sandbox の既知の失敗。
- `testdata/network/status-below-range.bnt` — sandbox の既知の失敗。
- `testdata/network/status-informational.bnt` — sandbox の既知の失敗。
- `testdata/network/todo194-json-parse-server.bnt` — sandbox の既知の失敗。
- `testdata/network/todo198-cancelled-accept-reregisters.bnt` — sandbox の既知の失敗。
- `testdata/network/unanswered-exchange.bnt` — sandbox の既知の失敗。

```text
golden: 845 cases; differential (golden run and bench): 296 matched
check mode core IR: 71 matched
```

差分が出た入力の集合が上の10件だけであることを確認した。既存の desugar_export の1件と lib の33件の ignore は変更していない。

### 7.5 大きな生の記録

必要なコマンド・出力の行は本書へ写し、台本と機械可読の要約も保存した。生の記録を一時の場所から参照せず、大きさと SHA-256 を示す。

| 生の記録 | バイト数 | SHA-256 |
|---|---:|---|
| 最終 all-refinement_domains | 3594 | `9eee1cc1304e55b26905101d245633532db63446401e79a216b434b9b6e6db0a` |
| 最終 all-desugar_export | 4258 | `9bad07109791a960f29ff6a718b5d72d94a3a3250b8c5e8326f2a3f50dc90445` |
| 最終 all-stdlib_doc_examples | 414 | `e6694e51a250e1489e6236931abbde9a3449f5d79c3caf28565395de3416ef66` |
| 最終 all-golden | 15335 | `77f37ca47b52f0d3b8672ac047402d927abef619a869eec3b7b5a52e94078044` |
| 最終 all-lib | 197273 | `40b1a9cd65a58293754aa565ac081c73e9be16167e301a36d165de73ce867924` |
| 初回 lib 全件（10失敗） | 216646 | `e69a6a95edaa8bee394cbb59f72fc2e81fa533f433545b2762c1ce8e4782e7d6` |

## 8. 共通の指示10の grep と最終の監査

依頼の B_WORK に対して、次のコマンドを実行した。

```sh
git diff 59346f1b9251ff3af547dbfb186241e81d539a38 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は23行である。

```diff
+    let name = name.strip_prefix("Benitoite.").unwrap_or(name);
+    let name = name.strip_prefix("IO.").unwrap_or(name);
+    name.strip_prefix("Network.").unwrap_or(name).into()
+            let module = &load.modules.modules[usize::try_from(binding.module.0).unwrap()];
+            .unwrap();
+            out.decl_types.get(binding).unwrap().params[1],
+    let core = crate::ir::desugar::desugar(&load.modules, &load.asts, &resolved, &types).unwrap();
+        let (module_name, local) = name.rsplit_once('.').unwrap();
+                    .unwrap(),
+            .unwrap()
+            .unwrap()
+        let def = core.defs.iter().find(|d| d.binding == binding).unwrap();
+        let scheme = types.decl_types.get(binding).unwrap();
+    let map = resolved.stdlib("Benitoite.NonEmptyList.map").unwrap();
+                    resolved.bindings.get(*def).unwrap().kind
+                assert_eq!(usize::try_from(row.arm).unwrap(), i);
+                    .unwrap()
+                        CorePat::Var(id) => inner.iter().find(|(v, _)| v == id).unwrap().1.clone(),
+    let binding = resolved.bindings.get(id).unwrap();
+    let module = &load.modules.modules[usize::try_from(binding.module.0).unwrap()];
+        ValKind::Var(id) => env.iter().rev().find(|(v, _)| v == id).unwrap().1.clone(),
+            .unwrap()
+        .unwrap_or(0);
```

23行はいずれも再開前からの試験のモジュールにある。最初の4行は `src/prelude/tests.rs`、残る19行は `src/typeck/tests/refinement.rs` であり、試験のモジュールの外の該当行は0である。前置きを除く unwrap_or は名前の照合の補助で、前置きが無い場合は元の名前を使う。unwrap は必須の型・宣言・IR の形が無ければ試験を失敗させる。最後の unwrap_or(0) も試験の中であり、型検査器の事実や義務を落とす処理ではない。

同じ grep を再開時の HEAD `0aaa0153ab95a4d2908fe205007037d5886b347b` からの差分に実行した結果は0行だった（grep の終了1、一致なし）。今回の本番のコードに該当行はない。

観測のないスロットや項を作れない場合の None は、義務を消すために使っていない。E_ListRefined のスロットは要素の値の事実を導入しないためのもので、要素の型の検査と篩の義務は残る。引数の値の候補が無い場合は、元のスロットの経路へ戻り、同じ引数の義務と結果を閉じる検査を行う。長さの整数を作れない場合は QueryError にし、成功や真へ置き換えない。

`git diff --check` は終了0だった。再開時の HEAD からの行数の増減は、Rust の本番が追加272・削除29、標準のソースが追加15・削除2、試験が追加390・削除14、生成物が追加14・削除2である。本番の削除には到達しなくなった旧別名の行を含む。試験の削除行は入力・コメント・固定値の置換であり、試験や拒否の行の削除ではない。

## 9. 取りまとめへの申し送り

単位の完了条件の受理・拒否・実行と、指定された統合試験全件・局所の build/clippy/fmt・最終の lib 全件を確認した。初回の lib 全件で4件の追随漏れが見つかったため、全件は計2回となった。最後は既知の HTTP 6件だけが失敗している。失敗を既知の項目へ混ぜず、初回と最終を分けて記録した。

- work の実行と sandbox の外での HTTP 6件・network 10入力の再確認は取りまとめの担当である。今回 work は実行していない。
- 線形の推論と listValueLength を含む証明書の交換への書き出しは R50。今回の受理は、Lean の証明書付きの実入口の #guard を基準にした。連言・直接の入れ子・元の xs の拒否の境界は維持した。
- signatures.md の getFrom の引数名は古い。既存の indexValues の value と Lean の checked の名前の差も、今回の公開の署名を保った対応として第3節に記録した。
- 型引数が未確定の空リストを渡して結果を注釈なしで破棄する入力の診断は、第6節の途中の InternalError の所見として申し送る。移管された型引数 Integer の5行の成功・拒否と取り違えない。
- 新しい後続の仕様判断、Lean の規則や証明の変更、依存の更新、性能の測定は行っていない。git の commit・checkout・branch・stash・reset・push は行っていない。

## 10. 続き2 — work で見つかった二つの失敗の修正

2026-11-20。今回の開始版は、取りまとめが作成した `706810b4bc83b7cf4d67563975918dc510952807` である。作業場所は `<repo>`、HEAD は作業の前後とも同じコミットの `m014/r40.15` である。ブランチや git の状態を書き換える操作は行っていない。第1〜9節の出力は前回の実装時の記録であり、この節が続き2の最終の結果である。

### 10.1 再現と random_programs の原因

取りまとめが work で見つけた random_differential の seed 27 と、property_library の list body の失敗を、それぞれ名指しして再現した。

| 修正前のコマンド | 結果の行 |
|---|---|
| `BENITOITE_RANDOM_PROGRAMS=1 BENITOITE_RANDOM_SEED=27 cargo test -p benitoite --test random_programs random_differential -- --nocapture` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 3.21s` |
| `cargo test -p benitoite --test property_library -- --exact refined_generator_shapes_typecheck` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 17 filtered out; finished in 0.68s` |
| `cargo test -p benitoite --test refinement_domains -- --exact ordinary_list_literals_join_precise_elements_and_spreads` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 64 filtered out; finished in 0.16s` |

新しい回帰試験は、本番のコードを直す前に seed 27 の縮めた入力で E0474 になった。篩のない型へ束縛する外側のリストの範囲が診断の位置であり、展開のない対照は同じ試験の先行する行で受理された。

原因は `src/typeck/generate.rs` の list の同一型判定だった。`element_types` は通常の要素だけを集める一方、`join_sources` は通常の要素と展開元の要素型の両方を持つ。旧コードは前者で「全て同じ」と判定して合流を省いていた。通常の要素が一つだけなら、展開元の型が異なっても常にこの判定を通る。R40.15 により値の引数のリテラルを保持すると、`List.length([-6, 19, -27])` の精密な結果の型が残り、この不備が表面化した。

同一型の判定を、展開元も含む `join_sources` の型の比較へ切り替えた。合流の規則・型の流れ・要素と展開の篩の義務は変えていない。リテラルの長さの事実、引数の値の判定、展開するリストの長さの扱いを弱める修正ではない。展開を含むリテラルへ固定の長さを与える変更もしていない。

回帰試験は `tests/refinement_domains.rs` の `ordinary_list_literals_join_precise_elements_and_spreads` に一つの表として置いた。入力の定義と共通の準備は同じファイルに保存されている。

| 行 | 期待と最終結果 |
|---|---|
| 展開を含まない通常の要素の対照 | 受理 |
| 依頼の seed 27 の縮めた入力 | 受理 |
| 精密な要素の後に展開 | 受理 |
| 精密な要素の前に展開 | 受理 |
| List の要素自体が List である入れ子と展開 | 受理 |
| List.length の引数が入れ子のリテラルである変種 | 受理 |
| 負の要素を展開して `List[Integer{v | v = 3}]` に束縛する対照 | E0474 で拒否 |

受理を R40.15 より前の通常の List の契約へ戻す回帰のため、依頼どおりこの受理に新しい Lean の対照は要求していない。拒否の対照を含め、全て本物の pipeline の診断と検査済みプログラムの有無で確認する。無作為試験の生成器、seed の選択、既知の seed の除外、件数、時間予算は変更していない。全件では seed 0 からの300プログラムを試し、反例は0件だった。

### 10.2 property_library の位置と Lean の判断

問題の `[]` は、`function listOfLength[T]` の中で Property.Gen の run に渡すラムダの本体にある。位置は次の注釈付きの束縛の右辺である。

```text
bind empty: List[T]{xs | List.length(xs) = 0} <- []
```

後続の listFrom への呼び出しでは `acc: empty` と局所の値を渡す。リテラルを直接渡す引数の位置ではなく、return の値でもない。累積の初期値を作る用途だが、検査する構文は明示の長さの注釈を置いた bind である。

この作業木の `formal/Benitoite/Release/Refinement/Surface/ListLiteralEntryExamples.lean` を読んで照合した。Lean のビルドは実行していない。

| Lean の箇所 | 読んだ定義・#guard と判断 |
|---|---|
| 55〜56行 `literalDef` | 長さの篩を注釈した `.bind .bind (lengthIs n) (.list int (args elems)) ...` であり、同じ束縛の位置 |
| 308行 | `#guard list_literal_entry% (accepted [("use", literalDef 0 [])])` — 空のリテラルを長さ0の注釈付き束縛へ受理 |
| 309行 | `#guard list_literal_entry% (rejectedAt [("use", literalDef 1 [])] [0, 0, 1])` — 長さ1の過剰な主張を拒否 |
| 313行 | `#guard list_literal_entry% ((plainEntry [("use", literalDef 0 [])]).toBool)` — 空の場合は証明書なしでも受理 |
| `Surface/CheckInfer.lean` の `.list` と E_ListRefined | 要素を束縛したリストの値で期待の述語を開く。空なら要素の義務がなく、要素型 T や周囲のラムダの局所の値に長さ0の証明は依存しない |

これは J-R40-5 の案 A で受理する位置である。篩の導入に使う一般の `valueOf?` へリストを加える必要はなく、引数の計画の `argValueOf?` の拡張に頼る位置でもない。E_ListRefined の長さの義務と、空のリストの値の長さ0の事実で成立する。ラムダの中の束縛であることは、この閉じた長さの事実を失わせる理由にならない。

`property_library` の list body の期待を Accept にし、コメントに `ListLiteralEntryExamples` の #guard と J-R40-5 案 A を書いた。同じ lists のソースを含む string body も、旧期待が同じ `function listOfLength` の `[]` 一件の拒否だったため、同じ根拠で Accept に追随した。ソースの本体と署名は変更していない。外から長さ0の初期値を受ける対照の行と、他の Reject・RejectAt の行も残している。この件について本番のリテラルの受理を追加で広げる変更はしていない。

### 10.3 変更範囲と test-audit

変更したファイルは次の4件だけである。標準の宣言・生成物・Lean・検査の設定・ブランチは変更していない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/generate.rs` | list の同一型判定の対象を合流元の全体に修正 |
| `crates/benitoite/tests/refinement_domains.rs` | 縮めた反例と、展開・入れ子・拒否の対照を一つの回帰試験へ追加 |
| `crates/benitoite/tests/property_library.rs` | 同じ空リテラルの束縛を含む2行の期待と説明を、Lean の受理へ追随 |
| 本書 | 続き2 の原因、判断、修正前後の出力、検査の記録を追記 |

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   篩のない通常の List の束縛が、精密な要素・展開・入れ子の組合せでも受理されることを守る。精密な要素型への流れには全ての要素の義務が残ることを拒否の対照で守る。property_library は、注釈付きの空の束縛で長さ0を利用できる契約を守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   展開の要素型を同一型の判定から外す、通常の要素が一つだけのリストで合流を省く、または修正のために展開の要素の篩の義務を捨てる場合に失敗する。実際に修正前のコードで縮めた seed 27 の受理が失敗し、最終の修正後に通った。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の R40.15 の局所検査には、精密な結果を持つ通常の要素が一つだけで、異なる要素型の展開を同時に含む反例がなかった。無作為試験が発見した入力を pipeline の既存の run_rows の境界へ固定し、一つの表で変種と拒否を確かめた。型検査の内部の配列や呼び出し方を別に検査する試験は足していない。全経路の実行の一致は既存の random_programs の seed 再現と全件の差分テストを使った。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。公開の pipeline と既存の試験の準備を使い、本番の API や設定を増やしていない。

試験の削除・ignore の追加はない。追加した回帰試験は7行の表（受理6行・拒否1行）で、単独の実行は1秒未満だった。深い入れ子や長いリストを増やす試験ではなく、新しい長い試験の指定は不要である。今回の差分は本番の Rust が追加5・削除2、試験が追加68・削除17である。試験の削除行は2行の期待・コメントの置換と fmt による配列の整形であり、試験の行や拒否の対照を削除したものではない。

### 10.4 最終の検査

完全名の存在と成功を別に確認した。

| 一覧のコマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --test refinement_domains -- --list` | `65 tests, 0 benchmarks` |
| `cargo test -p benitoite --test property_library -- --list` | `18 tests, 0 benchmarks` |

各一覧には `ordinary_list_literals_join_precise_elements_and_spreads: test` と `refined_generator_shapes_typecheck: test` がそれぞれ一度だけある。最終の各完全名の実行と seed の再現は次のとおりである。

| コマンド | 終了 | 出力の行 |
|---|---:|---|
| `cargo test -p benitoite --test refinement_domains -- --exact ordinary_list_literals_join_precise_elements_and_spreads` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 64 filtered out; finished in 0.42s` |
| `cargo test -p benitoite --test property_library -- --exact refined_generator_shapes_typecheck` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 3.90s` |
| `BENITOITE_RANDOM_PROGRAMS=1 BENITOITE_RANDOM_SEED=27 cargo test -p benitoite --test random_programs random_differential -- --nocapture` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.18s` |

seed の一件の再現は `programs: 1, counterexamples: 0` だった。全件の random_programs は環境変数による件数・種の指定を外し、既定の300プログラムと60秒の予算のまま実行した。反例0件で、必要な構文の出現数の検査も通った。

指定された5ターゲット全件と局所の検査を以下の順で行い、その後に lib 全件を一度実行した。全てのコマンドは20分以内に終わった。work の再実行、Lean のビルド、check-formal は行っていない。

| コマンド | 終了 | 出力の行 |
|---|---:|---|
| `cargo test -p benitoite --test random_programs -- --nocapture` | 0 | `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 55.43s` |
| `cargo test -p benitoite --test property_library` | 0 | `test result: ok. 16 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 7.88s` |
| `cargo test -p benitoite --test refinement_domains` | 0 | `test result: ok. 65 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.95s` |
| `cargo test -p benitoite --test desugar_export` | 0 | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.30s` |
| `cargo test -p benitoite --test golden` | 101 | `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 67.62s` |
| `cargo build -p benitoite --all-targets` | 0 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 23.51s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.79s`` |
| `cargo fmt --all -- --check` | 0 | `出力なし（rtk の案内を除く）` |
| `cargo test -p benitoite --lib` | 101 | `test result: FAILED. 2112 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 116.63s` |

golden の内訳は `golden: 845 cases; differential (golden run and bench): 296 matched`、`check mode core IR: 71 matched` だった。差分がある入力の集合を数え直し、第7.4節に列挙した既知の network 10入力だけであることを確認した。新しい golden の差分はない。

lib の6失敗も、第7.4節の HTTP の6完全名だけであり、各失敗は `Operation not permitted (os error 1)` によるソケット操作の拒否だった。その他の lib の失敗はない。この続き2での lib 全件の実行は一度であり、前回の実装時の2回と混同していない。既存の無視は property_library が2件、desugar_export が1件、lib が33件のままである。

### 10.5 共通の grep と記録

今回の開始版に対して、共通の指示10のコマンドを実行した。

```sh
git diff 706810b4bc83b7cf4d67563975918dc510952807 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了1（一致なし）。本番のコードに失敗を成功へ変える行や、事実・義務を捨てる行は追加していない。同じ型だという誤った判定で合流を省かず、既存の合流と型の流れ・篩の義務へ渡す修正である。`git diff --check` は終了0だった。

新しい試験の入力は `refinement_domains.rs` に、property_library の判断の根拠と実際のコマンド・出力はこの節に残した。生の出力を一時の場所から参照せず、大きさと SHA-256 を以下に残す。

| 生の記録 | バイト数 | SHA-256 |
|---|---:|---|
| seed 27 修正前 | 3413 | `cdd3192464c164c41c27bfb6c1f81f8d87ebf95d051a0497317fe7e78b1ec144` |
| 回帰試験 修正前 | 1781 | `fcec3988b3648526a720102cfdac2cc75b9c461835f4f25bb277586c611267f3` |
| property の期待修正前 | 999 | `af656ffd2c39644cf920ff46bcaee7844b581179d30c794c13bf00a1a998bef2` |
| all-random_programs | 1535 | `8aa9f9bc9f7190c2fa961aba8fa5fcd808f0e34915404c2a701f3e9c69ad92b6` |
| all-property_library | 1755 | `69bc7e6e81f61654baea570ce4cfff8c90c2370c15cbc7ac7845225acb514c29` |
| all-refinement_domains | 3663 | `3d138932beff341000cb6b5b06491a21f020f8ceda6433c852d3a10029ac34c0` |
| all-desugar_export | 4343 | `c11c276e56758ddf64775f6163371e4bffe5ed68225499b3cd1eb55a21b1c184` |
| all-golden | 15420 | `35e1807eb3632021d106f6fa5330796e50882797d7cf9519f9eecab8593a9a6f` |
| all-lib | 197273 | `663ff539e8439622d873b08473a0fd0bc779384783ac4ec6f7896f8bdd25cafd` |

二つの work の失敗への対応は完了した。今回、P1 の例外や新しい仕様判断を必要とする変更はない。残る HTTP・network の既知の失敗の環境外での再確認と、work の再実行は取りまとめへ申し送る。
