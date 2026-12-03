# R40.35c 篩が現れる出力の位置の網羅

2026-11-19。担当は Claude（Opus 5.5）である。基準 B_WORK は `c9a3a8c1c55a6b0ecd751e8c6ae1c9d998bf8610`、作業枝は `m014/r40.35c` である。作業場所は `<repo>` と書く。git の書き込み操作はしていない。

完了条件の三項目を満たした。指定の build・clippy・fmt・lib の全件は成功した。work、Lean のビルド、形式化の全比較、独立レビューと受け入れは取りまとめの担当であり、未実施である。

## 変えたファイル

| ファイル | 内容と理由 |
|---|---|
| `crates/benitoite/tests/desugar_export.rs` | 新しい試験 `export_refined_positions_are_covered` と、その表の行の型 `PositionExpect` を足した。Lean の例の JSON を読む補助 `lean_user_refined_json` を、ファイルを引数に取る `lean_example_json` へ分け、`StandardRefinedEntryExamples.lean` を読む `lean_standard_refined_json` を足した。既存の呼び出し側の振る舞いは変わらない |
| `crates/benitoite/tests/desugar_export/refined-positions.bnt`（新規） | 名前を持つ固定の入力。`UserRefinedEntryExamples.lean` の `summaryJson`・`localJson`・`nonvalueJson`・`clampRefinedJson` と同じ形の関数と、`StandardRefinedEntryExamples.lean` の `mapJson`・`headJson` と同じ標準の関数を呼ぶ関数の、8件の定義を持つ |
| 本ファイル | 検査の根拠と結果、申し送り |

触るファイルの外のファイルは変えていない。処理系の本番の `src/`・`examples/`、交換器（`tests/desugar_export/exchange.rs` など）、標準のソース、Lean は変えていない。P1 の処理系の受理は変わらない。標準のソースを変えていないので、`gen_skill` と標準の本体の検査の四件は対象外である。既存の試験の期待、拒否の行、ignore は変えていない。

## 試験の形

固定の入力を一度だけ型検査・脱糖し、`exchange::named_program_parts` で書き出す。この入口は全ての定義が `inScope`（又は accessor）であることを assert し、試験も8件の各定義に `inScope` があることを確かめる。区間の材料は同じプログラムの `exchange::definitions_recorded(.., true)` で書き出す。S・B は `named::export_refined_stdlib_header_and_builtin` と同じく、脱糖の後に `List.map`・`List.head` の束縛の `types.decl_types` と `core.schemes` の両方を Lean の精密な形へ書き換えた写しで、`named_stdlib_declarations`・`named_builtin_tables` を通す（脱糖の `erase_scheme` が篩を消すので、脱糖の前に書き換えると `named_stdlib_declarations` の一致の assert で止まる）。標準の写しは作っていない。

表は受理の行と拒否の行を持つ。受理の行は位置ごとにちょうど一つで、試験の最後で位置の集合が H・S・B・E・T・区間の材料と一致し各一件であることを assert する。一つの受理の行は、書き出した JSON と Lean の字面の組を一つ以上持つ。期待は Lean のファイルの JSON をそのまま読み、その guard が照合する位置の部分木を取る。手で書いた期待は、B の型名と構成子名の対応（後述）と、区間の材料の印の件数だけである。

| 行 | 位置 | 書き出しの値 | Lean の字面（定義と guard） |
|---|---|---|---|
| 受理 | H | `probe` と `clamp` の header の全体 | `summaryJson` の `-- decodeTy / Header / Expr.call` の `#guard`（header の引数）、`clampRefinedJson` の `-- makeOpPrim / StandardOperatorPrecision` の `#guard accepted clampRefinedJson` |
| 受理 | S | `List.map` の宣言の `header`・`dictParams` | `mapJson` の `-- Exchange.decodeTy` の `#guard`（`stdlib.functions[0].header.ret`） |
| 受理 | B | `List.head` の prim の全体 | `headJson` の `-- Exchange.decodeTy` の `#guard`（`builtins.prims[0].ret`） |
| 受理 | E | `probe`・`localResult`・`nonvalueResult` の let の型 | `summaryJson` の同じ `#guard`（let の型）、`localJson` の `-- E_CallDirectValues / B_Bind` の `#guard`（保持する一層）、`nonvalueJson` の `-- closeCallResult / outerType` の `#guard`（層を除いた `Integer`） |
| 受理 | T | `probe` の `id` の型引数 | `summaryJson` の同じ `#guard`（`funName` の型引数） |
| 受理 | 区間の材料 | `probe`・`localResult`・`clamp` の材料の `params`・`type`、`probe` の篩型の印の数 | `summaryJson`・`localJson`・`clampRefinedJson` の header の字面 |
| 拒否 | H | `probe` の結果を `List[Integer]{v \| List.length(v) = 0}` にする | `-- checkProgramAccepted` の `#guard rejected summaryBeyondJson` |
| 拒否 | H | `localResult` の結果を `Integer{r \| r < r}` にする | `#guard rejected localBeyondJson` |
| 拒否 | H | `nonvalueResult` の結果を `Integer{r \| r < r}` にする | `#guard rejected nonvalueBeyondJson` |
| 拒否 | H | `clamp` の `return high` を `return r` にする | `#guard rejected clampBadReturnJson` |

拒否の行の変更は、Lean の `*BeyondJson` が元の JSON から変えた箇所を JSON の全ての葉で比べて決めた。`summaryBeyondJson`・`localBeyondJson`・`nonvalueBeyondJson` は header の結果の篩だけを変える（順に `eq (listLength (var 0)) 0`、`lt (var 0) (var 0)`、`lt (var 0) (var 0)`）。`clampBadReturnJson` は `"inner":{"local":{"index":1}}` を index 0 にする（局所の文脈 `[low, high, r]` で high から r へ）。各行は固定の入力の該当の字面がちょうど一か所にあることを確かめてから置き換え、処理系がプログラムを作らず E0474 を出すことを確かめる。R40.35b の試験は `localBeyond` を `r < x` で書いたが、この表は Lean の字面の `r < r` に合わせた。

入力の種類（単位の節の「手順」）と行の対応は次のとおりである。引数の篩で受けた値を返す形と篩付きの別名を header に書く形は `probe`（H・E・T・区間の材料）、比較の枝の事実で結果の篩を示す形は `clamp`（H・区間の材料。J-R40-21 の案 A により入れた）、引数を参照する結果の篩を持つ関数を局所の変数と値でない式で呼ぶ形は `localResult`・`nonvalueResult`（E・区間の材料）である。

B の期待は `headJson` の prim の全体を読み、型名 `Option` を `data:<Option の束縛番号>` へ、構成子名 `Option.None` を `con:<Option の束縛番号>:<None のタグ>` へ写す。対応は解決済みの標準の束縛と `BindingKind::Ctor` から決める。R40.35a の試験と同じ既存の交換形式の名前の対応である。

区間の材料の印の数の期待 3 は Lean の guard の字面ではない。`probe` の本体で型が `NonEmpty` の式（`xs`・`id(value: xs)`・`ys`）を固定の入力から数えた値である。`located` は全ての式に型の印を付けるので、この三つの印が header の引数と同じ篩型を持つことを確かめる。R40.35b の試験の「2 以上」を件数の一致に強めた。

## 型付けできずに行から外した形と、版の外の理由

型付けできずに行から外した形は無い。単位の節の四つの入力の種類は全て今の規則で型付けでき、固定の入力の8件は名前を持つ書き出しで全て `inScope` になった。

区間の材料では、`localResult` と `nonvalueResult` の材料が `outside` に `dependent function type` を一件ずつ持つ。依存する署名を持つ `same` を頭に置く呼び出しで、callee の式の型が依存する関数型として `Surface::ty_mode` の `Ty::Fn` の分岐（`f.is_dependent()`）で版の外になるためである。R40.35b の results.md の「型を明示する区間の材料の依存する関数型は、従来の境界のままである」、群 X の範囲の「R50 に残すもの」の依存する関数の型に当たる既存の境界であり、篩型を書き出すようになったことによる理由ではない。試験はこの二件の理由を既存の理由のまま期待にし、残りの6件の材料の `outside` が空であることを要求する。`localResult` の材料の `type` は篩型のまま出ており、行で照合した。名前を持つ書き出し（`named_program_parts`）の側では、この二件も `inScope` である。区間の材料で依存する関数値の境界を外すのは R50 の扱いであり、この単位では変えていない。

## test-audit の作成時の関門

以下の四問は SKILL.md の文のまま示す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 交換の出力の H・S・B・E・T・区間の材料の各位置で、篩型を Lean の `RefinedJson.encodeTy` と同じ `refined` の行で出し、Lean の閉じ方が除く層だけを除く契約を、名前を持つ一つの固定の入力で全ての定義を版の内にしたまま守る。処理系の受理が、Lean が拒否する同じ主張（`*BeyondJson`・`clampBadReturnJson`）を E0474 で断ることも守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** どれかの位置で篩を落とす・版の外にする（H・S・B・E・T・区間の材料の各行）、局所の変数の呼び出しの層を落とす、値でない式の呼び出しの層を残す、比較の精密な行の結果の篩を header に出さない、区間の材料に篩型を理由とする版の外が戻る、名前を持つ入力の定義が版の外になる、処理系が Lean の拒否する主張を受理する退行で失敗する。`Surface::ty_mode` の `Ty::Refined` の分岐を基の型だけを出す形へ一時的に変えると、H の行（`probe` の header）で失敗することを確かめ、元に戻した（`git diff --stat` の出力0行）。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** R40.35a・.35b の試験は位置ごとに別の小さな入力を使い、名前を持つ一つの入力で全ての位置を同時に版の内に保つことと、S・B と利用者の位置が同じプログラムで並ぶことを確かめていない（単位の完了条件がこの網羅を求める）。交換の境界に表の形の試験を一つ置き、準備は Lean の JSON の読み出しを共有の補助 `lean_example_json` へまとめた。既存の試験は消していないが、それぞれ閉じ方の層数・比較の48行・六つの分解・写しの失敗の停止など、この表に無い契約を持つ。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。実際の pipeline、試験の中の既存の交換器の入口、検査済みのプログラムの公開の表を使う。本番の API・フラグは足していない。

新しい試験は1.04〜1.34秒であり、深い入れ子・長い列は無い。gc-stress のための大きさの分岐は要らない。10秒を超えないので長い試験にしない。

## 完全名の存在の確認

`cargo test -p benitoite --test desugar_export -- --list` は終了0で、次の行を出した。

```text
export_refined_positions_are_covered: test
69 tests, 0 benchmarks
```

## 完了条件と成功の確認

| 条件 | コマンド | 出力の行 |
|---|---|---|
| 新しい試験（H・S・B・E・T・区間の材料の各一行、名前を持つ固定の入力の全ての定義が `inScope`） | `cargo test -p benitoite --test desugar_export -- --exact export_refined_positions_are_covered` | `test export_refined_positions_are_covered ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 1.34s`、終了0 |
| 途中の検査 | `cargo test -p benitoite --test desugar_export -- export_refined_positions_are_covered` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 1.04s`、終了0 |
| `desugar_export` の全件 | `cargo test -p benitoite --test desugar_export` | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 46.75s`、終了0 |

ignored の1件は既存の `export_desugar_corpus` であり、この単位で増やしていない。

## 局所の検査

| コマンド | 出力の行・終了 |
|---|---|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 28.43s``、終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.81s``、終了0 |
| `cargo fmt --all -- --check` | 出力0行、終了0 |
| `cargo test -p benitoite --lib` | `running 2120 tests`、`test result: ok. 2087 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 106.30s`、終了0 |

fmt の最初の確認は整形差があり終了1だった。`cargo fmt --all` で整形した後の確認が上の行である。build・clippy・lib はこの整形の後に実行した。

lib の全件では、`runtime::io::http::tests` の6件もこの担当の環境では通った（ソケットの操作が断られなかった）。出力に `Operation not permitted` と `PermissionDenied` の行は0件だった。したがって sandbox の既知の失敗はこの実行では出ていない。33件の ignore は既存の指定である。

## 差分の監査

共通の指示10のコマンドを実行した。

```sh
git diff c9a3a8c1c55a6b0ecd751e8c6ae1c9d998bf8610 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了1である。`src/` と `examples/` に差分は無い。試験の側の `unwrap` は試験の失敗を panic で表すためであり、事実や義務を落とす経路は無い。表の行は失敗を成功へ変えず、拒否の行は置き換える字面がちょうど一か所にあることを先に確かめる。

`git diff --check` は終了0、出力0行である。差分の行数は `desugar_export.rs` が追加359・削除1、新しい入力の `refined-positions.bnt` が53行である。

## 計画からのずれと申し送り

- 計画の群 X は `units.md` から `units-x.md` に分かれている。依頼文の写しと `units-x.md` の R40.35c の節に食い違いは無かった。
- 各位置の受理の行を一つとし、一つの行に複数の照合を入れた（H に別名の header と比較の枝の header、E に保持と除去の二つの呼び出しなど）。完了条件の「各位置に一行」と単位の手順の四つの入力の種類を、同じ表で両立させるためである。
- 区間の材料の `localResult`・`nonvalueResult` は、依存する関数値の型を版の外とする既存の境界の理由を持つ（上の「型付けできずに行から外した形と、版の外の理由」）。区間の材料で依存する署名の関数の呼び出しを版の内にするのは R50 の扱いであり、取りまとめへ申し送る。標準の単位の名指しの交換試験の側へ回す形は無い。
- Lean の `#guard` は名前を持たない行なので、各行のコメントには Lean の定義名と、その guard の直前のコメント（`decodeTy / Header / Expr.call` など）を書いた。
- 未取り込みの R40.02・.03・.09・.17 を前提にしていない。署名の欄・構成子・引数・戻り値を変えていない。
- Lean のビルド、`scripts/check-formal.sh`、work は実行していない。20分を超えたコマンドは無い。取りまとめによる work・独立レビュー・受け入れが残る。
