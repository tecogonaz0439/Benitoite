# RV-R10a.C: R10a の群 C（名前解決）の独立レビュー

- 対象: `96ed3a9324d9e5bcf8b7484e13b53a7d5aac1074`（基準）から `959d8f3d11d287e7bcdc40606b6cfa0a4219a51e`（群 C の最後の取り込み）までの差分（単位 R10a.13〜R10a.16）
- 読んだもの: 上の差分（`src/resolve/`・`src/syntax/`・`src/typeck/`・`src/ir/desugar/`・`src/diag/codes.rs`・テストとゴールデン）、`r10a/r10a.13/`〜`r10a.16/` の results.md、`r10a/detail.md`（第2節・第4節の群 C と後の単位の行・J-R10a-4）、`r10a/signatures.md` 第7節・第8節、`u02/decisions.md`（R1・R3・R4・R5・R9(a)・R10、S5・S6・S8・S9）、`u02/candidates.md` の S5・S9、`decisions.md` の DET-L06・DET-L14、Lean の `Surface/Basic.lean`（`testerDecl`・`Program.lookupFun`）、`Surface/Theorems.lean`（`Program.WellFormed.testers`）、`Surface/Aliases.lean`（`AliasDecl.context`・`AliasDecl.WellFormed`・`AliasDecl.RangeArgs`）、`Typing.lean` の `bindParams`、`tests/desugar_export/exchange.rs` の交換名
- ビルド・テストは実行していない。以下の「確定」は読んで確定したこと、「要実行」は実行しないと確かめられないことを示す。

## 1. 決定と Lean との一致

### 中1. 別名の値引数の型から前の値引数を引ける規則は、Lean の `AliasDecl` が表さない形を受理側へ通す（申し送り (b)）

- 箇所: `src/resolve/walk.rs` の `alias_body`（値引数ごとに `names.current = Some(index)` を置いて `self.ty` を呼ぶ）
- 問題点: 名前解決は `type W(lo: Integer, hi: Integer{h | lo <= h}) = ...` の `lo` を値引数の束縛へ解き、誤りにしない。Lean の `AliasDecl.context` は `bindParams [] (a.valueParams.map Prod.snd)` であり、`bindParams` は各値引数の型を `shiftV ps.length 0` で一律にずらす（`Typing.lean`）。これは各値引数の型が値変数について閉じている（前の値引数を参照しない）ことを前提にした形であり、前の値引数を参照する型を入れると番号の意味が合わない。`AliasDecl.WellFormed` にも値引数どうしの依存を述べる欄は無く（`names`・`sorts`・`bodyWF` など）、`sorts` は値引数の型に sort を要求するだけである。u02 の S6・S7 と DET-L06 は関数の引数の規則であり、別名の値引数どうしの依存を受け付ける決定は見当たらない。
- 根拠: 確定（読んで確かめた）。R10a.14 の results.md「計画からのずれ」は「Lean の定理と矛盾するとまでは判断していない」としているが、上の `bindParams` のずらし方は依存を表せない。
- 影響: 今は型検査が `alias value parameters reached type checking` で断るので受理には至らない。R10a.22 がこの断りを外すと、Lean の展開の健全性（`AliasDecl.expandOpen_annotation`）の前提の外の別名を受理しうる。
- 修正案: 値引数の型の中では値引数を一つも引けないようにする（`alias_body` で値引数の型を解く間は `current = Some(0)` 相当にして、どの値引数への参照も E0470 にする）。依存を受け付けたいなら、Lean の `AliasDecl.context` と `WellFormed` を先に改める判断を設計者に問う（07-04 の Lean 先行）。どちらにするかを R10a.22 の前に決める。

### 中2. 範囲パラメータを宣言した別名へ閉じた範囲を渡す形（`MyPath["/data/**"]`）を受け付ける単位が無い（申し送り (f)）

- 箇所: `src/resolve/scope.rs` の `type_scope`（範囲の種類を持たない束縛に `t.scope` があれば誤りを報告する `else` の枝）、`r10a/detail.md` の R10a.22 の行
- 問題点: 名前解決は `MyPath["/data/**"]` を E0520 で断る。signatures.md 第8節「別名の範囲の実引数」と R10a.22 の行は、実引数を「閉じた範囲か、呼出し元が宣言した同じ種類の範囲パラメータ」とし、Lean の `AliasDecl.RangeArgs`（`Aliases.lean`。閉じた範囲で具体化する）もこの形を表す。ところが R10a.22 の触るファイルは `src/typeck/decls.rs` と `src/typeck/tests/refinement.rs` だけで、群 C の後に `src/resolve/` を触る単位は無い（detail.md で `src/resolve` を挙げる行は R10a.13〜.16 だけ）。名前解決が断る形を型検査の単位は受理できない。R10a.22 の完了条件のテストにも閉じた範囲を渡す例が無い。
- 根拠: 確定（`grep -n "src/resolve" r10a/detail.md` の結果と、`type_scope` の分岐）。
- 修正案: R10a.22 の触るファイルに `src/resolve/scope.rs` を加え、別名の範囲パラメータの位置の種類（`range R: path`）で閉じた原子を正規化して範囲の表に置く作業と、`alias_closed_range_argument_is_accepted` のようなテストを足す。受理しないと決めるなら、書ける形を制限する決定として設計者に問い、signatures.md 第8節を直す。

### 中3. S5・S7 の位置のうち、名前解決が処理系の不具合で断ったままの位置を受け持つ単位が無い

- 箇所: `src/resolve/walk.rs` の `ty`（`TypeExpr::Refined` で `!ctx.refinements` のときの `refined type reached name resolution`、`TypeExpr::Named` の `value arguments in a type reached name resolution`）
- 問題点: S5（u02 の決定と candidates.md）は、篩を `bind` の注釈・定数・data の構成子の欄・型引数などの型の位置に書けるとする。S6・S7 は値引数の適用（`Bounded(n)` など）を含み、detail.md 第2節の 6 は「宣言・適用・展開」を .08・.10・.14・.22 に割り当てる。群 C が名前を解くのは関数・ラムダの署名、別名の右辺、record の欄だけで、次の位置は名前解決が処理系の不具合の診断（終了状態 3）で止める。
  - `bind` の注釈・builder の注釈、定数の型、data の構成子の欄、`implement` の対象の中の篩（R10a.13 の results.md の表で「残した」）
  - 型の中の値引数の適用（`Window(n)`）。R10a.14 の依頼の範囲は別名の右辺と record の欄だけで、適用の名前解決はどの単位の行にも無い
  
  後の単位はこれらを前提にしている。R10a.22 の `alias_value_argument_is_substituted`、R10a.25 の「注釈・束縛・戻り値の Flow への義務」、detail.md 第6.5節の「篩の付いた注釈へ値を渡す」「S7 の値引数の適用で値を渡す」の受理の対照は、名前解決を通らないと作れない。
- 根拠: 確定（上の二つの断りと、detail.md の後の単位の触るファイル）。黙って捨てる経路ではない（観点 2 の意味では安全である）。
- 修正案: 群 D の前に、値引数の適用の名前解決（値引数の式を、その型を書いた位置の値の文脈で解く。署名なら前の引数だけ、本体の注釈なら局所の束縛）と、S5 の残りの位置の篩の名前解決を受け持つ単位を足す。定数と data の構成子の欄で篩を受理しないと決めるなら、処理系の不具合ではなく利用者向けの診断で断る形にし、設計者の決定として記録する。

### 軽1. 範囲パラメータを書ける宣言を、R5 より狭く top-level の関数と別名に限っている

- 箇所: `src/resolve/walk.rs` の `type_parameters`（`allow_range` を `ctx.module` のトップレベルの宣言の `Item::Fn`・`Item::Alias` で判定）、`src/diag/codes.rs` の E0473 の説明
- 問題点: R5 は「関数と型の別名（data・record には書かない）」である。実装は `implement` のメソッド・型クラスのメソッド・エフェクトの操作・外部の型も E0473 にし（R10a.15 の results.md）、E0473 の説明文は「implement, and method declarations cannot」と、決定に無い規則を利用者向けに述べる。
- 根拠: 確定（コードと決定の文面）。メソッドを「関数」に含めるかは決定の文面からは読めない。
- 修正案: 書ける形を制限する決定として設計者に問う。限るなら u02 の R5 の行に注記し、限らないなら `allow_range` の判定をメソッドへ広げる。

### 軽2. record の篩の束縛名を後の欄の名前とも照合する（E0472。申し送り (c)）

- 箇所: `src/resolve/walk.rs` の `refinement_binder`（`names.values` の全てと照合）
- 問題点: Lean の `RecordDecl` は番号で束縛し名前を持たないので、Lean 側の制約ではない。後の欄はその位置で見えない（E0471）ため、束縛名が後の欄と同じ名前でも取り違えは起きない。関数の R1（全ての引数と照合）に揃えた判断であり誤りではないが、受理を狭める実装者の判断である。
- 根拠: 確定。
- 修正案: R1 と揃える理由（後で欄の順を入れ替えたときに束縛名の意味が変わらない）を設計者に示して確認を取り、u02 の R10 の行に注記する。

### 情報1. 判定の関数（R10a.16）と Lean の平らな表との対応（申し送り (g)）

- Lean の `Program.testers` と `Program.lookupFun` は平らな `FunName` で引くが、Rust から Lean への交換（`tests/desugar_export/exchange.rs` の `fun_name`・`con_name`）は束縛の番号から `fn:<id>`・`con:<adt>:<tag>` の名前を作る。同じモジュールの二つの data が同じ名前の構成子を持つ形（`A.isCircle` と `B.isCircle`）も、交換の上では別の名前になり、平らな表で衝突しない。`Program.WellFormed.testers` の「同名の定義・取り出しの関数が無い」は交換の名前の上では常に満たされ、R9(a) の「同じモジュールの同名の関数は誤り」は表層の規則として `check_testers` が受け持つ。対応は合っている（確定）。R10a.16 の results.md の申し送りどおり、R50 の対応表で「交換名が一意であることにより `testers` の条件が満たされる」ことを明記するとよい。
- `check_testers` は同じモジュールのトップレベルの `Fn`・`BuiltinFn`・`ImplFn`・`Const`・`Op` の `isC` と照合して E0306 を出し、`(module, name)` で一度だけ報告する。構成子の名前が重なる data に判定の関数を作らない扱いは、E0309 の二重報告を避けるためで、data が既に誤りの間だけの扱いである（確定）。
- `resolve/lookup.rs` の一つの構成子の型を省く規則を、`Ctor` の子だけを数えて `children.get(&b.name)` も `Ctor` であることを確かめる形に直したのは正しい。判定の関数の名前は `is` で始まり、構成子・型の名前（大文字）と重ならない（確定）。
- 標準ライブラリの data に生成しない判断は、R9(a) の「利用者の data」の文面と合う。
- 判定の関数の公開の段階を、構成子と同じく data を親として判定する（`lookup.rs` の腕）のは、opaque な data の構成子を隠す既存の規則と揃っている。

### 情報2. 範囲パラメータの束縛の種類と混在の群（申し送り (d)・(e)）

- `BindingKind::RangeParam` は型パラメータと同じ `ctx.types` に置くが、`range_name` は種類が `RangeParam` の束縛だけを受け、`Position::Type` は `RangeParam` を含まない。範囲の位置以外で範囲パラメータを型として引くことは無い（確定）。signatures.md 第7節の表に無い構成子だが、範囲の名前空間（D17）を表す必要な追加であり、表を更新すればよい。
- `normalize` は名前を含む群で閉じた原子を検査するだけにして `Ok(None)` を返し、範囲の表に置かない。取りまとめが直させた点（閉じた原子だけを範囲として表に置くと狭く読む誤り）は直っている（確定）。

### 情報3. 別名の値引数に `LocalKind::Param` を流用した（申し送り (a)）

- `LocalKind::Param` は `shadow.rs` の `implicit_shadow` で早く戻る（E0338 を出さない）種類であり、別名の値引数の名前が外側の名前を隠しても診断しない点は関数の引数と同じになる。`check_later_value` と `refinement_binder` は束縛の番号と `TypeNames` で判定するので、種類の流用は結果に影響しない（確定）。`LocalKind::Param` のコメント（`resolve/mod.rs`）を「関数・メソッド・操作の引数と別名の値引数」に直すとよい。

## 2. 黙って弱める・捨てる経路

### 軽3. 名前解決を通った新しい形が型検査で止まることを確かめるテストが無い

- 箇所: `src/typeck/decls.rs` の `parameters`（`TypeParamKind::Range` を処理系の不具合で断る）、`ty_inner`（`TypeExpr::Refined`）、別名の値引数の二か所、`src/typeck/generate.rs` の `name`（`BindingKind::Tester`）
- 問題点: 範囲の表に載らない範囲付きの型・効果（混在の群、`File.Read[R]`、`Scope.PathIn[R]`）を型検査が `RangeIndex::TOP` として読む箇所（`typeck/decls.rs` の名前の型の `Ty::Con` と、エフェクトの `resolved.scopes.get(e.id)`）へ届かないことは、範囲パラメータの束縛が関数か別名の宣言の型パラメータにしか無く、その二つの型パラメータは必ず `Decls::parameters` を通って処理系の不具合になる（関数は `parameters(&f.type_params, ...)`、別名は全ての別名について `d.parameters(&a.type_params, ...)`）ことで保証されている。data・record・メソッドなどは名前解決の E0473 で止まる。ただし、この保証を固定するテストは無く、results.md の手での確認だけである（`grep` で `range parameter reached type checking` などの文言を照合するテストが 0 件）。R10a.21 の前に誰かが `parameters` の断りを外すと、`TOP` として黙って広く読む経路が開く。
- 根拠: 確定（コードの経路）。テストの有無は `grep` で確かめた。
- 修正案: 群 D の各単位が断りを外すまでの間、`typeck::tests` に「名前解決を通った範囲パラメータ・篩・値引数・判定の関数の各形が、型検査で処理系の不具合（終了状態 3）になる」ことを確かめるテストを一つ置くか、J-R10a-1 の仮の符号へ置き換える単位の完了条件に、範囲パラメータを持つ関数で `call_ranges` が `TOP` を含まないことの検査を加える。

### 情報4. `BindingKind` の新しい構成子の網羅の腕

- `Tester` は脱糖（`ir/desugar/exprs.rs` の三か所）と型検査（`generate.rs`・`decls.rs`）で処理系の不具合として断り、通常の関数として扱う腕は無い。`interval/flow.rs` は区間を未知とし、`interval/identity.rs` は `F::FunName` とするが、どちらも型検査が先に断るので受理に影響しない（確定）。`typeck/calls.rs`・`interval/fixed_domain.rs`・`interval/flow/range.rs`・`runtime/assert.rs` の `matches!` に `Tester` が無いのは、「通常の関数に限る」側の判定なので安全側である。
- `RangeParam`・`RefinementBinder` は値・直接の呼び出し先として脱糖が断り、型検査の `generate::name` では `instantiate` の側（既存の型パラメータと同じ扱い）に入る。名前解決の `Position::Value` に `RangeParam` は入らないので、式から範囲パラメータを引くことは無い（確定）。`RefinementBinder` は篩の述語の中だけで見え、述語は型検査の `ty_inner` が断るので、本体の式から届くことは無い。

## 3. 診断の符号

### 中4. E0469〜E0473 を型の章（E04）に置いた。名前の章は E03 である

- 箇所: `src/diag/codes.rs`（`// ---- E03: 名前、import、公開 ----` と `// ---- E04: 型 ----` の見出し。E0469〜E0473 は E04 の末尾）、`r10a/detail.md` の J-R10a-4 の案 A
- 問題点: J-R10a-4 の案 A は「構文は E02xx、名前は E04xx、型は E05xx」と書くが、`codes.rs` の章は E03 が名前、E04 が型、E05 がエフェクト・ハンドラである。J-R10a-4 の文面の誤りに従って、名前解決の拒否（篩の束縛名の同名、後の引数・欄の参照、範囲パラメータを置けない宣言）を型の章に置いた。同じ群の R10a.16 は名前の章の E0306 を使っており、群の中でも揃っていない。J-R10a-4 は「R60 で符号は変えない」とするので、直すなら今である。
- 根拠: 確定（`codes.rs` の章の見出しと detail.md の J-R10a-4）。
- 修正案: 五つの符号を E03 の空き番号へ移し（生成物の `skill/references/diagnostics.md` は `gen_skill` で作り直す）、J-R10a-4 の文面を「構文は E02xx、名前は E03xx、型は E04xx、エフェクトは E05xx」に直す。移さないと決めるなら、章の例外として J-R10a-4 に理由を書く。

### 軽4. 文言の小さな不一致

- E0469 の説明は「the parameter names of the same function」だが、ラムダと別名の値引数にも出る。E0306 は判定の関数との衝突でも「`isCircle` is defined more than once」と「first defined here」（data の名前を指す）を出し、生成した名前であることを述べない。R10a.16 の results.md が R60 へ送っているので、R60 の一覧に E0469 の説明も加える。
- 生成物 `skill/references/diagnostics.md` の差分は `codes.rs` の行と一致しており、手で直した形跡は無い（確定。生成の再実行はしていない）。

## 4. 入れ子の深さと再帰

### 軽5. ラムダの署名の後に `ctx.type_names` を戻さず `None` にする

- 箇所: `src/resolve/walk.rs` の `resolve_lambda`（`ctx.type_names = None;` と `ctx.refinements = refinements;`）
- 問題点: `refinements` は外側の値へ戻すが、`type_names` は `None` にする。関数の署名の篩の述語の中にラムダがあると、ラムダの後の述語の部分で後の引数の参照（E0470）を検査しなくなる。またラムダの本体は外側の `refinements`（署名の中なら真）を受け継ぎ、本体の注釈の篩を辿る。述語の中のラムダは R10a.17 が DET-L07 で断る予定なので、誤った受理には至らない見込みだが、診断の取りこぼしになる。
- 根拠: 確定（コード）。R10a.17 で断ることは未実装なので要実行。
- 修正案: `let saved_names = ctx.type_names.take();` で退避し、署名の後と本体の後で戻す。本体を解く間は `ctx.refinements = false` にする。

### 情報5. 再帰とループ

- 引数・値引数・record の欄の並びは `for` で下り、篩の基と述語は既存の `ty_in_list`・`expr` の再帰に乗る。述語の `and` の連なりは既存の式の辿り方に従う（確定）。
- 構文解析の `scope_name_mixes_with_closed_atom` は角括弧ごとに閉じ括弧まで字句を走査するので、型の角括弧の入れ子では入れ子の深さに比例して重なって走査する。入れ子の深さには既存の上限があるので問題にはならないが、`open` が `[` でないときは最初の `]` まで走査する点を、呼び出し側が常に `[` の位置を渡していることと合わせてコメントに書くとよい。

## 5. AGENTS.md「実装の規約」

- 処理系の本体（`tests.rs` 以外）に `unwrap`・`expect`・添字・`as` の変換は増えていない（`git diff` の追加行を `grep` で確かめた）。処理系の不具合の説明の文字列は規約どおり `text` に載せていない。利用者向けの文言は `diag::codes` と `resolve::text`（`RANGE_PARAMETER`・`RANGE_PARAMETER_NAME`）にある。
- 追加したコメントに作業 ID（R10a.xx）は無い。設計書の節は `（設計書 02-04「名前の引き方」）`・`「範囲引数の解決」` の形で引くが、これらの見出しが今の 02-04 にあるかは D10 の反映の対象であり、本レビューでは確かめていない（要確認。R10a.15 の results.md は設計書の反映を D10 へ送っている）。

## 6. テスト

### 軽6. 群 C の完了条件のうち、DET-L14 の拒否の例と受理の対照がゴールデンに無い

- 箇所: `testdata/names/refinement-*`
- 問題点: 群 C の完了条件は「DET-L06・DET-L14・R1 の拒否の例と受理の対照が `testdata/names/refinement-*` にある」である。ゴールデンは E0470（DET-L06）・E0469（R1）・E0471（R10）・E0473（R5）・E0306（R9(a)）の拒否の五つで、DET-L14（範囲パラメータは種類付き。`[R: path]` の書き忘れ・種類の無い宣言など）の例が無い。受理の対照は単体テスト（`resolve::tests` の各テストの後半）にはあるが、`check` の段では型検査が処理系の不具合で止まるので、ゴールデンには置けない。この事情を results.md か群の完了の記録に書いておくべきである。
- 修正案: DET-L14 の拒否の例（`range` の無い種類付きの宣言か、種類の無い範囲パラメータ）を一つ足すか、群 B のゴールデンで満たしているならその名前を群の記録に書く。受理の対照は単体テストで満たしたと記録する。

### 軽7. 混在の群で閉じた原子が二つ以上あると E0520（path の誤り）になる

- 箇所: `src/resolve/scope.rs` の `normalize`・`closed_range`、`src/syntax/parser/types.rs` の `expand_effect`
- 問題点: 閉じた原子だけの群（`File.Read["/a/**", "/b/**"]`）は原子ごとに展開して受理するが、名前を含む群は展開しないので、`File.Read[R, "/a/**", "/b/**"]` は `closed_range` の「path は一つ」に当たって E0520（`InvalidScope::PathPattern`）になる。endpoint で port だけを混ぜた形も path の誤りの種類で報告する。R4 は一つの閉じた原子の例だけを決めており、S9 は混在を「今の複数原子の略記の延長」と述べるので、受理を狭めているかは決定から確定できない。
- 根拠: 確定（コード）。診断の位置と文言は要実行。
- 修正案: 閉じた原子を複数許すかを R4 の補足として設計者に確かめる。許すなら `normalize` が閉じた原子を種類ごとに一つずつ検査する。許さないなら、閉じた原子が多すぎることを示す診断にする（R60 の文言の見直しに送ってよい）。

### 情報6. テストの契約と重複

- 足した単体テスト 13 件は、どれも拒否の例と受理の対照の組で、診断の符号・主な位置・補助の位置、または参照の表の束縛の種類（`RangeParam`・`Tester`・`RefinementBinder`）という観察できる契約を確かめている。`range_parameter_mixes_with_closed_atom` は範囲の表に混在の群を載せないこと（取りまとめが直させた誤りの再現）を確かめており、価値がある。
- ゴールデン 5 件は同じ拒否を単体テストと重ねて確かめるが、完了条件が求める JSON の診断の形（終了状態と位置）を固定する役割があり、重複として整理する必要は無い。読んだ 5 件の `.diag.json` は決定の意図どおりである（E0470 の主な位置は後の引数の参照 `m`、補助は `m` の宣言。E0469 の主な位置は束縛名、補助は引数。E0471 は後の欄 `high`。E0473 は data の範囲パラメータの名前。E0306 は利用者の関数の名前と data の名前）。
- `generated_tester_is_visible_with_data` は篩の外と篩の中の呼び出しが同じ束縛へ解けることを確かめ、`tester_name_collision_is_an_error` の後半（衝突しない形の解決）と一部重なる。後半の解決の確認は前者に任せて削ってよい（軽微。整理は任意）。

## 総評

条件付き可。名前解決の段の実装そのものは、篩の束縛名・前の引数・全ての引数・前の欄・範囲パラメータ・判定の関数の引き方が signatures.md 第7節と u02 の決定、Lean の表層に概ね一致する。新しい形を黙って捨てる・広く読む経路は見つからなかった。条件は次の二つである。

1. 中4（符号の章）を R60 の前に直すか例外として記録すること。
2. 中1〜中3（別名の値引数どうしの依存と Lean の差、閉じた範囲を別名へ渡す形、S5・S7 の位置の名前解決）を、群 D の該当単位（R10a.22・R10a.25）を起動する前に、計画の単位の追加か設計者の判断で処置すること。

| 重さ | 件数 |
|---|---|
| 重大 | 0 |
| 中 | 4 |
| 軽 | 7 |
| 情報 | 6 |

## 処置の確認（2026-11-09）

- 対象: `959d8f3d11d287e7bcdc40606b6cfa0a4219a51e` から `9ac7c21f7`（ブランチ `m014/r10a-c-fix`。3 コミット）までの差分、`r10a/r10a-c-fix/results.md`、`plan.md` の 2026-11-09 の二つの項、`r10a/detail.md`・`u02/decisions.md`・`r10a/method-range-params.md` の差分
- ビルド・テストは実行していない。results.md の検査の記録（lib 1436 件成功、`check.sh --level work` 終了 0）を引いて判断した。

### 所見ごとの判定

| 所見 | 判定 | 理由 |
|---|---|---|
| 中1 | 解けた | `alias_body` は値引数の型を解く間だけ `ctx.closed_value_params` に全ての値引数を置き、`check_later_value` が束縛の番号で照合して E0346 を出す。前・後・自分自身の三つをテストで確かめた。一覧は `type_names` と別の欄なので、`resolve_lambda` が `type_names` を入れ替えても残り、値引数の型の中のラムダの署名と本体の参照も捕まえる（読んで確定。ただしラムダの形のテストは無い。新規の軽N1）。本体の前に一覧を `None` に戻し、`type_names.current` は `None` なので、本体では全ての値引数が見える（既存の `alias_value_parameter_is_visible_in_body`）。照合は束縛の番号なので、ラムダの引数が値引数と同じ名前でも誤検出しない。Lean の `AliasDecl.context`（`bindParams` が値引数の型を閉じたものとしてずらす）と一致する |
| 中2 | 解けた（計画） | R10a.22 の行に `src/resolve/scope.rs`・`src/resolve/tests.rs` と `resolve::tests::alias_closed_range_argument_is_accepted` が加わり、別名の範囲パラメータの種類で正規化して範囲の表に置く作業が書かれた。起動に足りる |
| 中3 | 解けた（計画） | R10a.16a が群 C に加わり、S5 の残りの位置と S7 の適用、位置ごとの値の文脈（署名・本体の注釈・定数・data の構成子の欄）、外す断りの文言、型検査の断りのテストへ行を足すことまで書かれている。名前解決のファイルと完了条件のテストがそろっており、起動に足りる。R10a.22・R10a.25 の依存に .16a を書く必要は無い（.22 は .21 経由、群 D は群 C の後） |
| 中4 | 解けた | E0469〜E0473 を E03 の E0341〜E0345 へ移し、E0346 も E03 に置いた。旧符号はソース・テストデータ・生成物・detail.md・signatures.md に残っていない（`grep` で確かめた）。J-R10a-4 の文面も直った。生成物 `skill/references/diagnostics.md` の差分は `codes.rs` と一致する |
| 軽1 | 解けた（決定） | 設計者が R5 をメソッドと操作へ広げると決め、Lean を先に広げる計画（LMR）と処理系の 5 単位を置いた。それまで E0345 で断るのは Lean 先行の順序に合う。E0345 の説明文（implement・method は不可）は R10a.15m で直す必要がある（申し送り） |
| 軽2 | 解けた（決定） | 設計者が E0344 の今の扱いを保つと決めた |
| 軽3 | 解けた | `new_forms_stop_type_checking_with_an_internal_error` が六つの形（範囲パラメータ・混在・別名の範囲パラメータ・篩・値引数・判定の関数）で、名前解決が誤りを出さないことと、型検査の内部診断の注記を確かめる。断りを外す単位がこの行を置き換える約束も R10a.16a の行に書かれた |
| 軽4 | 解けた | R60 の行へ送った |
| 軽5 | 解けた | `resolve_lambda` は `type_names` を退避して署名の後と本体の後で戻し、本体の間は `refinements = false`、最後に外側の値へ戻す。`lambda_in_refinement_keeps_outer_parameter_scope` がラムダの後の後の引数の参照（E0342）を確かめる。ラムダの署名の中だけは外側の文脈が見えない（情報N3） |
| 軽6 | 解けた | `testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected` が `[R: path]` を E0222 と `range R: path` の修正案で断ることを固定した。符号が DET-L14 専用でない点は R60 に送られている |
| 軽7 | 解けた（決定） | 新しい `expand_effect` は先頭から一つずつ読み、文字列の直後がポートなら二要素、それ以外は一要素の原子にして全ての要素を順に覆う（`start` は常に 1 か 2 増え、`items.get(start)` が尽きるまで回るので、要素を落とさず、重ねず、止まる）。名前だけの原子は `normalize` が `Ok(None)` を返して範囲の表に載らず、閉じた原子はそれぞれ閉じた範囲として載る。形の誤った群は誤った原子を含む原子に分かれ、その原子が `closed_range` で E0520 になる（path に `[文字列, ポート]`、endpoint に文字列だけ・ポートだけ、`Invalid` の要素）ので、受理は広がらない。値型の複数の閉じた原子が E0520 のままなのは決定どおり |

### 新しい所見

#### 軽N1. E0346 のテストにラムダの署名の中の参照が無い

- 箇所: `src/resolve/tests.rs` の別名の値引数のテスト（later・earlier・self の三つ）
- 問題点: 依頼が挙げた「ラムダの署名の中を含む」形（`type W(n: Integer, m: Integer{k | (lambda(q: Integer{z | z < n}) return q end lambda)(k) = k}) = ...` のように、値引数の型の中のラムダの引数の型から値引数を引く形）は、`closed_value_params` が `type_names` と別の欄であることで捕まる（読んで確定）が、それを固定するテストが無い。後で一覧を `type_names` に統合すると、ラムダの退避で消えて黙って通る。
- 修正案: 上の形を for の表に一行足し、E0346 の主な位置が `n` になることを確かめる。

#### 軽N2. 形の誤った効果の角括弧が、原子の数だけ診断を出すようになった（要実行）

- 箇所: `src/syntax/parser/types.rs` の `expand_effect`
- 問題点: 以前は、文字列だけの列でも endpoint の組の列でもない群を一つの効果として残し、誤りを一つ報告した。新しい実装はどの群も原子に分けるので、たとえば `Http.Connect["a.example", 443, "b.example"]` や、範囲を取らない効果に角括弧を付けた形では、誤った原子ごとに E0520 などが出る。受理は広がらないが、既存の診断の件数と位置が変わりうる。既存のゴールデンは変わっていない（差分に無い）ので、件数が変わる形はテストに無いと見られる。
- 修正案: 範囲を取らない効果と、`Invalid` の要素を含む群は、以前どおり一つの効果として残す（展開は文字列・ポート・名前だけから成る群に限る）。変わった件数を許すなら、その形のテストかゴールデンを一つ置いて件数を固定する。

#### 情報N3. ラムダの署名の中では外側の引数の順序を検査しない

- `resolve_lambda` は自分の署名を解く間、外側の `type_names` を退避するので、関数の引数の型の篩の中のラムダの、その引数の型から外側の後の引数を引いても E0342 にならない。述語の中のラムダは R10a.17 が DET-L07 で断る予定なので、受理には至らない見込みである。R10a.17 の完了条件にラムダの拒否があることを確かめておけば足りる。

#### 情報N4. 処置の記録の申し送りの扱い

- results.md の申し送りのうち、範囲パラメータを持つ関数の効果の引数で E0513 も出る点は、範囲パラメータの断りを外す単位（R10a.21 か R10a.27）の依頼文に写す必要がある。今の detail.md の両単位の行には書かれていない。

### 総評（処置の確認）

可。中1〜中4 と軽1〜軽7 は全て解けた（中2・中3 は計画で、軽1・軽2・軽7 は設計者の決定で処置）。新しい所見は軽2 件・情報2 件で、どれも群 D の起動を止めるものではない。軽N1 はテストを一行足すだけ、軽N2 は R10a.16a か R60 で扱ってよい。
