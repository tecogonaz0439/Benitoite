# R10a 型表現と制約の生成の起動単位（下書き、再開1）

2026-11-09。R10a-plan の下書き。再開1で独立レビュー [RV-R10a-plan](../reviews/RV-R10a-plan.md)（条件付き可。重大1・中9・軽8・情報4）の全所見に処置した。処置の一覧は [results.md](results.md) の「再開1」の節にある。取りまとめが処置の確認を受け、分岐する判断（第7節）の答えを写してから担当を起動する。本書の作成は実装の開始を意味しない。形は [l70/detail.md](../l70/detail.md) に倣う。完全署名は [signatures.md](signatures.md)（本書で「第3節」と書くときは signatures.md の各節）、U07 の棚卸しは [u07.md](u07.md)、doc_default の処置の案は [doc-default.md](doc-default.md) にある。

基準は B_WORK `75bae762c2af183357b9fb5da6429120068c0338`（ブランチ `m014/r10a-plan`）。R10a の枠は plan「残りの手順と見込み」の R10a の行の能動時間 24〜56 時間（中心 40）であり、本書は枠を改めない（第8節）。

担当の変更（2026-11-09、設計者の指示）により、R 段の実装は DeepSeek Harness（headless）と DeepSeek V4.1 Flash（Ollama Cloud）が行い、設計とレビューは Claude Opus 5.5 が行う。担当は与えられた git worktree の中だけを書け、コミットはできない。Rust のビルドを伴う作業をこの担当に任せるのは R10a が最初である。このため、各起動単位は依頼文と本書の当該の単位の行と signatures.md の指定の節だけを読めば実装できるようにし、完了条件はテストの完全名と実行した件数で機械的に確かめられる形にした。

## 1. 入口の点検

### 1.1 起動条件の状態

| 起動条件（plan の段の表の R10a の行） | 状態 | 根拠 |
|---|---|---|
| L70 の受け入れ | 済み | plan「計画の変更と取りまとめへの確認点」2026-11-09 |
| U02 の確定 | 済み | README「設計者の決定」2026-11-05・06、[u02/decisions.md](../u02/decisions.md)。J70-9〜11 も決定済み |
| U07 | 棚卸しした（[u07.md](u07.md)）。設計者への提示が残る | plan「後でよいもの」の U07 の行 |
| 完全署名の固定 | 案を置いた（[signatures.md](signatures.md)）。未確定 10 点のうち群 A で 3 点を確かめる | signatures.md 第11節 |
| 詳細の独立レビュー | 本レビュー済み（RV-R10a-plan）。処置の確認が残る | — |
| 分岐する判断の答え | 未回答（J-R10a-1・3・4・5） | 第7節 |

### 1.2 処理系に既にあるもの

ソースを読んで確かめた（件数は `grep` による。コマンドは results.md）。

| R10a の項目 | 既にあるもの | 扱い |
|---|---|---|
| 確定した型 | `types/mod.rs` の `Ty`（`Con`・`Fn`・`Param`・`App`・`Rigid`。`PartialEq, Eq, Hash, PartialOrd, Ord` を導出）、`FnTy`（契約名 `param_names` を持つ） | **広げる**: `Ty::Refined` を足し、正規化する構築の関数 `Ty::refined` だけで作る。依存する関数型は `FnTy` のまま |
| 範囲の添字と範囲の署名 | `types/builtin.rs` の `RangeIndex`（`Fixed`・`Var`）と不変条件「範囲の変数は標準署名の内部だけで使う」「具体化の後は `vars_in(0)`」、`types/mod.rs` の `Ty::indices_valid(range_count)`、`types/signature.rs` の `RangeSignature`（`kinds`・`admission`・`shape`）、`TypeckOutput.range_signatures`・`call_ranges`、具体化の経路 `typeck/scoped_calls.rs` | **広げる**: 利用者の範囲パラメータを `range_signatures` に載せ、範囲変数を置いてよい場所の不変条件を改める（J-R10a-5、signatures.md 第4節）。`Scheme` は変えない |
| 推論の型と制約 | `typeck/infer.rs` の `ITy`・`IFnTy`・`IEffect`・`Constraint`（10 構成子）・`Reason`（型を持たない） | **広げる**: `ITy::Refined`・`Constraint::Refine`・値の文脈 |
| 型検査の出力 | `typeck/mod.rs` の `TypeckOutput`（「表に書く型は型変数を含まない」） | **広げる**: 確定した型だけを持つ `RefineOutcome` などの欄 |
| 型式から型への変換 | `typeck/decls.rs` の `ty`・`named`・`cache_alias`・`alias_types`・`TypeBudget` | **広げる** |
| 構文 | `syntax/ast.rs` の `TypeExpr`・`NamedType`・`AliasDecl`・`TypeParamKind`・`Attribute`、`syntax/parser/types.rs`・`items.rs`・`scope.rs`。`{`・`}`・`|` は `BadSymbol`（`syntax/lexer.rs`） | **広げる**（S1 の案 A。字句解析は変えない） |
| 名前解決 | `resolve/` の `collect.rs`・`scope.rs`・`walk.rs`・`lookup.rs`・`text.rs` | **広げる** |
| 区間解析 | `typeck/interval/`（`domain.rs` の `IntKind`・`i128` の `Interval`）。型を変えない静的な解析 | **そのまま使う**。R10a では触らない |
| 中間表現 | `ir/core_ir.rs`（`types::Ty` を持つ）、`ir/desugar/`、`ir/check.rs` | **広げる**（腕と生成判定関数だけ） |
| 交換の書き出し | `desugar_export`・`coverage_export` が読む書き出し | **広げる（腕だけ）**: 篩型に処理系の不具合を返す |
| 新しく作るもの | 篩の述語と項（`types/refine.rs`）、値の文脈、生成判定関数、record の全体の篩、`@proofSteps` の表 | **作る**（作り直すものは無い） |

集計: そのまま使う 1（区間解析）、広げる 9、新しく作る 5、作り直す 0。再開1で、範囲の添字を「そのまま使う」から「広げる」へ移した（中3）。lint の `clippy::wildcard_enum_match_arm` が deny なので、構成子を足すと全ての `match` の箇所がコンパイルの誤りになり、漏れをコンパイラが示す。

## 2. 範囲の確定

### 2.1 R10a が受け持つもの

| # | U02・L70 の項目 | R10a の受け持ち | 単位 |
|---:|---|---|---|
| 1 | S1 篩の字句（案 A） | 型の直後の `{` だけを篩として読む。他の位置の E0212・E0105 を保つ | .09 |
| 2 | S2 束縛名を必ず書く | `RefinedType.binder` | .09 |
| 3 | S3 述語は通常の式 | `OrExpr` として構文解析し、許す形を述語の項へ写す | .09・.17〜.19 |
| 4 | S4 判定の綴り（A） | 名前から `Pred` の構成子への写しの表。関数の宣言そのものは R40 | .18 |
| 5 | S5 篩を付けた別名 | 別名の展開で受ける | .22 |
| 6 | S6・S7・R2 値引数 | 宣言・適用・展開の値の置換（全 sort） | .08・.10・.14・.22 |
| 7 | S8・S9・R3・R4・R5 範囲パラメータ | 宣言・名前空間・使う位置・`range_signatures`・別名の範囲の写像（Lean の `expandOpen`）・`[R: path]` の修正案。R3 の host の未使用の扱いは R60 | .08・.11・.15・.21・.22・.27 |
| 8 | S10・R6・R7 `@proofSteps(n)` | 構文・置ける宣言・`proof_steps` の表。上限の使い方は R20、表示は R60・R70 | .11・.21 |
| 9 | R1 同名の拒否 | 名前解決 | .13 |
| 10 | R9(a) 生成判定関数 | 束縛・同名の誤り・スキーム（`testerPred`）・IR | .16・.24・.29 |
| 11 | R9(b) 範囲への所属 | リテラルの絶対形の pattern を `Pred::Member` へ。J70-10 の相対形の拒否 | .18・.19 |
| 12 | R10・J70-4 record の欄の参照 | 前の欄の名前の解決、基の型と全体の篩 | .14・.24 |
| 13 | R11 不透明な record の公開の射影 | 欄の経路を `Term::Field` の入れ子へ（measure の入れ子とは別） | .18 |
| 14 | D07 型の等号 | `Ty::refined` の正規形の不変条件、Equal の篩型 | .04・.28 |
| 15 | D17 骨格と名前空間 | `Ty::Refined`・依存する `FnTy`・sort 付きの項、値と範囲の名前空間 | .01〜.07・.13・.15 |
| 16 | D24 値の置換（表現の部分） | `shift_values`・`bind_values` | .02・.05 |
| 17 | Equal/Flow と依存引数の制約 | Flow への `Refine`、`ArgSlot`、Equal の篩型 | .25〜.28 |
| 18 | IR の表現 | 篩型と依存する関数型を通す、生成判定関数 | .29・.30 |
| 19 | 義務 #2 | J-R10a-3 の答えの形 | .23 |

計画との差: candidates.md S3 の「影響」は述語の許す形の検査を R10b に置いていたが、型の表現を作るために R10a へ前倒しする。R10b に残すのは、事実の推論と含意の判定への接続である。

### 2.2 R10a の外へ残すもの

| 残すもの | 受け持つ段 | R10a との境界 |
|---|---|---|
| 含意判定による新受理の完了（S-T を閉じる） | R10b | R10a は義務を集めるだけ。R10a の間の扱いは J-R10a-1 |
| 遅延 DNF・FM・整数の分枝・証明書の検査器・steps・固定幅 | R20 | R20 は `RefineOutcome` と `proof_steps` だけを読む |
| 未解決の Flow を Equal へ戻す二箇所（`Solver::solve` の中、signatures.md 第5節）、Fn/Var の共有、正負の制約、ラムダの自己契約、try/mapError の期待型、named argument の同時代入と評価順、独立コア検査、分岐の事実（D16）、J70-9 の枝の事実 | R10b | R10a はこれらの関数を変えない。Flow に `Refine` を添えるだけ（.25・.26） |
| 変性・F3・U1 の範囲添字の共変による受理の拡大 | R10b・R50 | R10a は表現だけ |
| PathBases・At・ScopeError・σ・`Refinement.check` の δ・動的な pattern、`Term::TargetValue` の基準と `Pred::Member` の基準付きの範囲 | R30 | signatures.md 第11節の 2・3 |
| 標準本体の篩、Float の分類・`charactersIn`・`pathMatches`・`hostMatches`・`Refinement.check`・安全な入口の宣言と本体、衝突18名 | R40 | R10a は名前の写しの表だけ。宣言の無い名前は「篩の中で使えない関数」として断る |
| 交換の新しい版の書き出し、F-CONN | R50 | R10a は書き出しの腕で処理系の不具合を返す |
| fmt の配置、E0212・E0105・E0520・E0513・E0801 の文言の分岐、JSON。E0341 の説明（ラムダと別名の値引数にも出る）と、生成した判定の関数との衝突の E0306 の文言（生成した名前であることを述べる。群 C のレビュー RV-R10a.C の軽4） | R60 | R10a は符号と最小の文言（J-R10a-4） |
| 群 B から送った診断の改善: (1) 型の直後で同じ行に中身が続く `{`（C 風の波括弧のブロック）に E0212 の修正案を出す（今は E0201）、(2) ラムダの結果型に括弧なしで値引数を書いた形（`lambda() -> Bounded(n) …` は結果型 `Bounded` と本体 `(n)` に読まれる）に、括弧で囲む修正案を出す、(3) 型を終えうる字句（大文字の名前・`]`・`)`・`die`）の直後の `{` を、式の位置でも改行の判定が篩の開きとして扱う近似の診断への影響（`f() {`・`if (x > 0) {`・`x == None {`・閉じが別の行にある `Point { x: 1,` など） | R60 | 受理は変わらない。R10a.09・R10a.10・群 B のレビュー（RV-R10a.B の中2・中3・中4 (b)） |
| CLI・設定・出どころの表示 | R70 | — |
| 設計書への反映 | D10・各段 | R10a の間は篩を持つプログラムを受理しない（J-R10a-1）ので、機能として設計書へ書かない。新しい符号は 02-10 の表へ載せる |
| DET-L28 の除外 module の一覧による拒否（構成で module を外す仕組みが入ったとき、許可の表の measure・判定の関数の module が外れていれば断る） | 構成で module を外す改造（docs/todo の TODO-263〜265） | 今は除外される module が無く、許可の表の外は E0469 で断る（R10a.19 の取りまとめの判断） |
| 複数の範囲パラメータを持つ別名へ閉じた範囲の群を渡す形（`Pair["/a/**", "h.example", 443]` など。今は断る） | R60 の前に設計者に問う（書ける形の制限。要素と範囲パラメータを位置と種類の幅で対応させる案がある） | R10a.22 の取りまとめの判断 |

### 2.3 義務の対応

L70 の後段へ送った義務のうち R10a を含む行は #1・#2・#36 の 3 行、plan の義務の対応表のうち受け持つ段に R10a を含む行は O124・O146・O167・O170 の 4 行である。

| 義務 | R10a の段別の完了条件 | 単位 | 証拠 | 残る段 |
|---|---|---|---|---|
| #1 | 表層の構文と型付けの判断・別名の展開（`expandOpen` を含む）・record の依存する欄・生成判定関数・新しい関数の署名を同じ形に作る | .01〜.30 | R10a.31 の対応表（Lean の名前・Rust の名前・テストの完全名）。F-CONN の差0件は R50 | R50 |
| #2 | 別名の型引数の捕獲 | .23 | J-R10a-3 の答えの形のテスト | R50 |
| #36 | 07-04 の範囲の記述と処理系の整合 | .31 | R10a は篩を受理しないので 07-04 を変えないことを results.md に記録 | 各 R 段・改造の終わり |
| O124 | 篩の整数の定数と項の sort が全幅（Integer8〜UnsignedInteger64、Byte）を表し、範囲外を「表現外」で断る | .01・.17 | `types::refine::tests::integer_constants_cover_all_widths`、`typeck::tests::refinement::constant_outside_width_is_rejected` | R10b・R40・R50・V10 |
| O146 | `@proofSteps(n)` の構文・置ける宣言・値の形・表 | .11・.21 | ゴールデン `testdata/syntax/refinement-proof-steps*`、`typeck::tests::refinement::proof_steps_only_on_top_level_functions` | R60・R70・V10 |
| O167 | 構文・名前解決・述語の写しで断る制限: DET-L22・L07・L31・L06・L14・L18・L28・L03・R1 | .09・.13・.15・.17〜.19 | 制限ごとの拒否の例と受理の対照のゴールデン（第6.5節の決まり） | R20・R10b・R40・R60・V10 |
| O170 | 確定した構文・署名を parser へ反映する | .08〜.12 | S1〜S10・R6 の各形の受理のゴールデン | R60・D10 |

取りまとめは起動の前に、O124・O146・O167・O170 の「状態と証拠」へ上の段別の完了条件と保存先（`r10a/<小文字作業ID>/results.md`）を追記し、独立レビューを受ける。

## 3. 完全署名の固定

[signatures.md](signatures.md) に置いた。新規の型 24・変更する型 10・新規の公開の関数とトレイト 18 であり、既存の公開の関数の引数は変えない。既存の不変条件の棚卸しは signatures.md 第0節、未確定の点の一覧は第11節にある。

## 4. 作業単位

### 4.0 各単位の依頼に付ける共通の指示

- 最初に AGENTS.md「実装の規約」「テストの運用」と、本書の当該の単位の行、signatures.md の指定の節を読む。
- 触るファイルは単位の行の「触るファイル」に限る。「全ての腕」とある単位では、コンパイラが示した `match` の箇所に限り直してよい。他を直す必要が生じたら、直さずに報告する。
- 実装の規約のうち、次を必ず守る（AGENTS.md「実装の規約」の写し。軽2）。
  1. 言語の規則の失敗を panic で表さない。型検査を通ったはずの状態の破れは `InternalError` か処理系の不具合の報告にする。
  2. `unwrap`・`expect`・添字（`v[i]`）を使わない。`get` と `?`、`let ... else` で書く（テストのモジュールを除く）。
  3. `as` の数値の変換は値が収まることが明らかな箇所に限り、他は `u32::try_from` などを使う。
  4. AST と中間表現は再帰で辿ってよいが、長さで積み重なるもの（述語の `and`・`or` の連なり）はループで下りる。
  5. 診断の文言は英語で `diag::codes` の表に、他の文は各モジュールの `text` に定数としてまとめる。
  6. コメントは日本語で「なぜ」を書き、根拠は現行の設計書の節を引く。作業 ID と保管した計画の節を本番へ残さない。
- テストを足すときは test-audit の作成時の関門の四つの問いに答え、results.md に書く。問いは SKILL.md の文のまま写す（軽1）: (1) そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。(2) どんな現実的な退行があれば、そのテストは失敗するのか。(3) 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。(4) 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。完了条件のテストの名前は、表の形のテストの一つの関数の名前でもよい（その場合、行の一覧を results.md に書く）。
- **完了条件のテストの確かめ方**（中5）: 単位の行に挙げた各完全名 N について `cargo test -p benitoite --lib -- --exact N` を実行し、出力に `test result: ok. 1 passed` があることを確かめ、results.md にコマンドと出力の行を写す。ゴールデンテストは、挙げたファイルが `testdata/` にあることと `cargo test -p benitoite --test golden` の成功で確かめる。
- **テストを置く場所**: `types/refine.rs` は同じファイルの `#[cfg(test)] mod tests`（完全名 `types::refine::tests::…`）。`Ty` の関数のテストも同じ場所。構文は `syntax/parser/types.rs` の既存の `mod tests`（`syntax::parser::types::tests::…`）。名前解決は `resolve/tests.rs`（`resolve::tests::…`）。型検査は新しいファイル `src/typeck/tests/refinement.rs` を `src/typeck/tests.rs` に `mod refinement;` で加える（`typeck::tests::refinement::…`。`typeck/decls.rs`・`solve.rs`・`calls.rs` には `mod tests` が無いため）。IR は `ir/desugar/tests.rs`（`ir::desugar::tests::…`）。
- 作業末に、`git diff <B_WORK> -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` の各行を results.md に写し、テストのモジュールの外の行には理由を書く（軽2、u07.md 第7節）。
- 途中は単位の行の「途中の検査」だけを実行し、作業末に第6節の work を一度実行する。結果は `r10a/<小文字作業ID>/results.md` に書く。

### 4.1 単位の一覧

見込みは能動時間であり実測ではない。30〜60 分を基本とし、60 分を超えうる単位は「超える理由」の欄に理由を書いた（中9）。依存の単位が取り込まれてから起動し、一つずつ直列に動かす。

#### 群 A: 方式の確認（型の表現）

| ID | 目的 | 触るファイル | 署名 | 手順 | 完了条件 | 依存 | 見込み・超える理由 |
|---|---|---|---|---|---|---|---|
| R10a.01 | 篩の述語と項の型 | 新 `src/types/refine.rs`、`src/types/mod.rs`（`pub mod refine;` の一行） | 第3節第1節の型（関数を除く） | 型と `BinderName` の手書きの実装 | `types::refine::tests::binder_names_do_not_affect_equality`・`types::refine::tests::integer_constants_cover_all_widths`。`grep -c 'crate::\(runtime\|external\|builtins\|cli\)' src/types/refine.rs` が 0 | なし | 30〜45 分 |
| R10a.02 | `Term`・`Pred` の `shift`・`bind`・`and`・`check_sorts` | `src/types/refine.rs` | 第3節第1節の関数 | `And`・`Or` の連なりはループ | `types::refine::tests::shift_then_bind_matches_lean_predbind_examples`（Lean の `termBind_*` の例を行にした表の形）・`types::refine::tests::check_sorts_rejects_measure_on_integer`・`types::refine::tests::long_conjunction_is_walked_without_recursion` | .01 | 45〜60 分 |
| R10a.03 | 腕の振り分けの表（読むだけ） | なし（`r10a/r10a.03/arms.md`） | — | `Ty`（`grep -rnE '(^|[^I])Ty::Rigid \{' src`、61 箇所・23 ファイル）、`ITy`（`grep -rnF 'ITy::Rigid' src`、49 箇所・10 ファイル）、`Constraint` の全ての場合の `match` を、それぞれ別の表で「基の型へ委ねる」「処理系の不具合」「篩を保って写す」に分ける。型の表示の関数の場所も書く | 二つの表の行数がそれぞれの grep の行数と一致する。取りまとめが確かめる | .02 | 30〜45 分 |
| R10a.04 | `Ty::Refined`・`RefinedTy`・`Ty::refined` と `Ty` の全ての腕 | `src/types/mod.rs`、`src/types/refine.rs`（`mod tests` だけ）、.03 の `Ty` の表の全ファイル（腕だけ） | 第3節第2節 | `RefinedTy` の欄は非公開。腕は .03 の表のとおり。書き出しと `ir/check.rs` の腕はここで最終の形（篩型と依存する `FnTy` に処理系の不具合）にする。`Ty::refined` の場合分けを Lean の `refineNorm` と一つずつ照らし、表を results.md に書く | `cargo build -p benitoite --all-targets` が通る。`grep -rn 'RefinedTy {' src` が 2 行（定義と `Ty::refined` の本体）。`types::refine::tests::refined_drops_true_predicate`・`types::refine::tests::refined_flattens_nested_refinements` | .03 | 60〜90 分。超える理由: 構成子を足すと 23 ファイルの腕が揃うまでクレートがコンパイルできず、途中で区切れない |
| R10a.05 | `Ty` の関数 | `src/types/mod.rs`、`src/types/refine.rs`（`mod tests` だけ） | 第3節第2.2節 | `norm`・`base`・`shift_values`・`bind_values`・`has_refinement`・`is_dependent` | `types::refine::tests::fn_without_bound_references_is_not_dependent`・`types::refine::tests::bind_values_shifts_under_refinement_binder`・`types::refine::tests::substitution_flattens_nested_refinements` | .04 | 30〜45 分 |
| R10a.06 | 推論の篩型・制約・値の文脈と `ITy` の全ての腕 | `src/typeck/infer.rs`、.03 の `ITy`・`Constraint` の表の全ファイル（腕だけ） | 第3節第5節の推論の中の型 | 確定（zonk）と逆の写しに篩の腕。`Constraint::Refine` の腕は集めるだけ | `cargo build -p benitoite --all-targets` が通る。`cargo test -p benitoite --lib typeck::` の失敗が 0 で、件数が取り込み前と同じ（件数を results.md に写す） | .05 | 60〜90 分。超える理由は .04 と同じ（10 ファイル） |
| R10a.07 | 出力の型と範囲変数の不変条件のコメント | `src/typeck/mod.rs`、`src/types/builtin.rs`・`src/types/mod.rs`・`src/types/signature.rs`（文書コメントだけ） | 第3節第4節・第5節の出力の型 | `TypeckOutput` に 4 欄。J-R10a-5 の答えの形で三つの文書コメントを改める | `cargo build -p benitoite --all-targets` が通る。`grep -n '標準署名の内部だけ' src/types/builtin.rs` が 0（推す案のとき） | .06 | 45〜60 分 |

群 A の完了条件: signatures.md 第11節の #1・#5・#12 を確かめ、results.md に確かめた形・改めた形を書く。取りまとめが signatures.md を改め、独立レビュー（本レビュー1回）を受けてから群 B へ進む。

#### 群 B: 構文

| ID | 目的 | 触るファイル | 署名 | 手順 | 完了条件 | 依存 | 見込み |
|---|---|---|---|---|---|---|---|
| R10a.08 | AST の新しい形と `TypeExpr`・`TypeParamKind` の全ての腕 | `src/syntax/ast.rs`、腕の箇所（`cli/tools/formatter`・`cli/tools/skill/generate.rs`・`cli/tools/doc_examples` を含む） | 第3節第6節 | formatter は新しい形を元の字面のまま出す | `cargo build -p benitoite --all-targets` が通る。`cargo test -p benitoite --lib syntax::` の失敗が 0 で件数が同じ | 群 A | 45〜60 分 |
| R10a.09 | 篩の構文解析 | `src/syntax/parser/types.rs`、`src/syntax/parser/mod.rs`（`BadSymbol` の字面を見る補助だけ）、`src/syntax/parser/text.rs` | 第3節第6節 | 型の直後の `{`・束縛名・`|`・`OrExpr`・`}`。読めないときは E0212 と修正案 | `syntax::parser::types::tests::refinement_after_named_type_is_parsed`・`…::refinement_inside_list_and_function_types_is_parsed`・`…::brace_after_bind_annotation_keeps_e0212_hint`・`…::refinement_without_binder_is_a_syntax_error` | .08 | 45〜60 分 |
| R10a.10 | 値引数の宣言と適用の構文解析 | `src/syntax/parser/types.rs`、`src/syntax/parser/decls.rs` | 同 | `type W[T](n: Integer) = …`、`Bounded(List.length(xs))`、`Between(low: 0, high: n)` | `syntax::parser::types::tests::alias_value_parameters_follow_type_parameters`・`…::value_arguments_use_call_rules` | .09 | 30〜45 分 |
| R10a.11 | 範囲パラメータと `@proofSteps` の構文解析 | `src/syntax/parser/types.rs`、`src/syntax/parser/items.rs`、`src/syntax/parser/scope.rs`（範囲の角括弧の要素に大文字の名前を受けるときだけ）、`src/syntax/parser/text.rs` | 同 | `[range R: path]`、`[R: path]` の修正案、`@proofSteps(200000)`（正の十進だけ） | `syntax::parser::types::tests::range_parameter_declares_its_kind`・`…::missing_range_keyword_gets_a_fix`。ゴールデン（群 B のレビューの処置で `testdata/syntax/refinement-syntax-s10-proof-steps-accepted.bnt`・`refinement-syntax-r6-proof-steps-rejected-values.bnt` へまとめた） | .10 | 45〜60 分 |
| R10a.12 | 構文のゴールデンテストと深さの形 | `testdata/syntax/`、`examples/stack_probe/support.rs` | — | S1〜S10・R6 の受理、DET-L22・R6・R7 の拒否。stack_probe に形 `refined-type`・`refinement-predicate` | `cargo test -p benitoite --test golden` が通る。`cargo run -p benitoite --example stack_probe -- measure refined-type max parse` が終了 0 | .11 | 45〜60 分 |

群 B の完了条件: u02/decisions.md の S1〜S10・R6 の受理の例と DET-L22・R6・R7 の拒否の例が `testdata/syntax/` にある。release_stack を .12 の work に入れる。本レビュー1回。

#### 群 C: 名前解決

| ID | 目的 | 触るファイル | 手順 | 完了条件 | 依存 | 見込み |
|---|---|---|---|---|---|---|
| R10a.13 | 篩の束縛名・引数・結果型の名前 | `src/resolve/walk.rs`、`src/resolve/scope.rs`、`src/resolve/lookup.rs`、`src/resolve/text.rs`、`src/diag/codes.rs`（新しい符号の行だけ） | signatures.md 第7節の順。R1 の同名の拒否。後の引数の参照の拒否（DET-L06） | `resolve::tests::refinement_binder_rejects_same_parameter_name`・`resolve::tests::later_parameter_reference_is_rejected`・`resolve::tests::result_type_sees_all_parameters` | 群 B | 45〜60 分 |
| R10a.14 | 別名の値引数と record の前の欄 | `src/resolve/walk.rs`、`src/resolve/scope.rs` | 別名の右辺で値引数、record の欄の型で前の欄 | `resolve::tests::alias_value_parameter_is_visible_in_body`・`resolve::tests::record_field_refers_to_earlier_field`・`resolve::tests::record_field_cannot_refer_to_later_field` | .13 | 30〜45 分 |
| R10a.15 | 範囲パラメータの名前空間と使う位置 | `src/resolve/walk.rs`、`src/resolve/collect.rs`、`src/resolve/scope.rs`、`src/resolve/text.rs`。R4 の混在（`File.Read[R, "/tmp/**"]`）の構文解析に要る `src/syntax/ast.rs` の `ScopeArgKind`（範囲の角括弧の要素に名前の要素を足す）と、範囲の角括弧に入るかを選ぶ `src/syntax/parser/types.rs` の分岐（群 B のレビュー RV-R10a.B の中4 (c)・処置の確認の中N1） | `Scope.PathIn[R]`・`Http.RequestIn[R]`・`File.Read[R]`・`File.Read[R, "/tmp/**"]`、型の別名の範囲パラメータ、別名へ範囲パラメータを渡す形（`MyPath[R]`）。data・record には書けない | `resolve::tests::range_parameter_resolves_in_scoped_type_and_effect`・`resolve::tests::range_parameter_mixes_with_closed_atom`・`resolve::tests::range_parameter_passes_to_alias`・`resolve::tests::range_parameter_is_rejected_on_data`・`syntax::parser::types::tests::range_parameter_mixes_with_closed_atom_in_brackets`（R4 の構文） | .14 | 60〜90 分（R4 の構文解析を含む。超える理由: 構文と名前解決の二つの段にまたがる） |
| R10a.16 | 生成判定関数の束縛 | `src/resolve/collect.rs`、`src/resolve/mod.rs`、`src/resolve/text.rs`、`src/diag/codes.rs` | 構成子ごとの `isC`。同名の関数・取り出しの関数との衝突を誤りに | `resolve::tests::generated_tester_is_visible_with_data`・`resolve::tests::tester_name_collision_is_an_error` | .15 | 45〜60 分 |
| R10a.16a | 篩と値引数の適用の残りの位置の名前解決（群 C のレビュー RV-R10a.C の中3。2026-11-09 に足した） | `src/resolve/walk.rs`、`src/resolve/scope.rs`、`src/resolve/lookup.rs`、`src/resolve/text.rs`、`src/resolve/tests.rs`、`src/diag/codes.rs`（新しい符号の行だけ） | S5 の残りの位置（`bind` と builder の注釈、定数の型、data の構成子の欄、`implement` の対象）の篩と、型の中の値引数の適用（S7。`Window(n)`）の値の式を、その型を書いた位置の値の文脈で解く（署名では前の引数、本体の注釈では局所の束縛、定数では定数と関数、data の構成子の欄では前の欄を引かない）。R10a.08 の名前解決の断り（`refined type reached name resolution`・`value arguments in a type reached name resolution`）を外す。型検査は後の単位まで断る（`typeck::tests::new_forms_stop_type_checking_with_an_internal_error` に行を足す） | `resolve::tests::refinement_in_annotation_sees_local_bindings`・`resolve::tests::refinement_in_constant_and_constructor_field_is_resolved`・`resolve::tests::value_argument_application_is_resolved_in_context` | .16 | 45〜75 分 |

群 C の完了条件: DET-L06・DET-L14・R1 の拒否の例と受理の対照が `testdata/names/refinement-*` にある。本レビュー1回。

#### 群 D: 型の変換・述語の写し・別名

テストの完全名の接頭辞は `typeck::tests::refinement::` である（以下では略す）。

| ID | 目的 | 触るファイル | 手順 | 完了条件 | 依存 | 見込み |
|---|---|---|---|---|---|---|
| R10a.17 | 述語の項の写し | 新 `src/typeck/refine_lower.rs`、`src/typeck/mod.rs`（mod の一行）、`src/typeck/text.rs`、新 `src/typeck/tests/refinement.rs`、`src/typeck/tests.rs`（mod の一行） | 束縛名・引数・リテラル（全幅）・`+`・`-`・単項 `-`・片方がリテラルの `*`・measure の一引数の呼び出し・欄の取得。`div`・`mod`・変数どうしの `*`・`/`・一般の呼び出し・`if`・`match`・ラムダを拒否（DET-L07）。measure の入れ子を拒否（DET-L31）。公開の射影の欄の経路は `Term::Field` の入れ子で受ける（軽5） | `linear_terms_are_lowered`・`div_in_refinement_is_rejected_with_reason`・`nested_measure_is_rejected`・`projection_route_is_not_a_nested_measure`・`constant_outside_width_is_rejected` | 群 C | 45〜60 分 |
| R10a.18 | 述語の写しと判定の名前の表 | `src/typeck/refine_lower.rs`、`src/typeck/text.rs`、`src/typeck/tests/refinement.rs` | 比較 6 種・`and`/`or`/`not`・`true`/`false`・S4・R9(a)・R9(b)・R11 の名前の表 | `comparison_and_logic_are_lowered`・`float_class_names_map_one_to_one`・`path_matches_literal_absolute_pattern_maps_to_member` | .17 | 45〜60 分 |
| R10a.19 | sort の検査と写しの拒否 | 同 | J70-10 の相対形の拒否、除外 module の measure の拒否（DET-L28）、`check_sorts`（DET-L03） | `relative_path_pattern_in_refinement_is_rejected`・`implicit_width_conversion_is_rejected` | .18 | 30〜45 分 |
| R10a.20 | 篩の型式と依存する関数型の確定 | `src/typeck/decls.rs`、`src/typeck/tests/refinement.rs` | `ty` に `TypeExpr::Refined`。番号は signatures.md 第2.1節 | `dependent_parameter_index_outside_refinement`・`dependent_parameter_index_inside_nested_refinement`・`result_type_index_counts_all_parameters`。写しを繋いだので `src/typeck/refine_lower.rs` の先頭の `expect(dead_code)` を消す（R10a.17 の暫定。取りまとめの判断） | .19 | 45〜60 分 |
| R10a.21 | 範囲パラメータの表と `@proofSteps` の表 | `src/typeck/decls.rs`、`src/typeck/tests/refinement.rs` | J-R10a-5 の答えの形で利用者の関数を `range_signatures` へ。範囲パラメータの断りを外すとき、範囲パラメータを持つ関数の効果の引数で E0513 も出る今の振る舞い（群 C の処置の記録 `r10a-c-fix/results.md`）を直し、`typeck::tests::new_forms_stop_type_checking_with_an_internal_error` の該当の行を受理の検査へ置き換える（RV-R10a.C の処置の確認の情報N4）。表の鍵は宣言の束縛にし、後の R10a.21m がメソッドと操作を載せられるようにする。範囲パラメータを宣言した本体の型を宣言した個数で `indices_valid` に掛ける。トップレベルの関数だけの `proof_steps`（R7） | `range_parameters_are_numbered_in_order`・`proof_steps_only_on_top_level_functions` | .20 | 30〜45 分 |
| R10a.22 | 別名の展開（`expandOpen`） | `src/typeck/decls.rs`、`src/typeck/tests/refinement.rs`、`src/resolve/scope.rs`（範囲パラメータを宣言した別名へ閉じた範囲を渡す `MyPath["/data/**"]` を、別名の範囲パラメータの種類で正規化して範囲の表に置く。今は E0520 で断る。群 C のレビュー RV-R10a.C の中2）、`src/resolve/tests.rs` | Lean の `AliasDecl.expandOpen` の順（型引数の置換、範囲の写像 `aliasRangeEnv`、値引数の置換）。範囲の実引数は閉じた範囲か、呼出し元が宣言した同じ種類の範囲パラメータ（`RangeArguments`） | `alias_value_argument_is_substituted`・`refined_alias_expands_like_lean_window_example`（Lean の `window_expand_annotation`）・`range_parameter_alias_expands_like_lean_path_alias`（Lean の `pathAlias.expandOpen [] [] [.rvar 0]` の例: `MyPath[R]` が `Scope.PathIn[R]` へ）・`alias_range_argument_kind_mismatch_is_rejected`・`resolve::tests::alias_closed_range_argument_is_accepted`。R10a.20 の番号のテストに signatures.md 第2.1節の例の `p: Bounded(n)` の行を足す。入れ子の関数型（`function(...)`）の自分の引数への依存を名前解決が束縛しない点（R10a.20 の申し送りの 2）を確かめ、要るなら名前解決の直しを報告する | .21 | 45〜60 分 |
| R10a.22a | 入れ子の関数型の自分の引数の名前解決（R10a.22 で見つけた。2026-11-10 に足した） | `src/resolve/walk.rs`、`src/resolve/tests.rs` | 型の中の関数型（`function(x: Integer) -> Integer{r \| r <= x}`）の引数を、その関数型の結果型・`uses`・後の引数の型の篩で引けるように束縛する（前の引数だけ・結果型は全ての引数。DET-L06 と同じ規則） | `resolve::tests::nested_function_type_parameters_are_visible` | .22 | 20〜40 分 |
| R10a.23 | 別名の型引数の捕獲（義務 #2） | `src/typeck/decls.rs`、`src/typeck/tests/refinement.rs` | J-R10a-3 の答えの形 | `alias_type_argument_capturing_a_local_value_is_rejected`（案 A のとき。案 B なら `…_is_shifted`） | .22 | 30〜45 分 |
| R10a.24 | record の全体の篩と生成判定関数のスキーム | `src/typeck/decls.rs`、`src/typeck/records.rs`（record の型付けの欄の型を読む箇所だけ）、`src/typeck/mod.rs`、`src/typeck/tests/refinement.rs` | Lean の `RecordDecl.refinement`・`conDecl`・`fieldEnv` と同じ番号。`testerPred` の結果型 | `record_refinement_matches_lean_field_env`・`ctor_fields_keep_only_base_types`・`tester_scheme_has_lean_tester_pred`。data・record の欄を関数の署名より先に埋める前処理を入れ、record を関数より後に宣言しても署名の述語で欄を読めること（R10a.20 の申し送りの 3）を確かめるテストを足す | .23 | 45〜60 分 |

群 D の完了条件: O124 の R10a の分、O167 の DET-L03・L07・L28・L31 の拒否の例と受理の対照（`testdata/types/refinement-*`）、義務 #2 のテスト。release_stack を .24 の work に入れる。本レビュー1回。

#### 群 E: 制約の生成

| ID | 目的 | 触るファイル | 手順 | 完了条件 | 依存 | 見込み |
|---|---|---|---|---|---|---|
| R10a.25 | 値の文脈の表と、注釈・束縛・戻り値の Flow への義務 | `src/typeck/context.rs`、`src/typeck/generate.rs`、`src/typeck/tests/refinement.rs` | 本体の検査ごとの `ValueCtx` の表。`Flow` を作る生成の箇所（`Constraint::Flow` の出現 26 箇所・6 ファイルのうち `generate.rs`）で、篩があれば同じ `Reason` の `Refine` を足す。`Solver::solve` の Flow を Equal へ戻す二箇所は変えない（軽6） | `annotation_with_refinement_adds_one_refine_obligation`・`flow_to_unrefined_type_adds_no_obligation`・`value_context_lists_bindings_in_scope` | 群 D | 45〜60 分 |
| R10a.26 | 呼び出しの引数の義務と依存する引数 | `src/typeck/calls.rs`、`src/typeck/tests/refinement.rs` | 引数 i の期待型を `ArgSlot` の置換で作り、Flow に `Refine` を添える | `dependent_argument_expected_type_uses_arg_slots`・`call_argument_with_refinement_adds_obligation`。`cargo test -p benitoite --test named_arguments --test checked_args` の失敗が 0 | .25 | 45〜60 分 |
| R10a.27 | 利用者の範囲パラメータの呼び出しごとの具体化（J-R10a-5 の案 A では、開いた列 `Vec<RangeIndex>` の `call_ranges` と全ての具体化の許容の検査を .27a・.27b として足す） | `src/typeck/scoped_calls.rs`（範囲の変数の具体化の既存の経路だけ）、`src/typeck/tests/refinement.rs` | 標準署名と同じ経路で、`range_signatures` の利用者の関数を新しい変数にし、`call_ranges` に結果を置く | `user_range_parameter_is_instantiated_per_call`。`cargo test -p benitoite --test scoped_calls --test scope_annotations` の失敗が 0 | .26 | 30〜45 分 |
| R10a.28 | 解く段: Equal の篩型と義務の出力 | `src/typeck/solve.rs`、`src/typeck/mod.rs`、`src/typeck/tests/refinement.rs` | Equal は基の型の単一化と正規形の述語の一致。`RefineObligation` を確定して `RefineOutcome` へ写し、型変数が残れば処理系の不具合。J-R10a-1 の答えの形 | `equal_refined_types_compare_after_norm`・`refine_outcomes_contain_no_type_variables`・`undecided_obligation_is_rejected_with_pending_code`（案 A のとき） | .27 | 45〜60 分 |

群 E の完了条件: 篩を持つ利用者のプログラムの型と制約が生成され、義務の数と文脈がテストで確かめられる。篩を持たない既存のプログラムで結果が変わらないこと（`cargo test -p benitoite --test golden --test coverage_export --test desugar_export` の失敗が 0）。release_stack を .28 の work に入れる。本レビュー1回。

#### 群 F: 中間表現と照合

| ID | 目的 | 触るファイル | 手順 | 完了条件 | 依存 | 見込み |
|---|---|---|---|---|---|---|
| R10a.29 | 生成判定関数の IR（J-R10a-5 の案 A では、`ValKind::Builtin.ranges` と関数の参照の範囲引数を開いた列にする .29a を足す） | `src/ir/desugar/decls.rs`、`src/ir/desugar/exprs.rs`、`src/ir/core_ir.rs`（既存の取り出しの関数の経路で足りないときだけ。足りなければ止めて報告） | 取り出しの関数と同じ経路 | `ir::desugar::tests::tester_lowers_to_constructor_test`。ゴールデン `testdata/eval/tester-outside-refinement.bnt`（篩の外で `Shape.isCircle(v)` を呼ぶ） | 群 E | 45〜60 分 |
| R10a.30 | 書き出しの腕の確かめ | 書き出しのテストのファイル（要るときだけ） | R10a.04 で置いた書き出しの腕が篩型と依存する `FnTy` に処理系の不具合を返すことを確かめ、要ればテストを足す（新しい腕は足さない） | `cargo test -p benitoite --test desugar_export --test coverage_export --test verify` の失敗が 0 | .29 | 30〜45 分 |
| R10a.31 | Lean との対応表と義務の記録 | `r10a/r10a.31/correspondence.md`（文書だけ） | signatures.md の各型・関数の Lean の名前・Rust の名前・テストの完全名。Lean の名前に `expandOpen`・`expandOpen_annotation`・`RangeArguments`・`aliasRangeEnv` を含める。義務 7 行の段別の判定 | 表の行数が signatures.md 第10節の型と関数の数と一致する。取りまとめが確かめる | .30 | 45〜60 分 |

群 F の完了条件: 段の表の R10a の完了条件「型と制約の生成を照合する」を、.31 の対応表と群 A〜F のテストで満たす。release_stack を .30 の work に入れる。段末の独立レビュー（本レビュー1回と処置の確認1回）。

R10a の範囲（2026-11-10 の設計者の決定。段末レビュー RV-R10a-stage の所見 14）: R10a は群 A〜F で閉じる。メソッドと操作の範囲パラメータの群 G（R10a.15m・.21m・.27m・.27n・.29m）は、LMR の受け入れに依る別の段 R10a-G とする（[method-range-params.md](method-range-params.md) 第6節）。段末の独立レビューは、Claude（Opus）の本レビューと処置の確認に加えて、ChatGPT Pro の本レビューと処置の確認を受ける（設計者の決定）。

### 4.2 群の一覧

| 群 | 単位 | 見込み（能動時間） | 完了条件の要約 |
|---|---|---|---|
| A 方式の確認 | .01〜.07 | 5時間〜7時間15分 | 型表現・制約・出力の型・範囲の不変条件。未確定 3 点を確かめる |
| B 構文 | .08〜.12 | 3時間30分〜4時間45分 | S1〜S10・R6 の受理と拒否、深さの形、release_stack |
| C 名前解決 | .13〜.16a | 3時間30分〜5時間（.16a を足した。群 C のレビュー RV-R10a.C の中3） | 値の名前・範囲パラメータ（別名へ渡す形を含む）・生成判定関数・篩と値引数の適用の残りの位置 |
| D 型の変換 | .17〜.24 | 5時間15分〜7時間15分 | 述語の写しと sort、`expandOpen`、捕獲、record の全体の篩、release_stack |
| E 制約の生成 | .25〜.28 | 2時間45分〜3時間45分 | Flow への義務、依存する引数、範囲の具体化、出力の型、release_stack |
| F IR と照合 | .29〜.31 | 2時間〜2時間45分 | IR、書き出しの腕、対応表 |
| 計 | 31 単位 | 21時間15分〜29時間30分 | — |

J-R10a-5 の案 A を選ぶと、R10a.27a（開いた列の `call_ranges`、45〜60 分）・.27b（全ての具体化の許容の検査、60〜90 分。超える理由: 検査の規則と呼び出しの経路を一度に変えないと既存の範囲付きの呼び出しのテストが通らない）・.29a（IR の範囲引数の開いた列、45〜60 分）の 3 単位（2時間30分〜3時間30分。案 A の見込み 3〜5 時間のうちの単位の積上げ）が加わり、34 単位・23時間45分〜33時間になる。案 C なら仮の符号で断る単位（30〜45 分）が一つ加わる。

60 分を超えうる単位は .04・.06（案 A では .27b も）で、理由は構成子の追加の後に全ての腕が揃うまでコンパイルできないことである。

## 5. 最初の群: 方式の確認

### 5.1 この下書きの間に確かめた形

| 形 | 確かめ方 | 結果 |
|---|---|---|
| 依存する関数型を `FnTy` のまま表すこと | Lean の `Ty.norm`・`Ty.foldFn`・`Ty.LeQ`（`Normalize.lean`・`FunctionNormalForm.lean`・`Le.lean`）を読んだ | 依存の有無で `.fn` と `.dependentFn` に一対一に対応する |
| 番号の付け方 | Lean の `Tel.param`（`Types.lean`）と `FunDecl` の注記（`Surface/Syntax.lean`）を読んだ | 束縛の深さに相対の de Bruijn 番号（signatures.md 第2.1節の例の表） |
| 篩の持ち方と正規形の不変条件 | Lean の `Ty.refined`。処理系の `Ty` の導出 | `Ty::refined` だけで作れば構造の等号が D07 と一致する |
| `BinderName` | `<tmp>` の小さなクレートで clippy と test（results.md 第1節 #5・#6） | 親の型の導出と両立する |
| 出力の型の不変条件 | `TypeckOutput` の文書コメント、`Reason` の欄 | 出力は確定した `Ty` だけ。`Reason` は型を持たない |
| 範囲の署名 | `RangeSignature`・`range_signatures`・`call_ranges`・`indices_valid`・`vars_in` | 利用者の範囲パラメータを同じ表へ載せられる（J-R10a-5 の案 A） |
| record の全体の篩・生成判定関数 | Lean の `RecordDecl.refinement`・`testerPred`・`Program.lookupFun`（`Surface/Basic.lean`） | 欄の篩は全て全体へ移す。判定の関数は宣言の表から引く |
| 別名の展開 | Lean の `AliasDecl.expand`（`Surface/Aliases.lean`）と `AliasDecl.expandOpen`・`RangeArguments`・`expandOpen_annotation`・`pathAlias_expandOpen_annotation`（`Surface/RangeAliases.lean`） | 範囲パラメータを別名へ渡す形は Lean で示してある（重1）。処理系も受ける |
| Flow を Equal へ戻す二箇所 | `typeck/solve.rs` の `Solver::solve` | R10a は変えない |
| 32 ビットの対象 | [u07.md](u07.md) 第4節 | 依存の段で失敗する |

再開1の申し送り: `Surface/Aliases.lean` の冒頭の注記「範囲の引数は閉じた範囲に限る」は、範囲変数を渡す展開が `Surface/RangeAliases.lean` にあることを指していない。注記の不足として取りまとめへ申し送る（形式化の変更ではない）。

### 5.2 確かめていない形

signatures.md 第11節の 10 点。群 A で #1（`TermVar`）・#5（範囲の経路）・#12（腕の振り分け）を確かめ、他は同節の単位で確かめる。合わなかったときは取りまとめへ報告し、signatures.md を改めてレビューを受ける。

## 6. 検査の割り当て

plan「検査の割り当て」の W-R の行を R10a の各単位へ具体化する。B_WORK は各単位の起動時に取りまとめが直前の取り込みの完全 ID へ置き換える。検査の前に同じ引数へ `--dry-run` を付けて選択を確かめる。

### 6.1 関係する統合テストの読者の棚卸し

| 統合テスト | 読む入力と理由 | 名指しする単位 |
|---|---|---|
| `golden` | `testdata/` の全区分。構文・名前解決・型の診断の期待 | 全単位 |
| `spec_examples` | 01-spec と 08-04 の text の例を構文解析・検査する | .08〜.12・.17〜.28 |
| `named_arguments` | 呼び出しの引数の規則と期待型 | .10・.26 |
| `checked_args` | 呼び出しの引数の検査（02-05「本体の後の検査」）。`typeck/calls.rs` の変更の読者（軽7） | .26 |
| `scoped_calls`・`scope_annotations` | 範囲付きの型と効果、範囲の変数の具体化 | .07・.15・.21・.22・.27 |
| `declarations` | 宣言の型と脱糖（別名・record） | .22・.24・.29 |
| `desugar_export`・`coverage_export` | `Ty` を交換の形へ書き出す | .04・.06・.28・.30 |
| `verify` | コード生成の出力の検証 | .29・.30 |
| `random_programs` | 生成したプログラムの構文解析と検査 | .09・.28 |
| `fmt_command` | formatter の腕と構文 | .08〜.11 |
| `skill_docs`・`reference_examples` | 構文の章や Skill の生成元を変えたときだけ（R10a は変えない計画） | 該当時 |

上の表に無いターゲットを省く理由は「篩・範囲パラメータ・値引数を含む入力を読まず、`Ty` を書き出さない」である。

### 6.2 work のコマンド

各単位の作業末に一度（リポジトリの根で実行）:

```
scripts/check.sh --level work --base <B_WORK> --test <上の表の該当ターゲット> ...
```

例（R10a.09）: `scripts/check.sh --level work --base <B_WORK> --test golden --test spec_examples --test random_programs --test fmt_command`。文書だけの単位（.03・.31）は Rust の全 lib を足さない。

群 B・D・E・F の最後の単位（.12・.24・.28・.30）の work は、`--dry-run` で確かめた通常の選択の一覧へ release_stack を足した `--only` にする:

```
scripts/check.sh --level work --base <B_WORK> --only <dry-run が選んだ単位の一覧>,release_stack --test <該当ターゲット> ...
```

### 6.3 release_stack と stack_probe の引数

release_stack は `python3 -B scripts/check/run_ignored.py --kind release-stack --configuration release`（最適化したビルドの深い再帰の 10 件）である。上の四つの work で、あわせて次を実行し、最小のスタックを results.md に記録する。

```
cargo run --release -p benitoite --example stack_probe -- measure list-type max all
cargo run --release -p benitoite --example stack_probe -- measure function-type max all
cargo run --release -p benitoite --example stack_probe -- measure refined-type max all
cargo run --release -p benitoite --example stack_probe -- measure refinement-predicate max all
```

`refined-type`・`refinement-predicate` は R10a.12 で足す。`refinement-predicate` の測定の結果で、述語の連なりをループで下りる規則（第4.0節の 4）が足りているかを確かめる（軽4）。最適化しないビルドの pipeline のテスト（`stages_fit_the_measured_stack_` で始まる lib のテスト 10 件、`src/pipeline.rs`）は既定 lib 全件に含まれ、16 MiB のスレッドで行う。新しい形の上限の深さが 16 MiB を超えたら、スタックの大きさを変えずに止めて報告する。R10a.12 で `stages_fit_the_measured_stack_through_refined_types` を足すかは、測った値を見て取りまとめが決める。

### 6.4 gc-stress・長いテスト・ヒープ・性能

- R10a は `runtime/heap`・`vm`・`builtins/iface.rs` を変えない計画であり、07-03「四水準の責任と例外」の例外の行に当たらない。heap-verify・gc-stress・doc_default・check-heap は対象外とし、根拠を各 results.md に書く（[doc-default.md](doc-default.md) 第5節）。
- 深い入れ子と長い並びのテストは、`cfg!(feature = "gc-stress")` の構成で大きさを下げる形で書く。足したテストを同構成で一度走らせ、1 件が数十秒以内であることを確かめる: `cargo test -p benitoite --lib --features gc-stress -- --exact <完全名>`。
- 10 秒を超えるテストを足すときは、長いテストにするかを results.md で判断する。R10a で長いテストを足す見込みは無い。
- 性能 short は、処理系を変えた取り込みごとに取りまとめが行う。R10a では各群の取り込みの後の計 6 回を見込む。

### 6.5 受理の対照の書き方（中7）

J-R10a-1 の案 A では、`Refine` の義務が一つでも残る定義を仮の符号で断るので、R10a の「受理」は次のように書く。

- R10a の受理の対照は、義務を作らない形で書く。例: 篩を持つ引数を受けるだけで値を渡さない定義、篩型から篩の無い型へ渡す（`forget` の向きの）Flow、生成判定関数を篩の外で呼ぶ形、篩を付けた別名を宣言するだけの形。期待は「診断なし」である。
- 義務を作る形（篩の付いた注釈へ値を渡す、S7 の値引数の適用で値を渡す、R10 の欄の参照を持つ record を構築する、など）の例は、期待を「J-R10a-1 の仮の符号だけが出る」とし、R10b で受理へ書き換える一覧を `r10a/<作業ID>/results.md` に残す（ファイル名と行）。
- 拒否の例は、仮の符号以外の符号（構文・名前・写しの誤り）を期待とする。

## 7. 分岐する判断

2026-11-09 の設計者の回答（plan「計画の変更と取りまとめへの確認点」の同日の項）: J-R10a-5 は案 A、J-R10a-3 は推す案（断る）。J-R10a-1・J-R10a-4 は取りまとめが推す案で進める（設計者の見直しの対象）。以下の各項の本文は下書きのままである。

### J-R10a-1: R10a から R10b までの間、篩の含意の義務が残るプログラムをどう扱うか

- 背景: R10a は義務を作るが判定しない。その間に篩を書いたプログラムを受理すると、含意を確かめずに受理することになる（DET-L09・DET-L16 に反する）。
- 案 A（推す）: 義務が一つでも残る定義を、仮の符号で断る（「篩の条件を確かめる手続きがまだない」の意味）。R10b でこの拒否を判定の結果に替え、R10b の完了条件に「仮の符号が `diag/codes.rs` と `testdata/` から消えていること（`grep` で 0 件）」を加える。受理の対照の書き方は第6.5節。
- 案 B: 義務を受理して警告だけを出す。
- 案 C: 篩の構文を機能の印（cfg）の後ろに隠し、R10b まで既定のビルドで受け付けない。
- 理由: A は誤って受理することがなく（設計原則1）、R10a の型と制約の生成をゴールデンテストで確かめられる。B は実行前に報告すべき誤りを見落とす。C は機能の印を足す改造になり（U07）、R10a の受理の経路を既定のビルドで検査できない。
- 実用への影響: 改造の途中だけで、公開の版には影響しない。

### J-R10a-3: 別名の型引数が使う位置の局所の値を参照する形（義務 #2）

- 背景: `type Window[T](n: Integer) = List[T]{xs | List.length(xs) = n}` を `Window[Integer{x | x <= limit}](3)` と使うと、型引数の中の `limit` が、展開の後に別名の値引数の束縛の下へ入る。Lean の `AliasDecl.expand_annotation`・`expandOpen_annotation` は前提の値の像の条件の下で示しており、この形は対象の外である（l70/stage-results.md の #2）。
- 案 A（推す）: 値引数を持つ別名の型引数の中で使う位置の局所の値を参照する形を断る。
- 案 B: 型引数の値の番号を値引数の数だけ移して（`shift_values`）捕獲を避けて受ける。Lean の定理の対象の外の受理が残る。
- 理由: A は Lean の示した範囲と同じであり、F-CONN の比較で差が0件になる。
- 実用への影響（A）: 局所の値に依存する篩を、値引数を持つ別名の型引数に書けない。代わりにその値を別名の値引数として渡す形に別名を書き直す。書ける形を狭める決定である。

### J-R10a-4: R10a で足す診断の符号の割り当て

- 背景: R10a は新しい拒否（R1 の同名、`[R: path]` の修正案、生成判定関数の同名、篩の中で使えない式、measure の入れ子、相対形の pattern、範囲の実引数の種類の不一致、義務 #2、`@proofSteps` の値と位置、J-R10a-1 の仮の符号）を作る。
- 案 A（推す）: R10a で `diag/codes.rs` の既存の章（構文は E02xx、名前は E03xx、型は E04xx、エフェクトは E05xx。2026-11-09 に群 C のレビュー RV-R10a.C の中4 で、名前を E04xx・型を E05xx とした誤りを直した。R10a.13〜.15 が E04 に置いた E0469〜E0473 は E0341〜E0345 へ移した）の空き番号を割り当て、文言は既存の書き方に揃えた最小のものを置く。R60 で文言・修正案・JSON をまとめて見直し、符号は変えない。J-R10a-1 の仮の符号だけは R10b で消す。
- 案 B: R10a は一つの仮の符号にまとめ、R60 で分ける。
- 理由: A は符号ごとのゴールデンテストを R10a で書け、R60 で期待の作り直しが文言だけになる。
- 実用への影響: 符号は改造の終わりまで公開されない。

### J-R10a-5: 開いた範囲（範囲変数を含む範囲の列）の表現と許容の検査を、どの段で作るか（再開2で書き直した。新重1）

- 背景: 処理系は範囲変数を標準署名の内部だけに置き、呼び出しごとの範囲を閉じた列で持つ（`TypeckOutput.call_ranges: NodeMap<Vec<scope::Range>>`。`ir/desugar/exprs.rs` が組み込みの値 `ValKind::Builtin { ranges }` へ写し、`vm/dispatch/tasks/io.rs` の `call_ranges` が IO の実行で読む）。`[range R: path]` を宣言した関数の本体で `File.readTextIn(path: p)`（`p: Scope.PathIn[R]`）と書くと、この呼び出しの範囲は呼出し元が決める `R` で、閉じた列に置けない。Lean はこの形のために `Val.fnRef`・`Val.prim` の範囲引数を `List RangeIx`（`.fixed`・`.rvar`）へ広げ、具体化を引数の列にも当てた（plan 2026-11-06、群 K の K.1）。範囲変数を含む型を組み込みへ渡すときの許容（`PrimSig.admits`）と関数の制約の照合を、呼出し元の範囲文脈の全ての適格な具体化について求める規則も足した（plan 2026-11-06、群 D 再開5）。再開1の推す案（閉じた列と `vars_in(0)` を保つ）はこの形を表せなかった。
- どの案でも R10a で作るもの: 範囲パラメータの宣言・名前空間・型の中の使う位置（R10a.11・.15・.21）、別名の `expandOpen`（R10a.22）、利用者の範囲パラメータの種類の表（`range_signatures`。R10a.21）、範囲変数を置いてよい場所の不変条件のコメント（R10a.07）。
- 案 A（推す）: 型と IR の表現・許容の検査を R10a、実行の表現を R30 で作る。R10a は、(1) 呼び出しごとの範囲を開いた列にする（`call_ranges: NodeMap<Vec<RangeIndex>>`。呼出し元の範囲変数を `RangeIndex::var` で持つ）、(2) 範囲パラメータを持つ関数の本体での呼び出しの許容を、全ての適格な具体化について検査する（群 D 再開5の規則）、(3) IR の `ValKind::Builtin.ranges` と関数の参照の値の範囲引数を開いた列にする。R30 は、実行時に呼出し元の具体化を受け渡して閉じる表現（バイトコードの組み込みの参照・関数の参照・VM の `call_ranges` の読み手）を、Lean の `Val.prim` の具体化と同じ意味で作る。R10a から R30 までの間は、実行の段に開いた列が届いたら処理系の不具合で止め、閉じた範囲で呼ぶ形と、範囲パラメータを注釈にだけ使う形だけが実行できる。所要時間（能動時間）の見込み: R10a に 3〜5 時間（単位 R10a.27a・.27b・.29a）、R30 に 6〜12 時間（確かめていない。R30 の詳細化で積み上げる）。実用への影響: 改造の途中だけで、公開の版では Lean と同じ形を全て受ける。
- 案 B: 型・IR・実行の表現と許容の検査を全て R10a で作る。R10a に 9〜17 時間を足す（確かめていない）。R10a の段で実行まで確かめられるが、R10a が `vm/`・`bytecode/` を触り、R30 の保持型・σ の作業と同じファイルを二度直す。
- 案 C: 全てを R30 で作る。R10a は、範囲パラメータを持つ関数の本体で範囲変数を含む範囲を呼び出しへ渡す形を、J-R10a-1 と同じ仮の符号の扱いで断り、R30 の完了条件でこの拒否を外す（`grep` で仮の符号が 0 件）。R10a に足す所要時間は 1 時間程度。書ける形を狭める案である（改造の途中だけ）: R10a〜R30 の間、Lean が示した形（開いた範囲を持つ値、全ての具体化の許容の検査）を処理系が受けず、R10b・R20 の照合にこの形を入れられない。
- 理由: A は R10b・R20・R50 が読む型と IR の表現を R10a で Lean と同じ形にし、実行の表現は R30 の IO の作業と同じファイルで一度に作る。
- 答えを待たずに起動できる単位: R10a.01〜.06、群 B（.08〜.12）、群 C の .13・.14・.16。答えを待つ単位: R10a.07・.15・.21・.22・.27・.29（範囲の経路を含むもの）。群 D・E の他の単位は答えを要しないが、依存の順により .15 の後になる。

### 外したもの

J-R10a-2（型の別名へ関数の範囲パラメータを渡す形を断るか）は、前提が誤っていたので外した（重1）。Lean の `Surface/RangeAliases.lean` の `AliasDecl.expandOpen`・`RangeArguments`・`expandOpen_annotation` がこの形を示しており、処理系も R5 の決定どおり受ける（R10a.15・.22）。

### 無いもの

公開 API（標準ライブラリの公開名と署名）を R10a で変えるものは無い。Lean の規則との食い違いのうち処理系で同じ形を作れないものは J-R10a-3 の一つだけである。

## 8. 見込み

### 8.1 R10a の枠との関係

R10a の枠は plan のまま 24〜56 時間（中心 40）とし、本書では改めない（中9）。第4節の積上げ（31 単位、21時間15分〜29時間30分）は情報として添える。積上げにはレビューへの応答・再開・ビルドと work の待ちを含まず、新しい担当の Rust の実績も無いので、積上げから枠を下げない。枠は群 A の実績で第8.2節の手順により改める。

| 参考（effort-ledger.md の外側の時間を段ごとに足したもの。能動時間と待ちを分離していない） | 実装・再開 | レビュー | plan の能動時間の中心 |
|---|---:|---:|---:|
| L00b | 24.8 時間 | 5.2 時間 | 56.5 |
| L10 | 7.4 | 3.4 | 45 |
| L20 | 23.1 | 4.3 | 154.25 |
| L30 | 7.1 | 1.6 | 69.5 |
| L40 | 18.3 | 2.9 | 25 |
| L50 | 9.3 | 2.3 | 60.25 |
| L60 | 12.7 | 2.5 | 29 |
| L70 | 64.6 | 10.7 | 43 |

段により外側の時間と中心の比が 0.1（L30）から 1.5（L70）まで違うので、比を一律に掛けない。L 段の担当は主に Codex（GPT-6.1-Sol）であり、R 段の担当とは違う。

### 8.2 担当の変更による不確かさと更新の手順

DeepSeek V4.1 Flash による Rust のビルドを伴う作業は R10a が最初で、速さと質の実績が無い。不確かさは主に三つである。(1) `match` の腕を多数のファイルへ足す機械的な作業（.04・.06・.08）の速さ。(2) Lean の定義を読んで同じ場合分けを書く作業（.02・.17〜.24）の正確さ（レビューの所見の数と再開の回数）。(3) ビルドと work の待ち（手元の `cargo check -p benitoite --lib` は 29 秒。work の全体は未測定）。

更新は測るための作業を足さず、群 A の 7 単位の通常の results.md から読む。

1. 群 A の各単位の外側の時間、ビルドと work の待ち、トークン数を effort-ledger.md に記録する（取りまとめ）。
2. 群 A の末に、単位ごとの「外側の時間 ÷ 見込みの中心」と、本レビューの所見の数・再開の回数を表にする。
3. 比が 0.5〜1.5 の範囲なら見込みを改めない。範囲の外なら、群 B〜F の残りの見込みを改めた案を設計者へ示す。ただし .03（読むだけ）と .04・.06（機械的な腕の追加）は他の単位と種類が違うので、その比を群 D へそのまま掛けない。群 D の最初の単位 .17 の実績でもう一度改める。
4. 見込みの上端の 2 倍を超えた単位は、共通依頼文のとおりビルドと関係する検査が通る区切りで止め、原因を調べて報告する。

### 8.3 R 段以降（R10a〜V10）の合計の見込み

plan の R10a〜V10 の能動時間の中心の和は 444.5 時間である（R10a 40・R20 52・R10b 64・R30 78.5・R40 86・R50 23・R60 24・R70 25・D10 40・V10 12。K10 は各枠の内数、相乗りと共通レビューの枠は含めない）。再開1では、台帳と F-REG の記録から導ける改めはないので、和を改めない（中9）。

| 段 | 改める候補 | 状態 | 根拠と導けない理由 |
|---|---|---|---|
| R10a | — | plan のまま | 第8.1節 |
| R50 | 増える見込み | 未確定 | F-REG の全体 7.5 時間・最後の照合 6.7 時間（plan 2026-11-09）は検査の待ちであり能動時間ではない。交換の新しい版を新機能へ広げる義務（l70 の #18〜#31 の 14 行）は行ごとの見込みが無い。R50 の詳細化で行ごとに積み上げる |
| R60 | 増える見込み | 未確定 | J-R10a-4 の符号の文言の見直しと E0212 の分岐が加わるが、台帳に R 段の実績が無い |
| R20・R10b・R30・R40・R70・D10・V10 | — | plan のまま | — |

群 A の末と R10a の段末に、実績から改めた案を設計者へ示す。
