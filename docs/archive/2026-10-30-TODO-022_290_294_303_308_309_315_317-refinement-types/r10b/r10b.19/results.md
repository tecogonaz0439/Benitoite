# R10b.19 の結果

2026-11-15。範囲パラメータを持つ利用者の関数を値として使う位置で、期待型から範囲を一つに決めて具体化し、決められない値と効果だけに範囲がある呼び出しを、処理系の不具合ではなく既存の範囲の誤りで断るようにした。

## 1. 基準と変えたファイル

- 基準（B_WORK）: `b852b1e1ee3deebf10122d7e7d09f753d4a5f829`（R10b.18 の取り込みの後の `san_benito`）。
- 変えたファイル（4。単位の「触るファイル」のとおり。`generate.rs` は触っていない）:
  - `crates/benitoite/src/typeck/calls.rs`
  - `crates/benitoite/src/typeck/decls.rs`
  - `crates/benitoite/src/typeck/scoped_calls.rs`
  - `crates/benitoite/src/typeck/tests/refinement.rs`
- 差分: 4 ファイル、414 行追加・152 行削除（`git diff --stat b852b1e1e`）。

## 2. 実装の要約

- `calls.rs` の `evaluate_arguments` は、位置の引数・名前付きの引数のそれぞれについて、呼び出し先の宣言の引数の型を「値の位置の期待型」として式の型付けの間だけ置く（`ScopedCalls::expected_value_type`。フィールドは `scoped_calls.rs` に足した）。期待型は式の根（括弧は内側の式を根にする）と組にして持ち、その根の名前の式だけが使う。ラムダの本体や呼び出しの頭のような入れ子の式へ期待を漏らさない。名前付きの引数は契約の名前で位置を決め、パイプの左辺の挿入の分だけ位置をずらす。
- `scoped_calls.rs` の `signature_at_call` は、範囲パラメータを持つ利用者の関数の名前を値として使う位置（直接の呼び出しの頭でない位置）で、期待型から宣言の範囲変数の候補を集め、全てが一つの閉じた範囲か呼出し元の範囲変数に決まったときだけ `instantiate_indices_user` で具体化する。`Top` は「決まらない」として受理しない。決められないときは既存の E0519（`scope_admission_diagnostic`）で断り、`ITy::Error` にする。集める走査は、呼び出しの引数の範囲を集める既存の `collect_range_indices` をそのまま使う（別の作り方を足していない。`pub(super)` にしただけ）。
- `decls.rs` の `check_range_calls`・`check_range_calls_in`（値として使う形を処理系の不具合として断る防御）を消した。値の位置の型は型検査の `signature_at_call` が必ず閉じた列で作るか、E0519 で断るので、同じ検査を二重に置かない。
- 範囲が引数の型から決まらない直接の呼び出し（範囲が効果だけに現れる関数など）は、`calls.rs` の `report_range_failure` で E0519 にする（`RangeFailure::Undetermined` を足した）。結果型や `uses` から範囲を逆算しない（O074）。
- メソッドと操作を値として使う位置の既存の扱い（`Top` の列で具体化する）は変えていない。

## 3. 完了条件

実行はすべて `<repo>/crates/benitoite` で行った。

| 項目 | コマンド | 出力の行 |
|---|---|---|
| `typeck::tests::refinement::range_function_value_is_instantiated_at_use` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_function_value_is_instantiated_at_use` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1887 filtered out; finished in 0.24s` |
| `typeck::tests::refinement::range_function_value_without_range_is_rejected` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_function_value_without_range_is_rejected` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1887 filtered out; finished in 0.40s` |
| `typeck::tests::refinement::effect_only_range_call_is_rejected_without_internal_error` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::effect_only_range_call_is_rejected_without_internal_error` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1887 filtered out; finished in 0.08s` |
| `typeck::tests::refinement::clause_range_does_not_escape_through_function_value` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_range_does_not_escape_through_function_value` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1887 filtered out; finished in 0.25s` |
| `grep -rn 'range parameter function value reached\|was not determined by call arguments' src/typeck` が 0 | 同上 | 0 行（`grep` の終了状態 1）。出力なし |

表の形の試験の行（`cases/` の台本と同じ形）:

- `range_function_value_is_instantiated_at_use`: 受理の行は「名前付きの引数 `consume(callback: read)`」「位置の引数 `consume(read)`」「範囲パラメータを持つ関数の本体で、呼出し元の範囲変数 `S` を期待型にする `apply(f: read)`」の 3 行。前の 2 行は `read` の名前の式の型が `Scope.PathIn["/data/**"]` と `File.Read["/data/**"]` になり、`call_ranges` にその名前の式を鍵にして一つの列が残ることを見る。3 行目は値の型と呼び出しの列が呼出し元の範囲変数 `var(0)` になり、宣言の範囲変数が残らないことを見る（どちらも `var(0)` なので、この行は呼出し元の範囲を値に使えることの受理を見る）。
- `range_function_value_without_range_is_rejected`: 拒否の行は「局所の束縛 `bind g <- read`」「関数の引数（期待型が `Scope.PathIn` と `File.Read`）」「record の欄（期待型が Top）」「名前だけのパイプ `path |> read`」「外側の期待型を持つラムダの本体の `bind _ <- read`」の 5 行。各行で E0519 があり、内部の診断が無いことを見る。最後の行は、期待型を根の式に限り、入れ子の式へ漏らさないことを守る。
- `effect_only_range_call_is_rejected_without_internal_error`: `function tick[range R: path]() -> Unit uses File.Read[R]` を `tick()` で呼ぶ 1 行。E0519 があり、内部の診断が無いことを見る。
- `clause_range_does_not_escape_through_function_value`: 受理の行は「節の中で `consume(callback: read)`（期待型が固定の `/data/**`）」の 1 行で、値の型に節の範囲の変数が無いことを見る。拒否の行は「節の中で `bind f <- read`」「節の中で `path |> read`」の 2 行で、E0519 があり、内部の診断が無く、値の型に節の範囲の変数が無いことを見る。

### 3.1 基準の版で失敗する確かめ

基準の版（B_WORK のソースから作った実行ファイル）と、この単位の後の実行ファイルで、`cases/` の台本の終了状態を比べた。

| 台本 | 基準 | この単位の後 |
|---|---|---|
| `cases/effect_only.bnt` | 終了状態 3（`user range parameter was not determined by call arguments`） | 終了状態 2・E0519・内部の診断なし |
| `cases/value_bind.bnt` | 終了状態 3（`range parameter function value reached type checking`） | 終了状態 2・E0519・内部の診断なし |
| `cases/value_pipe.bnt` | 終了状態 3（同じ） | 終了状態 2・E0519・内部の診断なし |
| `cases/value_argument_top.bnt` | 終了状態 3（同じ） | 終了状態 2・E0519・内部の診断なし |
| `cases/clause_value.bnt` | 終了状態 3（同じ） | 終了状態 2・E0519・内部の診断なし |
| `cases/value_argument_fixed.bnt` | 終了状態 3（同じ） | 終了状態 0（受理） |
| `cases/clause_value_fixed.bnt` | 終了状態 3（同じ） | 終了状態 0（受理） |

拒否の試験は基準で内部の診断が出るので、E0519 と「内部の診断が無い」を見る新しい期待で失敗する。受理の試験は基準で内部の診断が出るので失敗する。どちらも、直した振る舞いを捕まえる。

## 4. test-audit の作成時の関門

四つの問い（`.claude/skills/test-audit/SKILL.md` の文のまま）:

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

- `range_function_value_is_instantiated_at_use`
  1. 守る契約: 範囲パラメータを持つ利用者の関数を値として渡す位置で、期待型が範囲を一つに決めるとき、その範囲で具体化された関数値になり、宣言の範囲変数が値の型へ残らない（Lean の `E_Fun` の `RangesFit rs` と `funName ... rs`。設計者の決定 Q3）。あわせて、参照の位置で決めた列が `call_ranges` に残ることと、範囲パラメータを持つ関数の本体で呼出し元の範囲変数を値の範囲に使えることも見る（lean/plan.md 第7.2.1節の開いた列）。
  2. 現実的な退行: 宣言の範囲変数を値の型へ残す（直す前の状態）、`Top` にする、期待型と別の範囲にする、`call_ranges` に列を残さない、位置の引数と名前付きの引数の対応を取り違える、のいずれか。
  3. 既存のテストが捕まえない理由: 直す前の `range_parameter_function_as_value_is_not_widened` は値の位置をすべて内部の診断で断ることだけを見ており、期待型から具体化する受理の行が無かった。
  4. 差し込み口: 要さない。呼び出しの引数の評価という本番の経路に期待型を渡すだけで、試験専用の公開・フラグ・ラッパーを足していない。
- `range_function_value_without_range_is_rejected`
  1. 守る契約: 範囲を一つに決められない値の位置（`Top` の期待型、期待型の無い束縛、名前だけのパイプ）を、`Top` で広げず、処理系の不具合でもなく、既存の範囲の誤り（E0519）で断る（lean/plan.md 第7.2.1節。O074 の向き）。
  2. 現実的な退行: `Top` で受理する、内部の診断に戻す、E0519 を出さない、メソッド・操作の `Top` の値を巻き込んで断る、外側の期待型（ラムダを渡す引数の関数型など）を入れ子の式へ漏らして受理する、のいずれか。
  3. 既存のテストが捕まえない理由: 直す前の同じ行を持つ試験は内部の診断の文言を期待しており、利用者向けの誤りと「内部の診断が無い」を確かめていなかった。名前を `range_function_value_without_range_is_rejected` に変え、期待を Lean の規則で読んだ E0519 にした（第7節 2）。
  4. 差し込み口: 要さない。
- `effect_only_range_call_is_rejected_without_internal_error`
  1. 守る契約: 範囲が効果だけに現れ、引数の型から範囲を決められない呼び出しを、結果型や `uses` から逆算せず、既存の範囲の誤り（E0519）で断る（O074）。
  2. 現実的な退行: 内部の診断に戻す、結果や `uses` から範囲を推し当てて受理する、E0519 を出さない、のいずれか。
  3. 既存のテストが捕まえない理由: 範囲が効果だけに現れる署名の呼び出しを試す試験が無かった（`r10a` の段末の一覧が R10b に送っていた）。
  4. 差し込み口: 要さない。
- `clause_range_does_not_escape_through_function_value`
  1. 守る契約: 節の剛な範囲の変数が、範囲パラメータを持つ関数の値の型を通って節の外へ漏れない。期待型が固定の範囲を決める値は節の中でも受理し、その型に節の範囲の変数を残さない。決められない値は節の範囲の変数を写さずに断る（R10a.27n の剛な範囲の変数、`r10a/r10a.31/correspondence.md` の I-1）。
  2. 現実的な退行: 値の位置で宣言の範囲変数 `var(0)` を残し、それを節の範囲変数として読む（直す前の状態）、節の範囲の変数で具体化する、内部の診断に戻す、固定の範囲の値まで断る、のいずれか。
  3. 既存のテストが捕まえない理由: 節の範囲の脱出の試験はラムダ・コンテナ・失敗の型・効果の変数を経る形を見ており、範囲パラメータを持つ名前の関数を値として使う形を通っていなかった。
  4. 差し込み口: 要さない。

### 4.1 test-audit の報告

- 消したテスト: 無し。旧 `range_parameter_function_as_value_is_not_widened` は、同じ行を持ったまま名前と期待（内部の診断から E0519 と内部の診断が無いこと）を変えて残した（第7節 2）。
- 本番のコードの簡素化: `decls.rs` の `check_range_calls`・`check_range_calls_in`（112 行）を削除し、値の位置の検査を `signature_at_call` の一つの経路にまとめた。
- 候補にしたが残したテスト: メソッドと操作の値の `Top` の既存の 2 件（`range_parameter_method_as_value_is_instantiated_at_reference`・`range_parameter_operation_as_value_is_instantiated_at_reference`）は、関数の値の厳しい規則とは別の契約（R10a.27m）なので残した。
- 本番と試験の行数: 本番（`calls.rs`・`decls.rs`・`scoped_calls.rs`）は +202/−141、試験（`tests/refinement.rs`）は +212/−11。
- 次に行う作業: 第10節のとおり。

## 5. 途中の検査

| コマンド | 出力 |
|---|---|
| `cargo test -p benitoite --lib typeck::tests::refinement` | `test result: ok. 105 passed; 0 failed; 0 ignored; 0 measured; 1783 filtered out; finished in 4.62s` |
| `cargo test -p benitoite --test scoped_calls` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.12s` |

## 6. 単位の終わりの局所の検査

| コマンド | 出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 13.30s`（成功） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 5.53s`（警告なし） |
| `cargo fmt --all -- --check` | 出力なし（成功） |
| `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 61.85s` |
| `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.41s` |
| `cargo test -p benitoite --test desugar_export` | `test result: ok. 54 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.79s` |
| `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.10s` |

20 分を超えたコマンドは無い（最も長いのは lib 全件の約 92 秒と golden の約 61 秒）。

（追加の確かめ。work の代わりではない）`cargo test -p benitoite --lib` も一度実行し、`test result: ok. 1856 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 89.41s` だった。



## 7. 診断の変化の説明と、試験の期待の書き換え

1. **値の位置の内部の診断（終了状態 3）を E0519（終了状態 2）にした。** Lean の `E_Fun` は、表層の関数の名前が既に決めた閉じた範囲の列 `rs` を持つときだけ `.funName ... rs` を型付け、`RangesFit rs fd.rangeParams` を要求する（`S/Rules.lean`）。値の位置で `rs` を決める材料が無いことは、Lean の検査では「呼び出しの頭の署名が無効」という通常の失敗であり、処理系の不具合ではない。処理系には「範囲が決まらない」ことを表す利用者向けの符号がまだ無いので、同じ段の既存の範囲の誤り（E0519）で断る。受理は広げていない。
2. **`range_parameter_function_as_value_is_not_widened` を `range_function_value_without_range_is_rejected` に変えた。** 行（局所の束縛・関数の引数・record の欄）は同じで、期待を「内部の診断」から「E0519 があり、内部の診断が無い」に変えた。Lean の規則で読んだ変化（上の 1）であり、実装の出力に合わせた書き換えではない。名前だけのパイプの行を足した。旧名は `r10a` の結果の記録に残るが、それは履歴であり、ここでは現在の試験の名前を新しい契約に合わせた。
3. 効果だけに範囲がある呼び出しの内部の診断も、同じ理由で E0519 にした（`O074` の「結果・許容効果から逆算しない」）。`report_range_failure` は既存の範囲の失敗の報告であり、新しい符号を足していない。

## 8. 計画からのずれと申し送り

- **`generate.rs` を触らず、束縛の注釈・`return`・名前だけのパイプの位置は E0519 で断る。** 単位の「触るファイル」に `generate.rs` が無いので、期待型を置けるのは `calls.rs` が受け持つ呼び出しの引数の位置だけにした。単位は「型付けるか、既存の範囲の誤りで断る」を許すので、名前だけのパイプと注釈の無い `bind` は後者にした（`cases/value_bind.bnt`・`cases/value_pipe.bnt`）。注釈 `bind g: function(...scope...) <- read`、`return read`、`p |> read` を受理まで広げるには、`generate.rs` の `bind_stmt`・`return_expr`・`pipe` で `ScopedCalls::expected_value_type` を置く変更が要る（`R30` の範囲の値の実行、`R50` の書き出しの前に決める）。**申し送り**: 必要なら次の単位で `generate.rs` を触る。
- **防御（`check_range_calls`）を消した。** 値の位置の型は `signature_at_call` が必ず閉じた列で作るか E0519 で断るので、二重の検査を残さない。`decls.rs` から 112 行を消した。
- **`RangeFailure::Undetermined` を足し、`RangeFailure` と `collect_range_indices` を `pub(super)` にした。** 公開 API の型・署名は変えていない（`crates/benitoite` の外へ出る名前は無い）。
- **E0519 の文言は「範囲が決まらない」ことを述べない。** 既存の `scope_admission_diagnostic` は `effect` に名前を入れて「覆われない」と言う。`r10a/RV-R10a.E-confirm` の N-3・N-8 と同じ残りであり、R60 の文言の見直しへ送る。
- **`call_ranges` に値の参照の列を残す。** 脱糖の `fnRef` は既に `call_ranges` を名前の式の鍵で読む（`ir/desugar/exprs.rs`）。この単位で残す列は閉じた範囲か呼出し元の範囲変数だけで、宣言の範囲変数は残さない。`desugar_export` と `coverage_export` は通った（上の表）。R50 の書き出しの切り替えには触れていない。
- **性能**: `cases/many_args.bnt`（20 引数の呼び出し。各引数の型が篩付き）と `cases/nested_calls.bnt`（呼び出しを 50 段入れ子にした形）を、基準の版とこの単位の後で各 5 回測った（`/usr/bin/time -l`、`<repo>` の外の一時ファイルは使わず、台本は `cases/` に置いた）。

  | 台本 | 基準の版 | この単位の後 |
  |---|---|---|
  | `many_args.bnt` | 実時間 0.06 秒（5 回とも）・最大常駐 35,258,368〜35,766,272 バイト | 実時間 0.06 秒（5 回とも）・最大常駐 35,176,448〜35,438,592 バイト |
  | `nested_calls.bnt` | 実時間 0.06〜0.07 秒・最大常駐 36,143,104〜36,306,944 バイト | 実時間 0.06〜0.07 秒・最大常駐 36,077,568〜36,388,864 バイト |

  差は測定の幅の中にあり、引数の数・入れ子の深さで前提や時間が育つ変化は見えない。この単位の変更は引数ごとに期待型を置くだけの定数の仕事である。
- 基準の版と後の版の比較のため、`git archive b852b1e1e` で基準のソースを `<repo>` の外の一時ディレクトリへ展開し、共有の `target` でビルドした。基準の版のビルドが同じ `target` の実行ファイルを置き換えたので、`cargo clean -p benitoite` でパッケージの生成物だけを消してから現在のソースを再ビルドし、上の検査をすべて確かめ直した（依存の生成物は残り、再ビルドは約 40 秒だった）。git の commit・checkout・branch・stash・reset はしていない。

## 9. 作業末の記録（共通の指示の 9）

`git diff b852b1e1ee3deebf10122d7e7d09f753d4a5f829 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'` の出力は 0 行（終了状態 1）。試験のモジュールの外にも、この形の追加は無い。

## 10. 残り

- `bind` の注釈・`return`・名前だけのパイプの位置の受理（第8節の 1。`generate.rs` を触る次の単位）。
- 期待型を渡す経路は呼び出しの引数の位置だけである。パイプの左辺に置いた関数の値（`read |> consume`）、型変数を引数に持つ高階の関数への値（`List.map(xs: xs, f: read)`）、record の欄・list の要素（固定の範囲の注釈があっても）、括弧で囲んだ呼び出しの頭（`(read)(p)`）は、E0519 で断る。`List.map` の形は `xs` の要素型から範囲が後で決まる形であり、受理まで広げるには制約の段で範囲を解く必要がある（この単位の期待型の経路では扱わない）。
- E0519 の文言で「範囲が決まらない」ことを述べる（R60）。
- 20 引数・50 段の測定はこの単位の変更の前後だけであり、`call_contexts` の義務の前提の大きさそのものは、`.15` の測定の記録（`r10b.15/results.md` 第9・10節）と合わせて取りまとめが読む。

## 取りまとめの確かめ（2026-11-15）

- 第8節のずれを読み、どれも受け入れる。
  - 束縛の注釈・`return`・名前だけのパイプの位置を E0519 で断るのは、単位が許す「既存の範囲の誤りで断る」側である。受理まで広げるかは、取りまとめの申し送りに書き、R30・R50 の前に決める。
  - 二重の防御 `check_range_calls` を消したことは、取りまとめの探りで抜けが無いことを確かめた（下）。
- 受理を広げる変更なので、取りまとめが取り込み前（`b852b1e1e`、R10b.18 の取り込み）とこの単位の debug の実行ファイルで、探りの入力を走らせて比べた。入力は `cases/` の 9 本と、取りまとめが足した 5 本である。
  - 取り込み前に処理系の不具合（終了状態 3）だった 12 本は、受理か E0519・E0401 に決まった。
  - 受理:
    - 期待型が範囲を一つに決める引数の位置（`consume(callback: read)`。期待型の関数型の範囲が `"/data/**"`）
    - 節の中で固定の範囲を決める値
  - E0519:
    - `Top` の期待型
    - 注釈の無い束縛
    - 名前だけのパイプ
    - 効果だけに範囲がある呼び出し
    - 節の範囲が外へ漏れる形
    - 期待型の引数の範囲と効果の範囲が食い違う形
  - E0401: 効果の無い関数型へ渡す形。
  - 範囲を `TOP` にして受理した形は無い。
  - 期待型の効果の範囲が引数の範囲より広い形（`File.Read["/**"]`）は E0519 で、Lean より狭い。取りまとめの申し送りに書いて、.39 の一覧へ回した。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。期待の更新は無い。
- 作業末の work: `scripts/check.sh --level work --base b852b1e1ee3deebf10122d7e7d09f753d4a5f829 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test`（前の単位と同じ）。終了 0、約 310 秒。lib 1,856 件（ignored 32）。
