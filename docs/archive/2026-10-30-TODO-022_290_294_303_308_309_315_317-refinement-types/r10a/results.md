# R10a-plan の試行と検査の記録

2026-11-09。基準 B_WORK は `75bae762c2af183357b9fb5da6429120068c0338`（ブランチ `m014/r10a-plan`）。作業の外側の時間は `date` で 11:54〜12:12（JST）である。下書きだけの作業であり、処理系・設計書・plan.md・Lean は変えていない。git の状態を変える操作は行っていない。書いたファイルは `r10a/` の下の 5 つである（[detail.md](detail.md)・[signatures.md](signatures.md)・[u07.md](u07.md)・[doc-default.md](doc-default.md)・本書）。

## 1. 実行したコマンド

ビルドの出力先はすべて `<tmp>` の下である（`CARGO_TARGET_DIR`）。Lean のビルドは行っていない。

| # | コマンド（リポジトリの根で実行） | 終了 | 外側の時間 | 目的・結果 |
|---:|---|---:|---:|---|
| 1 | `CARGO_TARGET_DIR=<tmp>/target-u07 cargo check -p benitoite --lib` | 0 | 29 秒 | U07 の比較の基準（手元 aarch64-apple-darwin） |
| 2 | `CARGO_TARGET_DIR=<tmp>/target-u07 cargo check -p benitoite --lib --target wasm32-wasip2` | 101 | 11 秒 | 依存 `signal-hook-registry` 1.4.8 の誤り 13 件（`libc::sigaction`・`siginfo_t`・`SIGSTOP` などが無い）。処理系のコードまで到達しない |
| 3 | `CARGO_TARGET_DIR=<tmp>/target-u07 cargo check -p benitoite --lib --target wasm32-wasip2 --no-default-features` | 101 | 2 秒 | #2 と同じ |
| 4 | `CARGO_TARGET_DIR=<tmp>/target-u07 cargo check -p benitoite --lib --target wasm32-unknown-unknown --no-default-features` | 101 | 3 秒 | 依存 `errno` 0.3.14 の `compile_error!`（対象の OS が unknown） |
| 5 | `<tmp>/proto` の小さなクレートで `cargo clippy --all-targets`（lint は `wildcard_enum_match_arm`・`arithmetic_side_effects`・`indexing_slicing` を deny） | 0 | 1 秒 | `BinderName` の手で書いた `PartialEq`・`Hash`・`Ord` と、`derive` を持つ親の型（`Ty`・`RefinedTy`・`Pred` の写し）が両立する。警告はテストの中の `bool_comparison` の 1 件だけ（試しのコードの書き方） |
| 6 | 同じクレートで `cargo test` | 0 | 1 秒 | `tests::alpha_equal` が通る（束縛名だけが違う二つの型が等しく、`BTreeSet` で一つになる） |
| 7 | `python3 -I -`（effort-ledger.md の「約N分」「約N時間」の行を段とレビューに分けて足す台本。本書第3節） | 0 | 1 秒未満 | detail.md 第8.1節の表 |

#1〜#4 は一つの台本（`<tmp>/u07.sh`）で順に実行した。各回は 10 分の上限より十分短い。新しい対象は入れていない（`rustup target add` をしない）。ディスクの空きは開始時 98 GiB である。

## 2. 読んで確かめたことの出どころ

| 事柄 | 読んだもの |
|---|---|
| 処理系の型表現 | `crates/benitoite/src/types/mod.rs`（`Ty`・`FnTy`・`Scheme`・`AdtDef`・`CtorDef`・`FieldInfo`・`EffectSet`）、`types/builtin.rs`（`RangeIndex`・`Index`）、`types/scope.rs`（`Range`・`Kind`） |
| 推論の型と制約 | `typeck/infer.rs`（`ITy`・`IFnTy`・`IEffect`・`Constraint`・`Reason`・`ReasonKind`） |
| 型式の変換と別名 | `typeck/decls.rs`（`ty`・`named`・`cache_alias`） |
| 構文 | `syntax/ast.rs`（`TypeExpr`・`NamedType`・`AliasDecl`・`TypeParamKind`・`Attribute`・`StrArg`・`Arg`・`ScopeArgs`）、`syntax/parser/types.rs`、`syntax/lexer.rs`（`{`・`}`・`|` は `BadSymbol`） |
| 区間解析 | `typeck/interval/mod.rs`・`domain.rs` |
| 中間表現 | `ir/core_ir.rs`・`ir/check.rs` の冒頭 |
| 再帰の測定 | `examples/stack_probe.rs`・`examples/stack_probe/support.rs`、`src/pipeline.rs` の `stages_fit_the_measured_stack_` で始まる 10 件 |
| 検査の入口 | `scripts/check.sh`（`doc_default`・`release_stack`・ヒープの分類） |
| Lean | `formal/Benitoite/Release/Refinement/` の `Types.lean`（`Ty`・`Tel`）、`TermSyntax.lean`（`Term`・`Pred`・`termBind`・`predBind`）、`ScopeSyntax.lean`（`«Sort»`・`FieldRef`・`Measure`・`FloatClass`）、`Le.lean`（`Ty.LeQ`）、`Normalize.lean`（`Ty.norm`）、`FunctionNormalForm.lean`（`Ty.foldFn`）、`Surface/Syntax.lean`（`FunDecl`・`AliasDecl`・`RecordDecl`・`Declarations`）、`Surface/Aliases.lean`（`AliasDecl.expand`・`expand_annotation`）、`Surface/Basic.lean`（`fieldBase`・`fieldPreds`・`RecordDecl.refinement`・`testerPred`・`testerDecl`・`Program.lookupFun`） |

## 3. 台帳の集計の台本

effort-ledger.md の表の行（`| 2026-` で始まる 534 行）から、「所要」の欄の「約N時間」か「約N分」を読み、作業の欄が `RV` で始まるか「レビュー」を含む行をレビュー、他を実装・再開とし、作業の欄の最初の `L\d+[ab]?` で段に分けて足した。時間の無い行と、範囲の書き方（「約6分（11:04〜11:24）」以外の形）の一部は数えていない。能動時間と待ちを分離していない外側の時間であり、能動時間の確定値として使わない。

## 4. 計画からのずれと申し送り

- candidates.md S3 の「影響」は述語の許す形の検査を R10b に置いていたが、R10a へ前倒しした（detail.md 第2.1節の「計画との差」）。
- plan の段の表は R10a の検査の割り当てで性能 short を段末と取り込みごととする。R10a では群ごとの取り込みの後の計 6 回を見込んだ（detail.md 第6.4節）。
- U07 の所見（32 ビットの対象が依存の段で止まる二つの依存）を docs/todo の TODO-263〜265 へ足すことを、取りまとめへ申し送る（u07.md 第7節）。
- doc_default の処置の案は doc-default.md にある。AGENTS.md・07-03・`scripts/check.sh` は直していない。
- 分岐する判断 J-R10a-1〜4 の答えを、R10a の起動の前に得る必要がある（detail.md 第7節）。
- `<tmp>` の下の `target-u07`・`proto/target` は、取りまとめの判断で消してよい。

## 再開1: 独立レビュー RV-R10a-plan への処置

2026-11-09。[RV-R10a-plan](../reviews/RV-R10a-plan.md)（条件付き可。重大1・中9・軽8・情報4）の全所見に処置した。直したのは `r10a/` の下の detail.md・signatures.md・u07.md・doc-default.md と本書だけで、レビューの記録・処理系・Lean・plan.md は変えていない。git の状態を変える操作は行っていない。

### 所見ごとの処置

| 所見 | 処置 | 直した場所と内容 |
|---|---|---|
| 重1 | 直した（指摘は正しい） | `Surface/RangeAliases.lean` の `AliasDecl.expandOpen`・`RangeArgument`・`RangeArguments`・`aliasRangeEnv`・`expandOpen_annotation`・`pathAlias_expandOpen_annotation`、例 `pathAlias.expandOpen [] [] [.rvar 0] = .scoped "Scope.PathIn" .path (.rvar 0)` を読んで確かめた。J-R10a-2 を分岐する判断から外した（detail.md 第7節「外したもの」）。R10a.15（名前解決で `MyPath[R]` を受ける）と R10a.22（`expandOpen` の順と `RangeArguments`、`pathAlias` の例のテスト）に反映。signatures.md 第8節、detail.md 第5.1節、R10a.31 の対応表の Lean の名前に追加。「Lean との食い違い」を一つ（J-R10a-3）に直した。`Aliases.lean` の冒頭の注記の不足は取りまとめへの申し送りとして detail.md 第5.1節に書いた |
| 中1 | 直した | `Ty`（`ITy` を除く）61 箇所・23 ファイルと `ITy` 49 箇所・10 ファイルに分けた。R10a.03 の表を二つに、R10a.04・.06 の触るファイルを分けた。signatures.md 第2節の内訳を数え直した（`typeck` 9、`ir` 7、`types` 2、`external` 2、`builtins`・`bytecode`・`runtime` 各 1） |
| 中2 | 直した | 推論の中の `RefineObligation`（`ITy`）と出力の `RefineOutcome`・`OutCtxEntry`（確定した `Ty`）に分けた。R10a.28 で確定してから写し、型変数が残れば処理系の不具合とした。`Reason` が型を持たないことを `typeck/infer.rs` で確かめた（signatures.md 第0節・第5節） |
| 中3 | 直した。分岐する判断へ足した | `RangeSignature`・`range_signatures`・`call_ranges`・`Ty::indices_valid(range_count)`・`vars_in` の不変条件を棚卸しした（signatures.md 第0節）。不変条件を変える必要があるので J-R10a-5 を足した。推す案は利用者の範囲パラメータを `RangeSignature` に載せる案（`Scheme` を変えない。`Scheme.range_params` と `RangeParamInfo` を除いた）。三つの文書コメントを R10a.07 の触るファイルに挙げた |
| 中4 | 直した | signatures.md の単位の番号を detail.md 第4節の再開1の番号に揃え、未確定の点を signatures.md 第11節の一覧一つにした（残る 10 点、群 A で確かめるのは 3 点） |
| 中5 | 直した | 完了条件を完全名で書き、`cargo test -p benitoite --lib -- --exact <完全名>` の出力の `test result: ok. 1 passed` で確かめる形にした（detail.md 第4.0節）。`typeck/decls.rs`・`solve.rs`・`calls.rs` に `mod tests` が無いことを確かめ、型検査のテストは新しい `src/typeck/tests/refinement.rs`（`typeck::tests::refinement::…`）に置くと決めた。他の段の置き場所も第4.0節に書いた |
| 中6 | 直した | 番号の付け方を Lean の `Tel` の束縛の深さに合わせて書き直し、篩の外（別名の値引数）・篩の中・入れ子の篩・結果型の例の表を添えた（signatures.md 第2.1節）。R10a.20 のテスト三つで確かめる |
| 中7 | 直した | 受理の対照の書き方を detail.md 第6.5節に書いた。J-R10a-1 の案 A に、R10b の完了条件として仮の符号が `diag/codes.rs` と `testdata/` から消えていることを加えた |
| 中8 | 直した | 推す案を採り、`RefinedTy` の欄を非公開にして `Ty::refined` だけで作ると決めた。R10a.04 の完了条件に `grep -rn 'RefinedTy {' src` が 2 行を置いた。`ir/check.rs` は構造の等号のままでよくなった（未確定の #11 を閉じた） |
| 中9 | 直した | R10a の枠を plan のまま（24〜56、中心 40）とし、積上げは情報とした。R50・R60 の増額は台帳と F-REG の記録から導けないので「未確定」とし、R10a〜V10 の和を 444.5 のまま改めない（detail.md 第8.3節）。単位を 30〜60 分を基本に分け直し（22 → 31 単位）、60 分を超えうる .04・.06 に理由（構成子の追加の後に全ての腕が揃うまでコンパイルできない）を書いた |
| 軽1 | 直した | test-audit の四つの問いを SKILL.md の文のまま写し、表の形のテストの名前でもよいと書いた（detail.md 第4.0節） |
| 軽2 | 直した | 実装の規約の要点六つを共通の指示に写し、`unwrap`・`expect`・`as` の差分の grep を作業末に加えた |
| 軽3 | 直した（一部は取りまとめへ） | `syntax/parser/scope.rs`（R10a.11）、`resolve/text.rs`（R10a.13・.15・.16）、`typeck/records.rs`（R10a.24）を触るファイルに足した（いずれも存在を確かめた）。各ファイルの関数を読んで要るかを決めることは、起動の前に取りまとめが行う |
| 軽4 | 直した | `And`・`Or` の連なりはループで下りると signatures.md 第1節・detail.md 第4.0節・R10a.02 に書き、R10a.02 にテスト `long_conjunction_is_walked_without_recursion` を置いた。`refinement-predicate` の測定で確かめる（第6.3節） |
| 軽5 | 直した | `Pred::Member` の確度を未確定へ改め R30 で見直すとした（signatures.md 第11節の 3）。公開の射影の欄の経路は `Term::Field` の入れ子であり measure の入れ子ではないと書き、R10a.17 にテスト `projection_route_is_not_a_nested_measure` を置いた |
| 軽6 | 直した | Flow を Equal へ戻す二箇所が `typeck/solve.rs` の `Solver::solve` の中にあることを読んで確かめ、R10a.25 で変えないと書いた（signatures.md 第5節） |
| 軽7 | 直した | `checked_args` を第6.1節と R10a.26 の完了条件に加えた |
| 軽8 | 直した | u07.md 第6節の文を「数えた 7 つのパスの本番のコードには無い」に改め、数えていないパスと全体の 103 行を書いた |
| 情1 | 反映した | u07.md の「7 つ」を「6 つの機能と既定の集合」に改めた |
| 情2 | 反映した | doc-default.md 第4節 (2) を、食い違いの処置とは別の問いとして示すと書いた |
| 情3 | 反映不要 | 一致の確認であり、直すものは無い |
| 情4 | 反映不要 | 用語集への追加は D10 で行う（レビューの指摘どおり） |

集計: 直した 18（重1・中9・軽8）、反映した情報 2、反映不要の情報 2。直さなかった所見は無い。分岐する判断は J-R10a-2 を外し、J-R10a-5 を足した（J-R10a-1・3・4・5 の四つ）。

### 単位の数と見込みの変化

| 項目 | 前 | 再開1 |
|---|---|---|
| 単位の数 | 22 | 31 |
| 積上げ（能動時間） | 19時間30分〜28時間30分 | 21時間15分〜29時間30分 |
| 60 分を超えうる単位 | 16 | 2（.04・.06。理由を書いた） |
| R10a の見込み | 24〜40（中心 32）へ改める案 | plan のまま 24〜56（中心 40） |
| R10a〜V10 の中心の和 | 459.5 へ改める案 | 444.5 のまま（R50・R60 の増額は未確定） |
| 完全署名 | 新規の型 24・変更 11・関数 14 | 新規の型 24・変更 10・関数とトレイト 18 |
| 未確定の点 | 10（数え方が三通り） | 10（signatures.md 第11節の一覧。群 A で 3 点） |

### 確かめたコマンド

読むだけのコマンドである（ビルドはしていない）。リポジトリの根、又は `crates/benitoite` で実行した。

| コマンド | 結果 |
|---|---|
| `sed -n '1,30p' formal/Benitoite/Release/Refinement/Surface/RangeAliases.lean` と `grep -n 'def \|theorem \|example' …/RangeAliases.lean` | 冒頭の注記、`RangeArgument`・`RangeArguments`・`aliasRangeEnv`・`AliasDecl.expandOpen`・`expandOpen_annotation`・`pathAlias_expandOpen_annotation`・`example` を確かめた |
| `grep -rnE '(^|[^I])Ty::Rigid \{' src \| wc -l` | 61 |
| `grep -rlE '(^|[^I])Ty::Rigid \{' src \| sed -E 's#src/([^/]+)/.*#\1#;s#src/##' \| sort \| uniq -c` | builtins 1・bytecode 1・external 2・ir 7・runtime 1・typeck 9・types 2（23 ファイル） |
| `grep -rnF 'ITy::Rigid' src \| wc -l` | 49 |
| `grep -n 'pub struct TypeckOutput' -B6 src/typeck/mod.rs` | 「表に書く型は型変数を含まない」 |
| `sed -n '620,640p' src/types/mod.rs`、`sed -n '1,45p' src/types/signature.rs`、`grep -rn 'vars_in(' src` | `Ty::indices_valid(range_count)` の注記、`RangeSignature` の欄、`vars_in` の呼び出し 2 箇所 |
| `grep -rln 'range_signatures' src` | 10 ファイル |
| `grep -n 'Flow' src/typeck/solve.rs`、`sed -n '1576,1625p' src/typeck/solve.rs` | Flow を Equal へ戻す二箇所が `Solver::solve` の中にある |
| `ls src/typeck/records.rs src/syntax/parser/scope.rs src/typeck/scope` | 存在する |
| `grep -c 'mod tests' src/typeck/{decls,solve,calls,generate,context}.rs` | いずれも 0 |
| `sed -n '18,27p' .claude/skills/test-audit/SKILL.md` | 作成時の関門の四つの問い |
| `grep -rnE '\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b' src/typeck src/types src/resolve src/syntax src/ir \| grep -v '^\S*:\s*//' \| wc -l` | 103 |
| `grep -n 'J-R10a-2' r10a/*.md`、`grep -n '/Users/\|/private/' r10a/*.md` | J-R10a-2 は「外したもの」の 1 行だけ。手元の絶対パスは 0 件 |

## 再開2: 処置の確認（再開1）の所見への処置

2026-11-09。[RV-R10a-plan](../reviews/RV-R10a-plan.md)「処置の確認（再開1）」の新しい所見（重大1・軽3・情報2）と、一部だった中3・中5に処置した。直したのは detail.md・signatures.md と本書だけである。

| 所見 | 処置 | 直した場所と内容 |
|---|---|---|
| 新重1 | 直した（指摘は正しい） | `TypeckOutput.call_ranges: NodeMap<Vec<scope::Range>>`（`typeck/mod.rs`）、`ir/desugar/exprs.rs` が `ValKind::Builtin { ranges }` へ写す箇所、`vm/dispatch/tasks/io.rs` の `call_ranges`、plan 2026-11-06 の群 K（K.1）と群 D 再開5の記録を確かめた。J-R10a-5 を「開いた範囲の表現と許容の検査をどの段で作るか」に書き直し、案 A（型と IR・許容の検査を R10a、実行を R30。推す）・案 B（全て R10a）・案 C（全て R30、R10a の間は仮の符号で断る。書ける形を狭める案）を見込みと実用への影響つきで並べ、答えを待たずに起動できる単位と待つ単位を分けた（detail.md 第7節）。「実用への影響: 無い」を消した。signatures.md 第4節と第11節の 5 を改めた |
| 中3（一部） | 直した | 新重1 と同じ処置で、推す案の前提の誤りを解いた |
| 中5（一部）・新軽1 | 直した | R10a.04・.05 の触るファイルに `src/types/refine.rs`（`mod tests` だけ）を足した |
| 新軽2 | 直した | R10a.04 の手順に `Ty::refined` の場合分けを Lean の `refineNorm` と照らす表を足し、R10a.05 にテスト `substitution_flattens_nested_refinements` を足した。signatures.md 第2.2節に、`Ty` を作り直す全ての関数が `Ty::refined` を通ることを書いた |
| 新軽3 | 直した | 書き出しと `ir/check.rs` の腕を R10a.04 で最終の形にすると決め、R10a.30 を確かめとテストの単位に改めた |
| 新情1 | 反映した | signatures.md 第2.2節に、値の引数の番号は辞書の引数を含まず、R50 の書き出しで辞書の数だけずらすと書いた（第11節の 1 の確かめに含める） |
| 新情2 | 反映不要 | 問題の指摘ではない |

集計: 直した 6（新重1・中3・中5・新軽1〜3）、反映した情報 1、反映不要の情報 1。

単位の数と見込みの変化: 答えの前は 31 単位・21時間15分〜29時間30分のまま。J-R10a-5 の案 A を選ぶと 3 単位（.27a・.27b・.29a）が加わり 34 単位・23時間45分〜33時間、案 C なら 1 単位が加わる。R10a の枠（24〜56 時間、中心 40）は改めない。R30 に案 A の実行の表現の 6〜12 時間（確かめていない）が加わる見込みを、R30 の詳細化で積み上げる。

確かめたコマンド（読むだけ）: `grep -n 'pub call_ranges' crates/benitoite/src/typeck/mod.rs`、`grep -n 'ranges' crates/benitoite/src/ir/desugar/exprs.rs`、`grep -n 'call_ranges' crates/benitoite/src/vm/dispatch/tasks/io.rs`、`grep -n 'K.1\|再開5' plan.md`。
