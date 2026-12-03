# R50.20i 等値の型実引数の篩の差（`structuralEquality`）の処置

2026-11-25。基準は `f5f0e61aa0bd975001b8ad084e953a9cddadfd8f`（R50.20e）、作業のブランチは `m014/r50.20i` である。ビルドと試験は Linux・x86_64 の別機の作業木で行い、比較の Lean の実行ファイルは基準の既定のビルドを使った。Lean・交換の契約・`scripts/check/formal_plan.py`・07-03 は変えていない。

## 原因

F-CONN の全プログラムの脱糖の比較（`desugarDiff`）で P1 の対象外の 24 入力を除くと、`testdata/test/opaque-wrapper-equality.bnt` の `structuralEquality` だけが不一致で残っていた（R50.20e）。差は `%eq` の型実引数である。

- Lean の表層の `binary o t lhs rhs` は、演算子を選ぶ型 t（交換の `binary.operand`）を一つだけ持つ。脱糖は `Operator.typeArgs t = [t]` をそのまま `%eq`・`%ne` の型実引数にする（`Surface/Desugar.lean` の `.binary`）。両辺の型 l・u は子の式から求め、選んだ組み込みの関数の引数の型へ部分型で適合させる（`E_Binary` の `ValsTel`、01-12「演算子」）。
- Rust の書き出し（`tests/desugar_export/exchange.rs`）は、等値の t に型検査が記録したオペランドの型を篩とともに書く。Rust の脱糖は、02-06 の当時の決定（`eq[T]`・`ne[T]` の T は式の型と同じく芯で持つ）に従い、`erase_refinements` で T の篩を消していた。
- 篩付きの型の等値ごとに、型実引数の篩が両側で食い違う。全件では当該定義の 10 か所だけが該当した（後述）。

### 書き出しで t を芯にする案が P1 を壊すこと

書き出しで等値の t を芯（`erase_refinements`）にすれば脱糖の比較は一致するが、Lean の表層の検査の受理が狭まる。Lean の部分型 `Ty.LeQ`（`Release/Refinement/Le.lean`）は、集合の要素（規則が無い）、マップのキー（`map_value` が `k = k'` を要する）、不変の data の型引数（`invariant_cons` が正規形の一致を要する）で、篩付きの型を芯の型の部分型にしない。そのため、これらの位置に篩を持つオペランドは、芯の t を型実引数にした `eq[t]` の引数に適合しない。

次の探りの入力（[probes/](probes/)。golden の収集と検査の分類に拾われないよう、拡張子を `.bnt.txt` にして写した）で再現した（処理系はすべて受理する）。`Pos` は `type Pos = Integer{v | 0 < v}`、`Length` は `type Length[T] = List[T]{xs | 0 < List.length(xs)}` である。

| 入力 | 等値の両辺の型 |
|---|---|
| p1 | `Pos` どうし（`=`）、`Pos` と `Integer`（`<>`） |
| p2 | `List[Pos]`（`=`）、`Option[Pos]`（`<>`）、`Result[Pos, String]`（`=`） |
| p3 | `Set[Pos]`（`=`） |
| p4 | `Map[Pos, Integer]`（`=`） |
| p5 | `Map[Integer, Pos]`（`<>`） |
| p6 | 利用者の `data Box[T]` の `Box[Pos]`（`=`） |
| p7 | `Length[Integer]` と `List[Integer]`（`=`）、`List[Length[Integer]]`（`=`） |

当該の golden と p1〜p7（8 入力・15 定義）を一時の書き出しの試験（[probe-export-test.rs.txt](probe-export-test.rs.txt)。`tests/desugar_export/` に置き `desugar_export.rs` に `mod` を足して `R50_20I_INPUTS="golden=<path>,..."` で走らせた）で書き出し、`desugarDiff` と、照会の応答を含む `surfaceCheck`・`surfaceCheckAll` の一巡（`check_named.py` の `proof_reports`。台本は [probe-drive.py.txt](probe-drive.py.txt)）に通した。版ごと・入力ごとの結果と、生の corpus・`desugarDiff` の報告・照会の一巡の報告の大きさと SHA-256 は [probe-summary.json](probe-summary.json) にある（`before` が基準、`after` が不採用の版、`opt4` が採用した版）。

| 版 | `desugarDiff` の定義 | `surfaceCheck` | `surfaceCheckAll` |
|---|---|---|---|
| 基準 | 一致 5・不一致 10（篩付きの等値の全て） | 8 入力とも `ok` | 一致 15 |
| 書き出しで t を芯にした版（不採用） | 一致 15 | p3・p4 が `type or certificate check failed`（経路 `[0,0,1]`） | p3・p4 が各 1 件不一致、ほかは一致 |
| 脱糖で T の篩を残す版（採用） | 一致 15 | 8 入力とも `ok` | 一致 15 |

p3・p4 は処理系が受理し Lean が拒むので、書き出しで t を芯にする版は P1（処理系の受理 ⊆ Lean の受理）を破る。全件にこの形の入力は無く、F-CONN では検出されない。不採用の版の書き出しの差分は、交換の t を `self.ty(&operand.erase_refinements())` にするもの（[rejected-exporter-erasure.patch.txt](rejected-exporter-erasure.patch.txt)）であった。採用した版の比較は、脱糖の変更（コメントを除き最終のコミットと同じ）を基準の書き出しに当てて行った。

## 処置（設計者の決定、2026-11-25）

Rust の脱糖で `eq[T]`・`ne[T]` の T を篩とともに写す。書き出し・Lean・交換の契約は変えない。

- `crates/benitoite/src/ir/desugar/exprs.rs` の `finish_strict_binary`: 等値の型の引数を `operand.erase_refinements()` から `operand.clone()` に変え、理由をコメントに書いた。
- 02-06「コア IR」の【決定】: T を「脱糖が式の型から合成する型の引数（芯で持つ）」の列から外し、「型検査が `=`・`<>` に記録したオペランドの型」として篩とともに写す側へ移した。理由に、芯にすると集合の要素・マップのキー・不変の型の引数の位置に篩を持つオペランドが `eq[T]` の引数の型へ部分型で適合しないことを一文足し、01-12「演算子」「篩の正規形と制約の読み方」を引いた。下位 IR へ移すときに呼び出しの型の引数の篩を消す記述（02-06「下位 IR からコード生成へ渡すもの」の「型の引数の芯」）は既に `eq[T]` の T を含み、変えていない。コード生成の命令の選択は篩のない型の引数を読むので、実行は変わらない。
- `List.concatenate`・`escape`・`die` の終了の操作の合成した型の引数は変えていない（芯のまま）。

## 全件の書き出しの調査

基準と修正後の二つの版で、全件の書き出し（`export_desugar_corpus`。golden の全件と生成入力の種 0〜999、1,832 入力）を作り、入力ごと・定義ごとに交換文書を比べた。

| 版 | 入力 | corpus のバイト | corpus の SHA-256 |
|---|---:|---:|---|
| 基準 | 1,832 | 356,502,837 | `bf428382b2909d50f95b51d53e2e91d0209da6b399980b240dfcde7da43a9796` |
| 修正後 | 1,832 | 356,508,853 | `0834a4be29da728e71b5f9445f9d05d21c574c98bc590d57fbc62188151ab1d6` |

- corpus の差は、`testdata/test/opaque-wrapper-equality.bnt` の `structuralEquality` の核の `%eq` の型実引数（10 か所、葉の経路で 20）だけであった。ほかの定義、表層の欄、宣言の表、注釈は同じである。
- `builtins`・`stdlib`・`coverage` の文書は両版で同じ SHA-256 である（`6fb76f76…`・`d529463b…`・`37dd3f2b…`）。区間の書き出し（`named-programs-interval/`）も全ファイルが同じである。
- 修正後の核で、`%eq` は篩を持つ型実引数 10・持たない 728、`%ne` は持たない 74 であった。合成する型の引数は全て篩を持たない: `List.concatenate` 4,738、`Bytes.concatenate` 1、`die` の終了の操作 `Benitoite.IO.Process.exit` 1,502、`try` の `escape` 10,863。いずれも基準と同じ（差が無い）。
- 全件で等値の被演算子の型に篩を含むのは当該定義の 10 か所だけであった。F-CONN の束の全 JSON と標準のカタログ（等値 22・不等 2）にも、ほかの該当は無かった（R50.20i の初回の走査）。

## 全プログラムの脱糖の比較

両版の書き出しから P1 の対象外の 24 入力を除き（R50.20g の一覧）、基準の Lean の読み手が受け付けない `rustDiagnostic` の欄を除いて、`desugarDiff` に通した。

| 文書 | golden の定義 | random の定義 | 不一致 | 終了 | 外側の時間 | 最大常駐 |
|---|---|---|---|---:|---:|---:|
| 基準の書き出し（1,808 入力） | 一致 1,190・不一致 1 | 一致 72,778・不一致 0 | `structuralEquality` 1 | 1 | 397.7 秒 | 7.55 GB |
| 修正後の書き出し（1,808 入力） | 一致 1,191・不一致 0 | 一致 72,778・不一致 0 | なし | 0 | 296.9 秒 | 7.55 GB |

golden のプログラムは、基準が一致 389・不一致 1、修正後が一致 390・不一致 0（どちらも検査で拒否 418 を除く）であった。基準の報告の SHA-256 は `abc8190efe2e0bcb38d94df5b5bd18c3c342c082ed85354d877717d3c0c52c1d`（95,345 バイト）で、R50.20e の置き換えた写しの報告と同じである。修正後の報告は 17,427 バイト、SHA-256 `7d6b4c9afddc0670ef68659033abe045e3e9d29b6ced1713ab52f193d5da2e68`。比べた写しの corpus の SHA-256 は、基準 `19981ddc…`、修正後 `456b9c08…` である。生の出力は作業木の `target/` に置いたままで、改造のディレクトリへは写していない。

## 足した試験（test-audit の作成時の関門）

| 試験 | 守る契約 | 捕まえる退行 | 既存の試験で捕まらない理由 | 試験用の差し込み口 |
|---|---|---|---|---|
| `ir::desugar::tests::equality_type_arguments_keep_refinements_until_lowering` | `=`・`<>` の `eq[T]`・`ne[T]` の T は、篩付きの Integer・集合の要素・マップのキーの篩を残し、コア IR の検査を通り、下位 IR では型の引数が芯になり、値の型が芯の T の二引数から `Boolean` への関数になる（02-06「コア IR」「下位 IR からコード生成へ渡すもの」）。 | 脱糖が T の篩を消す（今回の差の元の形）。下位 IR の型の引数に篩が残る。値の型に篩が入る。 | 既存の `call_type_arguments_keep_refinements_until_lowering` は名前の式の呼び出しだけを扱い、演算子が持つ T に届かない。脱糖の比較は全件の F-CONN でしか走らない。 | 不要 |
| `equality_selection_type_matches_core_type_argument`（`tests/desugar_export.rs`） | 書き出した等値の選択の型（`binary.operand`）と、脱糖が書いた `%eq`・`%ne` の型実引数が、篩まで同じ型である（Lean の `Operator.typeArgs` と同じ対応）。当該の golden の 10 か所と、集合の要素・マップのキーと値・篩付きのリストのリストの 4 か所で、篩が残る。 | 書き出しで t を芯にする（P1 を破る上記の版）。脱糖と書き出しの片方だけが篩を消す。 | 脱糖の段の試験は交換の書き出しを通らない。既存の書き出しの試験は等値の型を照合しない。 | 不要 |

修正前の版で、前者は `same` の `has_refinement` の断言で失敗し、後者は `structuralEquality (fn:43)` の型の列の不一致で失敗した。書き出しで t を芯にした版（脱糖は修正前）では、後者が篩の残る数（期待 10、実際 0）で失敗した。修正後は両方通った。既存の試験の期待は変えていない。

## P1 の論証

変えたのは処理系の脱糖が書く `eq[T]`・`ne[T]` の型の引数だけであり、型検査の受理、表層の書き出し、交換の契約、Lean は変えていない。Lean の表層の検査が読む交換文書は修正の前後で同じである（全件の書き出しの比較で、表層の欄に差が無い）。したがって Lean の受理は変わらず、処理系の受理も変わらないので、P1 の包含は保たれる。コア IR の検査器は型の引数の芯を宣言の型へ代入してノードの型を求めるので、T に篩を残してもコア IR の検査は変わらない（追加した試験と lib の全件で確かめた）。

## 検査

基準のコミットは `f5f0e61aa0bd975001b8ad084e953a9cddadfd8f`。Cargo の target は作業木の中の `target/` を使った（全件の修正後の書き出しだけは、基準の書き出しと並べて走らせるため作業木の中の別の target を使った）。

| コマンド | 終了 | 外側の時間 | 出力 |
|---|---:|---:|---|
| `scripts/check.sh --level work --base f5f0e61aa0bd975001b8ad084e953a9cddadfd8f --dry-run` | 0 | 数秒 | 4 ファイル。fmt・lint_default・lib_default・tests_related（全統合対象）・source_rules・skill_generated・spec_tally。`== stop:` なし |
| `scripts/check.sh --level work --base f5f0e61aa0bd975001b8ad084e953a9cddadfd8f`（1 回目） | 1 | 10 秒 | fmt が足した試験の一行の折り返しで失敗。`cargo fmt --all` で直した |
| 同（2 回目） | 1 | 729 秒 | fmt・lint_default 合格。lib_default `2143 passed; 0 failed; 34 ignored`。tests_related は `desugar_export` `98 passed` を含め順に通り、`random_programs` の `random_differential` が `exceeded the 60 second budget: 82.98s`（300 プログラム、反例 0）で失敗し、ここで止まった |
| `cargo test -p benitoite --no-fail-fast` に、止まった後の 14 対象（`reference_examples` から `vm_reference_cells` まで）を `--test` で名指し | 0 | 214 秒 | 14 対象とも `0 failed` |
| `scripts/check.sh --level work --base f5f0e61aa0bd975001b8ad084e953a9cddadfd8f --only source_rules,skill_generated,spec_tally` | 0 | 2 秒 | 3 項目とも合格 |

`random_differential` の時間の上限は、この別機（最適化なしの test プロファイル）では基準の版でも超える既知の事象である（R50.20e で基準 80.6 秒・79.4 秒）。今回は全件の書き出し 2 本と別の作業の書き出しが同時に走っていた。

局所の比較と全件の調査:

| コマンド | 終了 | 外側の時間 | 出力 |
|---|---:|---:|---|
| 探りの 8 入力の書き出し（一時の試験。`CorpusStream`）を、基準・書き出しで t を芯にした版・修正後の 3 版で作成 | 0 | 各 4 秒 | 上の局所の比較の表 |
| 同 8 入力の `desugarDiff`、`check_named.py` の `proof_reports`（`surfaceCheck`・`surfaceCheckAll` と照会の応答） | — | 各 1 秒・11 秒 | 同上 |
| `BENITOITE_DESUGAR_DIFF_DIR=<dir> cargo test -p benitoite --test desugar_export -- --ignored --exact export_desugar_corpus`（基準） | 0 | 2,425 秒 | 全件の書き出し |
| 同（修正後） | 0 | 2,635 秒 | 全件の書き出し |
| 両版の P1 の対象外を除いた写しの `desugarDiff` | 1・0 | 397.7 秒・296.9 秒 | 上の全プログラムの比較の表 |
| `cargo test -p benitoite --lib -- ir::desugar::tests::equality_type_arguments_keep_refinements_until_lowering`、`cargo test -p benitoite --test desugar_export -- equality_selection_type_matches_core_type_argument`（修正前・書き出しで t を芯にした版・修正後） | 101・101・0 | 各 1 秒（ビルドを除く） | 足した試験の節 |
| `cargo test -p benitoite --lib -- desugar codegen bytecode ir::`（修正の試行の版） | 0 | 158 秒 | `149 passed; 0 failed` |

修正の試行の版では、`benitoite run` で `Set[Pos]`・`Map[Pos, Integer]` のキー・`Option[Pos]`・`Pos`・`NonEmptyList` の等値を実行し、期待どおりの真偽値を得た。

## 計画からのずれ・申し送り

- F-CONN の全プログラムの脱糖の比較（`program-desugar`）は、この修正で `structuralEquality` の不一致が消える見込みである（上の比較で確かめた）。F-CONN の束は修正前の書き出しなので、取りまとめがやり直す部分を決める。
- 書き出しで等値の t を芯にすると、集合の要素・マップのキー・不変の型の引数の位置で Lean の受理が狭まり P1 を破る。全件にこの形の入力が無いので F-CONN では検出されない。足した書き出しの試験がこの退行を捕まえる。
- 探りの入力、一時の試験、比較の台本、要約はこのディレクトリに写した。大きな生の出力（全件の corpus と `desugarDiff` の報告、探りの照会の一巡の各回の報告）は作業木の `target/` に置いたままで、大きさと SHA-256 だけを記録した。

## レビューの処置（RV-R50.20i、判定は可）

| # | 指摘 | 処置 |
|---|---|---|
| 軽1 | `exprs.rs` のコメントの根拠の節の名前 | 「（設計書 02-06「コア IR」）」と「（同「下位 IR からコード生成へ渡すもの」）」に直した |
| 軽2 | 書き出しの試験のコメントに作業の ID | ID を除き、「P1。設計書 02-06「コア IR」の理由」を引く形にした |
| 軽3 | 不採用の案が P1 を破る根拠が改造のディレクトリにない | 探りの 7 入力、一時の試験、比較の台本、不採用の版の差分、要約（[probe-summary.json](probe-summary.json)）を写し、本文から相対リンクで引いた |
| 軽4 | 下位 IR の確かめが Debug の文字列に依る。値の型を見ていない | 下位 IR の本体から `%eq`・`%ne` の呼び出しを取り出し、型の引数が `!has_refinement()` でコアの型の引数の芯と等しいこと、値の型の引数が芯の T の二つで結果が `Boolean` であることを断言する形に替えた |
| 情報5 | 書き出しの試験の期待の数 10 | 期待の数が各入力の篩付きの等値の数であることをコメントに書き添えた |
| 情報6 | 02-06 の新しい理由の出典 | 01-12「篩の正規形と制約の読み方」も引いた |

処置の後の検査は次のとおりである（基準は処置の前のコミット `5a2f4b22a49517c55815bdd1956f14a404fe0d09`）。

| コマンド | 終了 | 外側の時間 | 出力 |
|---|---:|---:|---|
| `scripts/check.sh --level work --base 5a2f4b22a49517c55815bdd1956f14a404fe0d09 --dry-run`（写した資料を足した後） | 0 | 数秒 | 16 ファイル。fmt・lint_default・lib_default・tests_related（全統合対象）・source_rules・skill_generated・spec_tally。`== stop:` なし |
| `scripts/check.sh --level work --base 5a2f4b22a49517c55815bdd1956f14a404fe0d09`（1 回目） | 1 | 16 秒 | lint_default が、軽4 で足した下位 IR の走査の `match` の `_` の腕で失敗（`clippy::wildcard_enum_match_arm`）。`if let` に書き換えた |
| 同（2 回目） | 1 | 518 秒 | fmt・lint_default 合格。lib_default `2143 passed; 0 failed; 34 ignored`。tests_related は `desugar_export` `98 passed` を含め順に通り、`random_differential` が `exceeded the 60 second budget: 77.92s`（300 プログラム、反例 0）で失敗し、ここで止まった |
| `cargo test -p benitoite --no-fail-fast` に、止まった後の 14 対象（`reference_examples` から `vm_reference_cells` まで）を `--test` で名指し | 0 | 181 秒 | 14 対象とも `0 failed` |
| `scripts/check.sh --level work --base 5a2f4b22a49517c55815bdd1956f14a404fe0d09 --only source_rules,skill_generated,spec_tally` | 0 | 1 秒 | 3 項目とも合格 |
| `cargo test -p benitoite --lib -- ir::desugar::tests::equality_type_arguments_keep_refinements_until_lowering`（処置の後） | 0 | 1 秒未満（ビルドを除く） | 通った |
