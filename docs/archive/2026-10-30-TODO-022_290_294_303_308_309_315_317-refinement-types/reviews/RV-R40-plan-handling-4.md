# RV-R40-plan-handling-4: 四回目のレビュー（RV-R40-plan-claude）の処置

2026-11-19。対象のレビューは [RV-R40-plan-claude](RV-R40-plan-claude.md)（文脈を持たない Claude、条件付き可。重は N1・N2）。処置の基準は `4c9549bee5c61352e459982beffc6eabdcb8a462`（`git rev-parse HEAD`）。git の書き込み操作、Lean と処理系のビルド、サブエージェントの起動はしていない。確かめた事実は、処理系と Lean のソースを読んで得た。

| 所見 | 判定 | 直した節 |
|---|---|---|
| N1【重】R40.35c の試験用の写しが作れない | 受ける。新しい判断 J-R40-20 にし、推す案 A で R40.35c を書き直した | [r40/units-x.md](../r40/units-x.md) 群 X の冒頭「試験の方式」・R40.35a・R40.35c、[units.md](../r40/units.md) 共通の指示14、[judgments.md](../r40/judgments.md) J-R40-20・J-R40-15、[detail.md](../r40/detail.md) 第7.2節 |
| N2【重】`ArgSlot`・`Local` の写しが無い | 受ける。新しい判断 J-R40-19 にし、推す案 A（Lean の閉じ方に合わせる）を置いた | units-x.md 群 X の冒頭「変数の写し」・R40.34・R40.35b、[units-lean.md](../r40/units-lean.md) R40-L.11c、[signatures.md](../r40/signatures.md) 第3.6節、judgments.md J-R40-19・J-R40-11、[checks.md](../r40/checks.md) 第10節の行18 |
| N3【中】R40.14 の後に落ちる二件 | 受ける | units.md R40.14・R40.01b、detail.md 第3.7節、judgments.md J-R40-4・J-R40-11 |
| N4【中】生成物と文書の例の件数表 | 受ける | units.md 共通の指示2・7、R40.01b・.12・.14・.15・.05b の触るファイル |
| N5【中】R40.36 の順・範囲・決める担当 | 受ける | units-x.md 群 X の冒頭「Checked* の型」・R40.36、units-lean.md R40-L.11d（新規）、units.md R40.01b、detail.md 第6.2節・第7.2節 |
| N6【中】JSON の正の向きの循環 | 受ける。Lean の `#guard` の字面を正とした | units-x.md 群 X の冒頭「正の向き」、units-lean.md R40-L.11a・.11b、signatures.md 第3.6節、checks.md 第8節 |
| N7【中】`concatenate` の合成した型 | 受ける（影響は区間の材料に限ると読んだ） | units.md 群 F の R40.30、detail.md 第7.1節、judgments.md J-R40-2 |
| N8【中】分解の箇所の panic | 受ける | units-x.md 群 X の冒頭「分解の箇所」・R40.35b、units.md R40.15、judgments.md J-R40-5 |
| N9【中】推論で不変な位置の型引数 | 受ける | checks.md 第10節の行13〜17、units.md R40.07・.08・.09・.12・.01b、judgments.md J-R40-11 |
| N10【軽】positions.py の限界 | 受ける | [r40/plan-scripts/positions.py](../r40/plan-scripts/positions.py)、results.md 第11.1節 |
| N11【軽】利用者向けの文書 | 受ける | units.md R40.28 |
| N12【情報】`trustedFuns` | 受ける | detail.md 第4節の表、units.md R40.05b・R40.08 の P1 |
| N13【軽】局所の不整合 | 受ける | detail.md 第11.3節、units.md R40.02・.09・.15a・.15・.07・.37・.05b・.24 と群 F の依存の欄 |

## N1【重】R40.35c の試験用の写し

- **確かめた事実**: 標準のソースは `src/prelude/mod.rs:9` の `pub const STDLIB` に埋め込まれ、`tests/desugar_export/builtins.rs` の `complete_stdlib` も `benitoite::prelude::STDLIB` を読む。今の標準のソースに篩付きの宣言は無い（`src/prelude/stdlib/` を `{x |` の字面で探して0件）。一方、`CheckedProgram` の `types`（`src/pipeline.rs:47`）と `TypeckOutput` の `decl_types`・`expr_types`・`type_args`（`src/typeck/mod.rs:212` 以降）は公開の欄である。既存の試験 `export_rejects_refined_type`（`tests/desugar_export.rs:1463`）は `Ty` を組み立てて `exchange::named_type` へ渡している。前の計画の R40.35a の「試験用の標準の宣言」も、同じ理由で今の基盤では置けなかった。
- **処置**: 新しい判断 J-R40-20 を置いた。推す案 A は、本番のコードを変えずに次の三つで篩が現れる出力の位置を網羅する形である。(1) 試験の中で `Ty`・`Pred`・`Term` を組み立てる。(2) 検査済みのプログラムの公開の表を試験の中で書き換えた写しを使う。(3) 今の規則で型付けできる利用者の篩付きの関数を入力にする。R40.35c は「篩が現れる出力の位置の網羅」（新しい試験 `export_refined_positions_are_covered`）に書き直し、R40.35a も (2) の形に直した。実際の標準の変更が既存の交換試験に及ぼす影響は、各標準の単位の作業木の実際の標準のソースで確かめる。共通の指示14 に、標準に篩を置く全ての単位の完了条件へ `desugar_export` の全件と detail.md 第7.2節の名指しの交換試験を入れることを書いた。案 B（`src/prelude/` に差し替えの口を足す）は、試験専用の本番 API を増やす（test-audit）ので推さない。

## N2【重】`ArgSlot`・`Local` の写し

- **確かめた事実**: 処理系の項の変数は三種（`src/types/refine.rs:266`）で、`bind_result`（`src/typeck/calls.rs:3193`。1322行から呼ぶ）は呼び出しの結果型の `Bound` を `ArgSlot` へ写す。Lean の項の変数は `Term.var (index : Nat)` だけ（`Release/Refinement/TermSyntax.lean:11`）である。Lean の表層の検査では、束縛 `.bind _ t e rest` が e の型を t へ包含で寄せ（`coerceExpr`）、後の文脈を `Γ.extend t` で広げる（`S/CheckInfer.lean:778〜783`）。よって束縛の型の篩は後の検査に使われる。呼び出しの結果型は `closeCallResult`（同77行）で閉じる。`outerValues?` が成り立てば引数の項へ置き換え、そうでなければ `dropBound`・`outerType`（同70〜74行）で引数を参照する層を落とす。引数の項は `inferExprsFuel` の中の `bindValue` が作る（同644〜655行）。実入口は `closeValues := false` などへ後戻りする候補を試す（同1088・1106・1160行）。交換の書き出しの `Surface::ty` は文脈を受け取らない（`exchange.rs:907`）。局所の番号は `expr` の系統が `env: &[SurfaceSlot]` で数える（1281行）。演算子の例外（907〜915行）は、関係の篩を式の型の位置で基の型で読んでいる。
- **処置**: 新しい判断 J-R40-19 を置いた。推す案 A は、Lean の閉じ方に合わせて写す形である。`Local` は文脈の de Bruijn 番号へ写す。`ArgSlot` は、Lean が項を作る形の引数ならその項へ写す。それ以外の `ArgSlot` と、文脈の外の `Local` を参照する層は、Lean が同じ位置で落とすので同じく落とし、数えて記録する。写しの細部（どの引数の形で項を作るか、候補ごとの違い）は R40-L.11c が Lean の定義を読んで表にし、`#guard` の字面を正とする。演算子の例外は「Lean の交換の版が演算子の関係を持たない」ことを根拠とする同じ種類の例外として保つと書いた。案 B（式の位置を一律に基の型へ写す）は、Lean の定義の上で束縛の型が篩を持つ位置なので、根拠が立たず推さない。案 C（Lean の項を広げる）は R40 の範囲を超え、見込みは不明とした。案 D（群 X を header に戻す）は、既存の名前を持つ固定の入力が版の外になるので推さない。処理系が `ArgSlot` の事実で受理し、Lean が層を落として断る形は P1 の差になりうる。そこで checks.md 第10節の行18 に対照例を置き、R40.08（処理系の側）と R40-L.11c（Lean の側）に割り当てた。見つかったら J-R40-11 の行として問う。署名は signatures.md 第3.6節に `RefinementScope` と `ty_in` を置いた。R40.34 の依存に R40-L.11c を足し、見込みを R40.34・.35b 各 90〜135 分、R40-L.11c 60〜90 分にした。

## N3【中】R40.14 の後に落ちる二件

- **確かめた事実**: `tests/declarations.rs:204` の `checked_lists_hide_representation_and_bind_indices_to_their_list` は Checked* と NonEmptyList の行を持つ。`src/typeck/tests/variance.rs:436` の `inferred_variances_verify` は、445行で `["NonEmptyList", "CheckedLength", "CheckedIndex"]` を `out.adts` から引き、455行で `opaque.len() == 3` を確かめる。
- **処置**: R40.14 の触るファイルに二つを足し、完了条件 (g)・(h) に置き換えの内容を書いた。(g) は、NonEmptyList の行を、構成子と欄の名前が無いことを確かめる行へ置き換える。期待の符号は実行の前に診断の表を読んで決める。(h) は、変性の表から NonEmptyList を除き、共変を確かめる行を足す。detail.md 第3.7節の対応表に、型引数の変性と構成子・欄の名前の行を足し、J-R40-4 の BREAKING_CHANGES に含めた。R40.01b にも、Checked* の行がちょうど `[E0340]` のまま通ること（加わるなら止める）と、変性の試験が通ることを足した。

## N4【中】生成物と文書の例の件数表

- **確かめた事実**: `tests/stdlib_doc_examples.rs` の83〜96行がモジュールごとの例の件数（`("Range", [2, 0, 1, 1])`・`("NonEmptyList", [1, 0, 0, 0])` など）を固定している。`crates/benitoite/skill/references/stdlib/` に生成のファイルがある。
- **処置**: 共通の指示2 に生成物を触るファイルに含めることを書き、共通の指示7 に件数表を触るファイルに含め理由を書くことを足した。R40.01b・.12・.14・.15・.05b の触るファイルに `tests/stdlib_doc_examples.rs` を足した。

## N5【中】R40.36 の順・範囲・決める担当

- **確かめた事実**: Lean の `checkedIntegerType` 等は record 全体の述語を持つ篩付きの data である（`L/StandardSafeContracts.lean:32〜41`）。交換の書き出しの `getter_definition`（`exchange.rs:2916`）は利用者の定義（`d.origin == User`）にだけ呼ばれる（3122〜3130行）ので、標準の Checked* の欄の篩は停止に当たらない。positions.py の Checked* の列で、利用者の header に Checked* を書く入力が6ファイルあった（results.md 第11.1節）。
- **処置**: R40.36 を「Checked* の篩付きの data の型を全ての型の位置で出す」に広げた。形を決めるのは新しい Lean の単位 R40-L.11d（`#guard` の字面を正とする）とした。R40.36 は R40.01b の作業木の上で続けて行い、取りまとめは二つを一回で取り込む。完了条件に、Checked* を header に書く入力を持つ既存の交換試験4件を名指しした。

## N6【中】JSON の正の向き

- **処置**: Lean の `#guard` の入力の字面を正とし、signatures.md 第3.6節の下へ写すことを R40-L.11a〜.11d の完了条件にした。Rust の試験はその字面を期待として読む。食い違ったら Rust を直す。Lean の字面が `decodeTy` と矛盾するなら止める（群 X の冒頭、checks.md 第8節）。

## N7【中】`concatenate` の合成した型

- **確かめた事実**: `exchange.rs:1638〜1664` は `concat_ty` を篩の無い `fn` の型で合成する。この型は `located_type`（1490行）を通り、`record_origins` が真のとき（区間の材料）だけ出力に付く。Lean の展開の規則 `inferSpreadFuel` は `concat` の署名を `headInfo` で表から取る（`S/CheckInfer.lean` の `inferSpreadFuel`）。したがって影響は区間の材料に限られる。
- **処置**: R40.30 の触るファイルに `exchange.rs` を足した。完了条件として、`concat` の型を Scheme から群 X の写しで出すことと、区間の読み手がこの型をどう使うかを読むことを書いた。依存する関数型（R50）を要するなら止める。見込みを 60〜90 分にした。detail.md 第7.1節に、この1件が書き出しの側の字面であるという注を足した。

## N8【中】分解の箇所の panic

- **確かめた事実**: `exchange.rs` の1401・1615・1675・1778・1861・1894行が、式の型を `let Ty::Fn(..)`・`let Ty::Con(..)` で分解する。
- **処置**: 群 X の冒頭に6か所を列挙し、R40.35b にそれらを篩の基で読む形にすることと、その試験 `export_refined_types_in_destructured_positions` を足した。R40.15 の完了条件に `desugar_export` の全件を足し、依存に R40.35a〜.35c を足した。

## N9【中】推論で不変な位置の型引数

- **処置**: checks.md 第10節に行13〜17を足した。`Reference.new` の後の `Reference.set`、Set の要素と Map の鍵へ精密な結果を入れる形で、期待は受理（今受理される形）である。行は R40.07・.08・.09・.12・.01b の完了条件に入れた。断られると分かったら、担当が止めて J-R40-11 に行を足すと書いた。標準の関数の名前と引数名は `std/Reference.bnt` の5・13行と `std/List.bnt` の36行で確かめた。

## N10〜N13

- **N10**: positions.py の冒頭に数え方の限界を書き、利用者の header の `Range.Checked*` の列を足した。走らせ直して終了0だった（results.md 第11.1節）。
- **N11**: R40.28 の触るファイルに `docs/reference/benitoite.md` の該当の節（2504・2539行）を足し、見込みを 75〜105 分にした。
- **N12**: detail.md 第4節の表に、交換の入口が標準の関数の header を `trustedFuns` として信頼する行を足した。R40.05b と R40.08 の P1 にも同じ経路を書いた。
- **N13**: detail.md 第11.3節の一行目を「再開4の処置の確認」にした。標準の宣言に篩を置く単位の依存の欄を「R40.35a〜.35c（取り込みの条件）」の書き方に揃えた。

## 起動してよい単位

detail.md 第7.3節に一覧を置いた。今すぐ起動してよい単位（判断を待たない）は次のとおり。

- Rust: R40.01a・R40.04・R40.11
- Lean: R40-L.00 → .03a → .01a1 → .01a2 → .01b → .01c、R40-L.11a、R40-L.02a

レビューの一覧にあった R40.05a・R40.06b・R40.06c・R40.06d は、依存の欄が J-R40-7・J-R40-8・J-R40-17 の回答を待つので、「判断の回答を待つ」に分けた。

## 見込み

detail.md 第11.1節を積み直した（済み・残り・判断の三欄を保った）。

| 区分 | 能動時間 |
|---|---|
| Rust の36単位 | 30時間15分〜45時間15分 |
| Lean の必須の13単位 | 9時間45分〜16時間 |
| 必ず行う分の計 | 46時間〜76時間15分 |
| 推す案の組合せ | 59時間45分〜99時間15分（.08c を含めると上端は101時間15分） |
| 全て案 A | 64時間15分〜108時間15分 |

J-R40-19 の案 C（Lean の項を広げる）は推さないので積まず、選ぶなら見込みは不明とした。


## 処置の確認への対応（2026-11-19、再開5）

[RV-R40-plan-claude](RV-R40-plan-claude.md) の末尾の「処置の確認」（条件付き可。N1・N3〜N13 は閉じた、N2 は一部）の新しい所見 C1〜C4 を全て受けた。基準は `12d8cfd1aabbbfa8505f37250ce9dfea3a3d1359`。

| 所見 | 処置 | 直した節 |
|---|---|---|
| C1【軽】R40.35a の写しは `core.schemes` も書き換える | 受ける。`exchange.rs:3486`（と演算子の3285行）の `assert_eq!` を読んで確かめた。群 X の冒頭「試験の方式」の (2) と R40.35a の完了条件を、`types.decl_types` と `core.schemes` の同じ束縛の両方を書き換える形にした。片方だけを変えて assert を外す形は置かない | [units-x.md](../r40/units-x.md) 群 X の冒頭・R40.35a |
| C2【中】J-R40-19 の規則と推す理由を Lean の定義の名前で | 受ける。束縛の型 t は Lean が計算せず書き出した型を後の文脈に使い、`closeCallResult` が決めるのは推論した型だけであることを、規則の (2) に書いた。層を残すかは `eligible`（`valueSlotsFree`）と層ごとの `retainableLayer`（`Slot.retainable`・`bindingRelationEnabled`・`ValueSlot.retainableAt`・`predFree`）で決まること、実入口が `closeValues := false`・`ordinary`・`operatorRelations := false` へ後戻りすることを、規則の (3)・(4) に書いた。推す理由は「書き出した型が優先の候補の推論した型と同じなら包含が反射で成り立つ」に改めた。R40-L.11c の読むものにこれらの名前と場所を名指しし、表の行（引数の sort と形、`eligible` が偽の形）と、後戻りの候補の中の束縛の `#guard` を足した。signatures.md 第3.6節の戻り値を、Lean の規則で落とす層（`Image::Dropped`）と写しの失敗（`MappingError`。止める）に分けた。R40.34 の (b)・(d) と R40.35b の (e) は、落ちる層の数を R40-L.11c の表から期待として書く | units-x.md 群 X の冒頭「変数の写し」・R40.34・R40.35b、[units-lean.md](../r40/units-lean.md) R40-L.11c、[judgments.md](../r40/judgments.md) J-R40-19、[signatures.md](../r40/signatures.md) 第3.6節 |
| C3【中】行18 の処理系の側を先の単位へ | 受ける。checks.md 第10節の行18 を、精密な呼び出しの結果が最初に現れる R40.02（`List.tail`・`head`）・R40.07（`List.tail(List.append(..))`）・R40.01b（`List.length`）にも、その単位の関数で書いた形で割り当てた。R40.08 の行は残した。R40-L.11c の (4) の `#guard` の入力を同じ形にそろえた | [checks.md](../r40/checks.md) 第10節、[units.md](../r40/units.md) R40.02・.07・.01b、units-lean.md R40-L.11c |
| C4【中】第7.3節と依存の欄 | 受ける。台本 [startable.py](../r40/plan-scripts/startable.py) で依存の欄から機械的に求め、第7.3節をその結果に合わせた。R40.02 は J-R40-14 と R40.06b（J-R40-8・17）の待ちへ移した。R40.15a は待ちへ移した。`List.getFront` 自体は篩を持たないが、R40.03 の非公開の組込みの仕組みを作業木へ写して使い、その篩付きの宣言が R40.06b を要するので、依存から R40.06b を外さない。R40-L.11a は J-R40-15 の案 A の単位なので待ちへ移した。R40-L.02b1・.02b2 は起動してよい側へ足した。台本は R40.17〜.19 も起動できると出した（宣言の結果は篩の無い `Boolean`）。R40.17 の依存の欄に取り込みの条件（R40.35a〜.35c）を明記し、R40.27・.28 に依存の欄（群 B〜D）を足した。結果は results.md 第12.1節 | [detail.md](../r40/detail.md) 第7.3節、units.md R40.17・.27・.28、[results.md](../r40/results.md) 第12節 |
| 見込み | C2・C3 の分として、R40-L.11c を 75〜120 分、R40.02 を 75〜120 分、R40.07 を 60〜105 分、R40.01b を 75〜105 分にした。必ず行う分は47時間〜78時間15分、推す案の組合せは60時間45分〜101時間15分になった | detail.md 第11.1節 |

起動してよい単位（確定版）は次のとおりである。

- Rust: R40.01a・R40.04・R40.11、R40.17 → R40.18・R40.19（取り込みは R40.35a〜.35c の後）
- Lean: R40-L.00 → .03a → .01a1 → .01a2 → .01b → .01c、R40-L.02a → .02b1 → .02b2


## 処置の確認（二回目）への対応（2026-11-19、再開6）

二回目の処置の確認（可）の D1〜D3 を受けた。D1 は、units.md の R40.18・.19 の依存の欄に、R40.17 の作業木の上で続けて行い B_WORK を R40.17 の作業木の枝の先頭とすることと、取り込みを R40.35a〜.35c の後に R40.17 → .18 → .19 の順にすることを書き、detail.md 第7.3節にも同じことを書いた。D2 は、detail.md 第7.3節に、Lean の二つの列は `L/StandardSafeBodies.lean`・`L/PublicNames.lean` と本体の行のファイルを共に触るので同じ担当が直列に行う、と書いた。D3 は、units-lean.md の R40-L.11c の (1) の表の行に、呼び出しでない式の型（`if`・`match` の合流の型、J-R40-5 の案 A のリテラルの型）を足し、Lean の優先の候補が推論する型と同じ型を書き出すことを書いた。
