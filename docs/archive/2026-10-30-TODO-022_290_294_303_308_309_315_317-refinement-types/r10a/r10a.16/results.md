# 生成判定関数の束縛（r10a.16）の結果

## 基準

- 作業ブランチ: `m014/r10a.16`
- 基準のコミット（B_WORK）: `eae7cbb966f8daf55726c5a38062190a32bbc6ea`

## 変えたファイル

判定の関数の生成と名前解決の本体:

- `crates/benitoite/src/resolve/mod.rs`
- `crates/benitoite/src/resolve/collect.rs`
- `crates/benitoite/src/resolve/lookup.rs`（下の「計画からのずれ」を参照）
- `crates/benitoite/src/resolve/checks.rs`（網羅の腕だけ）
- `crates/benitoite/src/resolve/tests.rs`
- `crates/benitoite/testdata/names/refinement-r9a-tester-name-collision.bnt`
- `crates/benitoite/testdata/names/refinement-r9a-tester-name-collision.mode`
- `crates/benitoite/testdata/names/refinement-r9a-tester-name-collision.exit`
- `crates/benitoite/testdata/names/refinement-r9a-tester-name-collision.diag.json`

`BindingKind::Tester` を足したための網羅の腕（腕だけ）:

- `crates/benitoite/src/ir/desugar/effects.rs`
- `crates/benitoite/src/ir/desugar/exprs.rs`
- `crates/benitoite/src/typeck/decls.rs`
- `crates/benitoite/src/typeck/generate.rs`
- `crates/benitoite/src/typeck/interval/flow.rs`
- `crates/benitoite/src/typeck/interval/identity.rs`
- `crates/benitoite/src/typeck/scope/lower.rs`
- `crates/benitoite/examples/derive_inventory/mod.rs`
- `crates/benitoite/examples/derive_inventory/schema.rs`
- `crates/benitoite/tests/desugar_export/exchange.rs`
- `crates/benitoite/tests/desugar_export/interval.rs`

`src/diag/codes.rs` は変えていない（符号は既存の E0306 を使った）。

## 判定の関数の名前と束縛の作り方

利用者の data（`ModuleKind::Entry`・`User`・`Package`）の構成子 `C` ごとに、data の束縛の中の名前 `isC` に `BindingKind::Tester { constructor }` の束縛を作る。`constructor` はその構成子の `Ctor` 束縛の番号である。名前は data の名前で修飾して引き（`Shape.isCircle`）、篩の外と篩の述語の中の同じ呼び出しは同じ束縛へ解ける。

作り方は record の欄（取り出しの関数）に合わせた。

- 束縛は包む型の `members` に子として置く。`Shape.Circle` と同じく、型の名前を左に書いた経路で引く。
- 公開の段階と `@deprecated` は包む data から受け継ぐ。
- ソースに名前を書かないので、宣言のノードは持たず、`DeclSite::Table` とし、名前の位置は持たない。
- 構成子の名前が重なっている data には作らない。その data は構成子の重なりの E0309 で既に誤りであり、判定の関数の名前も重なって同じ誤りを二度報告することになるためである。

## 引く順と衝突の検査

Lean の `Program.lookupFun` の順（通常の定義 → 取り出しの関数 → 判定の関数）は、処理系では修飾された経路で実現している。`D.isC` は data `D` の子の表に入り、通常の定義はモジュールのトップレベルの表、取り出しの関数は record の子の表に入る。三つが同じ綴りで競合するのは、判定の関数の名前 `isC` が同じモジュールの関数の名前空間の名前と同じ場合だけである。この場合を誤りにするので、引く順が結果を変える場面は残らない。

衝突の検査は `collect` の最後に行う。同じモジュールのトップレベルに、判定の関数の名前 `isC` と同じ名前の関数・定数・エフェクトの操作があれば、E0306（関数の名前空間の重なり）で報告する。主な位置は利用者が書いた宣言の名前、補助の位置は data の名前である。

取り出しの関数との衝突は、追加の拒否を置いていない。判定の関数は `D.isC`、取り出しの関数は `R.f` と、それぞれ包む型の名前で修飾して引く。両者が同じ綴りになるには同じモジュールで record と data が同じ名前を占めることになり、トップレベルの名前の重なり（E0305）が先に拒む。data と record が同じ名前を持つことはできないので、この衝突は受理の経路に現れない。

## 使った符号と理由

E0306（`` `{name}` is defined more than once ``）を使った。理由は次のとおり。

- 実際の診断の表では、名前の章は E03xx であり、E04xx は型の章である（`docs/design/02-impl/02-10-diagnostics.md`「診断コード」と `crates/benitoite/src/diag/codes.rs` の区切りのコメント）。J-R10a-4 の「名前は E04xx」は、この表の区分と一致しない。
- E0306 は、関数と同じ名前空間の名前（関数・定数・エフェクトの操作）の重なりに使う符号である。生成する判定の関数は関数であり、同じモジュールの関数と同じ名前を持てないので、この符号の意味に合う。
- 新しい符号を割り当てる必要はなかった。E0306 の説明（「関数・定数・エフェクトの操作が一つの名前空間を共有する」）は、この拒否の理由をそのまま述べている。文言を生成の関数に合わせて詳しくするのは R60 の仕事である。

ゴールデンでは、E0306 の主な位置が `isCircle`、補助の位置が `Shape` になることを確かめた。

## 標準の data の扱い

標準ライブラリの data（`Option`・`Result` など）には判定の関数を生成しない。理由は二つある。

- R9(a) が生成の対象とするのは「利用者の data」である。
- 標準ライブラリの `Option` は `isSome`・`isNone`、`Result` は `isOk`・`isError` をトップレベルの関数として既に宣言している。生成すると `Option.isSome` などの名前が既存の関数と同じ関数の名前空間に入り、E0306 の衝突になる。標準ライブラリのソースをすべて解決する既存のテストも通らなくなる。

生成の対象は `ModuleKind::Entry`・`User`・`Package` のモジュールの data とした。

## 腕の振り分け

`BindingKind::Tester` が来たときの意味を、位置ごとに次のように決めた。

| 位置 | 腕 | 理由 |
|---|---|---|
| `resolve::lookup` の `Position::accepts`（値） | 値として受ける | 判定の関数は関数の値である |
| `resolve::lookup` の `kind_label`・`kind_name` | 値の名前 | 診断の種類の表示 |
| `resolve::lookup` の `reject_opaque` | 構成子の data を親として扱う | 判定の関数は構成子の名前を明かすので、公開でない data の内部表現を見せない |
| `resolve::lookup` の `final_name` | 構成子だけを数える | 下の「計画からのずれ」を参照 |
| `resolve::checks` の `declaration_kind` | 関数 | 契約の公開性の検査で来ても関数として扱う |
| `ir::desugar::exprs` の `name_expr`・`direct_name`・`prepare`・`finish_list` | 処理系の不具合 | 判定の関数の値・呼び出しの脱糖はまだない。通常の関数として黙って扱わない |
| `ir::desugar::effects` の `std_ctor` | 処理系の不具合 | 標準の構成子ではない |
| `typeck::decls` の型の名前 | 処理系の不具合の診断 | 名前解決が型の位置で受け付けないので、来たら不具合 |
| `typeck::generate` の `name` | 処理系の不具合の診断 | 判定の関数の型付けはまだない。通常の関数として黙って型付けない |
| `typeck::interval::identity` | `F::FunName` | 判定の関数は型クラスの制約を持たない関数の値であり、出現の形は通常の関数名と同じ |
| `typeck::interval::flow` | 数の区間は未知 | 判定の関数は値として関数であり、数の区間を持たない。本体はまだ脱糖しない |
| `typeck::scope::lower` | `Argument::Other` | 定数でも局所でもない |
| `derive_inventory`・`desugar_export` のテスト補助 | 関数、または来ない種類 | 開発用の書き出しとテストの補助。判定の関数は宣言のノードを持たない |

型検査は判定の関数をまだ扱わない。篩の外で `Shape.isCircle(v)` を呼ぶプログラムは名前解決を通り、型検査で「generated tester reached type checking」の処理系の不具合の診断（終了状態 3）で止まることを、CLI で確かめた。これは意図した途中の状態である。

## Lean と照らした点

- `Surface/Basic.lean` の `testerDecl` は、構成子 `c` の data の型引数と同じ数の値の型引数を持ち、引数 `value: D[T…]`、結果 `Boolean{testerPred c}`、エフェクトなしの宣言を作る。R10a.16 は束縛と名前だけを作り、宣言の型は R10a.24、本体は R10a.29 が作る。
- `testerPred c` は結果（番号 0）が true であることと引数（番号 1）の構成子が `c` であることの同値を表す。この単位では述語への写しは作らない。
- `Program.lookupFun` は通常の定義、取り出しの関数、判定の関数の順に引く。整形式 `Program.WellFormed.testers` は、判定の関数の名前が同じモジュールの定義・取り出しの関数と重ならないことを要求する。処理系はこの要求を衝突の検査で表し、引く順が結果を変える場面を残さない。
- Lean の `ConName` は `Shape.Circle` の形で data の名前を含む。処理系の `Tester` の `constructor` は構成子の束縛を指し、data はその束縛から辿れる。名前の綴りは `D.isC` とした。
- `Program.WellFormed.testers` の取り出しの関数の条件は、処理系では修飾名が同じにならないため受理の経路に現れない（上の「引く順と衝突の検査」）。

## ゴールデンの作り方

`crates/benitoite/testdata/names/refinement-r9a-tester-name-collision.bnt` に、data `Shape` の構成子 `Circle` と、同じモジュールの `function isCircle` を書いた。`.mode` は `check` とした。

期待の `.exit` と `.diag.json` は、処理系を実行して作った。`BENITOITE_GOLDEN_FILTER=refinement-r9a-tester-name-collision BENITOITE_BLESS=1 cargo test -p benitoite --test golden` で作り、その後に中身を読んで、E0306 の主な位置が `isCircle`、補助の位置が `Shape` であり、終了状態が 2 であることを確かめた。作った後に `BENITOITE_BLESS` なしの同じ絞り込みと、全件のゴールデンでも通ることを確かめた。

## 途中の検査

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 成功（20.84 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::generated_tester_is_visible_with_data` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::tester_name_collision_is_an_error` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib resolve::` | 55 passed、0 failed（1.30 秒） |
| `cargo test -p benitoite --lib typeck::` | 227 passed、0 failed、1 ignored（39.29 秒） |
| `cargo test -p benitoite --test golden --test spec_examples --test declarations --test desugar_export` | declarations 33 passed、desugar_export 49 passed、golden 2 passed、spec_examples 7 passed。失敗 0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 成功 |
| `cargo fmt --all -- --check` | 成功（`cargo fmt --all` の後に再実行） |

`git diff eae7cbb966f8daf55726c5a38062190a32bbc6ea -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` の一致は、すべて `crates/benitoite/src/resolve/tests.rs` のテストのモジュールの中の `.unwrap()`・`.expect()` であった。テストの失敗を panic で表すための許可の範囲にある。本番のコードに一致はない。

## test-audit の作成時の関門

### `resolve::tests::generated_tester_is_visible_with_data`

1. 守る振る舞い: 利用者の data の各構成子に `D.isC` の `BindingKind::Tester { constructor }` の束縛ができ、篩の外と篩の述語の中の呼び出しが同じ束縛へ解けること。data の名前による修飾と、`constructor` がその構成子を指すことも確かめる。判定の関数の束縛の数を 2 と数えるので、prelude の data にまで生成する退行も失敗にする。
2. 現実的な退行: 生成を落とす、名前を `is` の後に構成子の名前を続ける形から変える、data の子の表でなくモジュールのトップレベルに置く、篩の述語の中の名前を解かない、別の構成子の束縛を指す、といった退行で失敗する。
3. 既存のテストが捕まえない理由: これまで利用者の data の構成子の判定の関数の束縛は存在しなかった。名前解決のゴールデンにも例がなく、既存のテストは構成子・欄・関数の束縛だけを見ている。名前解決の段の公開の出力（`refs` と `bindings`）で確かめるのが持ち主の境界である。
4. 本番のコードに差し込み口を要するか: 要さない。`ResolveOutput` の既存の `bindings` と `refs` だけを読む。

### `resolve::tests::tester_name_collision_is_an_error`

1. 守る振る舞い: 判定の関数と同じ名前の通常の定義が同じモジュールにあると、E0306 で誤りになり、衝突しない名前は通り、判定の関数の呼び出しはそのまま解けること。
2. 現実的な退行: 衝突の検査を落とす、別のモジュールの名前まで拒む、衝突しない名前まで拒む、符号を変える、主な位置と補助の位置を取り違える、といった退行で失敗する。
3. 既存のテストが捕まえない理由: 生成する判定の関数の名前の衝突は新しい拒否であり、既存の重なりのテストは利用者が書いた宣言どうしの重なりだけを見ている。E0306 の既存のテストも、生成の名前を対象にしていない。
4. 本番のコードに差し込み口を要するか: 要さない。利用者が書いた関数の名前の位置と、data の名前の位置を読むだけである。

## 計画からのずれと申し送り

- `crates/benitoite/src/resolve/lookup.rs` の `final_name` を、構成子だけを数える形に直した。判定の関数を data の子の表に置くと、一つの構成子が型と同じ名前を持つ型（`Token` の `Token` など）を修飾なしで構成子として読む既存の規則が、子の数の検査で崩れた。この規則を保つには、子の数を数えるときに判定の関数を除く必要がある。単元の「触るファイル」は `collect.rs`・`mod.rs`・`text.rs`・`tests.rs` だったので、この変更は計画の外である。`resolve::tests::opaque_representation_is_private_to_its_declaring_module` の退行を直すための最小の変更であり、`lookup.rs` の他の変更は腕だけである。
- 構成子の名前が重なっている data には判定の関数を作らない。既存の `resolve::tests::declaration_collisions_and_parameter_names` が、同じ誤りを E0309 で二度報告しないことを要求したためである。data が誤りである間だけの扱いで、正しい data の生成には影響しない。
- 標準ライブラリの data には生成しない判断をした。理由は上の「標準の data の扱い」にある。R40 で標準ライブラリに判定の関数を足すときは、この判断を見直す必要がある。
- E0306 の文言は、生成した判定の関数が原因であることをまだ述べない。R60 で、生成の名前であることと data の名前を示す文言・注記を検討する。符号は変えない。
- 型検査と脱糖は判定の関数をまだ扱わない。篩の外で呼ぶプログラムは型検査で処理系の不具合の診断（終了状態 3）になり、これは意図した途中の状態である。型と本体は R10a.29 が作る。
- 取り出しの関数との衝突の拒否は、処理系の名前の引き方では受理の経路に現れないため、ゴールデンとテストを置いていない。Lean の整形式の条件は、修飾名が同じにならないことから満たされる。R50 の Lean との対応表で、この条件の扱いを確かめる。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base eae7cbb966f8daf55726c5a38062190a32bbc6ea --test golden --test spec_examples --test declarations --test desugar_export`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed。lib 1434 件成功） |
| 外側の時間・最大常駐量 | 204.16 秒・1799307264 バイト |
| ヒープの検査 | 対象外。名前解決と網羅の腕だけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめの点検: 型検査（`typeck/generate.rs`・`typeck/decls.rs`）と脱糖（`ir/desugar/exprs.rs` の三つの腕）は、判定の関数を処理系の不具合として断り、通常の関数として黙って型付け・脱糖する経路は無い。数の区間の流れ（`typeck/interval/flow.rs`）は判定の関数を区間の未知な関数として扱うが、同じプログラムは型検査が先に断るので受理を広げない。

群 C のレビューへの申し送り（取りまとめ）: 判定の関数は data の子（`Shape.isCircle`）に置き、衝突は同じモジュールの修飾なしの `isCircle` と照合する。Lean の `Program.testers` は平らな名前であり、同じモジュールの二つの data が同じ名前の構成子を持つ形との対応を確かめること。`resolve/lookup.rs` の一つの構成子の型を省く規則を、構成子だけで数えるように直したこと（単位の行の外のファイル）。
