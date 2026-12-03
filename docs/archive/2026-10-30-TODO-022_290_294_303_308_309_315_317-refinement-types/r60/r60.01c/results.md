# R60.01c の結果

基準 B_WORK は `da88d87e91cb262817a8d23c60fefc220f82cbd4`（R60.01 の最後）、作業ブランチは `m014/r60.01c` である。単位の定義は [units.md](../units.md) の R60.01c の行、方針は [detail.md](../detail.md) 第5節の J-R60-10（設計者の決定: 案 B）、前提は [R60.01 の結果](../r60.01/results.md) 第2節の棚卸しに従った。ビルドと試験は mpgz690edgew の作業木 `/home/tecogonaz/src/benitoite-m014/r60c` で、`systemd-run --user --scope -p MemoryMax=24G -p MemorySwapMax=0` の下で行い、手元（m4macmini）では走らせていない。比べるための開始版（`3c0d927c651fc4a6e2bd5dffdaab73eeed68234c`、R60.01 の前）のバイナリは、同じ機械の別の作業木 `r60c-base` で作った。

## 1. 変えたこと

| ファイル | 変更 |
|---|---|
| `tools/derive/test_derive.py` | 生成した JSON の decode が返す `Codec.ConversionError.expected`（`Refinement.CheckError.expected` の値）の期待 5 か所を新しい表示に改めた（第3節）。「局所参照の表示は基の型」というコメントを、前の欄の参照を生成した decode の局所の束縛の名前で示すことに改めた |

Rust のソース、生成 Skill、derive の生成記録（`tools/derive/examples/derive.generated.json`）、derive の例の生成した領域、外部の照合の golden、try の移行の道具は変えていない。それぞれ作り直しても差が出なかったか、期待を持たないためである（第2節）。

## 2. 生成物と記録の一覧

### 2.1 作り直した生成物

| 生成物 | 作り直し方 | 結果 | 旧 SHA-256 | 新 SHA-256 |
|---|---|---|---|---|
| 生成 Skill の `crates/benitoite/skill/references/`（71 ファイル）と `crates/benitoite/src/cli/tools/skill/bundle.rs` | `cargo run -p benitoite --example gen_skill` | 差なし（`git status --short` が空） | 同じ | 同じ |
| うち `references/stdlib/Failure.md`（`Ty::show` を使う唯一の標準の署名 `Failure.raise[T, E]: function(error: E) -> T uses Failure.Fail[E]`） | 同上 | 差なし。篩と範囲変数を含まない | `1c1a0c460ab825392d3d510a221b9c3fe79ec8ec7e7ffd7d6db43bd931021f04` | 同じ |
| `bundle.rs` | 同上 | 差なし | `d094c9064510fa7b77aa253421b18c9efb731d1416eec59db82b24c91ed02501` | 同じ |
| derive の生成記録 `tools/derive/examples/derive.generated.json` | 作り直さない（`derive.py check` で照合。第2.3節） | 照合が通る | `6a6a76998ff1e3f5586023ce970dbb43f866b104f011ea8ccdceea115d7c0005` | 同じ |
| derive の例 `tools/derive/examples/Bounded.bnt`・`People.bnt`・`Address.bnt`（生成した領域） | 同上 | 照合が通る | `b33bac5f…0bd7`・`88aa1cf9…fb90`・`b003b5e8…37ed` | 同じ |

`references/` の 71 ファイルの SHA-256 の一覧（パスの順）の SHA-256 は `50f867a7ca9cf3ba7d4993d6783f78452a9df1272950151142a3f89f838e5a38` で、作り直しの前後で同じである。

### 2.2 変えた記録

| ファイル | 旧 SHA-256（`da88d87e9`） | 新 SHA-256（`16bdaeb88`） |
|---|---|---|
| `tools/derive/test_derive.py` | `48cfe35eb55248bcf6f61c396542313ea7054053ed19a9b9415df34e690b0f49` | `99a67748fe98c9dc2ea94a6da607bdf80ca25ffb7b7d4a915cea24f14dc9742d` |

### 2.3 在庫の出力の新旧（リポジトリに置かない一時の出力）

同じ入力を開始版と今の版のバイナリに与え、JSON の木を比べた。

| 出力 | 旧 SHA-256 | 新 SHA-256 | 差 |
|---|---|---|---|
| derive の在庫（`derive_inventory --root tools/derive/examples --config tools/derive/examples/derive.json`、938,108 → 938,112 バイト） | `5fa6341d5f87d3eb537e7c970a49d8fc9c1eae4927b4299886ddfdd53e7cf86a` | `819d84c2c3f36a908682117e931a8938f8a52dcc55c3923076d235d2aa655c5f` | 6 か所。全て `metadata.resolved`（下の表） |
| try の移行の在庫（第2.5節の入力） | `df8255564a37c64e943809adb5e0016ebde68f2d37e345807b8eb8879cdf9729` | `5e4695f557ab15b2e9e49e60eafe9d37ec9c195090915c8199022d711d742c2d` | 1 か所。`effective_effects` の `Failure.Fail[…]` |

derive の在庫の差は、`records` の `Bounded.Sample` の 3 欄と、`targets[2]`（同じ `Bounded.Sample`）の 3 欄の `metadata.resolved` だけである。

| 欄 | 旧 | 新 |
|---|---|---|
| `count` | `Integer{n \| and(3 <= n, n <= 12)}` | `Integer{n \| 3 <= n and n <= 12}` |
| `items` | `List[Integer]{xs \| and(2 <= List.length(xs), List.length(xs) <= 3)}` | `List[Integer]{xs \| 2 <= List.length(xs) and List.length(xs) <= 3}` |
| `label` | `String{s \| and(2 <= String.characters(s), String.characters(s) <= 3)}` | `String{s \| 2 <= String.characterCount(s) and String.characterCount(s) <= 3}` |

`Bounded.Span` の `high`（`Integer{h | low <= h}`）は、前の欄（引数のスロット）を参照する層を基の型 `Integer` で示すまま変わらない（R60.01 の第1節）。型の木（`type`）・位置・入力のハッシュ・`configSha256` は変わらない。

### 2.4 derive の版を変えなかった根拠

R60.01 の第2.4節の結論（`metadata.resolved` は意味ハッシュの入力・生成記録・承認済みの manifest の照合のどれにも入らない）を、実行で確かめた。

- 在庫の差が `metadata.resolved` の 6 か所だけである（第2.3節）。`derive.py` の意味ハッシュ（`structure`）は型の木から作り、`metadata` を読まない。
- 保存した生成記録 `derive.generated.json` と例の生成した領域は変えずに、今の版のバイナリで `python3 -B tools/derive/derive.py check --root tools/derive/examples --config tools/derive/examples/derive.json` が通った（第4節）。`check` は在庫を作り直し、生成記録のハッシュと生成した本体を照合する。
- `test_derive.py` の全 67 件が通った（第4節）。同梱の例を写して生成・照合する試験（`test_json_and_property_two_modules_all_basic_types_and_containers`）と、`metadata` を書き換えても `structure` が同じことを確かめる試験（`test_v4_reader_and_semantic_hash_contract`）を含む。
- 承認済みの manifest はリポジトリに置かれていない（`preview` が作り、`apply` が照合する一時のファイル）。manifest の入力には道具のバイナリの SHA-256 が入るが、これはビルドのたびに変わる値であり、版の変更とは別である。

したがって、`GENERATOR_VERSION = '3.2.0-refinement'`・`INVENTORY_VERSION = 5`・`HASH_VERSION = 5` は変えていない。

変わったのは、生成した decode を実行したときの `Codec.ConversionError.expected` の文字列（実行時の値）である。生成した本体は型の木から `derive.py` が作るので変わらず、この値は処理系の `Refinement.check` が `Ty::show` で作る（R60.01 の第2.2節。.01b の対象の `ir/desugar/refinement_check.rs`）。`test_derive.py` の 3 件がこの値を期待に持っていたので、第3節のとおり期待を改めた。

### 2.5 外部の照合の診断と try の移行の在庫

開始版の golden（`testdata/external`）・lib の試験（`src/external/tests.rs`）・`tests/declarations.rs`・`tests/test_command.rs` の E1008・E1009・E1010 の期待には、篩の述語を表示する型も範囲変数も無く、作り直す期待は 0 件である（R60.01 の work で `golden` が通り、この単位の work で `declarations` が通った）。try の移行の道具（`tools/try-actions-migrate/test_migrate.py`）も `Failure.Fail[…]` の文字列を期待に持たない。

表示が実際に変わることを、入力を作って開始版と今の版で確かめた（入力はリポジトリに置かない）。

| 入力 | 開始版 | 今の版 |
|---|---|---|
| E1008（`b: String{s \| String.characterCount(s) <= 3 and not (s = "x")}` を `s64` の引数に） | ``declared as `String{s | and(String.characters(s) <= 3, not(s = "x"))}` `` | ``declared as `String{s | String.characterCount(s) <= 3 and not (s = "x")}` `` |
| E1009（結果 `String{t \| 0 < String.byteLength(t) or t <> "y"}`） | `String{t \| or(0 < String.bytes(t), t != "y")}` | `String{t \| 0 < String.byteLength(t) or t <> "y"}` |
| E1010（`a: function(y: Integer{v \| 0 < v and v <> 5}) -> Integer`） | `function(y: Integer{v \| and(0 < v, not(v = 5))}) -> Integer` | `function(y: Integer{v \| 0 < v and not (v = 5)}) -> Integer` |
| try の在庫（`uses Failure.Fail[String{s \| String.characterCount(s) >= 1 and s <> "x"}]` の関数の `try`） | `Failure.Fail[String{s \| and(1 <= String.characters(s), s != "x")}]` | `Failure.Fail[String{s \| 1 <= String.characterCount(s) and s <> "x"}]` |

E1008・E1009 の注記（`… is passed as string`）も同じ表示になる。受理と拒否（診断の符号と件数、try の在庫の `check_codes`）は新旧で同じだった。

## 3. 改めた期待（`tools/derive/test_derive.py`）

| 試験 | 行の名前 | 旧の期待 | 新の期待 |
|---|---|---|---|
| `test_refined_alias_decode_checks_fields_then_whole` | `high` | `Integer` | `Integer{h \| deriveValue0 <= h}` |
| 同 | `whole` | `Span{s \| Span.high(s) + -Span.low(s) <= 10}` | `Span{s \| Span.high(s) - Span.low(s) <= 10}` |
| `test_json_alias_without_refined_fields_checks_whole` | `whole` | `SpanRaw{s \| SpanRaw.high(s) + -SpanRaw.low(s) <= 10}` | `SpanRaw{s \| SpanRaw.high(s) - SpanRaw.low(s) <= 10}` |
| `test_json_refined_containers_keys_and_preceding_binder_capture` | `bounds`（`upper`） | `Integer` | `Integer{deriveValue0Self \| deriveValue0 <= deriveValue0Self}` |
| 同 | `bounds`（`text`） | `String{s \| 1 <= String.characters(s)}` | `String{s \| 1 <= String.characterCount(s)}` |

新の期待は、今の版の実行の出力（`left:` の値）と一致することを確かめてから書いた。最後の行は、前の行で止まって基準の版では実行されていなかった比較で、同じ規則（measure の名前）による。基準の版（`da88d87e9`）では、R60.01 の表示の変更によりこの 3 件が失敗していた（R60.01 は `test_derive.py` を走らせていない）。

## 4. 検査

| コマンド（mpgz690edgew の作業木） | HEAD | 終了 | 外側の時間 | 結果 |
|---|---|---:|---:|---|
| `cargo run -p benitoite --example gen_skill`（初回のビルドを含む） | `da88d87e9` | 0 | 1 分 54 秒 | 生成 Skill の差なし |
| `cargo build -p benitoite --example derive_inventory`・`--bin benitoite`・`--example try_actions_inventory` | `da88d87e9` | 0 | 約 1 分 10 秒 | |
| `python3 -B tools/derive/test_derive.py`（期待を改める前） | `da88d87e9` | 1 | 15 分 11 秒 | 67 件中 3 件が失敗（第3節） |
| `python3 -B tools/try-actions-migrate/test_migrate.py`・`tools/source-migrate/test_source_migrate.py` | `da88d87e9` | 0・0 | 7 秒・1 秒未満 | |
| `python3 -B tools/derive/test_derive.py` の失敗した 3 件（期待を改めた後） | `da88d87e9`＋変更 | 0 | 31 秒 | 3 件成功 |
| 開始版の `cargo build`（`r60c-base`、比べるためのバイナリ） | `3c0d927c6` | 0 | 3 分 10 秒 | |

作業末の work は、先に同じ基準と指定へ `--dry-run` を付けて選択を確かめた。この単位は Python の試験だけを変えたので、自動の分類は python_syntax と migrate_selftests だけを選び、`--test` の名指しを「--test is unused by the selected checks」（終了 2）で断る。units.md の検査の欄（skill_generated と `skill_docs`・`declarations`・`verify`）を満たすため、自動の選択と同じ二つに skill_generated と tests_related を足して名指しした（推す案で進めた点の 1）。Rust の lib 全件・clippy・fmt は、Rust を変えていないので足していない。

```sh
bash scripts/check.sh --level work --base da88d87e91cb262817a8d23c60fefc220f82cbd4 \
  --only python_syntax,migrate_selftests,skill_generated,tests_related \
  --test skill_docs --test declarations --test verify
```

W-P（derive の自己検査）は、work の後に `cargo build -p benitoite --example derive_inventory`・`cargo build -p benitoite --bin benitoite` と `python3 -B tools/derive/test_derive.py`、`python3 -B tools/derive/derive.py check --root tools/derive/examples --config tools/derive/examples/derive.json` を走らせた。

| 検査（mpgz690edgew、HEAD `16bdaeb88460d45b1c8d13bee6e339f589456bf6`） | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| 上の work（tests_related・skill_generated・python_syntax・migrate_selftests） | 0 | 3 分 19 秒（22:57:36〜23:00:55） | `declarations` 37 件成功（ignored 1）・`skill_docs` 8・`verify` 3 件成功。skill_generated は生成 Skill の差なし。python_syntax 成功。migrate_selftests は `test_source_migrate.py` 6 件・`test_migrate.py` 10 件成功 |
| `cargo build -p benitoite --example derive_inventory`・`cargo build -p benitoite --bin benitoite` | 0・0 | 7 秒 | Rust は基準から変わらず、作り直しのみ |
| `python3 -B tools/derive/test_derive.py` | 0 | 10 分 44 秒（23:01:02〜23:11:46） | 67 件成功 |
| `python3 -B tools/derive/derive.py check --root tools/derive/examples --config tools/derive/examples/derive.json` | 0 | 2 秒 | 保存した生成記録と生成した領域が、今の版の在庫と一致 |

検査の後の `git status --short` は空だった（作り直しで生成物は変わらない）。この後の変更は本記録だけである。

## 5. 推す案で進めた点

1. work の指定: 自動の分類が Rust の検査を選ばず `--test` を断るので、units.md の検査の欄の内容を `--only python_syntax,migrate_selftests,skill_generated,tests_related` と `--test` の名指しで実行した。Rust の lib 全件・clippy・fmt は足していない（AGENTS.md「Python だけの作業に Rust の全 lib を追加しない」）。
2. 前の欄を参照する層の期待: `Integer{h | deriveValue0 <= h}` は、利用者が書いた欄の名前 `low` ではなく、生成した decode の局所の束縛の名前 `deriveValue0` を示す。R60.01 の決定（本体の局所を名前解決の束縛の名前で示す）の結果をそのまま期待にし、表示を変えていない（第6節の申し送り）。
3. 外部の照合の診断と try の在庫は、作り直す期待が 0 件だったので、試験を足さず、入力を作って新旧の表示を確かめた記録にとどめた。表示の規則は `types::tests` の試験（R60.01）が持ち主の境界 `Ty::show` で確かめており、読者ごとに同じ規則の試験を重ねない（test-audit の作成時の関門）。

## 6. 計画からのずれと申し送り

- 生成 Skill・derive の生成記録・外部の照合の golden・try の移行の在庫は、作り直しても差が出なかった。作り直したのは `test_derive.py` の実行時の値の期待だけである。
- units.md の work の指定（`--test skill_docs --test declarations --test verify`）は、Rust を変えない単位では自動の分類が断る。第5節の 1 のとおり名指しで実行した。
- **.01b へ**: derive の生成した decode の `CheckError.expected` も、`ir/desugar/refinement_check.rs` が作る同じ値である。前の欄を参照する層は、生成した局所の名前（`deriveValue0`）で示され、利用者が書いた欄の名前（`low`）にはならない。derive が束縛を名前の衝突を避けて改名した場合も同様に改名後の名前が出る（`deriveValue0Self`）。.01b が局所の名前の渡し方を変えるなら、この 2 件の期待（第3節の 1 行目と 4 行目）も同じ単位で直す。
- **.22 へ**: 関数の型の引数の位置に書いた篩（E1010 の例）では、利用者の `v <> 5` が `not (v = 5)` と表示される。結果の位置（E1009 の例）と効果の型引数（try の在庫の例）では `<>` のまま出る。どちらも利用者が書ける形で、内部の表記ではないが、位置によって下ろしの形が違うことの現れである。原因は調べていない。02-10「型の表示」に書くときの材料とする。
- 一時の出力（在庫の JSON、確かめの入力と出力）は mpgz690edgew の `/home/tecogonaz/src/benitoite-m014/r60c-out/` と `r60c-probe/` にあり、SHA-256 を第2.3節に残した。回収の後に消してよい。

## 7. 外側の時間

22:30:57〜23:13 頃（約 42 分）。うち別機の待ち（ビルド・`test_derive.py` の二回・work）が約 35 分である。見込み（60〜120 分）の内に収まった。
