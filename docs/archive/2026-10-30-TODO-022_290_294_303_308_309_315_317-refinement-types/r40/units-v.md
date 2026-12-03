# R40 の単位: 群 V（値の引数で依存列を具体化する呼び出し）

2026-11-19。J-R40-22（設計者の決定）で足した群 V を、units.md が 100 KB を超えたため、このファイルに置いた。各単位の依頼文には、units.md の「共通の指示」の全文と、この節の冒頭の段落と当該の単位の節を写す。`src/` は `crates/benitoite/src/`、`std/` は `src/prelude/stdlib/`、`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` を指す（units.md と同じ）。

## 群 V: 値の引数で依存列を具体化する呼び出し（J-R40-22 の案 B）

設計者の決定 J-R40-22（[judgments.md](judgments.md)、plan.md の2026-11-19の項）により、Lean の表層の呼び出しの規則と脱糖（R40-L.13b〜.13d）と同じ形を処理系にも置く。処理系の今の型検査は、呼び出しの値の引数を `ArgSlot` のスロットへ束縛し、スロットの関係の型で部分型を検査する。通常の引数の義務は元の値の項を持たない（`src/typeck/calls.rs` の `argument_flow` が値の候補を `None` で渡し、`context.rs` の `finish_slot_values` も義務の value を補わない。枝 `m014/r40.18` の `r40/r40.18/results.md` の「続き」の (4)）。そのため、data の関係が構成子の判定だけになって欄の関係が失われ（R40-L.01c の第8節）、String の関係の型が `charactersIn` の一致を含まない形も断る（R40.18 の停止の原因）。各単位は、対応する Lean の単位の `#guard` と同じ入力の受理・拒否の行を完了条件に持つ（P1）。Lean の単位の取り込みの後にだけ起動する（共通の指示14）。

### R40.38 全値の直接の呼び出しで元の値の項から依存列を具体化する（R40.18 の原因の直しを含む）

- **目的**: 全引数が値（局所の変数・リテラル・符号付きリテラル・Unit・引数なし構成子。Lean の `Expr.valueOf?` の成功の範囲と同じ）の普通の直接の呼び出し（名前付きの関数・組込み・操作）で、値の引数を新しいスロットへ束縛し直さず、元の値の項で依存列（引数の型と結果型の `Bound`）を具体化する。結果型に `ArgSlot` を残さず、通常の引数の義務の value にも元の値の項を入れる（R40.18 の原因）。スロットの関係・依存する後続の引数・型の構造の検査・既存の拒否の義務は残す。値でない引数を一つでも含む呼び出しは今の経路のまま（R40.40）。
- **触るファイル**: `src/typeck/calls.rs`（`bind_result`・`bind_parameter`・`argument_flow` の周り）、`src/typeck/context.rs`（`finish_slot_values`）、必要なら `src/typeck/refine_query.rs`、`src/typeck/tests/refinement.rs`、`tests/refinement_domains.rs`。
- **完了条件**: `refinement_domains` の新しい試験 `value_arguments_instantiate_dependent_calls`（R40-L.13b の Checked* に依らない代表の `#guard` と同じ入力の受理・拒否。各行のコメントに Lean の `#guard` の名前）。R40.18 の停止の形の代わりの対照として、Float の分類の `need(x)` の行が今のまま受理されること（`float_classification_branches_follow_lean_rows`）。逆変の探り（スロットを参照する篩を引数の位置に置く形。共通の指示4）。共通の指示9 の四件。`desugar_export` の全件（交換の書き出しが式の型に `ArgSlot` の無い型を受けること）。R40.18 の作業木では、この単位の取り込みの後に `characters_in_branches_follow_lean_rows` を走らせ直す（R40.18 の依存）。
- **起こりやすい弱め方**: 値でない引数まで元の式で具体化する（評価の順と一回性が変わる）。値の項を入れたことを理由にスロットの関係や型の構造の検査を外す。義務の value に別の値の項を入れる。
- **P1**: R40-L.13b の `E_CallDirectValues` と同じ範囲（値の範囲を Lean の `valueOf?` より広げない）。Lean の `#guard` と同じ入力で、処理系だけが受理する行が無いこと。
- **依存**: R40-L.13b。
- **見込み**: 120〜180 分。
- **途中の検査**: `cargo test -p benitoite --test refinement_domains`、`cargo test -p benitoite --lib -- typeck::tests::refinement`。

### R40.39 メソッド・外部・名前付き引数・辞書・範囲の全値の経路

- **目的**: R40.38 の経路を、R40-L.13c と同じ範囲（メソッド、外部の関数、名前付きの引数の並べ替え、辞書付きの関数・操作、範囲引数・範囲変数を持つ頭）へ広げる。部分適用・パイプ・resume・間接の呼び出しは今の経路のまま。
- **触るファイル**: R40.38 と同じ。
- **完了条件**: `value_arguments_instantiate_dependent_calls` に R40-L.13c の `#guard` と同じ入力の行を足す（各形の受理と、今の経路に残る形の今の判断）。共通の指示9 の四件。`desugar_export` の全件。
- **起こりやすい弱め方**: 名前付きの引数の並べ替えで、ソース順と宣言順を取り違えて別の値で具体化する。範囲の許容・被覆の検査を値の経路を理由に省く。
- **P1**: R40-L.13c と同じ範囲。
- **依存**: R40.38、R40-L.13c。
- **見込み**: 90〜150 分。
- **途中の検査**: R40.38 と同じ。

### R40.40 値と値でない引数が混ざる直接の呼び出し

- **目的**: R40-L.13d と同じ計画で、値の引数は元の値の項のまま、値でない引数だけをソース順に一度ずつ評価してスロットへ束縛し、依存列を具体化する。`Range.getFrom(checked: c, ys: Range.indexValues(c))` の直接の形と `requireLength(c: c, xs: Range.lengthValues(c))` の形を受理する（O142・O143 の本来の使い方）。
- **触るファイル**: R40.38 と同じ。
- **完了条件**: `value_arguments_instantiate_dependent_calls` に R40-L.13d の `#guard` と同じ入力の行（直接の形の受理と過剰な篩の拒否）を足す。Range の行は R40.01b・R40.12 の後の標準のソースで確かめる（それより前に起動するなら、Range の行は R40.12 の完了条件で走らせる）。評価の順と回数を `runtime_builtins` か既存の実行の試験で確かめる（副作用のある値でない引数を二つ持つ呼び出し）。共通の指示9 の四件。`desugar_export` の全件。
- **起こりやすい弱め方**: 値でない引数を先に並べ替える。欄の関係を追加の事実として補う。
- **P1**: R40-L.13d と同じ範囲。
- **依存**: R40.39、R40-L.13d。
- **見込み**: 90〜150 分。
- **途中の検査**: R40.38 と同じ。

### R40.41 IR の脱糖を Lean の新しい呼び出しの脱糖に揃える

- **目的**: 処理系の IR の脱糖は、呼び出しの全ての引数を `eval` → `bind` で let に束縛する（`src/ir/desugar/exprs.rs` の `call`、`src/ir/desugar.rs` の `bind`・`finish`）。R40-L.13b・.13d の後の Lean の `Desugar.lean` は、全値の呼び出しに let を置かず（`callArgs 0` と `ArgPlan.direct`）、混在の呼び出しでは値でない引数だけを let に置く。交換の書き出しは処理系の core の定義（`desugar_export` の `core_definition`）を出し、R50 の F-CONN が Lean の脱糖と比べるので、IR の脱糖を同じ形にする。評価の順は変わらない（値には効果が無く、値でない引数はソース順のまま）。
- **触るファイル**: `src/ir/desugar/exprs.rs`、`src/ir/desugar.rs`、`src/ir/desugar/tests.rs`（呼び出しの let を確かめる既存の試験。`prepared_named_call_lowering_preserves_callee_then_source_order_and_argument_values` など）。
- **完了条件**: 既存の脱糖の試験のうち、全値の呼び出しの let を期待する行を、Lean の `Desugar.lean` の新しい `.call` の分岐を読んで書いた期待へ置き換える（置き換えの前と後の試験の名前と理由を results.md に書く）。`ir::desugar::tests` の全件、`golden` の全件（実行の結果が変わらない）、`desugar_export` の全件（core の定義の形が変わる試験があれば、期待は Lean の脱糖から書く）。共通の指示9 の四件。
- **起こりやすい弱め方**: 値でない引数の let まで外す（評価の順と回数が変わる）。golden の期待を理由の説明なしに書き換える。
- **P1**: 受理を変えない。Lean の脱糖との対応（設計書 07-04 の性質1）を保つための変更である。
- **依存**: R40.40、R40-L.13d。群 X とは独立で、`tests/desugar_export/exchange.rs` を触らないので、群 X の単位と同時に作業木を進めてよい。取り込みの順は R40.40 の後ならどちらでもよい。
- **見込み**: 60〜90 分。
- **途中の検査**: `cargo test -p benitoite --lib -- ir::desugar`、`cargo test -p benitoite --test golden`。
