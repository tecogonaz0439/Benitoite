# RV-R60.BC-confirm R60.BC-fix の処置の確認

2026-11-27。対象は `m014/r60.bc-fix` の `d674871cef8af0b02a5aedc00979f449d1d99d28`（親 `e33787264a5900c93ba8607637a927ddd5d777ed`）の差分である。処置の正は [RV-R60.B の処置](RV-R60.B-handling.md)・[RV-R60.C の処置](RV-R60.C-handling.md)、所見の本文は [RV-R60.B](RV-R60.B.md)・[RV-R60.C](RV-R60.C.md)、記録は [r60.bc-fix の結果](../r60/r60.bc-fix/results.md)、計画は [signatures.md](../r60/signatures.md) 第1.3節・第2.2〜2.5節・第4節と [obligations.md](../r60/obligations.md) の O098 である。レビューアは Claude。処置の確認の一回だけであり、繰り返さない。コードは読んだだけで、実行していない。行番号は対象のコミットのものである。

新しい所見は重 0・中 1・軽 1・情報 4。受理・拒否・符号・件数・主位置を変える経路は見つけていない。

## 行ごとの判定

パスの先頭の `src/`・`tests/` は `crates/benitoite/` を起点とする。

| 所見 | 判定 | 根拠 |
|---|---|---|
| B 中-1 W0406 の help | 直った | `src/diag/codes.rs` 1528 行の `explicit` は pattern の側だけに起点を書くよう案内し、対象の波括弧の名前が起点の指定にならないことを書く。`tests/cli_process/scoped_diagnostics.rs` の `path_base_warning_remains_when_run_observes_the_same_base` は help の文を照らし、root と cwd が違う実行で pattern だけを `{cwd}/data/**` に変えると警告が消え、cwd からの `data/in.txt` を指すことを確かめる。golden の 6 行（JSON と文章の 2 形式）も改めた |
| B 中-2 `data` の形 | 一部 | 範囲は構造になった（`src/diag/data.rs` の `ScopeRange`、`src/diag/render.rs` の `append_json_ranges`、`src/diag/scope_json.rs` の `range_value` を検査報告の `contract_scope_value` と共有）。範囲変数は `{"kind":"variable","name":…}`、`definition` は内部の鍵を出さない（`src/typeck/text.rs` 194 行の `scope_definition`）、`budget` は配列のまま。signatures.md 第4節と R60.11b の読者の表も改まった。ただし Top の要素を `contracts` の `{"kind":"all"}` でなく null にした（新しい所見の中-1）。実装のメソッドの `definition` は利用者の名前でなく人向けの文である（軽-1） |
| B 軽-1 `undeterminedRange` | 直った | `src/typeck/text.rs` の `scope_undetermined_diagnostic` が `ScopeReason::UndeterminedRange` を付け、`types/range-undetermined.diag.json` の 3 件が `role: admission`・`reason: undeterminedRange` になった。signatures.md 第5節の `rustReason` に `noLeanCounterpart` の扱いを書いた |
| B 軽-2 E0519 の主文の理由 | 直った | `src/diag/codes.rs` の E0519 の主文と 7 つの型板から `({reason})` を外し、組み立ての `.arg("reason", …)` も 4 か所とも外した。読者（`at_entry.rs`・`scoped_calls*`・`scope_annotations.rs`・`vm_handlers.rs`・lib の試験）は `data.scope.reason` か新しい主文の全文で照らす。`at_entry.rs` は空の一覧を通さない形（`!diagnostics.is_empty() &&`）に強めた |
| B 軽-3 段の依存 | 直った | 判定の三関数を `src/types/scope/warnings.rs`、W0405 の組み立てと重複の除去を `src/diag/scope_warnings.rs` へ移した。`src/resolve/` の本番のコードに `typeck` の参照は無い（`git grep`） |
| B 軽-4 署名と O098 | 直った | signatures.md 第1.3節に設計者の答えの日付・TODO-373・TODO-374 と、`path_bases_differ`・`path_base_difference` への改名を書いた。O098 の行も同じ答えと BC-fix の試験を持つ |
| B 軽-5 試験のコメントの D69 | 直った | `src/typeck/scope/warnings_mapped_tests.rs` 255 行付近を 03-09 の節で言い換えた。差分の追加行に `D[0-9]{2}`・`R[0-9]{2}`・`O[0-9]{3}` の形は無い |
| B 軽-6 `extra_text` の鍵 | 直った | `src/diag/mod.rs` 402 行の `scope_late_note_keys_are_in_the_table` が `typeck/scoped_calls.rs` と `typeck/text.rs` の `scope_note(` の呼び出しを全て読み、鍵が E0519 の表にあることを確かめる（6 か所。`git grep` の呼び出しの数と一致する）。329 行の試験については情報 1 |
| C 中-1 `proofSteps` の null | 直った | `src/pipeline.rs` が型検査の直前に `typecheck_started` を立て、`src/cli/check_report.rs` 183 行の `checked_proof_steps_value` が未着手を null にする。main の報告の全体と Target、`test --check` の Target が同じ関数を通る。`tests/cli_process/limit_reports.rs` 176 行の試験（構文・名前解決の誤りは null、空の検査は件数 0）と `test_reports.rs` の構文の誤りの入口は、直す前のコードでは件数 0 の集計が出るので失敗する |
| C 軽-1 報告の試験 | 直った | `src/cli/check_report.rs` の lib の試験が量の 5 欄と累計・最大に別々の値を入れて照らす。`limit_reports.rs` 115 行以降が `refuted`（拒否した義務の中の `proved: 2` を含む）と `unproved` の行を足した。`src/pipeline/proof_steps.rs` の 2 試験が採った試行・経路だけを数えることを照らし、results.md の「局所検査」の節の末に、捨てた葉を足す変更で 2 試験とも失敗することを確かめた記録がある |
| C 軽-2 打ち切りの葉の上限 | 直った | `proof_steps_retain_only_the_selected_route_even_when_stopped` が `StepsExceeded`・`Representation` の葉で `usage.limit == limit.value` と使用数を確かめる |
| C 軽-3 原子の組み立て | 直った | `src/cli/inspection.rs` の `function_contract` は原子を作らず、`contract_atoms` は `check_report::contracts_value` だけが呼ぶ。`run`・`test` の `--allow-effects` と doc の準備は観測を `None` で渡し、原子を作らない。新しい内部エラーは報告の経路にだけある（情報 2） |
| C 軽-4 `bounds` のまとめ | 処置なし（正しい） | 設計者の答えのとおりコードを変えていない。06-01 の改めは .22 |
| C 軽-5 `written` の字句 | 直った | `src/cli/inspection.rs` 343 行の `written_scope` が要素の位置を保ち、`src/cli/check_report.rs` 93 行の `written_value` がソースの表から字句を切り出す（引用符と raw の接頭辞を除き、エスケープは残す）。`scoped_reports.rs` のエスケープの行は、直す前のコード（`data/x`）では失敗する。signatures.md 第2.2節の欄の定めも改めた |

## 新しい所見

### 中

**中-1 `data.scope` の範囲の Top の要素が null のままで、検査報告の `contracts` の `{"kind":"all"}` と違う（読めば確定）**

- 場所: `src/typeck/text.rs` 166〜176 行（`diagnostic_scope_range` が `RangeExpr::TOP` を `None` にする）、`src/diag/render.rs` の `append_json_ranges`（`None` を null で描く）、signatures.md 第4節 212 行（「Top の要素は従来どおり `{"kind":"all"}` でなく null」）。共有の `src/diag/scope_json.rs` 37 行の `range_value` は Top を `{"kind":"all"}` にするが、診断の経路はその前に Top を外す。
- 問題: 設計者の答え（RV-R60.B の処置の「設計者の答え」）は、`data` の範囲を「`contracts` の `scope` と同じ構造」で書くことである。今の実装では、同じ `File.Read`（範囲引数なし）の原子が、検査報告の `contracts.atoms[].scope` では `{"kind":"all"}`、E0519 の `data.scope.required`・`known` では null になる。読み手は範囲の解析器を一つにできても、null を「全ての対象」と読む規則を診断の側にだけ持つことになる。`data` は欄の値そのものが null（配列が分からない）にもなるので、null が二つの意味で使われる。signatures.md は「従来どおり」とするだけで理由を書いておらず、この点の設計者の確認も記録に無い。公開の診断 JSON は 0.0.14 の公開の後に互換の対象になるので、後で `all` に揃えると版を上げることになる。
- 修正案: `diagnostic_scope_range` で Top を `Some(ScopeRange::Fixed(RangeExpr::TOP))` にして `{"kind":"all"}` で描き、配列そのものが分からない場合だけを null にする（signatures.md 第4節、golden の `known: [null]` の 2 件と `scoped_diagnostics.rs` 413 行、lib の試験の `Some(vec![None])` を同じ変更で直す）。null を保つなら、R60.11b の起動の前に設計者の了承を得て、理由を signatures.md 第4節と .22 の 02-10 に書く。

### 軽

**軽-1 機械向けの欄に人向けの英文が入る（実装のメソッドの `definition`、節の範囲変数の `name`）**

- 場所: `src/typeck/text.rs` 194〜213 行（実装のメソッドの `definition` に `impl_method` の型板の文 ``the method `project` of an implement block`` を入れる）、`src/types/mod.rs` 25 行の `clause_range_variable`（同じ名前の節の範囲変数を `R of op` とし、`diagnostic_variable_name` がそれを `name` に渡す）。signatures.md 第4節 210 行。
- 問題: 設計者の答えは「`definition` は利用者の名前で示す」である。実装は内部の鍵を外した点で答えに合うが、値は名前ではなく、逆引用符を含む英語の文である。機械の読み手（R60.11b の `test_range_rejections.py` など）はこの文との一致で照合することになり、`impl_method` の文言を直すと公開の JSON の値が変わる。範囲変数の `name` の `R of op` も同じ形である。
- 修正案: `definition` は `project`（モジュールがあれば `Module.project`）のような名前にし、実装のメソッドであることは別の欄（例 `definitionKind: "implMethod"`）か値の形で示す。節の範囲変数は `name` を宣言の名前にし、操作の名前を別の欄に置く。今の形を保つなら、R60.11b の前に設計者の了承を得て、文言が JSON の値を兼ねることを .22 の 02-10 に書く。

### 情報

1. **`scope_diagnostic_template_keys_are_in_the_tables`（`src/diag/mod.rs` 329 行）は手で書いた鍵の一覧を表と照らすだけで、呼び出し側を読まない。** `DiagBuilder::note`・`help` も鍵が無ければ鍵の名前を文にする（同ファイルの `build_message`）が、呼び出しで鍵を書き誤っても、この試験は一覧を直さない限り通る。処置の対象の `extra_text` は 402 行の試験が呼び出しを読んで守るので、処置は満たす。`DiagBuilder` の側の守りは RV-R60.A の軽-3 の処置の範囲で扱う。
2. **報告の経路に内部エラーが二つ増えた。** `src/cli/inspection.rs` 355 行（参照が見つからず範囲が Top でない原子。以前は `written` を null にして続けた）と `contract_atoms` の効果の番号の引き直し（`declared atom without effect name …`）である。どちらも `check --report=json` と `test --check` の版 1 の `contracts` を作るときだけ通り、`run`・`test` の `--allow-effects` と doc の準備は通らない。results.md の 1,233 本の比較で終了 3 は 0 件だった。入口の宣言の参照は関数の `uses` とファイルの `uses` だけで、効果の別名は無いので、起きる入力は見つけていない。
3. **`diag` が `types::scope` に依存するようになった。** `diag::data::ScopeRange` が `RangeExpr` を持ち、`diag::scope_json` が範囲の型を読む。`types` は `diag` を参照しないので循環はない。B 軽-3 の段の向き（前の段が後の段を呼ぶ）には当たらない。
4. **signatures.md 第1.3節の W0406 の行は、注記と修正案の型板の字面を説明の文に置き換えた。** 字面の正は `src/diag/codes.rs` と生成した `skill/references/diagnostics.md` にあり、両者は一致している。V10 の CHANGELOG の候補に help の変更を写すときは codes.rs から引く。

## 確かめたこと

- 差分 54 ファイルを全て読んだ。非試験の追加行に `unwrap`・`expect`・`panic!`・`#[allow]`・数値の `as` は無い（`mapped_block` の `.ok()` は移しただけ）。新しい英語の文は W0406 の help と内部エラーの説明だけで、前者は `diag::codes` にある。
- 黙って弱める形: 試験の照合は主文の部分一致から `data.scope.reason` の完全一致か主文の全文へ移り、弱めた行は無い。`at_entry.rs` は空の一覧を通さなくなった。`lib` の `scope_data_matches_the_start_version_fields` の期待は、定義名の先頭の点と `%impl:` の鍵を外した形に改めただけで、件数と理由は同じである。
- 型の表示の不変: `RangeIndex::suffix_in`（`src/types/builtin.rs`）は、添字なし（`range()` が `Some(TOP)`）を空、範囲変数を `[名前]`、名前を引けない変数を `[_]`、節の同名の変数を `[R of op]` とし、変更の前と同じ字面を返す。人向けの注記は `ScopeRange::suffix` で同じ字面を作る。
- `typecheck_started` は名前解決と位置の式の展開の後、`typecheck_with` の直前で立つ。`CheckResult` を作る全ての箇所が欄を明示する（コンパイルが強制する）。
- 実行はしていない。results.md の局所の検査・golden の再生成・1,233 本の比較の記録を、読んだコードと食い違わないものとして引いた。

作業の外側の時間: 約 7 分（08:16〜08:23、読むだけ）。
