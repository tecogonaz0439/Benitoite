# R60.19 の結果（コメントと試験の文字列の作業 ID、TODO-317）

基準 B_WORK は `679fc883cc905995913b51c3bbf4332e3246acfe` である。[作業の定義](../units.md)と[詳細の第3.4節](../detail.md#34-作業の-id-の残りtodo-317)に従い、`crates/benitoite/src/` の74ファイル、745行にあった作業の ID と改造文書への参照を置き換えた。同じ検索と除外を適用した結果は0行である。処理系のコード、試験関数名、試験に渡すスクリプト、診断の期待値は変えていない。

## 検索と除外

`git ls-tree -r --name-only "$B_WORK" -- crates/benitoite/src` で基準のファイルを列挙し、`git show "$B_WORK:<パス>"` で内容を読んだ。置き換え後は作業木の同じ範囲を読んだ。次の正規表現を OR で結んで一行ずつ照合した。ASCII の英数字と下線を境界にして、日本語に隣接する ID も拾う。複数の ID がある行も一行と数えた。

```regex
(?<![A-Za-z0-9_])(?:RV|J|DET)-[A-Za-z0-9]+(?:[-.][A-Za-z0-9]+)*(?![A-Za-z0-9_])
(?<![A-Za-z0-9_])(?:PL|[LRKVDFCSQPBATOIHNEXG])[0-9]{1,3}[a-z]?(?:-[A-Za-z][A-Za-z0-9]*)*(?:\.[0-9]+[a-z0-9]*)*(?![A-Za-z0-9_])
(?<![A-Za-z0-9_])(?:TODO-[0-9]{3}|u0[0-9]|U0[0-9]|O[0-9]{3}|D[0-9]{2,3})(?![A-Za-z0-9_])
(?<![A-Za-z0-9_])(?:[lrvk][0-9]{2}[a-z]?(?:[-.][a-z0-9]+)*/|reviews/|plan-l[0-9]+|(?:units|detail|plan|signatures|obligations|checks|results|placement|decisions|design|implementation-request)\.md|docs/(?:archive/|20[0-9]{2}-))
(?:(?:判断|問い?|義務|申し送り|所見|レビューの|軽|中|重大|重)[ \t-]*[0-9]+|レビューの ?[a-z][0-9]+|(?<![A-Za-z0-9_.])\.[0-9]{2}[a-z][ \t]*(?:の|で|を|と|へ|から|、|・|）|\)))
(?:設計案[ \t]*[0-9]+(?:\.[0-9]+)*|(?:改造|レビュー|確認|処置|担当|群)[^。\n]{0,18}(?:の(?![^。\n]*設計書)[ \t]*)?(?:中|軽|重大|重)-?[0-9]+|(?<![A-Za-z0-9_])(?:L-R[0-9]+[a-z]?\.[a-z][a-z0-9]*|(?:rv-[a-z0-9.-]+|r[0-9]+[a-z]?)[/-](?:probes|checks|results)[/-]?)|(?:改造の|設計者の決定|案[ \t]*[A-Z]|探り[ \t]*[A-Z]?[0-9]))
(?<![A-Za-z0-9_./-])\.[0-9]{2}[a-z]{0,3}(?=[` \t）。，、・]|$)
(?<![A-Za-z0-9_])(?:[rl][0-9]{2}[a-z]?\.[0-9][0-9a-z]*)(?![A-Za-z0-9_])
(?:Lean の計画|共通の指示)[ \t]*(?:の)?第[0-9]+(?:\.[0-9]+)+節|群 [A-Z] のレビューの申し送り|取りまとめの探り|二回目の判断
群 [A-Z] の(?:値の文脈|前)|段[ \t]*1の(?:重点入力|文字列表)|後の単位|外す単位|(?<![A-Za-z0-9_])p/s[0-9]{2}(?![A-Za-z0-9_])
```

- 16進表記の断片（`\u{A0}`・`\u{D800}`・`%E3`）、URL エスケープの不正入力 `%G0`、制御文字の区分 `C0`・`C1`、WIT と Wasm の型名（`S8`・`S16`・`S32`・`S64`・`I32`・`I64`・`F32`・`F64`・`V128`）、IP の型の構成子 `V4`・`V6`、試験入力の型・構成子・変数（例は `T15`・`A1`・`B2`・`E0`・`S1`）。設計書の章番号 `02-05` などは正規表現の対象に含めない。
- 診断コードの区分（`E01` ～ `E10`、`R01` ～ `R10`、`L01`）とトレースイベント `R09.exit`、現行の設計書で定める原則 `P1`、ヒープの内部で宣言している安全条件（`H11`・`O1` ～ `O9` など）、型検査モジュール内で定義するフックの番号（`T1` ～ `T7`・`E1` ～ `E7`・`P1` ～ `P5`）。同じ字面でも、定義や用例が別のものは一律には除外しなかった。例として計画の `P3` は置き換え、`typeck/mod.rs` のフック `P3` は残した。
- 試験の外の `debug_assert!` のメッセージ10行（`typeck/solve.rs` の6行と `typeck/solve/layers.rs` の4行）は編集範囲外である。通常の検査の診断と同じく変えていない。試験用の `observations` 内のアサーション文は対象に含めた。
- 既存の Lean の定義名、標準ライブラリの登録の鍵（例は `Body.b086`・`Primitive.p377`）、同じ試験内で定義した行の名前は作業 ID ではない。改造のファイルを指した `r10b.34b/probes/…` や `p/s05` は除外せず置き換えた。
- [レビューの処置](../r60.e-fix/results.md)では、決定の主体と日付を作業 ID として扱わず、決定の根拠を現行の設計書か本文の理由で示した。試験内の型の作業 ID は除き、試験関数名と外から指定する試験ターゲット名（`l21_json` など）は互換性のため改名の対象から外した。

基準の見積もりとの差は、単位とレビューの ID 以外に、節の参照、短縮した番号、計画の条件と補題の番号、試験ラベルに写した探りのパスを含めたためである。編集後に `git diff -U0` の追加行から`設計書 NN-NN「節名」` の参照を取り出し、各章で `git grep -n -F` が返す見出しと完全一致することを照合した。章と見出しの組は29件で、見つからない組や複数に一致する組はなかった。

標準ライブラリの `crates/benitoite/src/prelude/stdlib/Trait.bnt` では、コメント一行の参照先を設計書 03-06「Scope」へ変えた。行番号は変わらないが、後続の宣言のバイト位置は変わる。標準の書き出しへの影響は [K10 への一覧](../r60.21/results.md#k10-へ渡す-f-close-の影響段)に記す。

## ファイルごとの件数

パスは `crates/benitoite/src/` からの相対である。「対象行」は基準で検索に該当した行であり、置き換え後は全ファイルで0行である。差分には文をつなぎ直した前後の行も含むため、追加・削除の行数は対象行数と異なる。

| ファイル | 対象行 | 追加行 | 削除行 |
|---|---:|---:|---:|
| `builtins/funcs/json.rs` | 1 | 1 | 1 |
| `builtins/funcs/process.rs` | 1 | 1 | 1 |
| `builtins/funcs/scope/at.rs` | 1 | 1 | 1 |
| `builtins/iface.rs` | 1 | 1 | 1 |
| `builtins/table.rs` | 3 | 3 | 3 |
| `bytecode/codegen/emit.rs` | 1 | 1 | 1 |
| `bytecode/codegen/tests.rs` | 2 | 2 | 2 |
| `bytecode/program.rs` | 1 | 1 | 1 |
| `ir/decision.rs` | 3 | 3 | 3 |
| `prelude/stdlib/Trait.bnt` | 1 | 1 | 1 |
| `prelude/tests.rs` | 6 | 6 | 6 |
| `proof/arith/mod.rs` | 1 | 1 | 1 |
| `proof/builtin/mod.rs` | 24 | 24 | 24 |
| `proof/builtin/schema.rs` | 10 | 10 | 10 |
| `proof/certificate.rs` | 2 | 5 | 5 |
| `proof/closed.rs` | 2 | 2 | 2 |
| `proof/decide.rs` | 1 | 1 | 1 |
| `proof/kernel/mod.rs` | 1 | 1 | 1 |
| `proof/kernel/refute.rs` | 1 | 1 | 1 |
| `proof/outcome.rs` | 1 | 1 | 1 |
| `proof/query.rs` | 1 | 1 | 1 |
| `proof/search/atoms.rs` | 12 | 12 | 12 |
| `proof/search/mod.rs` | 47 | 47 | 47 |
| `proof/term.rs` | 1 | 1 | 1 |
| `resolve/tests.rs` | 1 | 1 | 1 |
| `resolve/walk.rs` | 2 | 2 | 2 |
| `runtime/heap/verification_tests.rs` | 4 | 4 | 4 |
| `runtime/io/services.rs` | 1 | 1 | 1 |
| `runtime/report.rs` | 1 | 1 | 1 |
| `runtime/run.rs` | 6 | 6 | 6 |
| `syntax/parser/effects.rs` | 1 | 1 | 1 |
| `syntax/parser/mod.rs` | 4 | 4 | 4 |
| `syntax/parser/types.rs` | 1 | 1 | 1 |
| `typeck/calls.rs` | 16 | 16 | 16 |
| `typeck/consts.rs` | 3 | 3 | 3 |
| `typeck/context.rs` | 59 | 62 | 65 |
| `typeck/decls.rs` | 8 | 7 | 8 |
| `typeck/effects/handle.rs` | 1 | 1 | 1 |
| `typeck/effects/tests.rs` | 6 | 6 | 6 |
| `typeck/generate.rs` | 17 | 18 | 18 |
| `typeck/interval/domain.rs` | 1 | 1 | 1 |
| `typeck/interval/identity/tests.rs` | 1 | 1 | 1 |
| `typeck/interval/tests/range_calls.rs` | 1 | 1 | 1 |
| `typeck/pattern_ext.rs` | 1 | 1 | 1 |
| `typeck/records.rs` | 10 | 10 | 10 |
| `typeck/refine_check.rs` | 6 | 7 | 6 |
| `typeck/refine_ctx.rs` | 12 | 11 | 12 |
| `typeck/refine_query.rs` | 1 | 1 | 1 |
| `typeck/scope/accept.rs` | 2 | 3 | 3 |
| `typeck/scope/accept_tests.rs` | 2 | 2 | 2 |
| `typeck/scope/local_tests.rs` | 2 | 2 | 2 |
| `typeck/scoped_calls.rs` | 7 | 7 | 7 |
| `typeck/scoped_calls_tests.rs` | 4 | 4 | 4 |
| `typeck/solve.rs` | 14 | 14 | 14 |
| `typeck/solve/layers.rs` | 28 | 29 | 29 |
| `typeck/tests.rs` | 1 | 1 | 2 |
| `typeck/tests/refine_check.rs` | 286 | 298 | 299 |
| `typeck/tests/refine_query.rs` | 1 | 1 | 1 |
| `typeck/tests/refinement.rs` | 25 | 25 | 26 |
| `typeck/tests/variance.rs` | 2 | 2 | 2 |
| `typeck/traits/mod.rs` | 1 | 1 | 1 |
| `typeck/variance.rs` | 1 | 1 | 1 |
| `types/mod.rs` | 4 | 4 | 4 |
| `types/refine.rs` | 1 | 1 | 1 |
| `types/scope/expr.rs` | 1 | 1 | 1 |
| `types/scope/expr/tests.rs` | 3 | 3 | 3 |
| `types/scope/text/tests.rs` | 60 | 60 | 60 |
| `vm/dispatch/lazy/tests.rs` | 5 | 5 | 5 |
| `vm/dispatch/tasks.rs` | 1 | 1 | 1 |
| `vm/dispatch/tasks/cancel.rs` | 1 | 1 | 1 |
| `vm/dispatch/tasks/tests/cancellation.rs` | 1 | 1 | 1 |
| `vm/mod.rs` | 1 | 1 | 1 |
| `vm/state.rs` | 1 | 1 | 1 |
| `vm/tests.rs` | 1 | 1 | 1 |
| 合計 | 745 | 765 | 772 |

## 置き換えの代表10行

日本語のコメントは、現在の規則か、検査が守る条件を読む人が判断できる文に直した。試験の文字列には失敗時に対象が分かる名前を付けた。

| ファイル | 前 | 後 |
|---|---|---|
| `runtime/run.rs` | 祖先のパッケージの設定を入口の root の決定へ使わない（D53、O164）。 | 祖先のパッケージの設定を入口の root の決定へ使わない（設計書 02-09「パスの起点の固定と実行の準備」）。 |
| `builtins/funcs/scope/at.rs` | 保存した九欄を型付きの公開値へ写す（改造の detail.md 第5.0節、signatures.md 第7.1節）。 | 保存した九欄を型付きの公開値へ写す（設計書 03-06「Scope」）。 |
| `ir/decision.rs` | 行の無い枝だけがこの形になる（RV-R10b.E の所見6）。 | 行の無い枝だけがこの形になる（設計書 02-06「判定の木への変換」）。 |
| `typeck/context.rs` | 同じ規則で展開する（units.md R10b.20 の手順 3）。 | 同じ規則で展開する（設計書 02-05「篩を含む型の合流」）。 |
| `typeck/refine_check.rs` | 葉ごとに与える（J-R20-3）。経路 (1) を先に試し、`Proved` でなければ (2) を試す。 | 葉ごとに与える（設計書 02-05「判定の上限と steps の計上」）。経路 (1) を先に試し、`Proved` でなければ (2) を試す。 |
| `typeck/scope/accept.rs` | Based・secrets・相対形を、観測した起点で絶対形へ置き換えてはならない（D62）。 | Based・secrets・相対形は実行ごとの起点で解くので、検査時に絶対形へ置き換えない。 |
| `types/scope/text/tests.rs` | parsePathPatternText / parseBasedRest: DET-R03、AtPatternText の ./ の例。 | parsePathPatternText / parseBasedRest: ./ 形は root を起点にする。 |
| `proof/outcome.rs` | 報告が O152 の四項目（使用数・上限・出どころ・版）を結果から写すことを | 報告が判定の結果の四項目（使用数・上限・出どころ・版）を写すことを |
| `proof/search/mod.rs` | `"B12 分類の分割"` | `"floatCompareClass 分類の分割"` |
| `typeck/tests/refine_check.rs` | `"r10b.34b/probes/c-r05.bnt"` | `"arithmetic result: comparison fact in branch"` |

## 差分の分類

`git diff -U0 "$B_WORK" -- crates/benitoite/src` の各行を、コメントか試験の文字列かに分類した。Rust では行頭の `//` が生文字列などの中でなく、字句としてコメントであることも照合した。文字列を変えた行は、試験関数か試験用モジュールに含まれることを確認し、新旧の文字列を同じ印に置き換えてその余りが完全一致することを確かめた。次に、変更した文字列だけを元に戻し、空行と行コメントを除いた全ての行を基準と比較した。関数宣言も別に抽出して一致を確認した。

| 分類 | 追加行 | 削除行 |
|---|---:|---:|
| コメント（文書コメントを含む） | 649 | 656 |
| 試験の文字列 | 116 | 116 |
| その他 | 0 | 0 |

置き換えた試験用の文字列は118個である。同じ行の三つのラベルを比較する `matches!` があるので、行数とは一致しない。ラベルの定義と三つの比較を同じ対応で置き換え、接頭辞で選ぶ12行も新旧で同じものを選ぶことを照合した。書式の穴、試験の入力、アサーションの条件と期待値、試験の関数名は変更していない。

## 局所の検査

Rust 1.98.1 で検査した。Cargo はオフラインとし、各コマンドは20分を上限に実行した。上限で停止したコマンドはない。

| 検査 | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| 全ターゲットのビルド `cargo build -p benitoite --all-targets` | 0 | 68.2秒 | 成功 |
| 全ターゲットの Clippy `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 7.3秒 | 成功 |
| 書式の照合 `cargo fmt --all -- --check` | 0 | 4.3秒 | 差分なし |
| 試験文字列を変えたモジュールとパス解析の試験 | 0 | 96.2秒 | 446成功、0失敗、3件は既定で ignored |
| ゴールデン全件 `cargo test -p benitoite --test golden`（`BENITOITE_BLESS=0`） | 101 | 83.0秒 | ループバック通信の10ケースに限り権限エラー。基準と失敗の内容が一致 |
| 基準のゴールデン全件（同じコマンドと環境） | 101 | 110.9秒（ビルド込み） | 同じ10ケースに限り同じ権限エラー |

試験文字列を変えたファイルの試験を、次のフィルタで実行した。範囲のパス解析の表も確認対象に加えた。

```sh
cargo test -p benitoite --lib -- \
  bytecode::codegen::tests prelude::tests proof::builtin proof::search \
  runtime::heap::ctx::verification_tests syntax::parser::effects syntax::parser::tests \
  typeck::solve::layers typeck::tests::refine_check typeck::tests::refinement \
  typeck::tests::variance vm::dispatch::lazy::tests types::scope::text::tests
```

ゴールデンは、変更後の試験の文字列がそろった時点と基準 B_WORK とを照合した。その後のソース差分はコメントのみである。両版とも938ケースを数え、参照インタプリタとの比較は296件、検査時のコア IR の比較は83件で一致した。ゴールデンの要約と失敗の全出力を抽出して比較し、バイト単位で同一であることを確認した。比較した出力の SHA-256 は両方とも `dcbbb9bbc01527cf92e62bac7a7553c221e686825cf9a6f24964773144fca026` である。失敗は `testdata/network/` の10ケースに限られ、起点は `Operation not permitted (os error 1)` である。比較の不一致は52項目（終了状態12、標準出力12、標準エラー出力20、診断 JSON 8）であり、どの項目にも両版の差はなかった。ほかのケースに失敗はなく、受理・拒否の変化は検出されなかった。期待ファイルの更新は0件である。

## 申し送り

作業末の work は取りまとめが別機で行う。この単位では `scripts/check.sh --level work` を実行していない。ループバック通信を許可した環境で、work のゴールデンを期待値どおりに完走することを確認する。git の書き込み操作は行っていない。
