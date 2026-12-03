# R10a.18 述語の写しと判定の名前の表

## 1. 基準と変えたファイル

- 基準のコミット: `5084a016475be89bb579514dc2d3459197b07ceb`（B_WORK）
- ブランチ: `m014/r10a.18`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/refine_lower.rs` | `predicate` と述語の写し、比較・論理・`true`/`false`、S4・R9(a)・R9(b)・R11 の名前の表、理由付きの診断。`TermNames` に `SortCtx` を要求 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 完了条件の三つのテスト。長い `and` の合成 AST と、比較・判定の呼び出しの行 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a.18/results.md` | 本書（新規） |

`crates/benitoite/src/diag/codes.rs` と `crates/benitoite/skill/references/diagnostics.md` は変えていない。新しい符号は要らず、理由は E0469 の `{reason}` で分けた。`gen_skill` を実行し、生成物に差が無いことを確かめた。

型検査への接続はしていない。`TypeExpr::Refined` と値引数の適用の今の断りは変えていない。`refine_lower.rs` の先頭の `expect(dead_code)` は残した。

## 2. 写す形と写し先

### 2.1 比較と論理

| 受ける形 | 写し先 | 備考 |
|---|---|---|
| `=`（両辺が整数） | `Pred::Eq` | |
| `<>`（両辺が整数） | `Pred::Not(Box::new(Pred::Eq(..)))` | `!=` は Benitoite の演算子ではないため `<>` を使う |
| `<`（両辺が整数） | `Pred::Lt` | |
| `<=`（両辺が整数） | `Pred::Le` | |
| `>`（両辺が整数） | `Pred::Lt(右, 左)` | 左右を入れ替える |
| `>=`（両辺が整数） | `Pred::Le(右, 左)` | 左右を入れ替える |
| 比較 6 種（両辺が整数でない） | `Pred::Compare { sort, op, left, right }` | `sort` は左辺の sort。左辺が `Integer` で右辺が違うときは右辺の sort にして、sort の不一致を sort の検査で報告できるようにする |
| `and` | `Pred::And` | 同じ演算子の連なりは明示の積み重ねで葉まで下り、左から順に積む |
| `or` | `Pred::Or` | 同上 |
| `not` | `Pred::Not` | |
| `true`・`false` | `Pred::True`・`Pred::False` | |

整数の比較に `Compare` を使わないのは、Lean の `Pred` が整数に `Compare` を持たず、`Comparison.Allowed` が整数を許さないためである。`>`・`>=`・`<>` は Lean の `Pred` の形（`lt`・`le`・`not eq`）に合わせて左右を入れ替える。

### 2.2 S4 の名前の表

| 受ける名前 | 写し先 | Lean・決定 |
|---|---|---|
| `Float.isNaN`・`Float.isFinite`・`Float.isInfinite`・`Float.isPositiveInfinity`・`Float.isNegativeInfinity`・`Float.isPositiveZero`・`Float.isNegativeZero` | `FloatClass { width: Binary64, class, value }`（`isInfinite` は二つの `FloatClass` の `Or`） | `floatClassesOf`・`floatWidthOf`・`floatClassAny` |
| `Float32.` の同じ七つ | `FloatClass { width: Binary32, class, value }` | 同上 |
| `String.charactersIn(text:, minimum:, maximum:)`（端が文字リテラル） | `CharactersIn { text, lo, hi }` | `predicateOfCall` の `String.charactersIn` |
| Decimal の表現可能性 | 表層の名前を設けない | S4 は「利用者は書かない。処理系が正常結果の事実として内部で使う」とする。この単位では呼び出しからの写しを作らない |

Float の分類の名前は `apiOfName` の `Float.isNaN` などの綴りに合わせた。`Float.isNan` ではなく `Float.isNaN` である。`isInfinite` は正の無限と負の無限の `Or` にする。

### 2.3 R9(a) 生成した構成子の判定

| 受ける形 | 写し先 | 備考 |
|---|---|---|
| `Shape.isCircle(v)`（`BindingKind::Tester { constructor }`） | `ConstructorIs { value, constructor }` | 引数は一つ。引数を項へ写す |
| 表に無い呼び出し | E0469（`a function call`） | |

### 2.4 R9(b) 範囲への所属

| 受ける形 | 写し先 | 備考 |
|---|---|---|
| `Scope.pathMatches(pattern: "<リテラル>", path: p)` | `Member { kind: Path, value: p, range: Range::Path(PathPattern) }` | pattern は文字列リテラルだけ。`PathPattern::parse` で正規化する |
| `Scope.hostMatches(pattern: "<リテラル>", host: h)` | `Member { kind: Host, value: h, range: Range::Host(HostPattern) }` | pattern は文字列リテラルだけ。`HostPattern::parse` で正規化する |
| pattern がリテラルでない | E0469（`the pattern of this predicate must be a string literal`） | |
| pattern を正規化できない | E0469（`the pattern cannot be normalized to a closed absolute pattern`） | 相対形の拒否の詳しい理由は R10a.19 で見直す |

範囲の正規化は既存の `types::scope` の `PathPattern::parse`・`HostPattern::parse` を使う。相対形はこの段階ではこれらの解析の失敗として E0469 になり、R10a.19 が相対形専用の拒否に置き換える。

### 2.5 R11 公開の射影の欄

R10a.17 の欄の取得の写し（`Term::Field` の入れ子）をそのまま使う。比較の両辺や measure の引数に欄の項を置ける。欄は `FieldRef.result` の sort を持ち、比較の形の選択に使う。欄の経路は measure の入れ子ではない。

### 2.6 引数の形

- 一引数の呼び出し（Float の分類・構成子の判定）は、位置指定でも名前付きでも受ける。
- 二つ以上の引数（`charactersIn`・`pathMatches`・`hostMatches`）は、標準の引数名（`text`・`minimum`・`maximum`、`pattern`・`path`、`pattern`・`host`）の名前付きだけを受ける。順序は問わない。
- 個数・名前・重複・穴が合わないときは E0469（`the arguments of this predicate do not match its contract`）にする。
- `charactersIn` の端が文字リテラルでないときは E0469（`the bounds of this predicate must be character literals`）にする。

## 3. 断る形と符号

新しい符号は足していない。R10a.17 の E0469 に理由を足し、E0470（measure の入れ子）はそのまま使う。

| 断る形 | 符号 | 理由（`{reason}`） |
|---|---|---|
| 表に無い関数の呼び出し | E0469 | `a function call` |
| 引数の個数・名前・重複・穴が合わない | E0469 | `the arguments of this predicate do not match its contract` |
| `charactersIn` の端が文字リテラルでない | E0469 | `the bounds of this predicate must be character literals` |
| `pathMatches`・`hostMatches` の pattern が文字列リテラルでない | E0469 | `the pattern of this predicate must be a string literal` |
| pattern を正規化できない | E0469 | `the pattern cannot be normalized to a closed absolute pattern` |
| 述語の位置の値（真偽値でないリテラル・名前・算術・`Unit` など） | E0469 | `a value that is not a predicate` |
| `if`・`match`・ラムダ | E0469 | R10a.17 と同じ理由 |
| 表に無い measure の呼び出しを述語として使う | E0469 | `a function call` |
| measure の引数が変数でも欄の連鎖でもない | E0470 | R10a.17 と同じ |

`not` の対象が述語でないときは、その対象の写しの誤りをそのまま返す。`and`・`or` の葉が述語でないときも同じである。

## 4. 名前の表を Lean と照らした結果

- `floatClassesOf` の七つの名前（`isNaN`・`isFinite`・`isInfinite`・`isPositiveInfinity`・`isNegativeInfinity`・`isPositiveZero`・`isNegativeZero`）と、`floatWidthOf` の `Float`・`Float32` を、一つの表 `float_classes_of(module, name)` にした。二つの幅で 14 行であり、`isInfinite` だけが二つの類の和になる。テストの表が全 14 行を確かめる。
- `predicateOfCall` の `String.charactersIn` は、対象・下端・上端の三つの引数を持ち、端が文字リテラルのときだけ `CharactersIn` にする。Lean の `identifyCore` が括弧を除くのと同じく、端の括弧は外して読む。
- `predicateOfCall` の生成した構成子の判定は、`BindingKind::Tester { constructor }` から構成子を引く。Lean の `testerDecl` の結果型（`testerPred`）は R10a.24 で作る。
- `Scope.pathMatches`・`Scope.hostMatches` は Lean の `PredicateCalls.apiOfName` の綴りに対応させ、`PredicateRows.Entry.predicate` と同じ `Member` にする。範囲は閉じた絶対形の `PathPattern`・`HostPattern` だけを持つ。
- R11 の欄は Lean の `fieldTermOf` の `Term.field` と同じく `Term::Field` にする。欄を measure として読む形は、measure の引数に欄の連鎖を置く形で受ける。
- Decimal の表現可能性は S4 のとおり利用者に綴りを設けない。処理系が正常結果の事実として内部で作る。

## 5. 長い `+` の連なりの確かめ

### 5.1 構文解析の深さ

`syntax/parser/exprs.rs` の `continue_bp` は、一つの二項演算の連なりを読むたびに `height = child(height).max(p.deepest)` とし、`p.enter(height)` を呼ぶ。`enter` は `MAX_DEPTH = 1000` を超えると E0208 で打ち切る。したがって、`+` の長い連なりも `and` の長い連なりも、ソースからは 1000 個程度の演算子までしか作れない。

一時的なテストで、50,000 個の `+` を持つ篩のソースを `modules::memfs::load_files` に通し、E0208 が出ることを確かめた（テストは残していない）。`and` を 3,000 個並べたソースも E0208 になった。

### 5.2 項の導出の実装

一時的なテストで `Term::Add` の連なりを直接作り、`Drop` の深さを測った。

| 深さ | スタック | 結果 |
|---:|---|---|
| 10,000 | テストのスレッド（2 MiB） | 通る |
| 20,000 | テストのスレッド（2 MiB） | スタックが溢れる |
| 100,000 | 16 MiB | 通る |
| 200,000 | 16 MiB | スタックが溢れる |

ソースから作れる `Term::Add` の深さは演算子の上限から 1000 未満であり、2 MiB のテストのスレッドでも 10,000 項まで通る。したがって、`Term` の導出の `Clone`・`Drop`・`PartialEq`・`Hash`・`Debug` を手書きに変える必要はない。signatures.md の「導出する」も変えない。長い `+` のテストは、構文解析が長さを抑えるため足していない。

### 5.3 長い `and` の写し

ソースの `and` の連なりは 1000 個未満に限られるので、テストの表では 900 個（`gc-stress` では 400 個）を使う。写しのループが数千項でも再帰しないことは、`Expr::Binary` の `and` を直接 3,000 個（`gc-stress` では 500 個）組んだ AST を `predicate` に渡して確かめた。`Pred` の `PartialEq` と `Drop` は群 A の手書きの実装であり、3,000 項の比較と解放が通る。

## 6. 途中の検査

すべてリポジトリの根で実行した。

### 6.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0（`Finished dev profile`）。

### 6.2 完了条件の三つのテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::comparison_and_logic_are_lowered
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::float_class_names_map_one_to_one
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::path_matches_literal_absolute_pattern_maps_to_member
```

出力:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1470 filtered out; finished in 0.06s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1470 filtered out; finished in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1470 filtered out; finished in 0.02s
```

`gc-stress` の構成でも、長い連なりを持つ `comparison_and_logic_are_lowered` を一度実行した。

```text
cargo test -p benitoite --lib --features gc-stress -- --exact typeck::tests::refinement::comparison_and_logic_are_lowered
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1470 filtered out; finished in 0.05s
```

### 6.3 関係するテストのまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 236 passed; 0 failed; 1 ignored; 0 measured; 1234 filtered out; finished in 38.00s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1412 filtered out; finished in 1.11s
test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 1411 filtered out; finished in 1.31s
```

参考として、lib の全件も実行した。

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1449 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 93.67s
```

### 6.4 ゴールデンテストと仕様の例

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 61.36s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.51s
```

### 6.5 生成物

```text
cargo run -p benitoite --example gen_skill
```

終了 0。診断の表を変えていないので、`crates/benitoite/skill/references/diagnostics.md` に差は無い。`git status --short` でも生成物の変更は無い。

### 6.6 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 6.7 禁止した書き方の確認

```text
git diff 5084a016475be89bb579514dc2d3459197b07ceb -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力:

```text
+            range: Range::Path(PathPattern::parse("/data/**").unwrap()),
+            range: Range::Host(HostPattern::parse("example.com").unwrap()),
```

どちらも `crates/benitoite/src/typeck/tests/refinement.rs` のテストのモジュールの中であり、テストの期待値を組み立てるための `unwrap` である。テストのモジュールの外には無い。

## 7. test-audit の作成時の関門

### 7.1 `comparison_and_logic_are_lowered`

1. 観察可能な振る舞い・不変条件・独立した契約: 比較 6 種・`and`・`or`・`not`・`true`・`false` が期待の `Pred` へ写り、同じ演算子の長い連なりが再帰せずに写ること。あわせて、S4 の `String.charactersIn`・Float の分類、R9(a) の構成子の判定、R11 の欄の比較が表の行として写ること。
2. 現実的な退行: 整数の `>`・`>=`・`<>` の左右の入れ替えを落とす、非整数の比較を `Compare` でなく `Eq`/`Le`/`Lt` にする、`and`/`or` の順序を逆にする、同じ演算子の連なりを再帰で下りる、表の名前を取り違える、のいずれかで失敗する。
3. 既存のテストがその失敗を捕まえない理由: 述語を `Pred` へ写す関数がこれまで無く、比較・論理・判定の呼び出しの写しを確かめるテストが無かった。長い連なりは、ソースの構文解析が `MAX_DEPTH` で抑えるため、AST を直接組む部分で確かめる。
4. 本番のコードが必要としない差し込み口: 要さない。テストは構文解析と名前解決の公開の入口、および `typeck::tests` から `refine_lower::predicate` を呼ぶ。`String.charactersIn`・`Scope.path*Matches` は標準にまだ宣言が無いので、利用者の所に同じ名前の関数を置き、テストで `ResolveOutput.stdlib_names` に標準の完全名として載せる。これは本番の差し込み口ではなく、外部の標準宣言の欠けをテストで補う準備である。

### 7.2 `float_class_names_map_one_to_one`

1. 契約: Float・Float32 の七つの分類の名前が、Lean の `floatClassesOf`・`floatWidthOf` と同じ幅と類の列へ一対一に写る。表に無い名前は写らない。
2. 退行: 名前の綴り（`isNaN` と `isNan`）、幅（`Float` と `Float32`）、`isInfinite` の二つの類の和、を変えると失敗する。
3. 既存のテストがその失敗を捕まえない理由: 分類の名前の表はこの単位で初めて作った。標準にまだ関数が無い名前もあり、ソースの呼び出しだけでは全 14 行を確かめられない。
4. 差し込み口: 要さない。表の関数 `float_classes_of` を `pub(crate)` にしてテストから直接呼ぶ。本番のコードはこの関数を述語の写しで使う。

### 7.3 `path_matches_literal_absolute_pattern_maps_to_member`

1. 契約: `Scope.pathMatches` のリテラルの絶対 pattern が `Member { kind: Path, .. }` へ写り、`Scope.hostMatches` も `Member { kind: Host, .. }` へ写る。pattern がリテラルでない形は理由付きの E0469 になる。
2. 退行: pattern をリテラルでなくても受ける、`path` と `host` の種類を取り違える、`PathPattern`・`HostPattern` の正規化を飛ばす、のいずれかで失敗する。
3. 既存のテストがその失敗を捕まえない理由: 範囲への所属を述語へ写す関数がこれまで無く、`Scope.pathMatches`・`Scope.hostMatches` は標準にまだ宣言が無い。
4. 差し込み口: 要さない。テストは利用者の所に同じ名前の関数を置き、`ResolveOutput.stdlib_names` に標準の完全名として載せる。本番のコードは解決済みの標準宣言の完全名だけを読む。

## 8. 計画からのずれと申し送り

1. **`src/diag/codes.rs` を変えていない。** 比較・論理・判定の呼び出しの拒否は、R10a.17 の E0469 の理由の引数で分けた。新しい符号を足すと同じ「篩に書けない述語」に複数の符号ができるためである。`gen_skill` の生成物にも差は無い。
2. **`src/typeck/text.rs` を変えていない。** 理由の文字列は `refine_lower.rs` の子の `text` モジュールに続けて置いた。R10a.17 の判断と同じである。
3. **`TermNames` に `SortCtx` を要求するようにした。** 比較の形（`Eq`/`Le`/`Lt` と `Compare`）を選ぶには、変数の sort が要る。`TermNames` は型を写す側が実装するので、R10a.20 は束縛の sort も返すようにする。signatures.md の型・関数は変えていない。
4. **標準にまだ無い判定の関数を、テストで標準の名前へ対応づけた。** `String.charactersIn`・`Scope.pathMatches`・`Scope.hostMatches` は標準ライブラリのソースにまだ宣言が無い。本番のコードは `resolved.stdlib_names` の完全名だけを読むので、R40 が関数を足すまでは、これらの呼び出しは名前解決で断られる。テストは利用者の所に同じ名前の関数を置き、`stdlib_names` に標準の完全名として載せて、写しと引数の形だけを確かめる。
5. **`DecimalRepresented` の表層の名前を設けていない。** S4 が「利用者は書かない。処理系が正常結果の事実として内部で使う」とするためである。R10b 以降で内部の事実として作る。
6. **相対形の pattern は、いまは `PathPattern::parse`・`HostPattern::parse` の失敗として E0469 になる。** R10a.19 が相対形専用の拒否に置き換える。閉じた絶対形だけを `Range::Path`・`Range::Host` に置く。
7. **整数の `>`・`>=`・`<>` の写し方を決めた。** `Lt`/`Le` の左右を入れ替え、`<>` は `Not(Eq)` にする。非整数は `Compare` にし、両辺の sort が違うときは左辺が `Integer` なら右辺の sort を使って、R10a.19 の sort の検査が不一致を報告できるようにした。
8. **長い `+` のテストは足していない。** `continue_bp` が二項演算の連なりを `MAX_DEPTH` で抑えるため、ソースから 1000 個程度より長い `+` は作れない。直接 `Term::Add` を作る一時的なテストで 10,000 項が 2 MiB のスタックで通り、100,000 項が 16 MiB で通ることを確かめた。ソースから作れる深さでは `Term` の導出の実装で足りる。テストは残していない。
9. **長い `and` のテストは、ソースの 900 項と、合成した AST の 3,000 項の二つで確かめた。** ソースは `MAX_DEPTH` のため 3,000 項を作れない。合成 AST は写しのループだけを確かめる。
10. **`refine_lower.rs` の先頭の `expect(dead_code)` は残した。** R10a.20 が写しを型検査へ繋いだときに外れる。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 5084a016475be89bb579514dc2d3459197b07ceb --test golden --test spec_examples`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 172.85 秒・1814380544 バイト |
| ヒープの検査 | 対象外 |

取りまとめの点検: 写せない述語を真にして受ける腕や、表に無い名前を別の判定に読み替える腕は無い。長い `+` の連なりは構文解析の入れ子の上限（E0208）で抑えられることを担当が確かめた。標準ライブラリの `String.charactersIn`・`Scope.pathMatches`・`Scope.hostMatches` の宣言は `r10a/detail.md` 第2.2節で R10a の外（後の段）に残してある。
