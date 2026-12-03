# R60.01b の結果

基準 B_WORK は `da88d87e91cb262817a8d23c60fefc220f82cbd4`（R60.01 の最後）、作業ブランチは `m014/r60.01b` である。単位の定義は [units.md](../units.md) の R60.01b の行、方針は [detail.md](../detail.md) 第5節の J-R60-10（設計者の決定: 案 B、表示を全ての読者で変える）に従い、R60.01 の棚卸し（[r60.01/results.md](../r60.01/results.md) 第2.2節・第6節）の申し送りを受けた。ビルドと試験は m1macmini の作業木 `~/src/benitoite-m014/r60b` で行い、手元（m4macmini）では走らせていない。

## 1. 変えたこと

R60.01 が `Ty::show` を変えたので、`Refinement.check` の拒否が返す `CheckError.expected` とその Show は、この単位の前から新しい書式（判定の関数・局所の名前・中置の論理など）になっていた。この単位は、残っていた名前の表の差を埋め、試験の期待・文書を追随させ、両方式で診断と同じ文字列になることを確かめる試験を足した。

| 対象 | 変更 |
|---|---|
| `ir/desugar/refinement_check.rs` の `refinement_check` | 期待型の表示に、脱糖中の関数の範囲パラメータの名前を渡す（開始版は空の表で、範囲変数が `[_]` になった）。+8 −1 |
| `ir/desugar.rs` の `State` | 欄 `range_owner`（脱糖中の関数の宣言のノード）を足した。+4 |
| `ir/desugar/decls.rs` の関数の脱糖 | `range_owner` に `f.id` を入れる。+1 |
| `resolve/mod.rs` の `ResolveOutput::range_param_names`（新規） | 宣言のノードから範囲パラメータの名前を宣言順に返す。型検査の `Body::range_param_names` の本体を移した。+43 |
| `typeck/context.rs` の `range_param_names` | 上の関数を呼ぶ形にし、使わなくなった `use crate::resolve::BindingKind` を消した。+1 −39 |
| `refinterp/tests.rs` | 試験 `refinement_check_expected_matches_diagnostic_display` を足し、`refinement_check_matches_vm` の後半の 2 行（List の measure・レコードの射影の期待型）をその表へ移した。+154 −10 |
| `tests/l21_json.rs` | 2 試験の期待（第3節） 。+11 −11 |
| `tools/derive/test_derive.py` | 3 試験の期待（第3節）。+7 −6 |
| `docs/design/03-interop/03-08-text-and-data.md`・`tools/derive/README.md` | 依存する欄の `expected` の記述（第4節）。+1 −1、+4 −3 |

範囲パラメータの名前は、名前解決の束縛の表を全て走査して集める。脱糖では `Refinement.check` の篩のある呼び出しに出会ったときだけ引き、関数ごとには引かない（走査の回数を篩の検査の数に限るため）。

節の範囲変数（ハンドラの節が束縛した剛な範囲の変数）を期待型が含む場合は、従来どおり `[_]` になる。節の名前の表（`clause_range_params`）は型検査の本体の中にだけあり、`TypeckOutput` に残らないためである。診断はこの場合 `[R]`・`[R of fetch]` を示すので、ここだけ診断と実行時の値が違いうる。篩の検査の期待型にこの変数が現れる形を利用者が書けるかは確かめていない（第8節）。

## 2. 読者ごとの判断

R60.01 の棚卸し第2.2節の実行時の値・実行時の報告の読者と、units.md の「合成表の表示器」を、この単位の範囲に照らした。

| 読者 | 範囲に入るか | 処置 |
|---|---|---|
| `Refinement.check` の `CheckError.expected` とその Show（`refinement_check.rs` → `builtins/funcs/refinement.rs`、参照インタプリタは同じ計画の `expected` を読む） | 入る（units.md の本体） | 範囲パラメータの名前を渡した。両方式で診断と同じ文字列であることを第3.1節の試験で確かめた |
| JSON の生成した decode の `Codec.ConversionError.expected` | 入る。生成した本文が `Refinement.CheckError.expected(error)` をそのまま欄に入れる実行時の値であり、表示の関数は上と同じ | 生成器（`tools/derive/derive.py`）は変えず、試験の期待と文書を直した。生成記録・在庫・manifest は .01c |
| 外部の関数の結果の篩の検査の報告（`external/check.rs` 526 行 → `RuntimeError::ExternalRefinement`、R0602） | 入る（実行時の報告） | 変更は要らなかった。同じファイルの診断 E1008〜E1010 と同じ名前の表（195 行）を使い、外部の宣言は型・範囲パラメータの表を持たない。R0602 の golden（`testdata/external/refinement-outer-failure.text.stderr`、`Integer{x \| 0 < x}`）は変わらない |
| 合成表の `CheckError.expected` の表示器（L70 #17、J-R40-9） | 入らないと判断した（第8節の推す案 1） | Lean の `StandardModel.checkExpectedText` は型を読まず固定の文字列 `"expected refinement"` を返す不透明な表示器であり、Lean の型 `Ty` は束縛の名前を持たない（自己も局所も番号で表す）ので、同じ表示を Lean で作れない。J-R40-9 の案 A（R50 の比較は `expected` の欄を外し、「`expected` の欄を除いた観測の一致」と呼ぶ）のままにした。Rust の交換（`tests/desugar_export/exchange.rs` 5036 行）は `plan.expected` を写して計画を作り直し、照合するだけで、Lean の値と比べない |

checks.md 第5節の「型の表示の変更が実行時の値と生成物に及ぶこと」の数え: F-CONN の書き出しと照合のうち、型の表示の文字列（`CheckError.expected`）を読む箇所は、Rust の交換の 1 か所（上の 5036 行。計画の照合の入力に写すだけ）と、Lean の不透明な表示器 `checkExpectedText` を使う定義・例である（`StandardModelSignatures.lean`・`StandardModelIORows.lean`・`SafeCheckSimulation.lean`・`CheckErasureExamples.lean`・`RefinementCheckExchangeExamples.lean`）。どちらも Rust の表示の文字列と比べないので、比較の結果への影響はない。`formal/tests/*.py` は `Refinement.CheckError` の型の名前だけを読む。区間と VM の段の比較の入力（`tests/desugar_export`）を `git grep` で `Refinement.check`・`CheckError.expected` について探し、`CheckError` を出力する入力は見つからなかった（`batch4/checked-lists.bnt` が Show するのは Range と NonEmptyList の失敗型であり、成功の経路だけを通る）。.21 の一覧には「影響なし（1 か所、交換の計画の照合）」と書けばよい。

## 3. 作り直したゴールデンと期待

| 種類 | 件数 | 内容 |
|---|---:|---|
| 実行のゴールデン（`.stdout`・実行時の報告の `.stderr`） | 0 | `testdata` に `Refinement.check` を使う入力は無く、篩の型を表示する実行時の報告は R0602 の 1 件だけで、表示は変わらない。`BENITOITE_BLESS` なしの `--test golden` が通った |
| 診断のゴールデン（`.diag.json`） | 0 | 作り直していない（新旧の大きさと SHA-256 の記録は無い） |
| `tests/l21_json.rs` の期待 | 2 試験・8 行 | 下の表 |
| `tools/derive/test_derive.py` の期待 | 3 試験・5 行 | 下の表 |
| lib の試験 | 1 試験を追加（9 行の表）、1 試験の後半の 2 行を移した | 第3.1節 |

差分を全件読み、全ての行で `expected` の型の表示の文字列だけが変わり、経路・`found`・`reason`・成否・終了状態は変わっていないことを確かめた（checks.md 第2節の .01b の条件）。

| 試験 | 行 | 開始版の期待 | 新しい期待 |
|---|---|---|---|
| `l21_json::refined_decode_rejects_first_failing_field`（生成した decode、`tools/derive/examples/Bounded.bnt`） | count の 2 行 | `Integer{n \| and(3 <= n, n <= 12)}` | `Integer{n \| 3 <= n and n <= 12}` |
| 同 | items の 2 行 | `List[Integer]{xs \| and(2 <= List.length(xs), List.length(xs) <= 3)}` | `List[Integer]{xs \| 2 <= List.length(xs) and List.length(xs) <= 3}` |
| 同 | label の 2 行 | `String{s \| and(2 <= String.characters(s), String.characters(s) <= 3)}` | `String{s \| 2 <= String.characterCount(s) and String.characterCount(s) <= 3}` |
| `l21_json::refined_record_decode_checks_in_order`（手書きの decoder） | high | `Integer`（局所を含む層を表示しなかった） | `Integer{h \| a <= h}` |
| 同 | whole | `Span{s \| Span.high(s) + -Span.low(s) <= 10}` | `Span{s \| Span.high(s) - Span.low(s) <= 10}` |
| `test_derive::JsonGeneration::test_refined_alias_decode_checks_fields_then_whole` | high | `Integer` | `Integer{h \| deriveValue0 <= h}` |
| 同 | whole | `Span{s \| Span.high(s) + -Span.low(s) <= 10}` | `Span{s \| Span.high(s) - Span.low(s) <= 10}` |
| `test_derive::JsonGeneration::test_json_alias_without_refined_fields_checks_whole` | whole | `SpanRaw{s \| SpanRaw.high(s) + -SpanRaw.low(s) <= 10}` | `SpanRaw{s \| SpanRaw.high(s) - SpanRaw.low(s) <= 10}` |
| `test_derive::JsonGeneration::test_json_refined_containers_keys_and_preceding_binder_capture` | upper | `Integer` | `Integer{deriveValue0Self \| deriveValue0 <= deriveValue0Self}`（生成器が束縛子を改名して前の欄の局所との衝突を避けたことが値に現れる） |
| 同 | text | `String{s \| 1 <= String.characters(s)}` | `String{s \| 1 <= String.characterCount(s)}` |

`test_derive.py` の期待は、.01c が受け持つ在庫の表示（`metadata.resolved`）ではなく、生成した decode を実際の処理系で実行した実行時の値である。R60.01 の検査は `test_derive.py` を走らせていなかったので、この 3 試験の失敗は R60.01 の申し送りに無かった。

### 3.1 追加した lib の試験

`refinterp::tests::refinement_check_expected_matches_diagnostic_display`（表の形、9 行）。test-audit の作成時の関門に従った。

- 守る契約: 拒否の `CheckError.expected` と `Trait.Show[CheckError]` の出力が、同じ文脈の同じ期待型を示す型検査の診断（E0401 の主位置の注記）の表示と同じ文字列であること（03-06「Refinement」の「診断と同じ書式の期待型の表示」）。参照インタプリタと VM の二つの実行方式（直接・要求）で、出力と結果が一致することも `run_range_comparison` が確かめる。
- 捕まえる退行: 脱糖が型検査と違う名前の表で期待型を表示すること（範囲変数の `[_]`、局所の名前の欠落）、表示の関数を読者ごとに分けること（J-R60-10 の案 A の形）、片方の実行方式だけが別の文字列を作ること。範囲パラメータの名前を渡さない開始版の形に戻すと、range variable の行が `List[Scope.PathIn[_]]{…}` で失敗することを m1macmini で確かめた。
- 期待の文字列は手で書き、診断は全検査の入口（`pipeline::check_text`）から得る。表示の関数を呼んで期待を作らない。
- 行: List の measure、レコードの射影、構成子の判定（`Shape.isCircle(v)`）、捕捉した局所と中置・前置の論理（`v < limit and not (v = 3)`）、measure の名前と選言（`String.characterCount`・`String.byteLength`。`<>` は否定した等号 `not (… = 1)` で示す）、浮動小数点数の分類（`Float.isFinite(f)`）、文字の範囲（`String.charactersIn(…)`）、減算（`x - 1 < 0`）、範囲変数（`List[Scope.PathIn[R]]{…}`）。
- 重なりの整理: `refinement_check_matches_vm` の後半は、同じ実行の比較で期待型の文字列だけを確かめる 2 行だった。この 2 行を新しい表の行に移し、後半を消した。

## 4. 仕様の記述

- 01-06「明示的な篩の実行時検査」と 03-06「Refinement」には、`CheckError.expected` の値の例が無い。03-06 は「診断と同じ書式の期待型の表示」と定めており、規則は変わらないので変えていない。
- 03-08 の篩付きの JSON 変換の段落の「依存する欄の `expected` には、診断の表示が捕捉した局所の値を示せない場合、基の型だけが現れることがある」は、R60.01 の後は成り立たない。「依存する欄の `expected` は、条件が読む前の欄を、生成した decode の局所の名前で示す（`Integer{h | deriveValue0 <= h}` など）」に改めた。`tools/derive/README.md` の同じ趣旨の英語の文も改めた。
- 02-10「型の表示」への述語と範囲変数の表示の規則の記述は .22 の受け持ちである（R60.01 の申し送り）。

## 5. V10 の互換登録（BREAKING_CHANGES の候補）

R60.01 とこの単位で、受理と拒否・終了状態・出力の行数は変わらず、次の実行時の観測の文字列が変わる。V10 の BREAKING_CHANGES の候補として申し送る。

| 観測 | 変化 | 例（開始版 → 新） |
|---|---|---|
| `Refinement.CheckError.expected` と `Trait.Show[CheckError]` の出力（`Refinement.CheckError(<表示>)`）、それを原因に含む `try … or die` の報告 | 期待型の篩の述語を、利用者が書く形で示す。構成子の判定は判定の関数、浮動小数点数の分類・文字の範囲・パスとホストの所属は標準の判定の関数、measure は標準の関数の名前、論理は中置の `and`・`or` と前置の `not (…)`、負の項との和は減算 | `Shape{v \| constructor_is(v, Circle)}` → `Shape{v \| Shape.isCircle(v)}`、`Integer{n \| and(3 <= n, n <= 12)}` → `Integer{n \| 3 <= n and n <= 12}`、`String.characters(s)` → `String.characterCount(s)`、`x + -1` → `x - 1` |
| 同 | 捕捉した局所を含む層を、基の型だけでなく束縛の名前で示す | `Integer` → `Integer{h \| a <= h}` |
| 同 | 範囲変数を関数の宣言の名前で示す | `List[Scope.PathIn[rvar 0]]{…}` → `List[Scope.PathIn[R]]{…}` |
| JSON の生成した decode の `Codec.ConversionError.expected` | 上と同じ。依存する欄は前の欄を生成した局所の名前（`deriveValue0` など）で示す | `Integer` → `Integer{h \| deriveValue0 <= h}` |
| 外部の関数の結果の篩の検査の報告（R0602 の主文） | 篩の述語の表示が上と同じ規則で変わる。引数のスロットを含む層は従来どおり基の型だけを示す | `Integer{x \| 0 < x}` は変わらない |

## 6. 検査

### 6.1 局所の試験（m1macmini の作業木）

| コマンド | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `cargo build -p benitoite --bins --lib --tests` | 0 | 2 分 37 秒 | 何もない target から |
| `cargo test -q -p benitoite --lib -- refinterp::tests::refinement_check` | 0 | 約 1 分 | 5 件成功 |
| 同（範囲パラメータの名前を渡さない形に一時に戻して） | 101 | 約 1 分 | 追加した試験の range variable の行が意図どおり失敗。戻した後に再び成功 |
| `cargo test -q -p benitoite --test l21_json`（期待の修正の前・後） | 101・0 | 各約 1 分 | 前は R60.01 の申し送りの 2 件が失敗、後は 7 件成功 |
| `python3 -B tools/derive/test_derive.py JsonGeneration.test_refined_alias_decode_checks_fields_then_whole`（`derive_inventory` と `benitoite` のビルドの後、この試験の期待の修正の後） | 0 | 4 秒 | 1 件成功 |
| `python3 -B tools/derive/test_derive.py`（全件。残りの 2 試験の期待の修正の前） | 1 | 2 分 45 秒 | 67 件中 2 件失敗（`test_json_alias_without_refined_fields_checks_whole`・`test_json_refined_containers_keys_and_preceding_binder_capture`。第3節） |
| `python3 -B tools/derive/test_derive.py JsonGeneration`（期待の修正の後） | 0 | 24 秒 | 11 件成功 |
| `cargo fmt --all -- --check` | 0 | 数秒 | |

### 6.2 作業末の work

HEAD `2ff77b361cfa1a2f2968863d689b9e80ab8094e9`。先に `--dry-run` で選択を確かめた（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally・python_syntax・migrate_selftests。formal_build は選ばれない）。units.md の名指しに、期待を変えた `l21_json` を足した（計画からのずれ。第7節）。

```sh
bash scripts/check.sh --level work --base da88d87e91cb262817a8d23c60fefc220f82cbd4 \
  --test golden --test checked_args --test random_programs --test runtime_builtins \
  --test spec_examples --test stdlib_doc_examples --test l21_json
```

| HEAD | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `2ff77b361` | 0 | 7 分 27 秒（22:50:40〜22:58:07） | fmt・clippy（lint_default）成功。lib 2,152 件成功（ignored 34。R60.01 の 2,151 件に追加の 1 件）。`checked_args` 11・`golden` 2・`l21_json` 7・`random_programs` 7（`random_differential` を含み、ターゲット全体で 72.72 秒。予算 180 秒の内）・`runtime_builtins` 35・`spec_examples` 7・`stdlib_doc_examples` 1 件成功。source_rules・skill_generated（生成 Skill の差なし）・spec_tally・python_syntax・migrate_selftests 成功 |

この後の変更は本記録だけである。

## 7. 計画からのずれと申し送り

- work の名指しに `--test l21_json` を足した。この単位が期待を変えた統合テストであり、units.md の欄に無かった。
- `tools/derive/test_derive.py` の 3 試験の期待を直した（第3節）。.01c は在庫の表示の確認で `test_derive.py` を走らせるので、この修正を前提にする。
- **.01c へ**: 生成した decode の依存する欄の `expected` に、生成器の局所の名前 `deriveValue0`・束縛子の改名 `deriveValue0Self` が現れる（第3節）。生成器が前の欄を欄の名前（`low`）で束縛すれば、宣言の `Integer{h | low <= h}` と同じ表示になるが、生成本文と生成規則の版が変わるので、この単位では変えていない（第8節の推す案 3）。
- **.21 へ**: 第2節の数え（影響なし、交換の計画の照合の 1 か所）。
- **.22 へ**: 02-10「型の表示」の規則に、篩の検査の期待型も同じ表示であることと、節の範囲変数を含む期待型の例外（第1節）を書くかを決める。
- **V10 へ**: 第5節の互換登録の候補。

## 8. 推す案で進めた点

1. 合成表の `CheckError.expected` の表示器（L70 #17）は Lean の定義を変えず、J-R40-9 の案 A（比較から `expected` の欄を外す）のままにした。Lean の型は束縛の名前を持たないので Rust と同じ表示を作れず、表示器を変えると Lean の定義が変わり F-CONN の指紋と形式化のレビューが要る。units.md の「同じ表示に揃える」をこの単位では満たしていない。取りまとめが、Lean の表示器を表の引数にする（J-R40-9 の案 B）か、このまま閉じるかを決める。
2. 節の範囲変数を含む期待型は `[_]` のままにした（第1節）。型検査の出力に節の名前の表を足すと `TypeckOutput` の形が変わるうえ、この形を利用者が書けるかを確かめていない。
3. 生成した decode の局所の名前（`deriveValue0`）が `expected` に現れる形は、生成器を変えずに文書（03-08・derive の README）へ書いた。
4. 範囲パラメータの名前を集める関数を、型検査の本体から名前解決の出力（`ResolveOutput::range_param_names`）へ移して脱糖と共有した。同じ規則を二か所に書かないためである。

## 9. 時間

作業の外側の時間は 22:30〜23:00（約 30 分。うちビルドと試験の待ちが約 15 分）。m1macmini の作業木 `~/src/benitoite-m014/r60b` と試しの入力 `~/src/benitoite-m014/r60b-probes`、bundle・差分の写し（`r60b0.bundle`・`r60b1.bundle`・`r60b-*.diff`）とログ（`r60b-build.log`・`r60b-derive.log`・`r60b-work.log`）を残している。片付けは取りまとめが決める。
