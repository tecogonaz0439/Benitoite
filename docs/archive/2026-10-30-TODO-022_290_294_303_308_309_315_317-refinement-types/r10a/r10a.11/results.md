# R10a.11 の結果

2026-11-09。範囲パラメータの宣言（`range R: path`・`host`・`endpoint`）と、`range` を書き忘れた `[R: path]` の修正案、`@proofSteps(n)` の整数の引数を構文解析で読むようにした。範囲の角括弧の要素に大文字の名前を書く形は、今の構文が型引数として読むことを確かめ、`scope.rs` は変えていない。`@proofSteps(n)` の値の大きさの検査と、関数以外への指定の意味の検査は後の段へ送る。

## 1. 基準と変えたファイル

- B_WORK: `cf522f1673bebd719ff4da5c0219ea0c7f22b244`
- ブランチ: `m014/r10a.11`
- 変えたファイル: 5。ほかに `crates/benitoite/testdata/syntax/` の新しいゴールデン 2 件と、この `results.md` を新規に作った。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/syntax/parser/types.rs` | `push_type_param` で `range R: 種類` を読む。`range_parameter_kind` を足す。`[R: path]` の修正案を E0222 に添える。`mod tests` の 2 テスト |
| `crates/benitoite/src/syntax/parser/items.rs` | `@proofSteps(n)` の整数の引数の読み方（`proof_steps_integer`）、属性名の許可、整数を欠く形の誤り、トップレベルの関数だけに付くことの検査（E0802）、`mod tests` の 1 テスト |
| `crates/benitoite/src/syntax/parser/text.rs` | `RANGE_WORD`・`RANGE_KIND`・`PROOF_STEPS_VALUE`・`NO_ARGUMENT` の 4 語 |
| `crates/benitoite/src/diag/codes.rs` | E0222 に `range` の鍵（範囲パラメータの書き方の修正案）と `fix [range]` を足す |
| `crates/benitoite/skill/references/diagnostics.md` | `cargo run -p benitoite --example gen_skill` の生成物。E0222 の `range` の 1 行が増える。手で編集していない |

`diag/codes.rs` は依頼の「修正案を付けるのに要る箇所（構文解析の外なら報告を先に）」に当たる。修正案の文言は診断表に置く規約（AGENTS.md「文言」）なので、構文解析の外の `diag/codes.rs` に置いた。新しい診断の符号は作っていない。E0222 の既存の行に鍵を一つ足しただけであり、既存の 2 つの鍵の文言は変えていない。

`crates/benitoite/skill/references/diagnostics.md` は、診断の表を変えたら同じ変更で作り直す規約（AGENTS.md「ディレクトリ構成」の `crates/benitoite/skill/` の行）に従った生成物である。この単位で触れるファイルの外だが、作り直さないと作業末の `skill_generated` が古い生成物として失敗する。生成器の出力をそのまま置き、手で直していない。

`scope.rs` は変えていない（第 4 節）。`crates/benitoite/testdata/syntax/` に置いたファイルは次の 7 つである。

- `refinement-proof-steps-accepted.bnt`・`.mode`・`.exit`
- `refinement-proof-steps-rejected-zero.bnt`・`.mode`・`.exit`・`.diag.json`

## 2. 範囲パラメータの読み方

`types::push_type_param` の先頭で、`effect` を読んだ後に、今の字句が小文字の識別子 `range` かを `p.word("range")` で見る。`range` と種類の語は予約語にせず、型パラメータの並びの先頭でだけ意味を持つ語にした（`equality`・`key` と同じ扱い。設計書 01-02「初回リリース版の文法の全体」の `FnTypeParam`）。

```
range R: path       → TypeParamKind::Range(scope::Kind::Path)
range H: host       → TypeParamKind::Range(scope::Kind::Host)
range E: endpoint   → TypeParamKind::Range(scope::Kind::Endpoint)
```

- `range` の後は大文字の名前を読み、`:` と種類の小文字の名前を読む。`:` の後は制約ではなく種類であり、`constraints` は空にする。範囲パラメータに制約は書けない。
- 種類の語が `path`・`host`・`endpoint` のどれでもなければ E0201（期待 `path`, `host`, or `endpoint`、見つけた語）の構文の誤りにし、その型パラメータを AST に残さない。読めない種類を値の型パラメータとして残して受理する経路は無い。
- `range` の前置きは `full` の値によらず読む。`parse_type_params` は関数・メソッド・操作・実装の型パラメータで `full=true`、型の別名・data・record・外部の型で `full=false` になる。型の別名の型パラメータにも書けるという R5 の決定に合わせ、`full=false` でも読む。data・record・外部の型に書けないことは、依頼のとおり名前解決（R10a.15）が宣言の種類で断る。実装の型パラメータにも今の構文では書けてしまうが、これは R5 の対象外であり、後の段で断る（第 8 節）。
- 別名での扱い: `type MyRange[range R: path] = Scope.PathIn[R]` は `alias.type_params[0].kind == TypeParamKind::Range(scope::Kind::Path)` になる。`mod tests::range_parameter_declares_its_kind` が関数と別名の両方で 3 種類を確かめる。
- `range` の前置きが無い `R` は、今までどおり値の型パラメータ（`TypeParamKind::Value`）である。

## 3. `[R: path]` の修正案

- 段: 構文解析（`types::push_type_param` の制約の読み方）。今の文法では `[R: path]` の `: path` を制約として読み、小文字の制約の表（`traits::builtin_constraint`）が E0222「`path` is not a built-in constraint」を出していた。名前解決や型検査ではなく、この構文解析の箇所で `path`・`host`・`endpoint` を見分けられる。
- 変えたこと: 制約の名前がこの 3 語のどれかなら、`traits::builtin_constraint` に渡す代わりに、同じ E0222 を `param` と `kind` の値付きで報告し、修正案の鍵 `range` を添える。
  - 文言: ``write `range {param}: {kind}`; a range parameter is declared with `range` ``。`[R: path]` では ``write `range R: path`; a range parameter is declared with `range` `` になる。
  - 置き換え: 型パラメータの名前 `R` の位置を `range R` に置き換える。適用すると `[range R: path]` になり、診断なく読めることをテストで確かめた。
- 符号: 新しく作っていない。既存の E0222 に修正案を足した。
- 限界: `full=false` の並び（型の別名・data・record・外部の型）の `[R: path]` は、今までどおり E0425「the constraint `path` cannot be written here」になる。E0425 には修正案の鍵が無く、宣言の種類（別名か data か）も `push_type_param` では分からないので、この単位では E0425 に範囲の修正案を足していない。別名の `[R: path]` にも同じ修正案を出すなら、E0425 の鍵と、宣言の種類を渡す形が要る。後の段（R60 の文言、D10）への申し送りとする。

## 4. 範囲の角括弧の要素の大文字の名前（S9）

`Scope.PathIn[R]`・`File.Read[R]` の `R` は、今の構文で読める。変えていない。

- `syntax/parser/types.rs` の `parse_named` は、型引数の角括弧の先頭が `StringLit`・`StrStart`・`IntLit` のときだけ `scope::parse` へ回し、それ以外は型引数の並びとして読む。`parse_arguments`（エフェクトの `uses`）も同じく、先頭が型を始める字句（`UpperIdent` を含む）なら型引数として読む。
- `R` は大文字の識別子なので、どちらの入口でも型引数（`TypeExpr::Named`）として AST に残り、構文の診断は出ない。`ScopeArgKind` の `Invalid` にはならない。`mod tests::range_parameter_declares_its_kind` が、`Scope.PathIn[R]` を引数に持つ関数を診断なしで読むことを確かめている。
- 名前を範囲パラメータと型のどちらに解くかは名前解決が決める、という S9 の分担にそのまま合う。`scope.rs` の字句（`element_token`）はもともと `UpperIdent` を受けるので、字句の変更も要らない。
- 申し送り: 閉じた原子と範囲パラメータを一つの角括弧に並べる `File.Read[R, "/tmp/**"]`（R4）は、先頭が `R` なので今の入口では型引数の並びとして読まれ、2 番目の文字列で E0201 になる。R4 を受けるには、`ScopeArgs` に名前の要素を表す形を足し、先頭の字句ではなく要素の種類で入口を選ぶ変更が要る。`ScopeArgKind` は `syntax/ast.rs` にあり、この単位で触れるファイルの外なので、実装せずに報告する（R10a.15・.21 の前提）。

## 5. `@proofSteps(n)` の読み方

`items::parse_attributes` で属性名が `proofSteps` のときだけ、引数を整数リテラルとして読む。

- 受ける字面: 十進（基数 10）の整数リテラルで、字面が ASCII の数字だけのもの。先頭は `0` でない（`0` は正でないので誤り）。`_` の区切り、十六進・八進・二進の接頭辞、`u8`〜`u64` などの幅の接尾辞、符号、文字列は受け付けない。字句解析器は `_` を落として数字列にするので、区切りの有無は字面（`p.snippet`）と数字列の一致で見分ける。先頭の 0 は字句解析器が E0115 で断るので、ここへは `0` だけが届く。
- `IntArg { span, digits }` の `digits` には、字面の十進の数字をそのまま入れる（`200000` なら `"200000"`）。`span` は整数リテラルの位置である。
- `0`・負の数・十進以外・`_`・接尾辞・文字列・引数の欠落・二つ目の引数は E0201 の構文の誤りにし、属性の値として受理しない。読めない引数を捨てて `integer: None` のまま受理する経路は無い。
- `@proofSteps` の名前は利用者のソースでも書ける属性の一覧に加えた。`@proofSteps` に引数が無い形（丸括弧なしと `()`）は E0201 で「no argument」を示す。
- 付けられる宣言（R7）: 構文解析の `check_decl_header` で、`Item::Fn`（トップレベルの関数）以外への指定を E0802「`@proofSteps` cannot be written on ...」にする。メソッドとラムダはトップレベルの宣言ではないので、この位置には現れない。本体のない `@builtin`・`@external` の関数を許すかは、ここでは分けていない（第 8 節）。
- 後の段へ送る検査:
  - 値の大きさ（`u64` に収まるか、steps の上限として扱えるか）は構文では見ない。`digits` をそのまま持ち、型検査（R10a.21 の `proof_steps` の表）で十進として読んで確かめる。桁数が大きい入力は構文では受理し、型検査で値の範囲の誤りにする。
  - 置ける宣言の意味の検査（本体のない関数を許すか、ほかの属性との組み合わせ）も R10a.21・R60 へ送る。構文で見るのは宣言の種類だけである。

## 6. ゴールデン

`crates/benitoite/testdata/syntax/` に 2 件を置いた。既存の `.bnt`・`.mode`・`.exit`・`.diag.json` の形に合わせている。

| ケース | `.mode` | `.exit` | 内容 |
|---|---|---|---|
| `refinement-proof-steps-accepted` | `fmt-check` | 0 | トップレベルの関数に `@proofSteps(200000)`。篩は含まない |
| `refinement-proof-steps-rejected-zero` | `check` | 2 | `@proofSteps(0)`。E0201 の構文の誤り |

受理のケースを `fmt-check` にした理由: 構文だけを確かめる専用の `.mode` は無い（`check`・`run`・`fmt`・`fmt-check`・`test` だけ）。`check` は構文解析の後の名前解決が「integer attribute reached name resolution」の処理系の不具合（終了 3）で断り、型検査も R10a.21 まで整数の属性を断る。`fmt-check` は構文解析と整形だけを行い、名前解決・型検査を通らないので、この単位の「構文として受理される」ことを確かめられる。`check` で受理されることの確かめは、`proof_steps` の表を作る R10a.21 の完了条件へ送る（第 8 節）。

作り方（期待のファイルは処理系を実行して作り、中身を読んで確かめた）:

1. `.bnt` と `.mode` を置く。
2. ゴールデンの実行器の書き直しで期待値を作る。

   ```
   BENITOITE_GOLDEN_FILTER=refinement-proof-steps BENITOITE_BLESS=1 \
     cargo test -p benitoite --test golden
   ```

3. 生成された `.exit` と `.diag.json` を読み、`refinement-proof-steps-accepted.exit` が `0`、`refinement-proof-steps-rejected-zero.exit` が `2`、`.diag.json` が E0201 の 1 行（`expected a positive decimal integer literal, such as `200000`, found `0``、位置は `@proofSteps(0)` の `0`）であることを確かめた。
4. 書き直さずに `cargo test -p benitoite --test golden` を通した。

単体の実行でも同じ結果を確かめた（書き直しの前）。

```
<repo>/target/debug/benitoite fmt --check crates/benitoite/testdata/syntax/refinement-proof-steps-accepted.bnt   # 終了 0
<repo>/target/debug/benitoite check --diagnostics=json crates/benitoite/testdata/syntax/refinement-proof-steps-rejected-zero.bnt
# 終了 2、E0201 の JSON を標準エラー出力へ
```

## 7. 途中の検査

すべて作業ディレクトリの根で実行した。

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 成功（`Finished` dev profile） |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::range_parameter_declares_its_kind` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::missing_range_keyword_gets_a_fix` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::items::tests::proof_steps_takes_one_positive_decimal_integer` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib syntax::` | `134 passed; 0 failed`（2.85 秒） |
| `cargo test -p benitoite --lib cli::tools::formatter` | `32 passed; 0 failed`（0.60 秒） |
| `cargo test -p benitoite --lib diag::`（診断表を触ったため追加） | `40 passed; 0 failed`（1.66 秒） |
| `cargo test -p benitoite --test golden` | `2 passed; 0 failed`（57.64 秒。ケースは全件） |
| `cargo test -p benitoite --test spec_examples` | `7 passed; 0 failed`（3.49 秒） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 成功（警告なし） |
| `cargo fmt --all -- --check` | 成功（差なし。先に `cargo fmt --all` を実行） |
| `git diff cf522f1673bebd719ff4da5c0219ea0c7f22b244 -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 4 行。すべてテストの中（`as usize` 2 行、テストの `unwrap` 2 行）と、`Parser::expect` の呼び出し（`p.expect(TokenKind::Colon)?`）1 行。本番の新しい `unwrap`・`expect`・数値の `as` は無い |

`scripts/check.sh --level work` は取りまとめが実行するので、実行していない。

## 8. test-audit の作成時の関門

足したテストごとに、SKILL.md の四つの問いに答える。

### `syntax::parser::types::tests::range_parameter_declares_its_kind`

1. 守るもの: 型パラメータの並びの `range R: 種類` が、3 種類それぞれの `TypeParamKind::Range` になり、別名の型パラメータでも同じになること。未知の種類が構文の誤りになり、値の型パラメータとして AST に残らないこと。
2. 現実的な退行: `range` の前置きを取り違えて `R: path` を制約として読む、種類の対応（path/host/endpoint）を入れ替える、未知の種類を捨てて値の型パラメータにする、別名の入口で `range` を読まない、のどれでも失敗する。
3. 既存のテストが捕まえない理由: `push_type_param` の入口を通すテストは `declaration_constraints_are_reported_and_left_out_of_the_ast` などにあるが、`range` の前置きと種類の対応を見るテストは無かった。`range` は予約語ではないので字句のテストでは見えない。
4. 差し込み口: 要らない。公開の `parse` と本物の字句解析・改行判定だけを使う。

### `syntax::parser::types::tests::missing_range_keyword_gets_a_fix`

1. 守るもの: `[R: path]` の誤りが E0222 のまま報告され、範囲パラメータの書き方の修正案（文言と、`R` を `range R` に置き換える編集）が付くこと。編集を当てた形が診断なく読めること。
2. 現実的な退行: `[R: path]` を未知の制約の一般の文言だけにする、修正案の鍵を E0222 の表から外す、編集の位置を `path` や `[` にする、3 語のどれかで修正案を落とす、のどれでも失敗する。
3. 既存のテストが捕まえない理由: E0222 の表と文言の整合は `diag` のテストが見るが、`[R: path]` という構文の入力から修正案が出ることは、構文解析のテストでしか確かめられない。既存の制約のテストは `equality`・`key`・`ordered` の 3 語だけで、範囲の 3 語を見ていない。
4. 差し込み口: 要らない。公開の `parse` と E0222 の既存の鍵だけを使う。

### `syntax::parser::items::tests::proof_steps_takes_one_positive_decimal_integer`

1. 守るもの: `@proofSteps(200000)` が `IntArg { digits: "200000" }` になり、位置が整数リテラルを指すこと。0・負の数・十六進・`_`・接尾辞・文字列・引数の欠落・二つ目の引数が E0201 になり、誤りの後の宣言が残ること。トップレベル以外の宣言への指定が E0802 になること。
2. 現実的な退行: 整数の検査を緩めて 0 や `1_000` や `0x10` を受ける、文字列を `args` に入れて受理する、引数の欠落を値なしで受理する、R7 の検査を落として data・record に付けられる、のどれでも失敗する。
3. 既存のテストが捕まえない理由: 属性のテストは文字列の引数と `@external` の 3 引数だけを見ており、整数の引数の字面と `IntArg` の値を見るテストは無かった。ゴールデンの 2 件は受理と 0 の拒否だけなので、`_`・十六進・接尾辞・文字列・複数引数・置ける宣言の表は単体のテストでしか網羅できない。
4. 差し込み口: 要らない。公開の `parse` と本物の字句解析を使う。

### ゴールデン `refinement-proof-steps-accepted`

1. 守るもの: トップレベルの関数に `@proofSteps(200000)` を付けた入力が、構文解析と整形の入口を通って受理されること（終了 0）。
2. 現実的な退行: 属性名の許可を落とす、整数の引数の読み方を壊す、整形が属性の整数を落とす・並べ替える、のどれでも失敗する。
3. 既存のテストが捕まえない理由: 構文解析の単体テストは AST を見るが、CLI の入口から終了状態までの受理と、整形の冪等な出力は見ていない。既存のゴールデンに整数を取る属性の入力は無い。
4. 差し込み口: 要らない。既存の `fmt-check` の方式をそのまま使う。

### ゴールデン `refinement-proof-steps-rejected-zero`

1. 守るもの: `@proofSteps(0)` が CLI の `check` で E0201 の構文の誤り（終了 2）になり、診断の JSON の文言と位置が `0` を指すこと。
2. 現実的な退行: 0 を正の整数として受ける、E0201 以外の符号や別の位置にする、終了状態を変える、のどれでも失敗する。
3. 既存のテストが捕まえない理由: 単体テストは診断の符号と AST を見るが、CLI の診断 JSON の形・位置・終了状態はゴールデンでしか確かめられない。
4. 差し込み口: 要らない。既存の `check` の方式をそのまま使う。

## 9. 計画からのずれと申し送り

- 受理のゴールデンの `.mode` は `check` ではなく `fmt-check` にした。名前解決と型検査が、この単位の後も整数の属性を処理系の不具合として断るためである（第 6 節）。`check` で受理されることの確かめと、`check` の受理のゴールデンは R10a.21 へ送る。
- `diag/codes.rs` の E0222 の行を触った。修正案の文言を診断表に置く規約に合わせるためで、構文解析の外なのでここに報告する（第 1 節）。
- 診断表を変えたので、`gen_skill` の生成物 `crates/benitoite/skill/references/diagnostics.md` も同じ変更に含めた。触るファイルの指定の外だが、生成物を古いままにすると `skill_generated` が失敗する。手では編集していない。
- `File.Read[R, "/tmp/**"]`（R4）の混在は、今の入口（先頭の字句で型引数と範囲引数を分ける）では読めない。`ScopeArgKind` に名前の要素を足し、入口を要素の種類で選ぶ変更が要る。`syntax/ast.rs` はこの単位で触れるファイルの外なので、実装していない（第 4 節）。R10a.15・.21 の前提として報告する。
- data・record・外部の型の型パラメータの `range` は、構文では読める。R5 の拒否は名前解決（R10a.15）が行う。`implement` の型パラメータにも構文では書けるが、R5 は関数と型の別名だけを許すので、これも後の段で断る必要がある。
- `@proofSteps` を本体のない `@builtin`・`@external` の関数に付けることを許すかは、構文では分けていない。R7 は「トップレベルの関数」だけを言うので、本体の有無の検査は型検査（R10a.21）へ送る。
- `u64` に収まるかの検査は構文では行わず、`digits` をそのまま `IntArg` に持たせた。十進として読む検査と上限の検査は型検査（R10a.21 の `proof_steps` の表）で行う。
- 型の別名の `[R: path]` には、E0425 の側に範囲の修正案が無い（第 3 節）。必要なら E0425 の鍵を足す作業を R60・D10 に送る。
- 設計書（01-02 の `FnTypeParam` と属性の文法）は変えていない。この単位では設計書を触れるファイルの外であり、D10 で反映する。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base cf522f1673bebd719ff4da5c0219ea0c7f22b244 --test golden --test spec_examples --test fmt_command`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 選んだ単位 | fmt・lint_default・lib_default・tests_related（golden・spec_examples・fmt_command）・source_rules・skill_generated・skill_docs 等の dry-run の選択どおり |
| 終了状態 | 0（selected checks passed）。lib 1,417 件成功・22 件 ignored |
| 外側の時間・最大常駐量 | 158.16 秒・1,808,875,520 バイト |
| ヒープの検査 | 対象外。構文解析器・診断の表・生成 Skill・ゴールデンだけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめの申し送り: R4（範囲パラメータと閉じた原子の混在 `File.Read[R, "/tmp/**"]` を受け付ける。u02/decisions.md）の構文解析は、範囲パラメータの名前解決の単位（R10a.15）の依頼に入れる。
