# R60.07 の結果

基準 B_WORK は `237a30d9eaade399928a44120661d66ed6dc02e6`（R60 の統合の枝 `m014/r60-int` の先頭。R60.01・01b・01c・L.01・R60.02・R60.08 を取り込み済み）、作業ブランチは `m014/r60.07` である。単位の定義は [units.md](../units.md) の R60.07 の行、方針は [detail.md](../detail.md) 第3.1節の #5、表示の規則は [R60.01 の記録](../r60.01/results.md)（節の範囲パラメータの表示名）に従った。読んだ前段の記録は `r10a/r10a-g-fix3/results.md` の N-3、`r10a/r10a.27n/results.md` の第7節 5、`reviews/RV-R10a.G-chatgpt-confirm.md` の N-3・N-4、`u02/candidates.md` の S1・S9・S10 の影響の行である。ビルドと試験は mpgz690edgew の作業木 `~/src/benitoite-m014/r607` で行い、手元（m4macmini）では走らせていない。

R60 の規則どおり、受理と拒否は変えていない。変えたのは診断の主文・ラベル・注記・補助位置・修正案と、符号の説明（`explain` と生成 Skill に入る）だけである。

## 1. 符号ごとの確定した文

### E0514（失敗の型の食い違いと、節のパラメータの逃げ出し）

節が束縛した型パラメータ・範囲パラメータを含む失敗の型が節の外へ出る形（`propagate_effects` の失敗の型の最初の流入。R10a-G の処置その2）は、失敗の型どうしの食い違いではないので、主文を別の型板に替え、E0401 と同じ逃げ出しの注記と節の補助位置を付けた。

| 欄 | 文 |
|---|---|
| 主文（逃げ出し、`escape_message`） | `failure type `{found}` cannot leave the clause of `{operation}`` |
| 注記（範囲、`escaped_range`） | `` `{param}` is a range parameter of the operation `{operation}`; a failure of this type cannot leave the clause `` |
| 注記（型、`escaped`） | `` `{param}` is a type parameter of the operation `{operation}`; a failure of this type cannot leave the clause `` |
| 補助位置（`clause`） | `` the clause of `{operation}` `` |
| 修正案（`escape`） | `` handle the failure inside the clause of `{operation}`, or raise a value whose type does not mention `{param}` `` |
| 主文・修正案（食い違い、従来どおり） | `` incompatible failure types `{expected}` and `{found}` in one effect set ``、`convert errors explicitly in a failure clause before joining effects` |
| 説明 | 末尾に `A failure type that mentions a type or range parameter bound by a handler clause cannot leave that clause.` を足した |

例（`testdata/handlers/clause-range-failure-escape`）: 基準は `incompatible failure types `Scope.PathIn` and `Scope.PathIn[R]` in one effect set` と `convert …` の修正案だけ、型パラメータ版（`clause-type-failure-escape`）は `` `T` and `T` `` だった。変更後は `failure type `Scope.PathIn[R]` cannot leave the clause of `fetch``、注記で `R` が操作 `fetch` の範囲パラメータであること、補助位置で節を示す。

宣言の `uses` に失敗の型が二つある E0514（`decls.rs` の `check_failure_types`）は、範囲変数を宣言の名前で示すようにした（基準 `Scope.PathIn[_]` と `Scope.PathIn[_]` → `Scope.PathIn[R]` と `Scope.PathIn[S]`）。

逃げ出しの修正案に「Top の型に広げてから投げる」を入れなかった。R10a.27n の I-1 のとおり `Scope.widenPathIn` は節の変数から Top への拡大を断り、RV-R10a.G の N-4 も回避の注記を確かめていないためである。

### E0513（引数を取れないエフェクトの引数）

`Failure.Fail` の失敗の型の数の誤りと、引数を取らないエフェクトへの引数を、主文で分けた。名前解決と型検査の二か所が同じ文を出すように、組み立てを共有の関数 `resolve::effect_arguments_diagnostic` に移した。

| 場合 | 主文 | 注記・補助位置・修正案 |
|---|---|---|
| `Failure.Fail` の型引数が 1 個でない・範囲引数を書いた | `invalid arguments for effect `Failure.Fail` (expected exactly one failure type argument)` | 修正案 `` write one failure type, such as `Failure.Fail[String]` `` |
| 利用者のエフェクトに範囲の字面（`Source["/data/**"]`） | `` effect `{name}` takes no type or scope arguments `` | 注記 `` only `File.Read`, `File.Write`, and `Http.Connect` take scope arguments `` |
| 利用者のエフェクトに範囲パラメータ（`Source[R]`） | 同上 | 注記 `` `{param}` is a range parameter; an effect declared with `effect` cannot take one ``、補助位置 `` range parameter `{param}` is declared here ``（範囲パラメータの宣言の名前）、修正案 `` to bound the targets of an operation, declare the range parameter on the operation and use it in a scoped type, such as `function fetch[range R: path](path: Scope.PathIn[R]) -> Unit` `` |
| その他の引数（`Other[Integer]`） | 同上 | なし |

従来の型板（`invalid type or scope arguments for effect … (expected type argument count: …)`）は表に残した。今はどの経路も使わない。説明に「範囲パラメータを取る標準のエフェクト」と「操作の範囲パラメータは操作自身に宣言する」を足した。

### E0520（範囲引数の誤り）

範囲の種類と範囲パラメータの宣言の位置で分けた。

| 場合 | 主文 | 注記・補助位置・修正案 |
|---|---|---|
| 範囲変数の種類が位置と合わない（効果・範囲付きの値型・別名の範囲の位置。型検査の段） | `` range parameter `{param}` has kind `{found}`, but `{name}` takes a range of kind `{expectedScopeKind}` `` | 補助位置（範囲パラメータの宣言の名前）`` `{param}` is declared here with kind `{found}` ``、修正案 `` declare a range parameter of kind `{expectedScopeKind}` for this position, such as `[range {param}: {expectedScopeKind}]` `` |
| 範囲の位置の名前がどの名前にも解けない（範囲パラメータの書き忘れ。名前解決の段） | 従来の文 `` invalid scope arguments for `{name}` (expected {expectedScopeKind}) `` | 注記 `found: …` に続けて `` `{param}` is not a range parameter of the enclosing declaration ``、修正案 `` to use `{param}` as a range parameter, declare it on the enclosing function, type alias, method, or effect operation, such as `function f[range {param}: {rangeKind}](...)` ``（`rangeKind` は位置の種類 `path`・`host`・`endpoint`） |
| 型などの名前に解ける名前（`File.Read[Integer]`）・字面の誤り | 従来の文 | 従来の `found: …` だけ |

別名の範囲パラメータの位置（`MyPath[R]`）の書き忘れは、別名が宣言した種類で報告するようにした（基準は種類によらず `path` の文を出していた）。説明に範囲パラメータの宣言の形と種類の一致を足した。

### E0105（字句として受け付けない記号）

`|` は篩型で使う記号になったので、`|` だけ別のラベルと修正案にした。ほかの記号（`~`・`#` など）は変えていない。

| 欄 | 文 |
|---|---|
| ラベル（`bar`） | `` `|` is written only inside a refinement type `` |
| 修正案（`bar_help`） | `` in a refinement type, write `|` between the bound name and the condition, such as `Integer{x | 0 < x}`; for a logical or, write `or` `` |
| 説明 | `This symbol is not part of the language. `|` is written only inside a refinement type, between the bound name and the condition.` |

パターンの `|`（E0236）と別名の右辺の `|`（E0237）は専用の符号のままである。

### E0801（知らない属性）

help の一覧に `@proofSteps(n)` を足した: `` the attributes are `@test`, `@test("...")`, `@deprecated("...")`, `@extensible`, `@opaque`, `@external("wasm", "...", "...")`, and `@proofSteps(n)` with a positive decimal integer literal `n` ``。

### E0476〜E0480

| 符号 | 変更 |
|---|---|
| E0476・E0477・E0478 | 修正案 `lambda` を足した: `` write a `lambda ... end lambda` that takes the placeholder values as parameters and makes the call ``。主文・ラベル・説明は変えない |
| E0479 | 説明の `The dictionary of a class` と `carrier type` を、表のほかの符号と同じ語（trait・the type without the refinement）に改めた: `The implementation of a trait is selected by its target type, and a refinement type cannot have an implementation of its own. Implement the trait for the type without the refinement, and use the value where the refinement is known, or pass the refinement's condition as a value argument.`。ラベル `a refinement type is written in the implementation target` と修正案 `implement the trait for the type without the refinement` を足した |
| E0480 | 変えない（文と説明が前の欄の参照を頂上の篩に限る理由と直し方を既に示している） |

## 2. 変えた関数と行数

行数は `git diff --numstat 237a30d9e HEAD`（本書を除く）。

| ファイル | 行数 | 関数 |
|---|---|---|
| `src/diag/codes.rs` | +34 −16 | E0105・E0476〜E0480・E0513・E0514・E0520・E0801 の行だけ |
| `src/typeck/solve.rs` | +50 −40 | `render_failure`（逃げ出しの注記を E0514 にも付け、E0514 の逃げ出しの主文と修正案を選ぶ） |
| `src/typeck/decls.rs` | +90 −24 | `Scope` に欄 `range_decls`（範囲パラメータの名前と宣言の位置）、`parameters`、`check_failure_types`、`declared_uses` の E0513、`check_range_variable_kind`、別名の範囲変数の種類の検査、`range_variable_kind_error`（新規） |
| `src/resolve/scope.rs` | +135 −32 | `effect_arguments`、`range_parameter_argument`・`undeclared_name`（新規）、`range_argument_error`（引数を型式で受ける）、`scope_names`、`scope_error`・`scope_error_builder`・`undeclared_range_error`（新規）、`effect_arguments_diagnostic`・`kind_word`（新規）、`alias_range_kinds` を `pub(super)` に |
| `src/resolve/walk.rs` | +16 −6 | `type_arguments`（別名の範囲の位置の種類） |
| `src/resolve/text.rs` | +4 | 種類の語 `PATH_KIND`・`HOST_KIND`・`ENDPOINT_KIND` |
| `src/resolve/mod.rs` | +1 | `effect_arguments_diagnostic` の再公開 |
| `src/syntax/parser/foreign.rs` | +8 | `report_unclaimed` の `|` の腕 |
| `src/typeck/calls.rs` | +8 −1 | `report_unmappable_partial` |
| `src/typeck/tests/refinement.rs` | +55 | 第4節 |
| `tests/cli_process/scoped_diagnostics.rs` | +1 −1 | E0513 の主文の期待 |
| `skill/references/diagnostics.md` | +30 −6 | `cargo run -p benitoite --example gen_skill` で作り直した |

型と公開の関数の名前は変えていない。`Scope`（`typeck::decls` の `pub(super)` の型）に欄を一つ足し、`Resolver::range_argument_error` の引数を `span` から型式と名前解決の文脈に替えた。どちらも非公開の補助である。

型板に足した引数（`param`・`operation`・`rangeKind`・`found`・`expectedScopeKind`）は、新しい golden と lib の試験で値が埋まることを確かめた（第4節。`{param}`・`{operation}` が残らないことを lib の試験で確かめ、golden の全文にも `{` の型板の残りが無い）。

## 3. ゴールデン

`BENITOITE_BLESS` なしで `--test golden` を全件走らせ、差分の出た 4 件だけを `BENITOITE_GOLDEN_FILTER` で一件ずつ作り直した（無関係の環境依存のファイルは作り直していない）。差分は全件読み、主文・修正案の変更だけであること（符号・位置・件数は同じ）を確かめた。新しい golden 8 件は `BENITOITE_GOLDEN_FILTER` で一件ずつ作った。

### 3.1 書き直した `.diag.json`（4 件。いずれも F-CONN の承認済みの期待の証拠、`r50/r50.20c/expected.json` の行）

| ファイル | 符号 | 変更 | 旧の大きさ | 旧の SHA-256 | 新の大きさ | 新の SHA-256 |
|---|---|---|---:|---|---:|---|
| `testdata/handlers/f1-arguments-extra.diag.json` | E0513 | 主文、修正案 `failure` | 383 | `b333f16a391f5aa839ea027beab7b78656a8ee5c79d9c7294e07da99d850b41e` | 426 | `9d7f38110d01674c42cc27174b2d3c0f8053d8e1e4469372928b798ddcc8db71` |
| `testdata/handlers/f1-arguments-missing.diag.json` | E0513 | 主文、修正案 `failure` | 385 | `b4d25ec19e059ca07dbf260288df322da9641f3e854de4c3f5126f9904fe38e4` | 428 | `826cb25df312f6aa2d94e805fba66f275322bb6aaf834be23b7a7440c670b4b4` |
| `testdata/handlers/f1-arguments-ordinary.diag.json` | E0513 | 主文 | 380 | `912d59a06276d26157d6be39702a342bc0b13368f459127dbcd7a535eab7bcdd` | 310 | `5752b71fc0894bd4325d5c763dad6439fdc065107911ad5fd4cac62414f54e5e` |
| `testdata/syntax/c11-attribute-unknown.diag.json` | E0801 | 修正案の一覧 | 449 | `638f2a28e4dd209cdac4eb7d7010d4a30e2fdd544968038f0f1e4a53e84ddbf6` | 511 | `fdacd57f411600816a12ab7f861e5f64f4006c274a62cfef0f4b3133ee872ef5` |

E0514 の既存の golden 12 件、E0105 の 3 件、E0513 のほかの件は変わらなかった（逃げ出しでない E0514 と `|` でない E0105 の文を変えていないため）。

### 3.2 足した golden（8 件。各 `.bnt`・`.mode`（`check`）・`.exit`（`2`）・`.diag.json`）

| ファイル | 符号（件数） | 大きさ | SHA-256 |
|---|---|---:|---|
| `testdata/lexical/refinement-bar-outside.diag.json` | E0105 ×1 | 483 | `4f90453f385d15626cce6fd8b46701ffba632feba24dd81a121775f8c5181885` |
| `testdata/effects/range-effect-arguments.diag.json` | E0513 ×3（Fail・字面・範囲パラメータ） | 1601 | `c5960c30ba40b6946fc8542abdbd195390d7f44442a9191bac6365f6872c0cd6` |
| `testdata/handlers/clause-range-failure-escape.diag.json` | E0514 ×1 | 735 | `fb568ef3e2dd5ff982b442a4ab21dd288d329e685e7af64bbe602db03ba9ee4f` |
| `testdata/handlers/clause-type-failure-escape.diag.json` | E0514 ×1 | 718 | `7ec43a3c169007ab7333af2cb34c887187e0a43a24d2555f3917a17fe65734d8` |
| `testdata/types/range-parameter-arguments.diag.json` | E0520 ×3（書き忘れ 2・型の名前 1） | 1593 | `48bff2781c3d67fb306df46e1e4f60b0917d58bee058c623dd78d22cb0509595` |
| `testdata/types/range-parameter-kind.diag.json` | E0520 ×3（値型・効果・別名の種類の不一致） | 2001 | `8c4eea97a375bb81ccd558022154121a17b08aec35f698caf18147c5734323f5` |
| `testdata/types/refinement-implementation-target.diag.json` | E0479 ×1 | 462 | `278b0499736bf1c47876f725ba83b4c3a7d06e393808d96691f55eee473057a1` |
| `testdata/types/refinement-partial-placeholder.diag.json` | E0476 ×1 | 524 | `243592693903746c7ea3483a96340673f5c8cfabef276ead551f50c5bc4dda96` |

E0477・E0478・E0480 の golden は足していない。E0477・E0478 は E0476 と同じ関数・同じ修正案の鍵を通り、lib の試験（`typeck::tests::refine_check`）が符号を確かめている。

## 4. 試験

足した・変えた試験（test-audit の作成時の関門に従った）:

- `typeck::tests::refinement::clause_range_variable_does_not_escape_the_clause`: 失敗の型の行（E0514）に、主文・注記・節の補助位置・修正案が範囲パラメータの名前 `R` で出ることを足した。
- `typeck::tests::refinement::clause_range_variable_does_not_escape_through_the_effect_variable`: 範囲パラメータ版と型パラメータ版の E0514 に同じ確かめを足した。
- 補助 `assert_clause_failure_escape`（新規）: 上の二つが共有する。型板の `{param}`・`{operation}` が残らないことも確かめる。守る契約は「逃げ出しの E0514 が逃げたパラメータと節を名指しし、失敗の型の食い違いの文にしない」こと。逃げ出しの注記を E0514 で付けない、`param` を空にする、修正案を `convert` に戻す、のいずれの退行でも失敗する。
- `tests/cli_process/scoped_diagnostics.rs` の `scoped_diagnostic_fields_and_effect_repairs_reach_cli`: E0513 の主文の期待を新しい文に改めた（CLI の JSON に届くことの確かめは変えない）。

E0513・E0520・E0105・E0476・E0479・E0801 の新しい文は、golden（第3節）が CLI の JSON の全文で固定する。

### 4.1 受理の変化 0 件の確かめ

- 書き直した golden 4 件は、符号の列（E0513 ×1、E0513 ×1、E0513 ×1、E0801 ×1）・主位置・件数・終了状態が基準と同じで、変わったのは `message` と `helps` だけである。
- 足した golden 8 件の入力は、作業の最初に基準の処理系で同じ形（`r607-probe` の入力）を `check` にかけ、符号の列と件数が変更後と同じであることを確かめた（E0105 ×2、E0513 ×3、E0514 ×1・×1、E0520 の各件）。E0476・E0479 は既存の lib の試験の入力と同じ形である。
- 関係する統合テストは、符号を確かめる期待を変えずに全て通った（`cli_process` 46・`declarations` 37（ignored 1）・`refinement_domains` 81・`skill_docs` 20・`scoped_calls` 69・`scope_annotations` 8・`spec_examples` 7・`desugar_export` 100（ignored 4）・`golden` 2）。受理か拒否を変える必要は出なかった。

### 4.2 走らせたコマンド（mpgz690edgew の作業木。重いものは `systemd-run --user --scope -q -p MemoryMax=24G -p MemorySwapMax=0` の下）

| コマンド | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `cargo build -q -p benitoite --tests --examples`（基準） | 0 | 約 4 分 | 基準の処理系で入力の診断を確かめた |
| `cargo test -q -p benitoite --lib -- typeck::tests::refinement::clause_range resolve:: syntax:: diag:: typeck::tests::refine_check` | 0 | 46 秒 | 424 件成功、1 件 ignored |
| `BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=<新しい 8 件を一件ずつ> cargo test -q -p benitoite --test golden` | 0 | 各数秒 | 8 件を作った |
| `cargo test -q -p benitoite --test golden`（作り直しなし） | 101 | 82 秒 | 4 件の差分（第3.1節）だけ。ほかに、手元から送った tar が macOS の `._*` を作り、その `.mode` が UTF-8 でないという失敗 7 件が出た。`._*` を消して以後は出ていない（リポジトリには入っていない） |
| `BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=testdata/<4 件>.bnt cargo test -q -p benitoite --test golden` | 0 | 各数秒 | 4 件を作り直した |
| `cargo run -q -p benitoite --example gen_skill` | 0 | 数秒 | `skill/references/diagnostics.md` だけが変わった（+30 −6） |
| `cargo test -q -p benitoite --no-fail-fast --test cli_process --test declarations --test refinement_domains --test skill_docs --test scoped_calls --test scope_annotations --test spec_examples` | 0 | 90 秒 | 全て成功（第4.1節） |
| `cargo test -q -p benitoite --no-fail-fast --test desugar_export --test golden` | 0 | 2 分 27 秒 | 全て成功 |
| `bash scripts/check.sh --level work --base 237a30d9eaade399928a44120661d66ed6dc02e6 --test golden --test scoped_calls --test scope_annotations --test skill_docs --dry-run` | 0 | 数秒 | fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally を選んだ |
| `bash scripts/check.sh --level work --base 237a30d9eaade399928a44120661d66ed6dc02e6 --test golden --test scoped_calls --test scope_annotations --test skill_docs`（HEAD `1895a579c02bd5b5bfcfd2ffb16975e3af29457d`） | 0 | 4 分 57 秒（02:15:25〜02:20:22） | 一度で成功。fmt・clippy（lint_default）・lib 2,154 件成功（ignored 34）・`golden` 2・`skill_docs` 20・`scoped_calls` 69・`scope_annotations` 8 件成功・source_rules・skill_generated（生成 Skill の差なし）・spec_tally |

## 5. 推す案で進めた点

1. E0514 の逃げ出しは主文を別の型板（`escape_message`）に替えた。単位の定義は注記を付けることだけを挙げるが、型パラメータ版の主文が `` `T` and `T` `` のままでは何が食い違うかを示さず、範囲版も期待側の `Scope.PathIn` は利用者が書いた型ではない（節の変数を Top に広げた型）ためである。符号は E0514 のままである。
2. E0514 の逃げ出しの修正案は「節の中で捕える」か「パラメータを含まない型の値を投げる」に限った（第1節の E0514 の末尾の理由）。
3. E0513 の組み立てを名前解決と型検査で共有した。型検査の経路は名前解決が先に断るので、今の入力では届かない。届いたときに別の文を出さないためである。
4. E0520 の書き忘れの修正案は、名前がどの名前にも解けないときだけ出す。型の名前（`Integer`）や型パラメータの名前に「範囲パラメータとして宣言せよ」と案内しないためである。
5. 別名の範囲の位置の誤りを、別名が宣言した種類で報告するようにした（基準は常に `path` の文）。文だけの変更で、受理は変わらない。
6. E0476〜E0478 にラムダの修正案、E0479 にラベルと修正案を足した。説明に既にある直し方を、LLM が読む修正案の欄にも出すためである（設計原則 4）。E0480 は変えなかった。
7. E0105 の `|` は、ほかの記号と同じ主文（`unexpected symbol`）を保ち、ラベルと修正案だけを替えた。合併型（`Integer | String`）にも同じ案内が出る。合併型の専用の案内は E0237（別名の右辺）にだけある。

## 6. 計画からのずれと申し送り

- 見込み 45〜60 分に対し、能動の時間は約 50 分だった（利用の制限で 00:25 頃から 02:12 まで止まった。外側の時間は 00:02〜00:25 と 02:12〜02:25）。
- **.23 へ**: 書き直した 4 件（第3.1節）は F-CONN の承認済みの期待の証拠である。新旧の大きさと SHA-256 は第3.1節にある。足した 8 件は証拠に無い新しい入力である。
- **.22 へ**: 01-06「エフェクトの宣言とハンドラの型付け（初回リリース版）」か 02-10 に、節のパラメータを含む失敗の型の逃げ出しの診断（E0514 の主文・注記）を書く候補がある。RV-R10a.G の N-4（Top への広げを推論せずに断る範囲）の記述と合わせる。
- **取りまとめへ（この単位の符号の外なので触っていない）**: E0247（`attributes are written with `@` and a lowercase name`）の修正案 `other` の属性の一覧は `@extensible`・`@opaque`・`@proofSteps(n)` を欠く。E0802 の説明は `@proofSteps` を付けられる宣言（トップレベルの関数）を挙げない。E0220 の説明「Attribute arguments are string literals」は `@proofSteps(n)` の整数の引数と合わない。どれも u02 の S10 の影響の行（E0801 の help の一覧・E0220 の扱い）に近く、どの単位が直すかを決めてほしい。
- mpgz690edgew に残したもの: 作業木 `~/src/benitoite-m014/r607`（ブランチ `m014/r60.07`、target を含む）、入力 `~/src/benitoite-m014/r607-probe/`、bundle `r607-base.bundle`・`r607-1.bundle`、記録 `r607-*.log`・`r607-*.sh`・`r607*.patch`・`r607*.tgz`・`r607-old-sums.txt`。
