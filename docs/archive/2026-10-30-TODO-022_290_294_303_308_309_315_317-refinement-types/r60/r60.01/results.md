# R60.01 の結果

基準 B_WORK は `3c0d927c651fc4a6e2bd5dffdaab73eeed68234c`（R60 の統合の枝の開始版）、作業ブランチは `m014/r60.01` である。単位の定義は [units.md](../units.md) の R60.01 の行、表示の形は [signatures.md](../signatures.md) 第1.4節、方針は [detail.md](../detail.md) 第5節の J-R60-10（設計者の決定: 案 B、表示を全ての読者で変える）に従った。ビルドと試験は m1macmini の作業木 `/Users/tecogonaz/src/benitoite-m014/r60a` で行い、手元（m4macmini）では走らせていない。

## 1. 変えたこと

表示の関数は `Ty::show`（と同じ関数を使う `show_qualified`）の一つのままで、全ての読者が同じ書式を使う。

| 対象 | 開始版の表示 | 新しい表示 |
|---|---|---|
| 構成子の判定 | `constructor_is(v, Circle)` | `Shape.isCircle(v)`（名前解決が判定の関数に付ける `data の名前.is構成子の名前`） |
| 本体の局所 | `#17`（実際には、局所を含む層を表示せず基の型だけを示していた） | 利用者の束縛の名前（`v < limit`）。名前を引けない局所を含む層は従来どおり基の型だけを示す |
| 引数のスロット | `#17.0`（表示しない層の扱い） | 変えない。含む層は基の型だけを示す（弱め方の「名前の引けない項を空にする」） |
| 浮動小数点数の分類 | `float_class(Float, v, finite)` | `Float.isFinite(v)`・`Float32.isNaN(v)` など。`isInfinite` は二つの判定の `or` |
| 文字の範囲 | `characters_in(v, 'a', 'z')` | `String.charactersIn(text: v, minimum: 'a', maximum: 'z')` |
| パスとホストの所属 | `member(Path, v, ["/data/**"])` | `Scope.pathMatches(pattern: "/data/**", path: v)`・`Scope.hostMatches(pattern: …, host: v)`。端点は判定の関数が無いので従来の形 |
| measure | `String.bytes`・`String.characters`・`Character.code` | `String.byteLength`・`String.characterCount`・`Character.toInteger`（標準ライブラリの関数の名前） |
| 論理 | `and(a, b)`・`or(a, b)`・`not(a)` | `a and b`・`a or b`・`not (a)`。`and` と `or` を混ぜる位置は括弧で囲み、同じ演算子の入れ子は括弧なしで並べる |
| 不等 | `a != b` | `a <> b`（01-02 の比較の演算子） |
| 減算 | `x + -1`・`x + -y` | `x - 1`・`x - y` |
| 宣言の範囲変数 | `[R]`（名前を引けないときは `[rvar 0]`） | `[R]`（名前を引けないときは `[_]`） |
| 節の範囲変数 | `[rvar 0]`（外の関数の `var 0` と同じ表示） | 節の操作が宣言した名前 `[R]`。外の宣言かほかの節の範囲パラメータと同じ名前なら `[R of fetch]` のように操作の名前を添える。節の表を持たない読者は `[_]` |

変えた関数（`crates/benitoite/src/types/mod.rs`）: `show_pred`（論理の中置と括弧）、`logic_operand_needs_parens`（新規）、`show_pred_leaf`、`show_term`、`show_arithmetic_operand`（新規）、`local_display_name`（新規）、`tester_display_name`（新規）、`refinement_is_displayable`、`text` の定数と `tester`・`float_tester`・`measure`・`clause_range_variable` など。`TyNames` に欄 `clause_ranges` と型 `ClauseRangeNames` を足した。`crates/benitoite/src/types/builtin.rs` の `RangeIndex::suffix_in` を新設し、`suffix` はその名前の表なしの形にし、使う所の無くなった `suffix_named` を消した。`crates/benitoite/src/typeck/context.rs` に `clause_range_names` を足し、`range_index_suffix`・`show_type_qualified`・篩の不一致の診断、`typeck/solve.rs` の E0501 の表示へ節の表を渡した。`TyNames` を作るほかの 14 か所は `clause_ranges: &[]` を足しただけである（節の表を持たない読者）。

行数（開始版からの差、`git diff --numstat`）: `types/mod.rs` +463 −95（うち lib の試験 2 件で約 +250）、`types/builtin.rs` +36 −10、`typeck/context.rs` +22 −9、`types/refine.rs` +20 −4（試験の期待）、`typeck/tests/refinement.rs` +20 −1（試験）、その他 11 ファイル各 +1〜2。

### 推す案で進めた点（設計の決定に無い選択）

1. 節の範囲変数の区別の書き方を `[R of fetch]` とした。E0401 の注記 `escaped_range` の「`R` is a range parameter of the operation `fetch`」と同じ語順で、利用者の構文と取り違えない形である。名前が衝突しないときは `[R]` だけにする。
2. 名前を引けない範囲変数を `[_]` とした。型パラメータの名前を引けないときの `_` と同じ扱いで、内部の番号を出さない。
3. 論理の演算子を中置と前置に改め、`!=` を `<>` に、負の項との和を減算に戻した。signatures.md 第1.4節は判定の関数名と束縛名だけを挙げるが、`and(…)`・`!=` も利用者が書けない内部の形であり、同じ表示の関数の中で直した。`and` と `or` を混ぜる位置は 01-02 の優先順位では不要な場合も括弧で囲む（標準ライブラリの署名の書き方と同じ）。`not` の被演算子は常に括弧で囲む。
4. 本体の局所（`TermVar::Local`）は名前解決の束縛の名前で示し、その層を表示するようにした。開始版は局所を含む層を基の型だけで示していた。同じ名前で束縛し直した二つの局所は区別しない（弱め方の「区別できない二つの変数を同じ名前で出す」）。
5. 判定の関数の名前は、名前解決と同じ規則（`data の名前.is構成子の名前`）で組み立てる。判定の関数を作らない data（構成子の名前が重なる data、標準ライブラリの data）の構成子の判定は、型検査の下ろしが判定の関数からしか作らないので現れない。
6. 引数のスロットを含む層、`decimal_represented`、端点の `member`、`Float64(0x…)` の浮動小数点数の字面、構成子の値の `Circle[…]` は変えていない（前の二つは利用者の書ける判定が無い、後の二つは今回の対象の内部の表記の外）。

## 2. `Ty::show` の読者の棚卸し

`git grep` で `src`・`examples` の `Ty::show`・`show_qualified`・`RangeIndex::suffix*`・`TyNames {` と、本体の `show_type*` を数えた（試験を除く）。detail の「約 20 か所」に対し、表示の呼び出しは 25 か所、`show_type*` の出現は型検査の 11 ファイルの 30 か所（定義を含む）である。

### 2.1 診断（この単位で新しい表示に移った。人向けの文）

| 読者 | 場所 | 渡す名前の表 | 備考 |
|---|---|---|---|
| 本体の型の表示（E04 の型の不一致の全般ほか） | `typeck/context.rs` の `show_type_qualified`（`show_type`・`show_type_with`・`show_type_named` を経て `calls.rs`・`consts.rs`・`effects/special.rs`・`generate.rs`・`pattern_ext.rs`・`refinement_check.rs`・`solve.rs`・`solve/layers.rs`・`traits/mod.rs`・`traits/solve.rs` の 30 か所） | 型・効果・範囲・節の名前 | 節の範囲変数が宣言の名前になった（第4節の確かめ） |
| 篩の不一致の期待と実際（E0454 など） | `typeck/context.rs` 3600 行付近 | 型・効果・範囲・節 | |
| 範囲の添字の表示（E0519 の注記・修正案、効果の名前） | `typeck/context.rs` の `range_index_suffix` → `scoped_calls.rs` の `remember_range_names`、`effects/declarations.rs` | 範囲・節 | 節の変数も同じ `suffix_in` を通る |
| E0519 の注記の範囲（名前の表に無い添字） | `typeck/text.rs` の `scope_index`（`RangeIndex::suffix`） | なし | 名前を引けない範囲変数は `[_]` |
| E0501 の `Failure.Fail[…]` | `typeck/solve.rs` 4125 行 | 型・効果・範囲・節 | |
| E0514 の期待と実際 | `typeck/decls.rs` 1188・1193 行 | 型パラメータだけ | 範囲変数は `[_]`。E0514 の文言の見直しは .06・.07 |
| E0403 の実際の型 | `typeck/generate.rs` 761 行 | なし | |
| 型クラスの実装の診断（E03・E06 系の `ty`） | `typeck/traits/collect.rs` の `show`（`traits/impls.rs` の 5 か所） | 型・効果パラメータ | |
| 衝突する型構成子の表示名の集め | `typeck/context.rs` の `qualified_type_names` | なし | 型構成子の名前だけを読み、述語と範囲を表示しない |
| 外部の照合の E1008・E1009・E1010 | `external/check.rs` 724・815 行（`unsupported`・`mismatch`） | 型・効果パラメータ | detail は `external/check.rs` を生成物に数えたが、この二つは診断である。篩や範囲変数を含む型でこの診断が出るかは確かめていない。開始版の golden（`testdata/external`）は作り直しが要らなかった |

### 2.2 実行時の値・実行時の報告（.01b・.01c の追随の対象）

| 読者 | 場所 | 観測 | この単位での変化 |
|---|---|---|---|
| `Refinement.check` の `CheckError.expected` | `ir/desugar/refinement_check.rs` 65 行の `target.show(&names)` → `check_plan` の `expected` → `builtins/funcs/refinement.rs` | 実行時の値と、その Show。JSON の生成した decode の `Codec.ConversionError.expected` にも入る | 変わる。`tests/l21_json.rs` の 2 件が失敗する（第3.2節）。範囲の名前の表を渡していない（`range_params: &[]`）ので、範囲変数は `[_]` になる |
| 外部の関数の結果の篩の検査 | `external/check.rs` 526 行 → `ExternalSpec.result_check` → `external/runtime.rs` の `RuntimeError::ExternalRefinement` | 実行時の報告の文 | 篩の述語の表示が変わりうる。detail は生成物に分類したが、読むと実行時の報告である |

### 2.3 生成物

| 読者 | 場所 | 出力 | この単位での変化 |
|---|---|---|---|
| 生成 Skill の標準の署名 | `cli/tools/skill/generate.rs` 468 行 | `Failure.raise[T, E]` の署名だけ（ほかの標準の署名はソースの字面を写す） | 篩と範囲変数を含まないので変わらない |
| derive の在庫の `metadata.resolved` | `examples/derive_inventory/mod.rs` 104 行の `show`（184 行の欄、337 行の別名の欄） | 在庫の JSON の表示用の欄 | 欄の篩の述語の表示が変わりうる。範囲の名前の表を渡していない |
| try の移行の在庫の `Failure.Fail[…]` | `examples/try_actions_inventory.rs` 48 行 | 移行の道具の `effective_effects` の文字列 | 篩か範囲変数を持つ失敗の型だけが変わる。detail の一覧に無かった読者である |
| IR の実装の名前 | `ir/desugar/decls.rs` 597・613・614 行 | `Show[Shape]` などの実装の名前 | 篩は消してから表示し、実装の頭は範囲パラメータを持てない（E0345）ので変わらない |

### 2.4 derive の版の確かめ（.01c の前提）

`metadata.resolved` は、意味ハッシュの入力・生成記録・承認済みの manifest の照合の**どれにも入らない**。

- 意味ハッシュ: `tools/derive/derive.py` の `structure` は `record_structure`（`semantic_type` の木）と依存・カスタム関数の署名・設定から作り、欄の `metadata` を読まない。`test_derive.py` の `test_v4_reader_and_semantic_hash_contract` が `metadata` を `{'resolved': 'unrelated display', …}` に変えても `structure` が同じであることを確かめている。
- 在庫の README（`crates/benitoite/examples/derive_inventory/README.md` 114〜115 行）も「Positions and this metadata never define type identity or semantic hashes」と定める。`tools/derive/README.md` も「display metadata」をハッシュの外と書く。
- 生成記録（`recordAfter`）は `structure` の行の並びであり、`metadata` を含まない。
- 承認済みの manifest の照合（`apply`）は、版・root・設定・入力の集合と入力ファイルの SHA-256 を照合し、`prepare()` で作り直した計画と比べる。計画の行は生成した本体のバイト列と入力のハッシュであり、在庫の JSON 自体のハッシュを含まない。テンプレートの失敗の文（`unsupported JSON field type: …`）は在庫の `metadata` ではなく、`derive.py` の `resolved_type` が型の木から作る。

したがって、表示の変更は生成規則の版 `GENERATOR_VERSION = '3.2.0-refinement'` と意味ハッシュの版 `HASH_VERSION = 5` を変える必要がない。.01c は `test_derive.py` を走らせて在庫の表示だけが変わることを確かめればよく、生成記録と承認済みの manifest を作り直す必要は無いと見込む（作り直しが要る結果が出たら、その時点で取りまとめへ返す）。

## 3. 検査

### 3.1 局所の試験

| コマンド（m1macmini の作業木） | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `cargo build -p benitoite --lib --tests` | 0 | 158 秒 | 誤り・警告なし |
| `cargo test -p benitoite --lib -q -- types:: typeck::tests::refine` | 0 | 約 60 秒 | 420 件成功、3 件 ignored |
| `cargo test -p benitoite --lib -q` | 0 | 153 秒 | 2,151 件成功、34 件 ignored |
| `cargo test -p benitoite -q --test golden`（`BENITOITE_BLESS` なし） | 0 | 97 秒 | 2 件成功。作り直しの要る golden は無かった |
| `cargo test -p benitoite --lib -q -- typeck::tests::refinement::clause_range types::tests`（試験の追加の後） | 0 | 約 30 秒 | 32 件成功 |

足した・変えた試験（test-audit の作成時の関門に従った）:

- `types::tests::refinement_predicates_show_written_forms`（新規、表の形 7 行）: 判定の関数・局所の名前・浮動小数点数の分類・文字の範囲・所属・measure・中置の論理と `<>`・減算と、名前を引けない構成子と局所の層を基の型で示すこと。持ち主の境界は公開の `Ty::show` である。
- `types::tests::range_variables_show_declared_names_and_distinguish_clauses`（新規、表の形 7 行）: 宣言の範囲変数の名前、名前を引けない `[_]`、節の変数の名前、外の宣言とほかの節との衝突の区別。
- `types::tests::indexed_type_identity_display_and_signature_instantiation`: 範囲変数の期待を `[rvar 0]` から宣言の名前 `[R]`・`[S]` に改めた。
- `types::refine::tests::failure_types_keep_order_and_display`: 期待を `constructor_is(v, C9)` から `Shape.isC9(v)` に改め、data の束縛を表に足した。
- `typeck::tests::refinement::clause_range_variable_does_not_escape_the_clause`: 型検査が節の表を表示へ渡す接続を確かめるため、全ての行で診断に `rvar` が無いこと、二つの行で `Option[Scope.PathIn[R]]`・`Option[Scope.PathIn[R of fetch]]` が出ることを足し、外の関数と節が同じ名前 `R` の行を足した。基準の版の実行ファイルでは、この二つの形の診断が `found `Option[Scope.PathIn[rvar 0]]`` だった（第4節）。

### 3.2 実行時の値と生成物の読者の統合テスト（参考の直接の実行。work には含めない）

.01b・.01c の読者が受ける変化を知るため、版 `f5b083ffb`（表示の変更と試験の追加。この後の整形と clippy の対処は表示の結果を変えない）で一度だけ走らせた。

```sh
cargo test -p benitoite --no-fail-fast -q --test l21_json --test checked_args --test runtime_builtins \
  --test spec_examples --test stdlib_doc_examples --test skill_docs --test declarations --test verify \
  --test reference_examples --test desugar_export --test cli_process --test test_command
```

cargo は `error: 1 target failed`（`l21_json`）で失敗を返した（終了の値は記録の取り方の都合で残っていない）。外側の時間 4 分 35 秒（22:13:36〜22:18:12）。

| 試験 | 結果 |
|---|---|
| `checked_args` 11・`cli_process` 46・`declarations` 37（ignored 1）・`desugar_export` 100（ignored 4）・`reference_examples` 1・`runtime_builtins` 35・`skill_docs` 8・`spec_examples` 7・`stdlib_doc_examples` 1・`test_command` 52・`verify` 3 | 成功 |
| `l21_json` | 7 件中 2 件が失敗: `refined_decode_rejects_first_failing_field`・`refined_record_decode_checks_in_order`。生成した decode の `Codec.ConversionError.expected`（`Refinement.CheckError.expected` の値）の期待が旧い表示のためである（第6節の .01b への申し送り）。直していない |

`random_programs`（参照インタプリタと VM の比較、予算 180 秒）は .01b の work が名指しするので、ここでは走らせていない。

### 3.3 作業末の work

m1macmini の作業木（HEAD `1c0619591c1f01a8151cbbc7008e2ed4c853907b`）で、先に `--dry-run` で選択を確かめた（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally。formal_build は選ばれない）。

```sh
bash scripts/check.sh --level work --base 3c0d927c651fc4a6e2bd5dffdaab73eeed68234c \
  --test golden --test refinement_domains --test scoped_calls
```

| 回 | HEAD | 終了 | 外側の時間 | 結果 |
|---|---|---:|---:|---|
| 1 | `4680af223` | 1 | 数秒 | fmt で失敗（新しいコードの整形の差）。別機の `cargo fmt --all` の差を当てた（`954a8b879`）。続けて別機で直接走らせた clippy（work と同じ構成）が `wildcard_enum_match_arm` を 4 件出したので、分岐を書き直した（`1c0619591`） |
| 2 | `1c0619591` | 0 | 4 分 53 秒（22:23:03〜22:27:56） | lib 2,151 件成功（ignored 34）、`golden` 2・`refinement_domains` 81・`scoped_calls` 69 件成功、clippy・fmt・source_rules・skill_generated（生成 Skill の差なし）・spec_tally 成功 |

この後の変更は本記録だけである。

## 4. 内部の表記が人向けの診断に出る golden と試験

開始版でも、`testdata` の `.diag.json` 492 件に `rvar 数字`・`constructor_is`・`#数字` を含むものは 0 件だった（`git grep -E 'rvar [0-9]|constructor_is|#[0-9]'`）。篩の述語を表示する golden は `Integer{x | 0 < x}` の 1 件だけで、その表示は変わらない。Rust の試験の期待で内部の表記を含むのは、`types/refine.rs` の `constructor_is(v, C9)` の 4 行と、`types/mod.rs` の `Scope.PathIn[rvar 0]`・`[rvar 1]` の 2 行で、いずれも第3.1節で改めた。`tests/l21_json.rs` の `and(…)`・`String.characters(…)`・`+ -` は実行時の値の期待であり、.01b が直す（第3.2節）。

開始版の処理系で内部の表記が人向けの診断に出る経路を、m1macmini で入力を作って確かめた。節の範囲変数を節の外へ出す二つの形（外の関数が範囲パラメータを持たない形と、同じ名前 `R` を持つ形）は、開始版で `found `function(x: _) -> Scope.PathIn[rvar 0]``・`found `Option[Scope.PathIn[rvar 0]]``、この単位の後で `Scope.PathIn[R]`・`Option[Scope.PathIn[R of fetch]]` になった。R10a.29 の判定の関数を関数の値として呼ぶ形（`constructor_is(#17.0, #46)`）は、開始版で既に診断が出なくなっていた（R10b の受理の拡大による）。

完了条件「内部の表記が人向けの診断の文に出る golden と試験が 0」は、golden 0 件・診断の文を確かめる試験 0 件で満たす。

## 5. 書き直した `.diag.json`

0 件。`BENITOITE_BLESS` なしの `--test golden` が通り、診断の golden の作り直しは要らなかった。F-CONN の承認済みの期待の証拠（R50.20c の 389 行）は、この単位では変わらない。

## 6. 計画からのずれと申し送り

- 見込みの「E0401 の golden 41 件の差分の読み」は要らなかった。篩の述語や範囲変数を表示する E0401 の golden が無いためである。
- detail が生成物に数えた `external/check.rs` は、526 行が実行時の報告、724・815 行が診断である（第2節）。`examples/try_actions_inventory.rs` は detail の一覧に無かった読者である。
- **.01b へ**: `tests/l21_json.rs` の `refined_decode_rejects_first_failing_field` と `refined_record_decode_checks_in_order` が失敗する（第3.2節）。期待の `Integer{n | and(3 <= n, n <= 12)}`・`String{s | and(2 <= String.characters(s), …)}`・`Span{s | Span.high(s) + -Span.low(s) <= 10}`・局所を含む層の基の型 `Integer` が、新しい表示 `Integer{n | 3 <= n and n <= 12}`・`String.characterCount`・`Span.high(s) - Span.low(s) <= 10`・`Integer{h | a <= h}` に変わるためである。直していない。`ir/desugar/refinement_check.rs` は範囲の名前の表を渡していないので、範囲変数を含む期待型は `[_]` になる。必要なら .01b で本体の範囲パラメータの名前を渡す。`external/check.rs` 526 行の実行時の報告も同じ表示を使う。
- **.01c へ**: derive の版を上げる必要は無い（第2.4節）。`metadata.resolved` の表示だけが変わる。try の移行の在庫の `Failure.Fail[…]` も同じ表示を使う。
- **.22 へ**: 02-10「型の表示」に、篩の述語と範囲変数の表示の規則（判定の関数・局所の名前・中置の論理・節の範囲変数の区別・名前を引けない `[_]`）を書く。今の 02-10 には述語の表示の記述が無い。
- signatures.md 第1.4節の「反例の値」の行（`name = value`）は、反例を示す .02・.03 の範囲であり、この単位では扱っていない。
