# R10a.17 述語の項の写し

## 1. 基準と変えたファイル

- 基準のコミット: `529c25247449547274023da81c6b859d0eda81c3`（B_WORK）
- ブランチ: `m014/r10a.17`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/refine_lower.rs` | 新規。篩の述語の式を `Term` へ写す `term` と `TermNames`、リテラルの幅の検査、measure・欄の解決、理由付きの診断 |
| `crates/benitoite/src/typeck/mod.rs` | `mod refine_lower;` の一行 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 新規。完了条件の五つのテスト |
| `crates/benitoite/src/typeck/tests.rs` | `mod refinement;` の一行 |
| `crates/benitoite/src/diag/codes.rs` | E0469・E0470 の行だけ |
| `crates/benitoite/skill/references/diagnostics.md` | `gen_skill` の生成物（E0469・E0470 の 15 行） |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a.17/results.md` | 本書（新規） |

`crates/benitoite/src/typeck/text.rs` は変えていない。理由は第7節に書く。

型検査の今の断り（`TypeExpr::Refined` と値引数の適用を `internal_diagnostic` にする箇所）は変えていない。写した項はまだ型検査のどこにも繋いでいない。

## 2. 受ける形と写し先

`term(resolved, names, expr)` は、名前解決の出力と、束縛を `TermVar` に対応づける `TermNames` を受ける。`TermNames` は値の名前を `TermVar` へ、欄の名前を `FieldRef` へ写す。番号は写す側が決める（第4節）。

| 受ける形 | 写し先 | 備考 |
|---|---|---|
| 篩の束縛名・関数の引数・その位置で見える値の名前 | `Term::Var(TermVar::Bound / Local / ArgSlot)` | どの `TermVar` にするかは呼ぶ側の `TermNames` が決める。解決済みの束縛が値でないときは内部診断 |
| 整数（接尾辞なし・`Integer`） | `Term::Integer(i128)` | 符号付き 64 ビットの範囲を E0408 で検査する |
| 整数（`s8`・`s16`・`s32`・`u8`・`u16`・`u32`・`u64`） | `Term::Integer(i128)` | 接尾辞の幅を E0447（`u8` は E0446）で検査する |
| 直接付いた単項 `-` と整数リテラル | `Term::Integer`（符号を畳む） | 下端ちょうど（`-128s8`、`-9223372036854775808`）を通す |
| 文字 | `Term::Character` | |
| `Float`・`Float32` | `Term::Float64(u64)`・`Term::Float32(u32)` | ビット列で持つ。無限大になるリテラルは E0409・E0448 |
| `Decimal` | `Term::Decimal { coefficient, scale }` | `Decimal::parse_literal` を使う。E0420・E0421 |
| `Boolean`・`Unit`・文字列 | `Term::Boolean`・`Term::Unit`・`Term::String` | |
| `+`・`-` | `Term::Add`・`Term::Add(l, Term::Neg(r))` | 整数リテラルの負号は `Integer(-n)` に畳む。`+`・`-` の連なりは明示の積み重ねで下りる |
| 単項 `-`（リテラル以外） | `Term::Neg` | 整数・浮動小数点数・十進のリテラルは符号を値へ畳む |
| 片方が整数リテラルの `*` | `Term::Scale(i128, Term)` | 両方がリテラルでも受ける（`Scale(c, Integer(d))`） |
| measure の一引数の呼び出し（`String.byteLength`・`String.characterCount`・`List.length`・`Bytes.length`・`Map.size`・`Set.size`・`Character.toInteger`） | `Term::Measure(Measure, Term)` | 引数は変数か公開の射影の欄の連鎖だけ（第3節） |
| 欄の取得 `Inner.value(Outer.inner(r))` の形 | `Term::Field` の入れ子 | 経路の各欄を `FieldRef` とし、内側から外側へ `Term::Field` を重ねる。measure の入れ子ではない |

負号を字句へ畳むのは、括弧を挟まずリテラルに直接付いた `-` だけである。`-128s8` は通るが、`-(128s8)` は内側の `128s8` を先に幅で検査するので E0447 になる。減算 `v - 128s8` も右辺の `128s8` を先に検査するので E0447 になる。既存の式の型検査がリテラルを書かれた幅で検査する振る舞いに合わせた。

measure の名前は、import の別名を含む解決済みの標準宣言の束縛で判定する。`resolved.stdlib_names` の完全名から `Measure` を引き、呼び出しの名前の束縛と照合する。

`Pred`（比較・論理・Float の分類・文字の範囲・所属・構成子の判定）はこの単位では作らない。比較・論理・判定の名前の表は次の単位で作る。

## 3. 断る形と符号

### 3.1 符号の分け方

- 篩の項として使えない式は、一つの符号 E0469 にまとめ、`{reason}` の引数で理由を区別する。
- measure の引数が変数でも欄の連鎖でもない場合は、別の符号 E0470 にする。
- 整数の幅の外・幅の負号・浮動小数点数の大きさ・十進の小数の表現は、既存の符号（E0408・E0446・E0447・E0405・E0409・E0448・E0420・E0421）を使う。

この分け方にした理由:

- 既存の `E0457`・`E0458`・`E0459`・`E0460` は、同じ「この位置では使えない」型の誤りを一つの符号と `{reason}` で分けている。E0469 もその書き方に揃える。
- 完了条件のテストの名前が `div_in_refinement_is_rejected_with_reason` であり、理由を引数で区別する形が求められている。
- 理由ごとに符号を分けると、R60 の文言の見直しで符号ごとの期待を作り直すことになり、利用者にとっては同じ「篩に書けない式」を何度も別の符号で読むことになる。
- E0470 だけは分ける。DET-L31 は「measure の引数の形」という別の制限であり、式そのものが項の形を持たないという E0469 の理由とは、利用者が直す場所が違う。
- 幅の外の整数は、式・定数の型検査が既に同じリテラルの形に同じ符号を使っている。新しい符号を足すと同じ条件に二つの符号ができるため、既存の符号を再利用する。

### 3.2 断る形の表

| 断る形 | 符号 | 理由（`{reason}`） |
|---|---|---|
| `div` | E0469 | ``the operator `div` `` |
| `mod` | E0469 | ``the operator `mod` `` |
| `/` | E0469 | ``the operator `/` `` |
| 変数どうしの `*`（どちらも整数リテラルでない） | E0469 | ``the operator `*` `` |
| 一般の関数の呼び出し | E0469 | `a function call` |
| 関数値をそのまま値として使う | E0469 | `a function value` |
| 欄・measure を呼ばずに値として使う | E0469 | `a field or measure used as a value` |
| 定数を値として使う（写す側が変数へ置かない場合） | E0469 | `a constant` |
| `if` | E0469 | ``an `if` expression`` |
| `match` | E0469 | ``a `match` expression`` |
| ラムダ | E0469 | `a lambda` |
| `not`・`and`・`or` を項として使う | E0469 | `a logical connective` |
| 比較を項として使う | E0469 | `a comparison` |
| その他の式（補間・リスト・record・パイプ・`return`・`try`・ブロック・`lazy`・`with`・`handle`・`resume`・構文の誤り） | E0469 | `this expression` |
| 欄・measure の呼び出しの引数が一つでない | E0469 | `a call to a field or measure takes one argument` |
| measure の引数が変数でも欄の連鎖でもない（入れ子の measure・関数呼び出し・リテラル・演算） | E0470 | ラベル `not a variable or a field` |
| 接尾辞なし・`Integer` の整数が符号付き 64 ビットの外 | E0408 | 既存の「`Integer` の範囲」 |
| `u8`（`Byte`）の整数が 0〜255 の外 | E0446 | 既存の「`Byte` の範囲」 |
| `s8`・`s16`・`s32`・`u16`・`u32`・`u64` の整数が幅の外 | E0447 | 既存の「`{ty}` の範囲」 |
| 符号なしの幅の整数に直接付いた `-` | E0405 | 既存の「`-` を適用できない」 |
| `Float`・`Float32` が無限大になる | E0409・E0448 | 既存の文言 |
| `Decimal` の桁数・範囲の外 | E0420・E0421 | 既存の文言 |

E0469 の主な位置は、断った式の位置である。E0470 の主な位置は measure の引数の位置である。幅の符号の主な位置は、整数リテラルの位置である。

## 4. 番号の付け方の確かめ

写しの関数自身は番号を決めない。`TermNames::variable` が返す `TermVar` をそのまま項に入れる。番号は signatures.md 第2.1節の「値の束縛の深さ」で、呼ぶ側が付ける。

テストでは `function f(x: Integer, n: Integer, r: Outer, q: Integer{v | v = …})` の `q` の型の篩の中で、次の対応を `TermNames` に渡している。

| 名前 | 位置 | 番号 |
|---|---|---|
| 篩の束縛名 `v` | `q` の型の篩の中 | `Bound(0)` |
| 引数 `r` | `q` の直前の引数 | `Bound(1)` |
| 引数 `n` | `q` の二つ前 | `Bound(2)` |
| 引数 `x` | `q` の三つ前 | `Bound(3)` |

`linear_terms_are_lowered` の `v`・`x`・`n`・`r` の行がこの対応を確かめている。結果型の篩（すべての引数が見える位置）と入れ子の篩の番号は、この単位では作らない。R10a.20 が型を写すときに呼ぶ側で付ける。

## 5. Lean と照らした点

- Lean の `Term`（`formal/Benitoite/Release/Refinement/TermSyntax.lean`）は `var`・`integer`・`character`・`float64`・`float32`・`decimal`・`boolean`・`unitValue`・`string`・`listValue`・`bytesValue`・`mapValue`・`setValue`・`dataValue`・`targetValue`・`field`・`measure`・`add`・`neg`・`scale` を持つ。この単位が作るのは、このうち変数・リテラル・`field`・`measure`・`add`・`neg`・`scale` である。リスト・対応・集合・データ・対象の値は、S3 の項の形に無いので作らない。
- Lean の `Measure`（`ScopeSyntax.lean`）は `stringBytes`・`stringCharacters`・`listLength`・`bytesLength`・`mapSize`・`setSize`・`characterCode` の七つである。Rust の `Measure` と同じ組であり、表層の名前は標準ライブラリの既存の関数名（`String.byteLength`・`String.characterCount`・`List.length`・`Bytes.length`・`Map.size`・`Set.size`・`Character.toInteger`）に対応させた。
- `Surface/Basic.lean` の `accessorMeasure` は、list・bytes・map・set の欄に measure を対応させる。`Surface/Predicates.lean` の `fieldTermOf` は、公開の射影の欄を `Term.field` と `FieldRef` で返す。この単位の欄の呼び出しの写しは、`fieldTermOf` と同じく `FieldRef` を持つ `Term::Field` にした。
- Lean の `FieldLink.route` は欄の経路を `List FieldRef` で持ち、`routeTerm` はそれを `Term.field` の入れ子にする。`Inner.value(Outer.inner(r))` を `Term::Field(value, Term::Field(inner, r))` にする形はこれと同じであり、measure の入れ子ではない。
- Lean の `Term` に減算の構成子は無い。`a - b` は `add a (neg b)` に当たる。直接付いた負号は、表層の `negInteger8`・`negInteger16`・`negInteger32`・`negInt`・`negFloat`・`negFloat32`・`negDecimal` と同じく、値の側で符号を畳む。
- `Surface/Predicates.lean` の `predicateOfCall`（Float の分類・`String.charactersIn`・生成した構成子の判定）と、`Pred` の比較・論理・所属は、この単位の範囲外である。次の R10a.18・R10a.19 で作る。
- Lean の `Predicates.lean` の注記と `RefinementBinderOk` は、束縛名が同じ宣言の引数名と同名にできないことを定める。これは名前解決（群 C）が既に検査しており、この単位では受け取った解決済みの名前を写すだけにした。

## 6. 途中の検査

すべてリポジトリの根で実行した。

### 6.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0（`Finished dev profile`）。

### 6.2 完了条件の五つのテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::linear_terms_are_lowered
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::constant_outside_width_is_rejected
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::div_in_refinement_is_rejected_with_reason
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::nested_measure_is_rejected
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::projection_route_is_not_a_nested_measure
```

各行の出力に次があった。

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1467 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1467 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1467 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1467 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1467 filtered out; finished in 0.03s
```

### 6.3 関係するテストのまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

結果:

```text
test result: ok. 233 passed; 0 failed; 1 ignored; 0 measured; 1234 filtered out; finished in 38.23s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1409 filtered out; finished in 1.12s
test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 1408 filtered out; finished in 1.33s
```

参考として、lib の全件も実行した。

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1446 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 87.95s
```

### 6.4 ゴールデンテストと仕様の例

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
```

結果:

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 58.71s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.54s
```

### 6.5 生成物

```text
cargo run -p benitoite --example gen_skill
```

終了 0。`crates/benitoite/skill/references/diagnostics.md` に E0469・E0470 の 15 行が加わった。他の生成物に差は無かった（`git status --short` で `src/cli/tools/skill/bundle.rs` は変更なし）。

### 6.6 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。fmt の差は `cargo fmt --all` で直した後に確かめ直した。

### 6.7 禁止した書き方の確認

```text
git diff 529c25247449547274023da81c6b859d0eda81c3 -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力なし（grep の終了状態 1）。追加した行に `unwrap`・`expect`・`as` の数値変換は無い。

## 7. 計画からのずれと申し送り

1. **`src/typeck/text.rs` を変えていない。** 理由の文字列は `refine_lower.rs` の中の `text` 子モジュールに置いた。この単位では写しを型検査へ繋がないため、`typeck/text.rs` に置くと lib のビルドで未使用になり、`build.warnings` の拒否に当たる。R10a.18 が写しを繋ぐときに、`typeck/text.rs` へ移すか、このままにするかを決めてほしい。
2. **`refine_lower.rs` の先頭に `#![cfg_attr(not(test), expect(dead_code, reason = "..."))]` を置いた。** この単位は写しを型検査へ繋がない一方、クレートは未使用の警告を拒否する。AGENTS.md の「`#[allow]` を書いてよい箇所」の表に無い lint の抑止なので、受け入れるか、別の扱い（写しを繋ぐ単位までモジュールを置かない、など）を指示してほしい。test のビルドでは期待を外しているので、テストから届かない補助関数が増えれば警告になる。また、写しを型検査へ繋いだ時点で期待が外れるので、この行を消し忘れるとビルドが失敗する。
3. **幅の検査は、リテラルの接尾辞の幅で行った。** `types/refine::Sort` は整数の幅を持たず、signatures.md の形を変えないため、`Integer8{x | x < 200}` のような「位置の基の型の幅」はこの単位では検査していない。R10a.19 の sort の検査で、基の型の幅を別に渡す必要があるなら、`Sort` ではなく呼ぶ側の文脈に幅を足す設計の確認が要る。
4. **`Character.toInteger` を `Measure::CharacterCode` の表層の名前とした。** Lean の `Measure` には `characterCode` があるが、表層の名前の対応表は今回読んだ範囲では見つからなかった。R10a.18 で Lean の名前の表を足すときに、別の名前（`Character.code` など）が決まっていれば差し替える。
5. **record の `FieldRef.constructor` は、record の宣言の束縛にした。** 型検査の `Item::Record` は `CtorDef.binding` に record の束縛を置いている。R10a.20 が `FieldRef` を作るときも同じにする。
6. **`+` の連なりの写しはループで下りるが、作る `Term::Add` は長さの分だけ深い。** 後で `Term` を再帰で辿る処理（`shift`・`bind`・`sort` など）に長い `+` の連なりを渡すと、そこで深さが積み重なる。R10a.20 以降で長い `+` を扱うなら、項の側の辿り方も明示の積み重ねにするかを決める必要がある。
7. **ヒープ・gc-stress・長いテストは対象外。** 足したテストはどれも小さく、1 件 0.03 秒以下である。`runtime/heap`・`vm`・`builtins/iface.rs` を変えていない。
8. **型検査への接続は無い。** `TypeExpr::Refined` と値引数の適用の今の断りは変えていない。R10a.20 が `ty` の `TypeExpr::Refined` で `term` を呼び、`TermNames` を実装する。

## 8. test-audit の作成時の関門

### 8.1 `linear_terms_are_lowered`

1. 観察可能な振る舞い・不変条件・独立した契約: 篩の項に書ける形（束縛名・引数・全幅の整数・文字・Float・Float32・Decimal・Boolean・Unit・文字列・加算・減算・単項負号・片方がリテラルの積・measure・欄の経路）が、期待の `Term` へ写ること。番号の対応も含む。
2. 現実的な退行: ある形を落とす、整数の符号を畳み忘れる、欄の経路の順を逆にする、番号を一つずらす、measure の引数の欄を平らにする、のいずれかで失敗する。
3. 既存のテストが捕まえない理由: これまで篩の項を `Term` へ写す関数が無く、写しの契約を確かめるテストが無かった。この契約の主となるテストをこの表の形の一つに置く。
4. 本番のコードが必要としない差し込み口: 要さない。テストは構文解析と名前解決の公開の入口だけを使い、`typeck::tests` から `refine_lower::term` を呼ぶ。

### 8.2 `constant_outside_width_is_rejected`

1. 契約: 各幅の整数の定数が、その幅の外で誤りになり、上端・下端ちょうどで通る。
2. 退行: 幅の検査を落とす、端点を一つ外す、符号を幅の検査の前に落とす、のいずれかで失敗する。
3. 既存のテストが捕まえない理由: 式・定数のリテラルの幅は既存の型検査が確かめているが、篩の述語の中のリテラルは別の経路であり、この経路のテストが無かった。
4. 差し込み口: 要さない。

### 8.3 `div_in_refinement_is_rejected_with_reason`

1. 契約: `div`・`mod`・`/`・変数どうしの `*`・一般の呼び出し・`if`・`match`・ラムダが E0469 で拒否され、理由の引数がそれぞれ区別できる。
2. 退行: いずれかの形を黙って受ける、理由を一つの文に潰す、別の符号にする、のいずれかで失敗する。
3. 既存のテストが捕まえない理由: 篩の述語は型検査がまだ断っており、述語の中の式の拒否を確かめるテストが無かった。
4. 差し込み口: 要さない。

### 8.4 `nested_measure_is_rejected`

1. 契約: measure の引数に入れ子の measure・関数呼び出し・演算を書くと E0470 になる（DET-L31）。
2. 退行: 入れ子の measure を項の入れ子として受ける、一般の呼び出しを E0469 にして理由を混ぜる、のいずれかで失敗する。
3. 既存のテストが捕まえない理由: measure の引数の制限はこの単位で初めて実装した。Lean の `predicateOfCall` の例は項の形だけを定めており、表層の引数の制限を確かめていない。
4. 差し込み口: 要さない。

### 8.5 `projection_route_is_not_a_nested_measure`

1. 契約: 公開の射影の欄の連鎖が `Term::Field` の入れ子に写り、measure の入れ子として拒否されない。measure の引数に欄の連鎖を書く形も通る。
2. 退行: 欄の連鎖を入れ子の measure と誤る、経路を一つの欄に平らにする、引数の欄を落とす、のいずれかで失敗する。
3. 既存のテストが捕まえない理由: 欄の取得は名前解決と型検査にテストがあるが、篩の項への写しの経路のテストが無かった。
4. 差し込み口: 要さない。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 529c25247449547274023da81c6b859d0eda81c3 --test golden --test spec_examples`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed。lib 1446 件成功。source_rules は `expect(dead_code)` を断らなかった） |
| 外側の時間・最大常駐量 | 170.59 秒・1918976000 バイト |
| ヒープの検査 | 対象外 |

取りまとめの判断（設計者の指示「推奨の方法で進めて」に従う。設計者の見直しの対象）:
- 符号 E0469・E0470 の再利用を受け入れた。群 C の処置で E0469〜E0473 を名前の章の E0341〜E0345 へ移して空いた番号で、公開していない。新旧の対応は `r10a-c-fix/results.md` にある。
- `refine_lower.rs` の先頭の `#![cfg_attr(not(test), expect(dead_code, ...))]` を、写しを型検査へ繋ぐまでの暫定として受け入れた。AGENTS.md「`#[allow]` を書いてよい箇所」の表に無い。`expect` なので、R10a.20 で写しを繋ぐと期待が外れてビルドが失敗し、消し忘れが残らない。R10a.20 の完了条件に、この属性を消すことを加えた（`r10a/detail.md`）。
- 理由の文字列を `refine_lower.rs` の子の `text` モジュールに置く形を受け入れた（AGENTS.md「文言」の「それぞれのモジュールの `text` という子のモジュール」に合う）。
- measure の表層名 `Benitoite.Character.toInteger`（`CharacterCode`）は、標準ライブラリの `Character.toInteger` と一致することを確かめた。
