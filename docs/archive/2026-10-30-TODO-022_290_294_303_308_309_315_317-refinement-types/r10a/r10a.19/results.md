# R10a.19 sort の検査と写しの拒否

## 1. 基準と変えたファイル

- 基準のコミット: `8df97bbbd461ab502af64672a3b902af3cf93466`（B_WORK）
- ブランチ: `m014/r10a.19`
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/refine_lower.rs` | `Pred::check_sorts` の適用、`SortError` の診断、整数の幅の照合、相対形の pattern の専用の理由。`TermNames` に整数の幅を返す口を足した |
| `crates/benitoite/src/typeck/tests/refinement.rs` | `implicit_width_conversion_is_rejected`・`relative_path_pattern_in_refinement_is_rejected` と、幅の文脈 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a.19/results.md` | 本書（新規） |

`crates/benitoite/src/diag/codes.rs` と `crates/benitoite/src/typeck/text.rs` は変えていない。生成物も差が無い。型検査への接続はしていない。`refine_lower.rs` の先頭の `expect(dead_code)` は残した。

## 2. sort の検査

### 2.1 検査を当てる位置

述語を最後にまとめて検査するのではなく、**比較と判定の呼び出しを一つ写すたび**に、その `Pred` に `Pred::check_sorts` を当てる。`Pred` は式の位置を持たないため、まとめて検査すると誤りの位置が述語全体になる。比較の `BinaryExpr` の位置、判定の呼び出しの位置を主な位置にできるよう、葉ごとに検査する。`And`・`Or`・`Not` の子は葉で検査済みである。

### 2.2 `SortError` と符号

| `SortError` | 符号 | 文言・引数 |
|---|---|---|
| `Mismatch { expected, found }` | E0401 | 「mismatched types」、`expected`・`found` に sort の表示名 |
| `ComparisonNotAllowed { sort, op }` | E0406 | 「values of type `{ty}` cannot be compared with `{op}`」、`ty` に sort の表示名、`op` に比較の綴り |
| `NoSort` | 処理系の不具合 | `internal_diagnostic`。写した項が sort を持たない状態は、この段では起きない |
| `UnboundVar` | 処理系の不具合 | `internal_diagnostic`。値の変数の文脈が欠けている状態 |

E0401 と E0406 は既存の符号である。新しい符号は足していない。E0406 を先に選ぶのは Lean の `Pred.Sorted` が `Comparison.Allowed` を先に確かめる順に合わせている。たとえば `Boolean` の `<` は E0406、`Integer` と `Float` の `=` は E0401 になる。

### 2.3 幅・符号・Byte・他の数の暗黙の変換

`Sort` は整数の幅を持たないので、`Pred::check_sorts` だけでは `Integer8` と `Integer` の比較を区別できない。R10a.17 の申し送り 3 に従い、比較の両辺の整数の幅を別に照合する。

- 値の変数の幅は `TermNames::integer_width` が返す。篩の束縛名の幅は、その篩の基の型の幅を呼ぶ側が入れる。欄の幅は `TermNames::field_integer_width` が返す。
- measure の結果は `Integer` とする。算術の項は、両辺の幅が同じならその幅、片方が型のないリテラルなら他方の幅、両辺の幅が違えば誤りとする。
- 型のない整数リテラルは、比較の相手の幅に合わせる。その値が相手の幅に収まらなければ E0401 にする（`Integer8{x | x < 200}` の `200`）。
- 接尾辞付きの整数リテラルは、書いた幅が比較の幅と違えば E0401 にする（`Integer8{x | x < 1s64}`、`Integer` の `v = 1u8`）。算術の中の接尾辞付きリテラルも同じく調べる（`Integer8{x | x + 1s64 = 0}`）。
- 両辺に幅の分かる変数が無く、リテラルだけの比較では、明示した接尾辞の幅どうしを比べる。明示が無ければ既定の `Integer` の比較とし、値は R10a.17 の幅の検査で既に `Integer` の範囲にある。
- 幅の誤りは E0401 にし、`numeric_width` の修正案（`{suffix}` の接尾辞を使うか明示的に変換する）を付ける。`expected`・`found` は `Integer8`・`Byte`・`Integer` などの型の表示名である。

これで `Integer8{x | x < 200}`、`Byte{x | x = -1}`、`Integer8{x | x < b}`（`b: Integer`）、`Integer{v | v = 1u8}` などが E0401 になり、`Integer8{x | x < 100}`、`Byte{x | x < 255}`、`Integer8{x | x < b}`（`b: Integer8`）は通る。

### 2.4 幅の検査の範囲

- 篩の基の型の幅は、束縛名の変数の幅として渡す。`Integer8{x | …}` の `x` は `Integer8` である。
- 比較に束縛名が出てこない形（`Integer8{x | 1 < 2}` など）は、型のないリテラルだけの比較として既定の `Integer` で扱う。`Integer8` への変換は無いので、`Integer8` の幅では検査しない。
- 欄の幅は `field_integer_width` が返す。R10a.20 は欄の宣言の型から実際の幅を返す。テストの欄は `Integer` とした。

## 3. 相対形の pattern の拒否

`Scope.pathMatches` の pattern が `/` で始まらないとき、`PathPattern::parse` の失敗より前に、専用の理由で E0469 にする。

```text
a relative path pattern; use `Scope.At` for a relative pattern
```

診断の全体は「this expression cannot be used in a refinement type (a relative path pattern; use `Scope.At` for a relative pattern)」となる。`/data/**` のような絶対形は従来どおり `PathPattern::parse` で正規化して `Member` にする。`/` で始まるが形式の誤った pattern（`/a/../b` など）は、従来どおり一般の pattern の理由（`the pattern cannot be normalized to a closed absolute pattern`）になる。相対形を絶対形へ読み替えない。

## 4. 除外 module の measure・関数

### 4.1 一覧が見つからなかったこと

除外 module の一覧は、既存の定義に見つからなかった。

- `crates/benitoite/src/prelude/mod.rs` の `STDLIB` は `prelude` と `unofficial` の印だけを持ち、「構成で外した module」の一覧を持たない。`unofficial` は import の名前の区別であり、除外の一覧ではない。
- `r10a/u07.md` は、`--no-default-features` が外すのは `gc-mark-sweep` だけで、Wasmtime・ureq/rustls・mio・jiff などを機能で外す構成は今は無いとしている。32 ビットの構成も無い。
- Lean の `formal/Benitoite/Release/Refinement/` にも、除外 module の一覧は無い。`StandardModel*` は Http などの外部モデルを含む。

「無ければ実装を進めずに報告する」に従い、除外 module の一覧を推測して実装することはしていない。除外 module の measure の拒否の行も、既存の表へ足していない。必要なら、どの module を構成で外すか（OS・Http・Wasm・暗号のどれを、どの機能の名前で外すか）の一覧を設計者に決めてもらう必要がある。

### 4.2 いまの許可表が行うこと

現在の述語の写しは、measure を七つの表（`String.byteLength`・`String.characterCount`・`List.length`・`Bytes.length`・`Map.size`・`Set.size`・`Character.toInteger`）に限り、判定の呼び出しも Float・Float32 の分類、`String.charactersIn`、`Scope.pathMatches`・`Scope.hostMatches`、生成した判定の関数に限る。**この表に無い関数・measure は、たとえ除外 module のものでも E0469 の「a function call」で断る**。これは除外 module の一覧を使った拒否ではなく、許可表の外側を断る既存の振る舞いである。DET-L28 の「構成で外した module」を名指しで拒否する検査は、一覧が決まるまで作らない。

## 5. Lean と照らした点

- Lean の `Pred.Sorted` は、`Eq`・`Le`・`Lt` の両辺に `HasSort .integer` を求め、`Compare` には `Comparison.Allowed s o` と両辺の `HasSort s` を求める。この順と条件を `check_sorts` の結果の診断（E0401・E0406）に写した。
- Lean の `«Sort»` に整数の幅は無い。幅の照合は Rust の DET-L03 のための追加であり、Lean の `Pred.Sorted` を変えない。Rust の `Sort` も変えていない。
- J70-10 は `Scope.pathMatches` の pattern を絶対形だけとし、相対形は `At` を使う。この単位の専用の理由はその決定に対応する。Lean の `PathPattern` の解析は絶対形だけを受ける。
- 除外 module の一覧は Lean にも Rust にも無い（第4.1節）。

## 6. 途中の検査

すべてリポジトリの根で実行した。

### 6.1 ビルド

```text
cargo build -p benitoite --all-targets
```

結果: 終了 0（`Finished dev profile`）。

### 6.2 完了条件の二つのテスト

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::implicit_width_conversion_is_rejected
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::relative_path_pattern_in_refinement_is_rejected
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1472 filtered out; finished in 0.05s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1472 filtered out; finished in 0.02s
```

長い連なりを持つ既存の `comparison_and_logic_are_lowered` と、幅の表を持つ `implicit_width_conversion_is_rejected` を `gc-stress` の構成でも一度実行した。

```text
cargo test -p benitoite --lib --features gc-stress -- --exact typeck::tests::refinement::comparison_and_logic_are_lowered
cargo test -p benitoite --lib --features gc-stress -- --exact typeck::tests::refinement::implicit_width_conversion_is_rejected
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1472 filtered out; finished in 0.05s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1472 filtered out; finished in 0.05s
```

### 6.3 関係するテストのまとまり

```text
cargo test -p benitoite --lib typeck::
cargo test -p benitoite --lib types::
cargo test -p benitoite --lib resolve::
```

```text
test result: ok. 238 passed; 0 failed; 1 ignored; 0 measured; 1234 filtered out; finished in 53.60s
test result: ok. 59 passed; 0 failed; 0 ignored; 0 measured; 1414 filtered out; finished in 1.42s
test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 1413 filtered out; finished in 2.17s
```

参考として lib の全件も実行した。

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1451 passed; 0 failed; 22 ignored; 0 measured; 0 filtered out; finished in 84.66s
```

### 6.4 ゴールデンテストと仕様の例

```text
cargo test -p benitoite --test golden
cargo test -p benitoite --test spec_examples
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 111.16s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.83s
```

### 6.5 生成物

```text
cargo run -p benitoite --example gen_skill
```

終了 0。診断の表を変えていないので、生成物に差は無い（`git status --short` でも生成物の変更は無い）。

### 6.6 静的な検査

```text
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

結果: clippy は終了 0、fmt は差なし。

### 6.7 禁止した書き方の確認

```text
git diff 8df97bbbd461ab502af64672a3b902af3cf93466 -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力:

```text
+        let depth = u32::try_from(parameters.len() - index).unwrap();
+            range: Range::Path(PathPattern::parse("/data/**").unwrap()),
```

どちらも `crates/benitoite/src/typeck/tests/refinement.rs` のテストのモジュールの中である。一つ目は幅のテストの引数の深さ、二つ目は相対形のテストの絶対形の期待値である。テストのモジュールの外には無い。

## 7. test-audit の作成時の関門

### 7.1 `implicit_width_conversion_is_rejected`

1. 観察可能な振る舞い・不変条件・独立した契約: 幅・符号・Byte・他の数の暗黙の変換が要る比較を E0401 で断り、同じ幅の比較と、幅に収まる型のないリテラルを通すこと。基の型の幅に収まらない定数（`Integer8{x | x < 200}`）も断ること。
2. 現実的な退行: 幅の検査を落とす、`Sort` の一致だけを見る、接尾辞の幅を見ない、`Byte` の符号を見ない、算術の中のリテラルを見ない、E0406 と E0401 を取り違える、のいずれかで失敗する。
3. 既存のテストがその失敗を捕まえない理由: R10a.17 はリテラルの接尾辞の幅だけを検査し、基の型の幅との照合を残した。R10a.18 は比較の形を作るが、sort の検査を当てていない。幅の比較を確かめるテストはこれが初めてである。
4. 本番のコードが必要としない差し込み口: 要さない。テストは構文解析と名前解決の公開の入口と、`typeck::tests` から `refine_lower::predicate` を呼ぶ。幅の文脈は `TermNames` の実装であり、R10a.20 が本番で実装する。

### 7.2 `relative_path_pattern_in_refinement_is_rejected`

1. 契約: `Scope.pathMatches` の相対形の pattern が、絶対形の解析の失敗とは別の理由で E0469 になり、`Scope.At` の手がかりを持つ。絶対形 `/data/**` は通る。
2. 退行: 相対形を絶対形に読み替える、一般の pattern の誤りにする、絶対形を拒む、`Scope.At` の手がかりを落とす、のいずれかで失敗する。
3. 既存のテストがその失敗を捕まえない理由: R10a.18 は pattern がリテラルかどうかだけを確かめ、相対形を確かめていなかった。相対形の拒否は J70-10 でこの単位に割り当てられた。
4. 差し込み口: 要さない。テストは利用者の所に `pathMatches` の関数を置き、解決の出力で標準の完全名に対応づける（R10a.18 と同じ準備）。本番は `resolved.stdlib_names` の完全名だけを読む。

## 8. 計画からのずれと申し送り

1. **除外 module の一覧が無いため、DET-L28 の一覧による拒否を実装していない。** `STDLIB` の分類は prelude と unofficial だけで、構成で外す module の一覧ではない。`r10a/u07.md` も、大きな依存を外す機能は今は無いとしている。除外 module の measure の拒否の行も足していない。どの module を構成で外すかの一覧を決めてもらう必要がある。現在の許可表の外側は E0469 で断るので、除外 module の関数・measure が表に無い限りは既に断られるが、これは DET-L28 の一覧による検査ではない。
2. **新しい符号を足していない。** sort の不一致は E0401、比較の種類の不許可は E0406、相対形は E0469 の理由、measure の入れ子は E0470 を使う。既存の符号で理由を区別できるためである。`gen_skill` の生成物にも差は無い。
3. **`TermNames` に整数の幅を返す口を足した。** `integer_width` と `field_integer_width` である。R10a.20 は束縛名・引数の型と欄の型から幅を返すようにする。signatures.md の型・関数は変えていない。
4. **幅の検査は比較の両辺とその算術の項を対象にする。** 基の型の幅は、束縛名の変数の幅として渡す。束縛名が出てこないリテラルだけの比較は、明示した接尾辞の幅で比べ、明示が無ければ既定の `Integer` とする。`Integer8{x | 1 < 2}` のような、束縛名に触れない比較を `Integer8` の幅で検査しない。これは変換が要らないためである。
5. **相対形の判定は「`/` で始まらない」とした。** `/a/../b` のような絶対形の形式の誤りは、従来どおり一般の pattern の理由になる。相対形専用の符号は足さず、E0469 の理由の引数で分けた。
6. **`SortError::NoSort`・`UnboundVar` は処理系の不具合にした。** 写した項が sort を持たない、値の変数が文脈に無い状態は、この段では起きない。
7. **`refine_lower.rs` の先頭の `expect(dead_code)` は残した。** R10a.20 が写しを型検査へ繋いだときに外れる。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 8df97bbbd461ab502af64672a3b902af3cf93466 --test golden --test spec_examples`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 182.25 秒・2403565568 バイト |
| ヒープの検査 | 対象外 |

取りまとめの判断（設計者の指示「推奨の方法で進めて」に従う。設計者の見直しの対象）: DET-L28 の「除外 module」の一覧は今の処理系に無い。構成で module を外す仕組みは無く（`r10a/u07.md`。`--no-default-features` が外すのは `gc-mark-sweep` だけ）、除外される module は今は空である。篩の中で使える measure と判定の関数は許可の表（七つの measure と R10a.18 の名前の表）に限られ、表の外の関数は E0469 で断るので、DET-L28 は今の構成では満たされる。構成で module を外す仕組み（docs/todo の TODO-263〜265）を入れるときに、許可の表の measure・関数の module がその構成で外れていれば断る検査を足す（`r10a/detail.md` 第2.2節に行を足した）。
