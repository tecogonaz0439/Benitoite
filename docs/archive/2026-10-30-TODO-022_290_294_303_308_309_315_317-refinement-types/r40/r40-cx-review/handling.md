# RV-R40.B・RV-R40.CX の所見の処置（R40.CX-fix）

2026-11-20。作業木は `Benitoite-r40b`、枝は `m014/r40.cx`、基準 B_WORK は `76cb149172a6ce61ebc04f438bfd8f648c585dc6`（R40 の群 B〜D・F・X を合わせた版）である。本単位は RV-R40.CX の中-2・軽-2・軽-5・軽-6 を扱った。受理と拒否の規則は変えていない。git の書き込み操作と別の作業木の操作は行っていない。

## 1. 所見と処置の先の一覧（軽-6）

群 B のレビュー（RV-R40.B、11所見）と群 C・X のレビュー（RV-R40.CX、8所見）を一つの表に並べる。「R40.CX-fix」は本単位で、コミットは取りまとめが作る（本書の時点で未コミット）。情報の所見は処置を要しないので、申し送りのあるものだけを載せる。

| レビュー | 所見 | 処置した単位とコミット、又は残りの割り当て | 状態 |
|---|---|---|---|
| RV-R40.B | 中-1: P1 の根拠が R の作業木に無い Lean の枝にある | Lean の枝の取り込み `09635f3fa4c961a5d8e77f3f6decac57ad994283`（R40-L.08a〜.18g）。取り込んだ `formal/` は R40-L.18g（`0dd4775162484194d4e6e9666b2ae7e931a90338`）の既定の build と同じ内容である（RV-R40.CX の前書き: `git diff 0dd477516 09635f3fa -- formal` が空）。`desugar_export` の全件は R40.15b（`e930fc35047c3347f791e3f40b53c1bbdd32fb76`）と R40.15c（`1b6b289b3fdf920aba8d41e7d002ff7b712130b1`）で通った | 済み |
| RV-R40.B | 中-2: NonEmptyList の別名化の後、None・Error の腕の if・match が断られる | 設計者の決定（2026-11-20、記録 `4f75f2eb0e08c9d6f44bf8a6f1fb1f56a34c88ad`）に従い、R40.14b（`66fdae636b2649fcfe57deedd422aa3517b6c05a`）で直した | 済み |
| RV-R40.B | 中-3: 区間の交換比較から range-identity の定義を外した決定の記録が無い | 設計者の決定を plan.md に記録した（`123dfcc17378015dcc63ce1aa2bdc3fc579cb4a7`）。戻す義務は [obligations.md](../obligations.md) の「区間の比較の除外を戻す」の行（R50） | 済み（戻すのは R50） |
| RV-R40.B | 中-4: 精密な List.length を関数の値として渡す形の P1 の確かめが空振り | Lean の側は R40-L.18g（`0dd477516`）の `DependentValueMergeEntryExamples.lengthApply`。処理系の行は本単位（RV-R40.CX の軽-2、第3節） | 済み |
| RV-R40.B | 中-5: 名前の差176名を一つの汎用の理由で通している | R40.B-fix（`db5edc9d049678873fa657d3a91a7187c1a873d2`）。[r40-b-review/handling.md](../r40-b-review/handling.md) | 済み |
| RV-R40.B | 中-6: 空のリストを篩付きの引数へ渡すと終了3 | 設計者の決定（`4f75f2eb0`）に従い、R40.15c（`1b6b289b3`）で位置付きの E0407 にした | 済み |
| RV-R40.B | 軽-1: 試験のコメントと results.md が古い | R40.B-fix（`db5edc9d0`） | 済み |
| RV-R40.B | 軽-2: 局所を挟む map の受理の行に同じ入力の `#guard` が無い | R40.B-fix（`db5edc9d0`）で「Lean に同じ入力なし」と記録。Lean の行は R40-L.08g（`fc7dbb39f2363477fdd8536964adf9786efa403e`、B_WORK に含まれる）の `UserRefinedEntryExamples.mapReturnLocalJson` ほか。本単位で `refinement_domains.rs` の行のコメントを、この `#guard` の名前へ直した。[R40.08 の results.md](../r40.08/results.md) 286行の「Lean に同じ入力なし」は過去の単位の記録なので書き換えず、本行を正とする | 済み |
| RV-R40.B | 軽-3: `hint_awaiting_destination` の論証の二点 | R40.B-fix（`db5edc9d0`）。[R40.08 の results.md](../r40.08/results.md) 296・304行 | 済み |
| RV-R40.B | 軽-4: 2026-11-20 の判断が plan.md・judgments.md に無い | 一部は取りまとめが plan.md に記録した（`c931690e43267d26da3d892ca06e1400fe467254`・`123dfcc17`・`4f75f2eb0`・`0b0628609eb5f9e32af322a0d4084b5c435c75f9`）。残り（RV-R40.CX の軽-1）は取りまとめが plan.md に記録した（`badf0d21cfd45784a897bfdf9753f37e66d663b7`） | 済み（J-R40-23 の補いの judgments.md への書き足しは RV-R40.CX の軽-1 の行） |
| RV-R40.B | 軽-5: Map・Set の本体の字面と利用者の検査 | R40.B-fix（`db5edc9d0`） | 済み |
| RV-R40.CX | 中-1: R40.14b・R40.15b の受理の6行と探りの3形に同じ入力の `#guard` が無い | Lean の R40-L.14g（`4a50127f2c7628aa5fc44d8d0e52056e69f93cf3`、`ExpectedBranchEntryExamples`）で例を置いた。そこで分かった P1 の3件は R40.14c（処理系）と R40-L.16b（Lean）に割り当てた。処理系の各行のコメントを `#guard` のラベルへ直すのも R40.14c | 残り（R40.14c・R40-L.16b） |
| RV-R40.CX | 中-2: Range の引数名の変更がリファレンスの表に無い | 本単位で `docs/reference/benitoite.md` を直した（第2節）。設計書 03-06・signatures.md・docs/ja は R40.28（第2節の一覧） | 一部済み（残りは R40.28） |
| RV-R40.CX | 軽-1: 2026-11-20 の判断の記録の残り | 取りまとめが plan.md に記録した（`badf0d21c`） | 済み |
| RV-R40.CX | 軽-2: 依存する関数値の処理系の行が無い | 本単位（第3節） | 済み |
| RV-R40.CX | 軽-3: 篩の中の射影の引数名を確かめない | 本単位の依頼に割り当てが無い。取りまとめへ返す（レビューの案は E0451 で照合するか docs/todo に項目を足す） | 未割り当て |
| RV-R40.CX | 軽-4: ラムダの `return` で期待型が if の枝へ渡らない | 本単位の依頼に割り当てが無い。R40-L.14g の (G) の `#guard` がこの形を扱う。R40.14c の扱いかを取りまとめが決める | 未割り当て |
| RV-R40.CX | 軽-5: 新しい補助の関数のスタックを測り直していない | 本単位（第4節）。一段の大きさは増えておらず、直しは要らなかった | 済み |
| RV-R40.CX | 軽-6: RV-R40.B の処置の記録が分散 | 本書の本節 | 済み |
| RV-R40.CX | 情報-6: CHANGELOG に群 C の新しい公開の関数と NonEmptyList の別名化の行が無い | レビューの案は R40.28 か段の締めで書くこと。取りまとめが割り当てる | 未割り当て |
| RV-R40.DF | 中-1: R40.31 の効果の型引数の既定化が J-R40-23 (d) の範囲を越え、handle で精密な失敗を受ける形を断る | R40.27 の依頼に割り当てが無い。設計者の判断を要する（第7節） | 未割り当て |
| RV-R40.DF | 軽-1: 群 F の「証明書付きで Lean が受理する形」の記録と R50 の義務の出どころの欠け | R40.27（未コミット）。[R40.30](../r40.30/results.md)・[R40.31](../r40.31/results.md)・[R40.32](../r40.32/results.md)・[R40.33](../r40.33/results.md) の results.md に受理の行を名指しで追記し、[obligations.md](../obligations.md) の末尾の表の出どころに R40.30〜.33 を足した | 済み |
| RV-R40.DF | 軽-2: R40.31 で区間の比較から外れた PureJson の4定義が R50 の義務に無い | R40.27（未コミット）。obligations.md の「区間の比較の除外を戻す」の出どころと閉じる条件に、`export_interval_manifest` の `outsideDependentFunction` の全件（PureJson の4定義を含む）を足した | 済み（戻すのは R50） |
| RV-R40.DF | 軽-3: `pos_effect` の根拠が同じ入力でない、新しい行の名前が拒否の理由と合わない | R40.27（未コミット）。`refine_check.rs` のコメントを「同じ規則の類例」に直し、`refinement.rs` の行を「the declared refined failure does not refine an inferred base type argument」へ改名した。[R40.31](../r40.31/results.md) に追記 | 済み（`Pos` の形の `#guard` は R50 の P1 の確かめ） |
| RV-R40.DF | 軽-4: derive の生成器は欄の篩を型付けでなく実行時の検査で示す | R40.27（未コミット）。[R40.22](../r40.22/results.md) に方式と O119 (2) の閉じ方の差を追記し、[inventory-final.md](../r40.27/inventory-final.md) の O119 の行を二つに分けて書いた。生成器は変えていない | 一部済み（方式を直すか obligations.md の O119 を分けて書くかは取りまとめ） |
| RV-R40.DF | 軽-5: Codec の失敗の `expected` が表層にない名前と `and(…)` を示す | R40.27（未コミット）。[R40.25](../r40.25/results.md) に追記し、docs/todo の候補に挙げた（inventory-final.md 第7.1節） | 未割り当て（docs/todo の登録は取りまとめ） |
| RV-R40.DF | 情報-1: 精密な `List.isEmpty` の結果を if の枝で使えない | docs/todo の候補に挙げた（inventory-final.md 第7.1節） | 未割り当て（docs/todo の登録は取りまとめ） |

## 2. 中-2: Range の引数名の直し

`docs/reference/benitoite.md` で次を直した。

| 行 | 前 | 後 |
|---|---|---|
| 2464〜2466 | `minimum(value: CheckedInteger)`・`maximum(value: …)`・`value(value: …)` | `minimum(checked: CheckedInteger)`・`maximum(checked: …)`・`value(checked: …)` |
| 2508・2509 | 検査済みの長さ・添字の射影の欄の「(each takes value)」 | 「(each takes checked)」。NonEmptyList の行（2510行）は `value` のままで正しい（`NonEmptyList.bnt` の `toList`・`head`・`tail` の引数名は `value`） |
| 2520・2525（例） | `Range.checkedLength(checked)`・`Range.get(checked)` | `Range.checkedLength(checked: checked)`・`Range.get(checked: checked)`。名前を書いた呼び出しで、長さ・添字の射影の新しい名前も `reference_examples` が確かめる |

Range の節の例（2482〜2486行）は既に `Range.minimum(checked: checked)` と書いていたので変えていない。

R40.28 で直す箇所（本単位では触っていない）:

| ファイル | 行 | 内容 |
|---|---|---|
| `docs/design/03-interop/03-06-stdlib.md` | 246〜248 | `minimum`・`maximum`・`value` の型の `function(value: CheckedInteger)` |
| 同 | 271〜274 | `lengthMinimum`・`lengthMaximum`・`checkedLength`・`lengthValues` の `function[T](value: CheckedLength[T])` |
| 同 | 276〜278 | `indexValue`・`indexValues`・`get` の `function[T](value: CheckedIndex[T])` |
| [signatures.md](../signatures.md) | 91〜102 | 固定署名の10行（`value` の引数名と篩の中の `value`） |
| `docs/ja/reference/benitoite.md` | 2323〜2325 | 訳の Range の表。リリースのときの訳し直しの対象（AGENTS.md の `docs/ja/` の行）。2370・2371行は引数名を書いていない |

`l40/`・`l60/`・`u02/` と [R40.36 の results.md](../r40.36/results.md) の旧名は、過去の単位の記録なので直さない。Scope の `host(value: CheckedHost)` などは名前を変えていない関数で、正しい。旧名の再検査には次の正規表現を使った（レビューの案の `\w+\(value: Checked` の形）。`docs/reference`・`crates` に該当は0行。

```sh
git grep -n -P '\b(minimum|maximum|value|lengthMinimum|lengthMaximum|checkedLength|lengthValues|indexValue|indexValues|get)(\[T\])?\(value: Checked' -- docs crates tools ':!docs/archive'
```

## 3. 軽-2: 依存する関数値の行

`crates/benitoite/tests/refinement_domains.rs` の `list_length_precise_result_positions` に、R40-L.18g の `DependentValueMergeEntryExamples` の (1) の4入力を足した。各行のコメントに Lean の `#guard` のラベルを書いた。名前の検査の E0454 の行は残した。

| 処理系の行 | 期待 | Lean の `#guard` |
|---|---|---|
| length value fits a dependent function parameter | 受理 | 「(1) List.length を依存する関数型の引数へ渡す形の受理（証明書なし）」と「(1) 受理（証明書あり）」（`lengthApply`） |
| user function with the same result refinement fits a dependent function parameter | 受理 | 「(1 利用者) 同じ結果の篩を持つ利用者の関数の受理（証明書なし）」（`exactDef`） |
| function value without a result refinement does not fit a dependent function parameter | E0474 | 「(1 篩なし) 結果に篩の無い関数の値の拒否」（`plainDef`） |
| length value does not fit a parameter expecting one more | E0474 | 「(1 合わない) …」（`applyBeyondDef`・`probeBeyondDef`。probe の結果は篩の無い Integer） |

入力は Lean の定義（`applyDef`・`probeDef`・`exactDef`・`plainDef`・`applyBeyondDef`・`probeBeyondDef`）を表層へ写した。4行とも処理系の判断が Lean と一致した。

## 4. 軽-5: スタックの測り直し

R40.14b・R40.15b の前の版（`09635f3fa`。`git archive` でスクラッチへ書き出し、別の target でビルドした）と B_WORK に本単位の試験・文書の変更を足した版（本番のコードは B_WORK と同じ）で、`stack_probe -- measure <形> max all` を測った。列は「形、段、最大深さ、半分の深さの最小バイト数、最大深さの最小バイト数、一段のバイト数」である。

### 4.1 最適化したビルド（checks.md 第4節の13形と、分岐の8形）

| 形 | R40.16 の記録 | 前（`09635f3fa`） | 後（B_WORK） |
|---|---|---|---|
| call | 996,3260416,6488064,6481 | 996,3276800,6520832,6514 | 996,3145728,6258688,6250 |
| binary-right | 498,573440,1114112,2171 | 同じ | 同じ |
| binary-left | 996,1114112,2211840,2204 | 同じ | 同じ |
| pipe | 996,1130496,2244608,2237 | 996,1114112,2228224,2237 | 996,1032192,2064384,2072 |
| unary | 996,835584,1654784,1644 | 同じ | 同じ |
| parentheses | 996,262144,491520,460 | 同じ | 996,147456,294912,296 |
| list-type | 997,573440,1130496,1116 | 同じ | 同じ |
| function-type | 997,475136,933888,919 | 同じ | 同じ |
| refined-type | 499,262144,524288,1048 | 同じ | 同じ |
| refinement-predicate | 993,65536,81920,32 | 同じ | 同じ |
| refinement-decomposition | 995,884736,1753088,1743 | 同じ | 同じ |
| named-refinement-arguments | 997,65536,65536,0 | 同じ | 同じ |
| mutual-data-variance | 1000,131072,262144,262 | 同じ | 同じ |
| if | 記録なし | 498,851968,1671168,3289 | 同じ |
| else-if | 記録なし | 994,1671168,3325952,3329 | 同じ |
| if-comparison | 記録なし | 498,851968,1687552,3355 | 同じ |
| else-if-comparison | 記録なし | 994,1671168,3325952,3329 | 同じ |
| match-body | 記録なし | 331,1146880,2277376,6810 | 同じ |
| match-subject | 記録なし | 993,835584,1654784,1648 | 同じ |
| match-integer-body | 記録なし | 331,1146880,2277376,6810 | 同じ |
| match-integer-subject | 記録なし | 993,835584,1654784,1648 | 同じ |

R40.16 の13形と比べ、増えた形は無い。call・pipe・parentheses は減った（前の版から後の版の間の別の単位の変更によるインライン化の差と見られる。原因は調べていない）。分岐の8形は前と後で全列が一致した。

### 4.2 最適化しないビルド（lib の 16 MiB の試験と同じ構成）

`stages_fit_the_measured_stack_through_deep_branches` が通す8形と、設計書 02-01 が最大とした record-base を測った。

| 形 | 前（`09635f3fa`） | 後（B_WORK） |
|---|---|---|
| if | 498,3407872,6799360,13620 | 同じ |
| else-if | 994,6799360,13549568,13581 | 同じ |
| if-comparison | 498,3424256,6799360,13554 | 同じ |
| else-if-comparison | 994,6799360,13549568,13581 | 同じ |
| match-body | 331,3555328,7094272,21318 | 同じ |
| match-subject | 993,3293184,6520832,6494 | 同じ |
| match-integer-body | 331,3555328,7094272,21318 | 同じ |
| match-integer-subject | 993,3293184,6520832,6494 | 同じ |
| record-base | 994,7585792,15089664,15098 | 同じ |

分岐の8形は前と後で一致した。`expected_branch_block`・`if_condition` は `#[inline(never)]` を持ち、`mark_expected_call`・`mark_expected_if` は明示の積み重ねで辿るので入れ子の深さに応じた再帰を足さない。測った形で一段の大きさは増えていないので、再帰の関数の局所を補助へ出す直しはしていない。

ただし、record-base の最大深さの量は 15,089,664 バイト（約 14.4 MiB）であり、設計書 02-01「関数の呼び出しと処理系のスタック」の記録（13,959,168 バイト、2026-10-20 の測定）より約 1.1 MB 多い。この増加は R40.14b・R40.15b の前の版で既にあり、群 C・X によるものではない。16 MiB（16,777,216 バイト）に対する余裕は約 10% である。record-base を通す試験（`stages_fit_the_measured_stack_through_deep_records`）は long の印が付き、lib の全件では走らない。設計書の数値の更新と余裕の扱いは取りまとめへ返す（R40.28 か docs/todo）。

### 4.3 release_stack

`python3 -B scripts/check/run_ignored.py --kind release-stack --configuration release` を一度実行した。終了0、外側の時間は約161秒（最適化したビルドの2分23秒を含む）。

```text
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 2148 filtered out; finished in 16.77s
completed 10 release-stack tests
```

## 5. 指定の試験

最後に次を一度ずつ実行した。lib の全件は依頼どおり実行していない。時間は外側の時間である。

| コマンド | 結果 | 時間 |
|---|---|---:|
| `cargo test -p benitoite --test refinement_domains` | 78 passed、0 failed | 15秒 |
| `cargo test -p benitoite --test reference_examples` | 1 passed、0 failed | 4秒 |
| `cargo test -p benitoite --test stdlib_doc_examples` | 1 passed、0 failed | 4秒 |
| `cargo build -p benitoite --all-targets` | 終了0 | 1秒未満（先のビルドの続き） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0 | 79秒 |
| `cargo fmt --all -- --check` | 終了0 | 4秒 |

`git diff --check` も終了0である。変更したのは `docs/reference/benitoite.md`（7行の置き換え）、`crates/benitoite/tests/refinement_domains.rs`（試験の4行の追加と2行のコメント）、本書（新規）だけで、本番のコードと標準の .bnt は変えていない。

## 6. 取りまとめへの申し送り

- RV-R40.CX の軽-3・軽-4・情報-6 は本単位の依頼に割り当てが無く、未割り当てである（第1節）。
- 中-2 の設計書 03-06・signatures.md・docs/ja の直しは R40.28 へ（第2節の表）。
- 最適化しないビルドの record-base が 15,089,664 バイトになり、設計書 02-01 の記録より約 1.1 MB 多い。16 MiB の試験の余裕は約 10% である（第4.2節）。R40.14b・R40.15b の前から在る差である。

## 7. RV-R40.DF の処置（R40.27、2026-11-20）

群 D・F のレビュー（RV-R40.DF、重0・中1・軽5・情報5）の処置を第1節の表に足した。作業木は `Benitoite-r40b`、枝は `m014/r40.e`、基準は `c12350057356a5eb90f9c3b0db570250980c42c0` である。軽-1〜5 は記録と試験の行の名前の直しだけで、受理と拒否の規則・試験の期待は変えていない。直したファイルは次のとおりである。

| ファイル | 直した内容 | 所見 |
|---|---|---|
| `r40/r40.30/results.md`〜`r40.33/results.md` | 末尾に「証明書付きで Lean が受理する形」の節（受理の行の名前と Lean の判定の入力） | 軽-1 |
| `r40/obligations.md` | 末尾の表の二行の出どころと閉じる条件 | 軽-1・軽-2 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | `pos_effect` の行のコメント | 軽-3 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 行の名前とコメント（期待の `E0514` は同じ） | 軽-3 |
| `r40/r40.31/results.md` | 末尾に軽-3 の直しの記録 | 軽-3 |
| `r40/r40.22/results.md` | 末尾に生成器の篩の示し方の記録 | 軽-4 |
| `r40/r40.25/results.md` | 末尾に `expected` の表示の記録 | 軽-5 |

中-1（R40.31 の既定化が handle で精密な失敗を受ける形を断る）は R40.27 の依頼に割り当てが無い。レビューの案は、範囲の拡張と狭まりを受理・拒否の例を添えて設計者に問い、決めた規則に合わせて `failure_precise_results_follow_lean_entry` か J-R40-23 の表に行を足し、`plan.md` に記録することである。取りまとめへ返す。情報-2〜5 は処置を要しない（情報-5 の `bounded_shrinkers_keep_refinements` と `refine_shrinker_skips_failing_candidates` の重なりの整理は段の後でよい）。
