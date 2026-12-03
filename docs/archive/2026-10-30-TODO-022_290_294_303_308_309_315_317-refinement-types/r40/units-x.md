# R40 の単位: 群 X（交換の書き出しの篩型）

2026-11-19。[units.md](units.md) の群 X を、再開4で units.md が 100 KB を超えたため、このファイルへ分けた。各単位の依頼文には、units.md の「共通の指示」の全文と、この節の冒頭の範囲の段落と当該の単位の節を写す。`src/` は `crates/benitoite/src/`、`std/` は `src/prelude/stdlib/`、`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` を指す（units.md と同じ）。再開5（処置の確認の C1・C2）で、変数の写しの規則を Lean の `eligible`・`retainableLayer`・`Slot.retainable`・`bindingRelationEnabled` と候補の後戻りの名前で書き直し、R40.35a の写しに `core.schemes` を足した。RV-R40.A の処置で、比較の精密な行の扱い（J-R40-21）を群 X の冒頭と R40.35b・.35c に足した。

## 群 X: 交換の書き出しの篩型（J-R40-15 の案 A。RV-R40-plan-2 の所見1、RV-R40-plan-3 の所見1）

**範囲（群 X の各単位の依頼文に全文を写す）**: R40 による標準の型・契約の変更によって、既存の交換の入力の署名（利用者と標準の宣言の header）、局所の型（式の型。let の束縛・match の照合の値・return と match の注釈・リストの型など `exchange.rs` の `node_ty`・`annotation` が出す位置）、型引数（`targs`）、組込みの表、区間の材料（`record_origins` の `Surface`）に現れる篩を扱う。実装の形は、`Surface::ty`（`tests/desugar_export/exchange.rs:961`）が全ての型の位置で `Ty::Refined` を篩型の行として出す一様な形とする。篩の出どころ（標準の宣言・別名の展開・利用者の注釈）で出力を分けない。**R50 に残すもの**: record の欄の篩の取り出しの定義（`getter_definition` の停止）と data の宣言の record 全体の篩、`Refinement.check` の値（`RefineCheck`）、依存する関数の型、外部の宣言、全 corpus の書き出し（`export_desugar_corpus`）と全比較（F-CONN）。これらは今の「版の外」の扱いと拒否の試験を保つ。篩を出力時に消す、既存の入力を単純にする、既存の試験を外す・対象外へ移す案は置かない。

**変数の写し（J-R40-19 の案 A。RV-R40-plan-claude の N2 と処置の確認の C2）**: 処理系の述語の変数は `TermVar::Bound`・`Local(BindingId)`・`ArgSlot { call, index }` の三種（`src/types/refine.rs:266`）で、呼び出しの結果型は `bind_result`（`src/typeck/calls.rs:3193`）で `ArgSlot` を持つ。Lean の項の変数は de Bruijn の `Term.var` だけである。写しの規則を Lean の定義の名前で次のとおり固定する。(1) `Bound` は型の中の束縛の番号のまま、`Local` は書き出しの文脈（`SurfaceSlot` の並び）での de Bruijn 番号に篩の束縛の深さを足した番号へ写す。(2) 束縛の型 t（`.bind _ t e rest`）は Lean が計算せず、書き出した型をそのまま後の文脈に使う（`S/CheckInfer.lean:778〜783` の `Γ.extend t`）。Lean の `closeCallResult`（同77行）が決めるのは e の推論した型 `se.type` だけで、`coerceExpr … se t` が `se.type` を t へ寄せる。そこで、呼び出しの結果型を出す位置では、書き出す型を、Lean の優先の候補（`bindingMode = related`・`closeValues = true`）の `closeCallResult` が返す型と同じにする。同じなら `coerceExpr` は最初の分岐（`rawTyEq`）で成り立つ。(3) その型は `S/CheckOuterValues.lean` の `outerValues?` で決まる。`eligible`（引数の数の一致と、基の型に引数のスロットが無いこと〔`valueSlotsFree`〕）が偽なら、`outerType` と同じく引数を参照する全ての層を落とす。真なら `closeLayers` が層ごとに `retainableLayer` で残すかを決める。`Slot.retainable` は、引数の型に sort と項があり `bindingRelationEnabled`（`L/ValueBindingRelation.lean:10`。`target` の sort は偽、data は構成子が要る）が真なら `ValueSlot.retainableAt` の位置の条件を、それ以外は層がその引数を参照しないこと（`ValueSlot.predFree`）を求める。関数の型のように sort を持たない引数を参照する層は落ちる。残す層の引数のスロットは、`bindValue` が `bindingAt?` で作る項へ置き換える。引数の式は呼び出しの `positions`（名前付きの引数の並べ替え）で引く。(4) 実入口は、優先の候補が検査に通らなければ、式やブロック全体を `closeValues := false`（`outerType` で全て落とす）、さらに `bindingMode := ordinary` で推論し直し、演算子の関係も `operatorRelations := false` で後戻りする（`inferExprCandidates`・`inferBlockCandidates`・`inferBlockExpectedCandidates`、同1083〜1170行）。書き出した t が優先の候補の閉じ方で強いと、後戻りした候補の `se.type` は t より弱く、`coerceExpr` が包含を示せないことがある。この形は R40-L.11c の `#guard` で確かめ、断られるなら、後戻りの候補の閉じ方に合わせるかを J-R40-19 の問いとして返す。この食い違いは処理系の受理を広げない（処理系の受理は書き出しに依らない）が、Lean が断る形で現れ、R40 の中では R40-L.11c の `#guard` でしか見えない。(5) 落とす層は (3) の Lean の規則で落とす層だけとする。写しの失敗（文脈に束縛が見つからない、写せない構成子）は層を落とさず、処理系の不具合として止める（signatures.md 第3.6節の戻り値で区別する）。試験は入力ごとに落ちる層の数を R40-L.11c の表から期待として書く。層を落とすのは群 X の「篩を出力時に消す案は置かない」の例外であり、根拠は「Lean の定義の上で、その位置の型がその層を持たない」ことに限る。演算子の結果の関係を基の型で読む今の例外（`exchange.rs:907〜915`）も、Lean の交換の版が演算子の関係を持たない（R50）ことを根拠とする同じ種類の例外として保つ。

**比較の精密な行（J-R40-21。RV-R40.A の所見2）**: 交換の書き出しは比較を `table::OPERATORS` の通常の名前（`%Integer.less` など。`exchange.rs` の `operators`、2297行）で出し、Lean の `Exchange/Convert.lean` の `makeOpPrim`（481行）は名前をそのまま選ぶ。`CanonicalNames.primitiveName` にも通常の比較を精密な行（`L/StandardModelSignatures.lean` の p405・p406・p408 の `%Integer.less.refined`・`%Integer.lessOrEqual.refined`・`%Integer.greaterOrEqual.refined`。provider は `StandardOperatorPrecision.table`）へ写す対応は無い（R40.05a の results.md「比較の精密な行を実際に使う条件」）。処理系は比較の結果の関係を枝の事実に使う（入れ子の正の比較の文の中の `return x` を受理する）ので、群 X が篩を交換へ出すと、その形は通常の行を選ぶ Lean の入口で断られる見込みである。扱いは J-R40-21 の回答に従う（推す案 A: R40.35b が比較を精密な行の名前で出し、R40-L.11c の (5) で局所確認する）。回答の前は、比較の枝の事実で結果の篩を示す形を R40.35c の位置の網羅の入力に使わない。

**正の向き（N6）**: Lean の側の `#guard` の入力の字面（R40-L.11a〜.11d が置き、signatures.md 第3.6節の例へ写す）を正とする。Rust の試験はその字面を期待として読む。食い違ったら Rust を直す。Lean の字面が `decodeTy`・`RefinedJson.lean` と矛盾するなら、両方の担当が止めて報告する。

**篩の無い型を前提に分解する箇所（N8）**: `exchange.rs` は式の型を `let Ty::Fn(..)`・`let Ty::Con(..)` で分解する（1401・1615・1675・1778・1861・1894行）。篩の層を持つ型がここへ来ると panic する。R40.35b はこれらの分解を篩の基で読む形にする（出力の型は変えない）。

**Checked* の型（N5）**: Lean の Checked* は record 全体の述語を持つ篩付きの data（`L/StandardSafeContracts.lean:32〜41` の `checkedIntegerType` 等）である。処理系は record の篩を `record_refinements` に置き、型には `Ty::Refined` を出さない。R40.36 は、record 全体の篩を持つ標準の data の型を、全ての型の位置で Lean と同じ篩付きの data として出す。data の宣言（`dataDecls`）は Lean の ConDecl と同じく篩を持たない。利用者の record の篩は R50 に残す（`getter_definition` の停止を保つ）。

**試験の方式（J-R40-20 の案 A。N1）**: 標準のソースは `src/prelude/mod.rs:9` の `STDLIB` に埋め込まれ、試験から差し替える口は無い。群 X の試験は、(1) `Ty`・`Pred`・`Term` を試験の中で組み立てて `exchange::named_type` 等へ渡す形（既存の `export_rejects_refined_type` と同じ）、(2) 検査済みのプログラムの公開の表（`types.decl_types`・`expr_types`・`type_args`）と脱糖の後の `core.schemes`（`core_ir::Program::schemes`）を試験の中で書き換えた写し（`exchange.rs:3486` と演算子の3285行の `assert_eq!` が二つの一致を確かめるので、同じ束縛の両方を書き換える。片方だけを変えて assert を外す形は置かない）、(3) 今の規則で型付けできる利用者の篩付きの関数の入力、で位置を網羅する。本番のコードに試験専用の口を足さない。

標準の宣言に篩を置く全ての単位は、この群の R40.35a〜.35c の取り込みの後にだけ取り込む（共通の指示14）。Lean の交換の層は篩型を既に読む（`formal/Benitoite/Exchange/Syntax.lean:70`・`110`、`Exchange/RefinedJson.lean`）ので、Lean の受け入れは R40-L.11a〜.11d の局所確認で先に確かめる（R30 の Lean L1 の D4c〜D4f の前例）。群 X の単位は J-R40-15・J-R40-19・J-R40-20 の回答の後に起動する。

### R40.34 述語と項の交換の出力と変数の写し

- **目的**: Rust の交換の書き出し（`tests/desugar_export/exchange.rs` の `Surface`）に、`src/types/refine.rs` の `Pred`・`Term` を Lean の `Benitoite.Release.Refinement.Pred` の JSON（`Exchange/RefinedJson.lean` と `Pred` の `toJson`）と同じ形で出す関数を足し、群 X の冒頭の「変数の写し」を実装する。型の出力に文脈（`SurfaceSlot` の並びと篩の束縛の深さ）を渡す。この単位では出力の関数と写しだけを置き、`Surface::ty` の `Ty::Refined` の扱いは変えない（R40.35a・.35b）。
- **触るファイル**: `tests/desugar_export/exchange.rs`（又は新しい `tests/desugar_export/refined.rs` と `mod` の一行）、`tests/desugar_export.rs`（試験）。
- **署名**: signatures.md 第3.6節。
- **完了条件**: (a) 新しい試験 `export_refinement_predicates_match_lean_json`（`Pred` の全ての構成子と、`Term` の変数以外の全ての構成子を一つずつ、`Bound` の変数で出す。期待の JSON は R40-L.11a の `#guard` の字面）。(b) 新しい試験 `export_refinement_variables_follow_lean_closing`（`Local` の束縛が文脈の de Bruijn 番号へ写る行、`retainableLayer` が真で `ArgSlot` が項へ置き換わる行、`Slot.retainable` が偽で層が落ちる行〔引数が値でない、関数の型の引数、`target` の sort、構成子の無い data〕、`eligible` が偽で全ての層が落ちる行、文脈の外の `Local` の層が落ちる行。期待の字面と、入力ごとに落ちる層の数〔0 を含む〕は R40-L.11c の `#guard` と表から書く）。(d) 写しの失敗（文脈に無い束縛を指す `Local` を試験で組み立てる）が層を落とさず止まる行。(c) 書けない構成子が出たら処理系の不具合として止める行。呼び出しの `positions`（名前付きの引数の並べ替え）を通した `ArgSlot` の行を (b) に一つ入れる。
- **起こりやすい弱め方**: 出せない構成子を `true` や空にして出す。写せない変数を持つ層を、Lean が同じ位置で保つのに落とす。
- **P1**: 交換は受理を変えない。Lean の復号と閉じ方と同じ形であることを確かめる。
- **依存**: R40-L.11a、R40-L.11c、J-R40-19・J-R40-20 の回答。
- **見込み**: 90〜135 分。
- **途中の検査**: `cargo test -p benitoite --test desugar_export -- export_refinement_`。

### R40.35a 標準の宣言の header と組込みの表の篩型

- **目的**: `named_stdlib_declarations`（`exchange.rs:3454`）と `named_builtin_tables`（`builtins.rs:323`）が出す標準の関数の宣言の型と組込みの型に現れる `Ty::Refined` を、R40.34 の述語の出力で `{"refined":{"base":…,"predicate":…}}` として書き出す。
- **触るファイル**: `tests/desugar_export/exchange.rs`・`builtins.rs`、`tests/desugar_export/named.rs`（試験）。
- **完了条件**: 群 X の冒頭の試験の方式で、検査済みのプログラムの `types.decl_types` の標準の関数（`Benitoite.List.map` と `List.head`）の Scheme と、脱糖の後の `core.schemes` の同じ束縛の Scheme の両方を signatures.md の精密な形に書き換えた写しを作り（`exchange.rs:3486` の `assert_eq!` が一致を確かめる。RV-R40-plan-claude の処置の確認の C1）（`decl_types` に項目の無い組込みは `Ty` を組み立てる）、(a) `named.rs:351` の宣言の書き出しの試験と同じ形の試験が篩付きの header を出す、(b) 新しい試験 `export_refined_stdlib_header_and_builtin`（篩付きの標準の宣言と篩付きの組込みの型が `refined` の行で出て、R40-L.11b の `#guard` の字面と同じ JSON になる）、(c) `desugar_export` の全件。
- **起こりやすい弱め方**: 標準の宣言の篩を出力時に落とす。篩付きの宣言を出力から外す。
- **P1**: 交換は受理を変えない。
- **依存**: R40.34、R40-L.11b。
- **見込み**: 45〜60 分。
- **途中の検査**: `cargo test -p benitoite --test desugar_export`。

### R40.35b 利用者の header・式の型・型引数・区間の材料の篩型

- **目的**: 群 X の範囲のとおり、`Surface::ty` を全ての型の位置で篩型を出す形にする。利用者の定義の header（`exchange.rs:2769` の `decl_types`）、式の型（`expression_ty`・`node_ty`・`annotation`）、型引数（`targs`）、区間の書き出しの材料が対象である。変数は R40.34 の写しで出す。群 X の冒頭の「篩の無い型を前提に分解する箇所」の6か所を篩の基で読む形にする。R50 に残す三つの形（record の欄の篩の取り出し、`RefineCheck`、依存する関数の型）は今の拒否を保つ。演算子の結果の関係を基の型で読む今の例外（`is_operator_refinement`、911行）は、J-R40-19 の案 A のとおり保ち、R40-L.11c の局所確認で Lean の交換の版が同じ位置に関係を持たないことを確かめて results.md に書く。
- **触るファイル**: `tests/desugar_export/exchange.rs`、`tests/desugar_export/interval.rs`（区間の材料の型の出力を変える場合）、`tests/desugar_export.rs`（試験）。
- **完了条件**: (a) `export_rejects_refined_type`（`tests/desugar_export.rs:1463`）を、利用者が篩型を書いた入力を `refined` の行で受ける試験 `export_accepts_refined_type_in_user_positions`（header・let の束縛の型・型引数の三つの位置。期待は R40-L.11c の `#guard` と同じ JSON）へ置き換える。置き換えの理由（交換が運ぶ型の範囲の変更）と、置き換える前と後の試験の名前を results.md に書く。(b) `export_rejects_dependent_function_type`（1484行）と `export_rejects_refined_record_field`（1691行）は今のまま通る。(c) `desugar_export` の全件。 (d) 新しい試験 `export_refined_types_in_destructured_positions`（6か所の分解のそれぞれに、篩の層を持つ式の型が来る入力。panic せず、出力の型は基の型の分解で今と同じ）。 (e) 層を落とす位置の入力ごとに、落ちた層の数が R40-L.11c の表の期待と一致する（`export_refined_positions_are_covered` と同じ入力を使ってよい）。 (f) J-R40-21 の案 A のとき: `operators` が、`StandardOperatorPrecision.table` に行のある比較（p405・p406・p408 などの公開名）を精密な行の名前で出す。名前の字面と、入れ子の正の比較の文の中の `return x` の入力（R40.05a の `scalar clamp`）を書き出した JSON が R40-L.11c の (5) の `#guard` の字面と同じ。表に行の無い演算子は今の名前のまま。演算子の結果の関係を基の型で読む今の例外（`is_operator_refinement`）は、精密な行で出す比較について J-R40-19 の規則（優先の候補が推論する型）に置き換え、置き換えの前と後を results.md に書く。
- **起こりやすい弱め方**: R50 に残す三つの形まで黙って版の内にする（record の篩を落として出すなど）。利用者の位置の篩を出力時に落として版の内に見せる。
- **P1**: 交換は受理を変えない。
- **依存**: R40.34、R40.35a、R40-L.11c。
- **見込み**: 90〜135 分。
- **途中の検査**: `cargo test -p benitoite --test desugar_export`。

### R40.35c 篩が現れる出力の位置の網羅（J-R40-20 の案 A）

- **目的**: 篩が現れる交換の出力の全ての位置（detail.md 第7.2節の H・S・B・E・T と区間の材料）を、群 X の冒頭の試験の方式で一度ずつ通す。標準の写しは作らない（RV-R40-plan-claude の N1。標準のソースは `STDLIB` に埋め込まれ、利用者のモジュールでは `@builtin` を宣言できず、精密な結果を通常の関数の本体で示せない形がある）。実際の標準の変更が既存の通常の交換試験に及ぼす影響は、各標準の単位の完了条件に名指しした既存の交換試験で、その単位の作業木で確かめる（共通の指示14）。
- **手順**: H・E・T と区間の材料は、今の規則で型付けできる利用者の篩付きの関数（引数の篩で受けた値を返す、比較の枝の事実で結果の篩を示す〔J-R40-21 の回答の後。案 A なら R40.35b の (f) の後に入れ、案 C なら入れずに理由を results.md に書く〕、引数を参照する結果の篩を持つ関数を局所の変数と値でない式で呼ぶ、篩付きの別名を header に書く）の入力で通す。S・B は R40.35a の表の書き換えの写しで通す。型付けできない形が出たら、その形を results.md に書き、名指しの交換試験の側（標準の単位の完了条件）へ回すことを取りまとめへ報告する。
- **触るファイル**: `tests/desugar_export.rs`（試験）、`tests/desugar_export/` の下の新しい試験用の入力。
- **完了条件**: 新しい試験 `export_refined_positions_are_covered`（H・S・B・E・T・区間の材料の各位置に一行。各行のコメントに位置と、期待の字面を写した R40-L.11b・.11c の `#guard` の名前）。名前を持つ固定の入力の全ての定義が `inScope` になる。`desugar_export` の全件。
- **起こりやすい弱め方**: 篩を持つ部分を入力から削って通す。型付けできない形を黙って行から外す（外したら results.md に書く）。
- **P1**: 交換は受理を変えない。
- **依存**: R40.35b。
- **見込み**: 45〜75 分。
- **途中の検査**: `cargo test -p benitoite --test desugar_export -- export_refined_positions_are_covered`。

### R40.36 Checked* の篩付きの data の型と corpus の部分の確認

- **目的**: R40.01b で Checked* が record の篩を持つと、処理系は篩を `record_refinements` に置き、型には `Ty::Refined` を出さない。Lean の Checked* は record 全体の述語を持つ篩付きの data（`checkedIntegerType` 等）なので、群 X の冒頭の「Checked* の型」のとおり、record 全体の篩を持つ標準の data の型を、全ての型の位置（標準と利用者の header、式の型、型引数、区間の材料）で Lean と同じ篩付きの data として出す。形は R40-L.11d の `#guard` の字面に従う（Lean の側を正とする。N6）。data の宣言（`builtins.rs` の `dataDecls`）は Lean の ConDecl（`StandardSafeFieldGap` の `ciDecl`）と同じく篩を持たない。あわせて、全 corpus の書き出しのうち、R40 で精密にする関数を参照する golden の入力（results.md 第8.1節の表の corpus の列が 1 以上の関数）から数件を選び、通常の（ignored でない）書き出しの経路で書き出して版の外が増えないことを確かめる試験を置く（全件の書き出しは F-CONN）。
- **作業木と取り込み**: R40.01b の作業木の上で続けて行い（標準の Checked* が篩を持つ状態で確かめるため）、取りまとめは R40.01b と一回で取り込む（RV-R40-plan-claude の N5）。
- **触るファイル**: `tests/desugar_export/builtins.rs`・`exchange.rs`、`tests/desugar_export.rs`（試験）。
- **完了条件**: 新しい試験 `export_checked_records_match_lean_types`（`Range.minimum` の標準の header の引数、`batch4/checked-lists.bnt` の `lengthSummary` の利用者の header の引数、`Range.checkInteger` の `Ok` の値の let の束縛の型、Checked* を型引数に持つ式の四つの位置で、R40-L.11d の `#guard` の字面と同じ型）と `export_corpus_sample_with_refined_stdlib`（選んだ golden の入力の書き出しで、標準の宣言の `outside` が空）。利用者の header に Checked* を書く入力を持つ既存の交換試験 `batch3::export_batch4_checked_lists`・`batch3::export_batch3_range`・`export_interval_identity`・`export_interval_manifest`（`interval/range.bnt`・`rangeCall.bnt`・`rangeValue.bnt`・`vm-range.bnt`。results.md 第11.1節）。`desugar_export` の全件。
- **起こりやすい弱め方**: record の篩を型から黙って落としたまま出す（Lean の型と食い違う）。標準の header だけを篩付きにして、利用者の位置を篩無しで出す。
- **P1**: 交換は受理を変えない。
- **依存**: R40.01b（同じ作業木）、R40.35a〜.35c、R40-L.11d。
- **見込み**: 60〜90 分。
- **途中の検査**: `cargo test -p benitoite --test desugar_export`。
