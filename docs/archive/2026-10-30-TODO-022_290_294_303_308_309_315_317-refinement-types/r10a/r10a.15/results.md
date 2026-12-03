# R10a.15 の結果

2026-11-09。範囲パラメータを範囲の名前空間の束縛にし、範囲付きの値型の添字・範囲付きのエフェクトの引数・関数型の中・別名へ渡す位置で、宣言した範囲パラメータへ解くようにした。あわせて、範囲パラメータの名前と閉じた原子を一つの角括弧に並べる形（`File.Read[R, "/tmp/**"]`・`Scope.PathIn[R, "/data/**"]`）を構文解析で読むようにした。data・record・implement・メソッドの型パラメータに範囲パラメータを書いた形は E0473 で拒む。名前解決が通った後の型検査は、範囲パラメータをまだ扱わないので、処理系の不具合の診断で止まる。

## 1. 基準と変えたファイル

- B_WORK: `4bbaef8b6bdd5f3275e93d8f27c2c693584ad250`
- ブランチ: `m014/r10a.15`
- 追跡しているファイルの変更: 23。ほかに `testdata/names/` の新しいゴールデン 1 ケース（4 ファイル）と、この `results.md` を新規に作った。
- `git diff <B_WORK> --stat -- crates/benitoite` は 23 ファイル・674 行の追加・89 行の削除である（新しいゴールデンと `results.md` は未追跡なので含まない）。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/syntax/ast.rs` | `ScopeArgKind::Name { name, id }` を足した。名前の束縛は名前解決が決めるので、解析の段では綴りと参照のノード番号だけを持つ |
| `crates/benitoite/src/syntax/parser/scope.rs` | 範囲の角括弧の要素が大文字の名前一つだけなら `ScopeArgKind::Name` にし、ノード番号を振る |
| `crates/benitoite/src/syntax/parser/types.rs` | 角括弧の中に名前と閉じた原子が混ざるかを対応する `]` まで見る `scope_name_mixes_with_closed_atom` を足し、`parse_named` と `parse_arguments` の入口で範囲の角括弧として読む。テストを 1 件足した |
| `crates/benitoite/src/resolve/mod.rs` | `BindingKind::RangeParam { owner, index }` を足した |
| `crates/benitoite/src/resolve/walk.rs` | 範囲パラメータの束縛を作る。範囲の位置の名前を解く `range_name`・`range_type_argument` と、型引数の位置ごとに型か範囲かを選ぶ `type_arguments` を足した。R10a.08 の断りを外した |
| `crates/benitoite/src/resolve/scope.rs` | 範囲の角括弧の名前を解く `scope_names`、範囲の位置の誤りを報告する `range_argument_error`、別名の型パラメータのうち範囲の位置を返す `type_parameter_range_positions` を足した。`normalize` を、閉じた原子だけなら閉じた範囲、名前を含むなら閉じた原子を検査したうえで `None` を返す形にした |
| `crates/benitoite/src/resolve/lookup.rs` | `BindingKind` を網羅する腕に `RangeParam` を足した（`kind_label`・`kind_name`・`reject_opaque`）。`Position::Type`・`Position::Effect` では受け付けない |
| `crates/benitoite/src/resolve/checks.rs` | `BindingKind` を網羅する腕に `RangeParam` を足した |
| `crates/benitoite/src/resolve/text.rs` | `RANGE_PARAMETER`・`RANGE_PARAMETER_NAME` の 2 語 |
| `crates/benitoite/src/diag/codes.rs` | E0473 の行を足した（ほかの行は変えていない） |
| `crates/benitoite/src/typeck/decls.rs` | 範囲パラメータの既存の断りを保ち、型の位置に範囲パラメータが来たときの腕を足した |
| `crates/benitoite/src/typeck/generate.rs`・`src/typeck/interval/flow.rs`・`src/typeck/interval/identity.rs`・`src/typeck/scope/lower.rs`・`src/ir/desugar/effects.rs`・`src/ir/desugar/exprs.rs`・`examples/derive_inventory/mod.rs`・`examples/derive_inventory/schema.rs`・`tests/desugar_export/exchange.rs`・`tests/desugar_export/interval.rs` | `BindingKind` を網羅する腕だけを足した |
| `crates/benitoite/src/resolve/tests.rs` | 完了条件の単体テスト 4 件を足した |
| `crates/benitoite/skill/references/diagnostics.md` | `cargo run -p benitoite --example gen_skill` で作り直した（E0473 の 8 行の追加だけ） |

`BindingKind` を網羅する腕は、単位の行のファイルの外にも及んだ。`resolve/mod.rs` の束縛の種類は依頼が「要るなら足す」としている。`lookup.rs`・`checks.rs`・`typeck/decls.rs`・`typeck/generate.rs`・`typeck/interval/`・`typeck/scope/lower.rs`・`ir/desugar/`・`examples/derive_inventory/`・`tests/desugar_export/` は、新しい構成子のためにコンパイラが求めた腕だけを足した。`typeck/decls.rs` の腕は、範囲パラメータを型として読んだときに黙って `Unit` を返さず、処理系の不具合として断るためのものである。

## 2. R4 の構文の読み方

### 2.1 混在を範囲の角括弧として読む

`parse_named`（型の名前の後）と `parse_arguments`（`uses` のエフェクトの後）は、角括弧の先頭の字句だけで入口を選んでいた。先頭が `StringLit`・`StrStart`・`IntLit` なら範囲の角括弧、それ以外は型引数の並びである。この形では `File.Read[R, "/tmp/**"]` は先頭が `R`（`UpperIdent`）なので型引数の並びとして読まれ、2 番目の文字列で E0201 になった。

`scope_name_mixes_with_closed_atom` を足し、角括弧の中を対応する `]` まで走査して、一つの要素が大文字の名前だけであり、かつ別の要素が閉じた原子（`StringLit`・`StrStart`・`IntLit`）であるときに、範囲の角括弧として読むようにした。`parse_named` は従来の先頭の字句による判定も残している。`parse_arguments` は、先頭が型を始める字句でも混在なら範囲の角括弧へ回す。

- `File.Read[R, "/tmp/**"]`・`Scope.PathIn[R, "/data/**"]` は `ScopeArgs` の要素が `Name("R")` と `String("/tmp/**")`（または `"/data/**"`）になる。
- `File.Write["/a/**", "/b/**"]`・`Http.Connect["host", 443]` は従来どおり範囲の角括弧で、展開の規則も変えていない。
- `File.Read[R]` は閉じた原子がないので、従来どおり型引数の並びとして読む。

### 2.2 混在の群を閉じた範囲の表に置かない

混在の群の意味は「範囲パラメータの範囲と閉じた原子の範囲の和」であり、閉じた原子だけの範囲は実際より狭い。`normalize` は、群に `ScopeArgKind::Name` が一つでもあれば、閉じた原子の形だけを `closed_range` で検査し、閉じた範囲を作らずに `Ok(None)` を返す。呼び出し側（`effect_arguments`・`type_scope`）は `Ok(None)` のときに `ResolveOutput.scopes` へ何も入れない。閉じた原子は AST に残り、開いた範囲の型と IR の表現（R10a.21・.27）がそれを読む。

閉じた原子だけの群（`File.Read["/closed/**"]` など）は従来どおり閉じた範囲として表に載る。`resolve::tests::range_parameter_mixes_with_closed_atom` は、同じ関数の `uses` に閉じた群と混在の群を並べ、前者は表に載り、後者は載らないことを確かめる。混在の群でも、閉じた原子が既存の範囲の文字列として不正なら（`File.Read[R, "not a path"]`）、今までどおり E0520 を報告する。

### 2.3 `File.Read[R]` を型引数のまま読む判断

名前だけの `File.Read[R]` は、今までどおり型引数（`TypeExpr::Named`）として読む。理由は、R10a.11 で確かめたとおり、この形が既に型引数として構文解析を通り、`R` を範囲パラメータと型のどちらに解くかは名前解決が決める分担（S9）になっているためである。構文の段で範囲の角括弧に変えると、名前だけの角括弧を範囲と型のどちらにも読めなくなり、別名の型引数（`Map[K, V]` など）と同じ字面を不必要に分けることになる。範囲の位置であることは、解決先の型（`Scope.PathIn`・`Http.RequestIn`）と、範囲パラメータを宣言した別名の型パラメータの並びから決まる。

### 2.4 `ScopeArgKind::Name` の形

`ScopeArgKind::Name { name, id }` は綴りだけでなく参照のノード番号を持つ。名前解決の出力 `ResolveOutput.refs` は名前を使う箇所のノード番号を鍵にするので、角括弧の要素からも同じ表に参照を載せるにはノード番号が要る。位置は既存の `ScopeArg.span` が持つ。解析の段では名前の束縛を決めず、綴りと位置だけを残す。

## 3. 範囲の名前空間の束縛

### 3.1 束縛の種類と番号

`BindingKind::RangeParam { owner, index }` を足した。`owner` は範囲パラメータを並べた宣言のノード番号、`index` はその宣言の範囲パラメータの並び（`range R: path`）の中の位置である。型パラメータの `index`（値の型パラメータと型構成子の並び）とは別に数える。Lean の `FunDecl.rangeParams`・`AliasDecl.rangeParams` が `tparams` と別の列であることに対応する。

`type_parameters` は、`TypeParamKind::Range` のときに範囲パラメータの束縛を作り、`ctx.types` に名前を入れる。`ctx.types` は型パラメータとエフェクト変数が共有している既存の名前の表であり、範囲パラメータも同じ表に置く。ただし束縛の種類を分け、`Position::Type` と `Position::Effect` では受け付けない。範囲の位置でだけ `range_name` が `RangeParam` の束縛を引く。既存のエフェクト変数が同じ表にありながら `uses` の位置でだけ引かれるのと同じ作りである。

### 3.2 型パラメータと同名の範囲パラメータ

同じ宣言の型パラメータと範囲パラメータに同じ名前を書くと、既存の重複の検査（`seen`）が E0312 を出す。この検査は種類を問わず宣言の型パラメータの並びの綴りを見ているので、型・エフェクト・範囲の間で名前を分ける規則にはしていない。既存のエフェクト変数も同じ扱いであり、名前空間を分けるのは「引く位置」であって「同じ宣言で同じ綴りを二度宣言できること」ではない。この単位ではその既存の決まりを変えていない。

### 3.3 範囲の位置の解き方

- `range_name` は、名前の表から引いた束縛が `RangeParam` のときだけ参照の表に載せる。型パラメータ・型・値の束縛は範囲の位置では受け付けない。
- `range_type_argument` は、型引数が修飾なしの名前一つだけのときに `range_name` を呼ぶ。値引数・範囲の角括弧・入れ子の型引数を持つ式は範囲の名前として解かない。
- `type_arguments` は、名前の型の型引数を宣言の型パラメータの並びに従って位置ごとに分ける。範囲付きの値型（`scoped_type_kind` が `Path`・`Endpoint` を返す組み込みの型）は全ての引数が範囲、範囲パラメータを宣言した別名はその位置だけが範囲、それ以外は型である。
- 範囲の角括弧の中の名前は `scope_names` が解く。`normalize` は名前を除いた閉じた原子だけを検査し、名前を含む群は閉じた範囲を作らずに `None` を返す。閉じた範囲の表 `ResolveOutput.scopes` には置かない。閉じた原子は AST にそのまま残り、開いた範囲として後の単位が読む。

## 4. 使う位置

| 位置 | 形 | 解き方 |
|---|---|---|
| 範囲付きの値型の添字 | `Scope.PathIn[R]`・`Http.RequestIn[E]` | 組み込みの型の `value_kind` が範囲の種類を返すので、型引数を範囲として解く |
| 範囲付きのエフェクトの引数 | `File.Read[R]`・`File.Write[R]`・`Http.Connect[E]` | 組み込みのエフェクトの `scope_kind` が範囲の種類を返すので、型引数を範囲として解く |
| 関数型の中 | `function(path: Scope.PathIn[R]) -> Unit uses File.Read[R]` | `TypeExpr::Fn` の引数の型と `uses` を同じ規則で辿る |
| 型の別名へ渡す形 | `MyPath[R]`（別名が `range R: path` を宣言している） | 別名の宣言の型パラメータの並びで範囲の位置を調べ、その位置の実引数を範囲として解く |
| 名前と閉じた原子の混在 | `File.Read[R, "/tmp/**"]`・`Scope.PathIn[R, "/data/**"]` | 角括弧の名前を範囲として解き、閉じた原子は検査したうえで AST に残す |

種類が合わない使い方（path の `R` を `Http.Connect[R]` に書くなど）は、この単位では検査しない。名前解決は名前を範囲パラメータへ解くところまでを行い、種類の照合は型検査の単位へ送る。関数の範囲パラメータの種類の表と本体の検査は R10a.21、別名の範囲の実引数の種類は R10a.22（`RangeArguments` の `alias_range_argument_kind_mismatch_is_rejected`）が受け持つ。detail.md の R10a.21・R10a.22 の行で確かめた。

## 5. 書ける宣言と拒否の符号

範囲パラメータを書けるのは、トップレベルの関数と型の別名の宣言だけにした（R5）。`type_parameters` は、その宣言のノードが `Item::Fn` か `Item::Alias` のときだけ範囲パラメータを受け付ける。それ以外（data・record・implement・メソッド・型クラス・エフェクトの操作・外部の型）では、束縛は作るが E0473 を報告する。束縛を作るのは、同じ宣言の中の範囲の使用を解いてから拒否の診断を一つに保つためであり、受理する経路ではない。

符号は `diag/codes.rs` の名前の章（E04xx）の空き番号 E0473 を割り当てた（J-R10a-4）。理由は、範囲パラメータを置ける宣言の種類という名前と宣言の位置の誤りであり、既存の E0469〜E0472 と同じ章に置くのが自然であるため。文言と修正案は R60 で見直す。

## 6. 外した断りと残した断り

| 位置 | この単位の扱い | 根拠 |
|---|---|---|
| 名前解決の範囲パラメータ（R10a.08 の `range parameter reached name resolution`） | **外した**。範囲パラメータの束縛を作り、範囲の位置で解く | 依頼の「扱えるようにした位置で外す」 |
| 関数の宣言の範囲パラメータ | **残した**（型検査の `parameters` が処理系の不具合として断る） | 型検査はまだ範囲パラメータを扱わない。範囲の変数を型パラメータとして黙って登録しないため |
| 型の位置に来た範囲パラメータ | **残した**（`typeck/decls.rs` の腕が処理系の不具合として断る） | 範囲パラメータを型として読んで `Unit` にする経路を作らないため。名前解決が通った後に `check` が終了状態 3 で止まるのは、依頼のとおり正しい |
| 値引数を含む型・別名の値引数の適用 | **残した**（従来どおり処理系の不具合） | この単位の対象外。値を落とすと別名の意味が変わる |
| data・record の構成子の欄・定数の型など、値の名前を引く文脈の外の篩 | **残した**（従来どおり処理系の不具合） | この単位の対象外 |

## 7. Lean と照らした点

Lean は読むだけで、ビルドしていない。

- `formal/Benitoite/Release/Refinement/Surface/Syntax.lean` の `FunDecl` は `tparams`・`rangeParams`・`neffs` などを別の欄に持ち、`AliasDecl` も `tparams`・`valueParams`・`rangeParams` を別に持つ。範囲パラメータを型パラメータと別の列・別の番号で持つ本実装の束縛の作り方は、この分け方に合う。
- `Ty` の範囲付きの値型は `Ty.scoped` の範囲添字に `RangeIx.rvar i` を持ち、エフェクトの原子も範囲添字を持つ。この単位では名前を `RangeParam` の束縛へ解くところまでを行い、`RangeIx` への写しと種類の照合は型検査の単位（R10a.21・.22）に残した。
- `Surface/Aliases.lean` の `AliasDecl.expand` は型引数・範囲引数・値引数の順に置換し、`RangeAliases.lean` の `AliasDecl.expandOpen` は開いた範囲引数 `RangeArgument`（閉じた範囲、または呼出し元が宣言した同じ種類の範囲変数）を受ける。`MyPath[R]` の `R` を呼出し元の範囲パラメータへ解く形は、この `rvar` の実引数に対応する。展開そのものは R10a.22。
- `RangeAliases.lean` の `pathAlias_expandOpen_annotation` の例（`pathAlias.expandOpen [] [] [.rvar 0] = .scoped "Scope.PathIn" .path (.rvar 0)`）と、本実装の `type MyPath[range R: path] = Scope.PathIn[R]` の本体の `R` が別名自身の範囲パラメータへ解けることを照らした。
- 種類の照合は Lean の `RangeArgument` が `ks[i]? = some k` で行う。本実装はこの単位では行わず、R10a.21・.22 へ送る。

## 8. ゴールデン

`crates/benitoite/testdata/names/` に 1 ケースを置いた。群 C の完了条件の `refinement-*` の名前に合わせている。

| ケース | `.mode` | `.exit` | 内容 |
|---|---|---|---|
| `refinement-r5-range-parameter-on-data-rejected` | `check` | 2 | `data Bad[range R: path]` の `R`。E0473 |

作り方（期待のファイルは処理系を実行して作り、中身を読んで確かめた）:

1. `.bnt` と `.mode` を置いた。
2. `BENITOITE_GOLDEN_FILTER=refinement-r5-range-parameter BENITOITE_BLESS=1 cargo test -p benitoite --test golden` で `.exit` と `.diag.json` を作った。
3. `.exit` が `2`、`.diag.json` が E0473 の 1 行で、主な位置が `data Bad[range R: path]` の `R`、ラベルが `only functions and type aliases take range parameters` であることを読んで確かめた。意図（data に範囲パラメータを書いた形の拒否）どおりである。
4. 書き直さずに `cargo test -p benitoite --test golden` を通した。

## 9. テストの作成時の関門

### 9.1 `syntax::parser::types::tests::range_parameter_mixes_with_closed_atom_in_brackets`

1. 守るもの: R4 の混在の角括弧を範囲の角括弧として読み、名前と閉じた原子を要素として保持するという構文の契約（観察できる AST の形）。
2. 現実的な退行: `scope_name_mixes_with_closed_atom` が常に偽を返す、または `ScopeArgKind::Name` の分類が落ちると、`File.Read[R, "/tmp/**"]` は E0201 になり、`Scope.PathIn[R, "/data/**"]` は型引数として読まれて文字列で誤りになる。テストは失敗する。
3. 既存のテストが捕まえない理由: `range_parameter_declares_its_kind` は名前だけの `[R]` を確かめ、既存の範囲のテストは全て文字列か整数の閉じた原子だけを扱う。混在の入口を通るテストがない。
4. 本番に要する差し込み口: ない。公開の構文解析の入口と既存の `parse_source` だけで確かめる。

### 9.2 `resolve::tests::range_parameter_resolves_in_scoped_type_and_effect`

1. 守るもの: 範囲付きの値型の添字・範囲付きのエフェクトの引数・関数型の中の `R` が、宣言した範囲パラメータの束縛へ解けるという名前解決の契約（参照の表と束縛の種類）。
2. 現実的な退行: 範囲の位置を型引数として解くと E0304 になり、参照の表に載らなくなる。`Scope.PathIn` の範囲引数を型として辿る退行、`File.Read` の型引数を無視する退行でも失敗する。
3. 既存のテストが捕まえない理由: R10a.11 の構文のテストは `Scope.PathIn[R]` が読めることだけを確かめ、名前解決のテストは範囲パラメータを持たない。範囲パラメータの宣言が名前解決を通ること自体が新しい。
4. 本番に要する差し込み口: ない。`resolve_files` と公開の出力だけで確かめる。

### 9.3 `resolve::tests::range_parameter_mixes_with_closed_atom`

1. 守るもの: 混在の群で名前を範囲パラメータへ解き、閉じた原子を捨てずに残し、閉じた範囲の表には置かないという契約。混在の群のエフェクト・型のノードも名前の要素のノードも表の鍵にしない。閉じた原子だけの群は従来どおり表に載り、混在の群の閉じた原子が不正なら E0520 を報告する。
2. 現実的な退行: `normalize` が混在を丸ごと `PathPattern` にして拒む、名前だけを処理して閉じた原子を落とす、混在の群の閉じた原子だけから閉じた範囲を作って `scopes` に置く、閉じた原子の検査を飛ばす、のいずれでも失敗する。
3. 既存のテストが捕まえない理由: 構文のテストは AST の形だけを確かめ、名前解決の混在の経路を通らない。範囲の解決の既存のテストは閉じた原子だけを扱う。
4. 本番に要する差し込み口: ない。エフェクトと値型の両方の公開の出力で確かめる。

### 9.4 `resolve::tests::range_parameter_passes_to_alias`

1. 守るもの: 範囲パラメータを宣言した別名の本体の `R` が別名自身の束縛へ解け、`MyPath[R]` の実引数の `R` が呼出し元の範囲パラメータへ解けるという契約。
2. 現実的な退行: 別名の型引数を全て型として解く（E0304）、別名の実引数を別名自身の範囲パラメータへ結び付ける（`owner` の取り違え）、範囲パラメータの位置を型パラメータの位置と取り違える、のいずれでも失敗する。
3. 既存のテストが捕まえない理由: 別名の値引数のテストは値の名前を扱い、範囲パラメータを持つ別名の適用は通っていない。
4. 本番に要する差し込み口: ない。公開の参照の表と束縛の `owner` で確かめる。

### 9.5 `resolve::tests::range_parameter_is_rejected_on_data`

1. 守るもの: R5 の「範囲パラメータを書けるのは関数と型の別名だけ」という契約。data・record・implement・メソッドの型パラメータで E0473 を出し、主な位置を範囲パラメータの名前にする。
2. 現実的な退行: `type_parameters` が宣言の種類を見ずに範囲パラメータを受理すると、4 つの宣言全てで誤りが消える。診断の位置が `range` の語や宣言の名前に移っても失敗する。
3. 既存のテストが捕まえない理由: R10a.11 の構文のテストは関数と別名で範囲パラメータが読めることだけを確かめ、宣言の種類による拒否は名前解決の段で初めて決まる。
4. 本番に要する差し込み口: ない。4 つの宣言を表の形のテストの行にし、公開の診断で確かめる。

ゴールデンはテスト関数ではないが、`refinement-r5-range-parameter-on-data-rejected` が E0473 の終了状態 2 と診断の形を CLI の入口から確かめる。

## 10. 途中の検査

すべて作業ディレクトリの根で実行した。

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 成功（`Finished` dev profile、26.85 秒） |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::range_parameter_mixes_with_closed_atom_in_brackets` | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::range_parameter_resolves_in_scoped_type_and_effect` | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::range_parameter_mixes_with_closed_atom` | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::range_parameter_passes_to_alias` | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::range_parameter_is_rejected_on_data` | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib resolve::` | `53 passed; 0 failed`（1.37 秒） |
| `cargo test -p benitoite --lib syntax::` | `138 passed; 0 failed`（2.96 秒） |
| `cargo test -p benitoite --test golden` | `2 passed; 0 failed`（63.08 秒） |
| `cargo test -p benitoite --test spec_examples` | `7 passed; 0 failed`（3.63 秒） |
| `cargo test -p benitoite --test scoped_calls` | `34 passed; 0 failed`（2.77 秒） |
| `cargo test -p benitoite --test scope_annotations` | `18 passed; 0 failed`（2.71 秒） |
| `cargo run -p benitoite --example gen_skill` | 成功。`skill/references/diagnostics.md` に E0473 の 8 行が増えた。ほかの生成物と `bundle.rs` に差分は無い |
| `cargo test -p benitoite --lib diag::`（診断の表を触ったため追加） | `40 passed; 0 failed`（1.70 秒） |
| `cargo test -p benitoite --lib cli::tools::formatter`（構文の入口を触ったため追加） | `32 passed; 0 failed`（0.59 秒） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 成功（終了 0） |
| `cargo fmt --all -- --check` | 成功（終了 0） |

`git diff <B_WORK> -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` の出力は次の 8 行で、すべてテストのモジュール（`src/resolve/tests.rs` と `src/syntax/parser/types.rs` の `mod tests`）である。テストのモジュールは `clippy::expect_used` を許している。

```
+    let inner_uses = function_type.uses.as_ref().expect("expected uses");
+    let inner_args = inner_effect.args.as_ref().expect("expected range args");
+    let uses = read.uses.as_ref().expect("expected uses");
+    let args = effect.args.as_ref().expect("expected range args");
+    let uses = read.uses.as_ref().expect("expected uses");
+    let scope = effect.scope.as_deref().expect("expected scope arguments");
+    let scope = path_in.scope.as_deref().expect("expected scope arguments");
+    let uses = read.uses.as_ref().expect("expected uses");
```

## 11. 計画からのずれと申し送り

- `ScopeArgKind::Name` は綴りだけでなくノード番号を持つ。参照の表の鍵がノード番号であるため。`syntax/ast.rs` の依頼の「名前の要素を足す」の範囲で、形を詳しく決めた。
- `BindingKind::RangeParam` は signatures.md 第7節の表に無い構成子である。範囲パラメータを型パラメータと別の名前空間に置くために要ると判断した。`index` は範囲パラメータの並びの中の位置で、型パラメータの番号とは別である。
- 範囲パラメータを書ける宣言の検査を、`type_parameters` が宣言のノードから `Item::Fn`・`Item::Alias` を引いて行う。このため、data・record・implement・メソッドだけでなく、型クラス・エフェクトの操作・外部の型にも書けば E0473 になる。R5 の「関数と型の別名」に合わせた結果であり、依頼の 4 種類はテストで確かめた。
- 範囲の位置の種類の照合（path の `R` を `Http.Connect[R]` に書く形）は、この単位では行っていない。R10a.21（関数の範囲の種類の表と本体の検査）と R10a.22（別名の範囲の実引数の `RangeArguments`）へ送る。
- 混在の角括弧は、閉じた原子を検査するだけで閉じた範囲の表には置かず、閉じた原子を AST に残す。後の R10a.21・.27 が開いた範囲として読む。範囲パラメータを持つ関数の本体では型検査がまだ範囲パラメータを扱えないため、`check` では名前解決の後に処理系の不具合で止まる。
- 別名が型パラメータと範囲パラメータを両方持つときの位置ごとの実引数（`Sized[Integer, R]` など）は、`type_parameter_range_positions` で位置を分ける形にした。この単位のテストは範囲パラメータ一つ（`MyPath[R]`）だけであり、混在した別名の適用は R10a.22 の展開のテストで確かめる。
- 角括弧の中の名前と閉じた原子の混在の判定は、要素の先頭の字句だけを見る近似である。型引数として妥当でない並びに文字列が混ざる形は範囲の角括弧として読むが、どちらにせよ誤りであり、受理を広げない。エフェクトの endpoint の名前と host/port の混在（`Http.Connect[E, "host", 443]`）は `normalize` が閉じた部分を検査して開いた範囲として扱うが、この形のテストは足していない。
- `type_parameter_range_positions` は `has_type_parameters` と宣言の探索が重なる。この単位では既存の関数を変えずに足した。整理は後の単位の監査で行う。
- 設計書（02-04 の範囲引数の解決など）への反映は D10 で行う。この単位では設計書を変えていない。
- 作業末の `scripts/check.sh --level work` は指示どおり実行していない。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 4bbaef8b6bdd5f3275e93d8f27c2c693584ad250 --test golden --test spec_examples --test scoped_calls --test scope_annotations --test desugar_export`（macOS の `/usr/bin/time -l` を付けて一度。網羅の腕を足した `tests/desugar_export` を関係する統合テストに加えた） |
| 終了状態 | 0（selected checks passed。lib 1432 件成功） |
| 外側の時間・最大常駐量 | 193.19 秒・1920745472 バイト |
| ヒープの検査 | 対象外。構文解析と名前解決だけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめの点検: 最初の実装は、範囲パラメータと閉じた原子の混在の群で閉じた原子だけの範囲を閉じた範囲の表に置き、型検査が範囲を実際より狭く読む経路を作っていた。同じ実装のセッションへ処置を送り、混在の群は閉じた原子を検査するだけにして表に置かない形に直した（上の「混在の群を閉じた範囲の表に置かない」節）。処置の後、範囲パラメータを書いた関数・別名（混在の形を含む）を `check` に通し、型検査が処理系の不具合（`range parameter reached type checking`）で止まることを確かめた。

群 C のレビューへの申し送り（取りまとめ）: 混在の群の処置。`BindingKind::RangeParam` を signatures.md の表に無い構成子として足したこと。範囲パラメータを宣言した別名へ閉じた範囲を渡す形（`MyPath["/data/**"]`）は今は E0520 で断り、別名の範囲の実引数を扱う R10a.22 で受理するかを確かめること。
