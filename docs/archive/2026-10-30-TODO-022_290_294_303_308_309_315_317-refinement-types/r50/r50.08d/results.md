# R50.08d の結果

基準 B_WORK は `7b68cbd381cd4bd2668564b26ee2800f71e84d64`、ブランチは `m014/r50.08d` である。設計者の決定 A1（2026-11-22）に従い、処理系の IR が呼び出しの型引数の篩を残すようにした。比較の道具 `desugarDiff` は Lean の脱糖の結果を書き換えずに比べる。担当は Claude（Opus）のサブエージェントである。設計者の指示により、ビルド・試験・測定はすべて別機で走らせた。Rust の試験と測定は別の作業機、Lean のビルドと Lean の道具を呼ぶ試験は推論サーバで走らせた。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/types/mod.rs` | `TypeArg::erase_refinements`・`TypeArgs::erase_refinements` を加えた。型の引数の篩を芯へ落とし、エフェクトの引数は写すだけにする |
| `crates/benitoite/src/ir/desugar.rs` | `State::targs` が型検査の記録した型引数の篩を消さずに返す。組み込みの値の型は芯の引数で代入する |
| `crates/benitoite/src/ir/desugar/exprs.rs` | 直接の名前（関数・操作・組み込み・判定の関数）、構成子の名前と呼び出しの値の型を芯の引数で代入する。レコードの更新の構成子の型引数は、元の値の型検査の型（頂上の篩だけを外した型）から取る |
| `crates/benitoite/src/ir/desugar/dicts.rs` | メソッドの呼び出しの型を芯の引数で代入する |
| `crates/benitoite/src/ir/check.rs` | コア IR の検査器は、呼び出し・構成子・メソッドの型引数を芯で検査する（`instantiate` の入口、辞書の引数の対象、メソッド、構成子の欄の型） |
| `crates/benitoite/src/ir/decision.rs` | 判定の木への変換が、下位 IR へ写すときに型引数と構成子の型引数の篩を消す |
| `crates/benitoite/src/ir/desugar/tests.rs` | `assert_erased` が型引数の位置の篩を許す（効果の引数と、型引数でない全ての型は従来どおり消えていることを確かめる）。試験 `call_type_arguments_keep_refinements_until_lowering` を加えた |
| `crates/benitoite/tests/desugar_export/exchange.rs` | 核の書き出しが IR の型引数を篩付きで書く。篩が局所や呼び出しの引数を読むときは、同じ位置の表層の文脈と呼び出しの閉じ方で書き、ラムダの注釈と同じく表層の番号を核の番号へ移す。表層の文脈を持たない位置で層を落とすと止まる |
| `formal/DesugarDiff/Main.lean` | `eraseCoreTypeArgument` を外し、`encodeV19Core` の引数 `isInstantiation` を除いた |
| `docs/design/02-impl/02-06-ir-and-lowering.md` | 「コア IR」に型引数の篩の決定を加え、ノードの型の表を芯の代入に改めた。「コア IR の検査器」と「下位 IR からコード生成へ渡すもの」に芯で読むことを書いた |
| 本記録 | 結果 |

## 型引数を比較・鍵・辞書の選択に使う箇所

型引数（`TopFn`・`Builtin`・`Op` の `targs`、`Ctor` の `tys`、`MethodCall` の `targs`）を読む箇所を `git grep` で全て調べた。篩を除いた芯で読む必要がある箇所は、全て芯で読むように直した。下位 IR は基準と同じ形（篩なし）になる。

| 段 | 箇所 | 読み方 | 処置 |
|---|---|---|---|
| 脱糖 | `State::targs`（名前の式・レコードの式の型引数） | IR に写す | 篩を残す |
| 脱糖 | 直接の名前・組み込み・構成子・メソッドの値の型（`Scheme::fn_ty().subst`） | 型の代入 | 芯の引数で代入。ノードの型は基準と同じ |
| 脱糖 | レコードの更新の構成子の型引数 | IR に写す | 元の値の型検査の型の引数（篩付き）を写す。表層の書き出しと同じ出どころ |
| 脱糖 | `eq[T]`・`ne[T]`、リストの展開の `List.concatenate`、`try` の `escape` の構成子、`die` の終了の操作 | 式の型から合成 | 変えない（芯）。下の申し送りを参照 |
| 脱糖 | `Refinement.check`（`refinement_check.rs`） | 型検査の表を直接読む | 変更不要（IR の型引数を読まない） |
| コア IR の検査器 | `instantiate`（引数の数・カインド・組み込みの制約・範囲と節のスコープ・添字・代入） | 比較と代入 | 入口で芯へ落とす |
| コア IR の検査器 | 適用の辞書の引数の対象との照合（`dictionary_arguments`） | 比較 | 芯で照合 |
| コア IR の検査器 | メソッドの呼び出し | 比較と代入 | 芯で照合 |
| コア IR の検査器 | 構成子の欄の型と値の型（`field_types`） | 比較と代入 | 芯で求める |
| 判定の木への変換 | `val`・`lower_method` | 下位 IR へ写す | 篩を消す |
| 判定の木への変換 | `match` の列の欄の型（`field_types`） | 代入 | 列の変数の型（芯）を読み、型引数を読まない。変更不要 |
| コード生成 | `plan`・`equality`（`eq[T]` の T による命令の選択） | 比較 | 下位 IR が芯なので変更不要。篩が届くと処理系の不具合を返す既存の検査が残る |
| コード生成 | `builtin_value` の原型の共有の鍵（`depends_on_type_args`） | 鍵 | 下位 IR が芯なので変更不要 |
| 契約の起点の収集 | `required.rs` の `targs`・構成子の `tys` | 篩の項を辿る | 下位 IR が芯なので、基準と同じ起点を集める |
| 参照インタプリタ | `refinterp` | 型引数を読まない | 変更不要 |
| VM・ランタイム | — | 型引数を持たない | 変更不要 |
| 最適化 | — | 初回リリース版は中間表現の最適化を行わない（02-06「最適化」） | 該当なし |
| 交換の書き出し（試験） | 核の `fnRef`・`prim`・`op`・`meth`・`con` の `tys` | 書き出し | 篩付きで書く |

## 完了条件

| 条件 | 結果 |
|---|---|
| 1. 呼び出しの型引数の篩を残し、型引数でない位置の消し方を変えない | 済み。`assert_erased` が全ての脱糖の試験で、型引数でない位置の篩の不在を確かめる。新しい試験が、型引数に篩が残り、値の型が芯で、下位 IR に篩が無いことを確かめる |
| 2. 後の段が同じ実行の結果を出す。読む箇所の表 | 済み（上の表）。下位 IR は基準と同じ形である。lib 全件、ゴールデンテスト、無作為の差分試験（反例0）、実行時の組み込みの試験が通った |
| 3. 書き出しが篩付きの型引数を書き、`eraseCoreTypeArgument` を外す。前回の比較が一致する | 済み。`g3` の `checked-lists/main` を含め、`desugarDiff` が読む全ての corpus で一致した。基準の書き出しを新しい道具で比べると `g3`・`k4` が不一致になり、篩を一件だけ芯に落とした負例も不一致になる |
| 4. 設計書の型引数の篩の記述を直す | 済み（02-06 の三か所）。基準の設計書には「型引数の篩を消す」と明記した文がなく、コードのコメントだけが根拠であった。決定として新たに書いた |
| 5. 性能 | 目立った増加なし（下の「性能」） |

## 局所の検査

`<D>` は推論サーバの写しの `target/desugar-diff/claude-r50`（絶対パス）、`<bin>` は `formal/.lake/build/bin` である。一時の台本（全 corpus への `desugarDiff` の適用、篩の数え上げと負例、時間の計測）は作業木の外へ出して捨てた。本記録には結果だけを残す。

| コマンド | 結果 |
|---|---|
| `remote-lake.sh claude-r50 build`（`formal/`） | 終了0、`Build completed successfully (2594 jobs).`。`declaration uses 'sorry'` は0件。メモリの上限は `lakefile.toml` の `-M 12288` |
| `remote-lake.sh claude-r50 env lean -M 12288 <tmp>/axioms-desugar.lean`（`Main.lean` の写しに `#print axioms` を足した） | 終了0。`encodeV19Core`・`compareCorpus`・`run` はいずれも `[propext, Classical.choice, Quot.sound]` |
| `cargo fmt --all -- --check` | 終了0 |
| `cargo build -p benitoite --all-targets` | 終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0 |
| `cargo test -p benitoite --lib` | 終了0、`2136 passed; 0 failed; 34 ignored`（足した試験を含む）。交換の書き出しを直した後に `--lib ir::` を再実行し、`106 passed; 0 failed` |
| `cargo test -p benitoite --test desugar_export` | 終了0、`84 passed; 0 failed; 2 ignored` |
| `cargo test -p benitoite --test spec_examples` / `golden` / `refinement_domains` / `coverage_export` / `reference_examples` / `runtime_builtins` | いずれも終了0。7・2・79・3（1 ignored）・1・35 件が成功 |
| `cargo test -p benitoite --test random_programs` | 終了101。`programs: 300, counterexamples: 0` で、60秒の予算の検査だけが 76.4〜77.3 秒で失敗した。同じ機械で基準版を交互に二回ずつ走らせると、基準 76.50・76.42 秒、変更後 76.72・76.39 秒であった。作業機の負荷（load average 10〜27、8 コア）による失敗で、変更による増加はない |
| `BENITOITE_DESUGAR_DIFF_DIR=<D> cargo test -p benitoite --test desugar_export -- --nocapture --skip export_interval` | 終了0、`80 passed; 0 failed; 2 ignored; 4 filtered out` |
| 書き出した全ての `*corpus.json` に `<bin>/desugarDiff` を適用（三文書が揃う入力は四引数、ほかは二引数） | 90 件のうち 85 件が終了0・不一致0。`batch3/{b3,blocks,g2,g3,k3,k4,m1,t3}`・`width-smoke`・`at-entry` 37 件・`at-runtime`・`range-sources` 16 件などを含む。残る5件は下記 |
| 同（残る5件） | 区間の交換の3件（`*-interval/interval-manifest-corpus.json`、版1）と `effects-corpus.json` は `desugarDiff` の入力ではない（終了2）。`generated-record-property` は `Person.address` の `definition.header.ret` の不一致1件で、核の型引数でなく見出しの戻り値の差である。三回目の記録の未接続の標準本体の一覧にある |
| 核の型引数の篩の数え上げ（`fnRef`・`prim`・`op`・`meth`・`con` の `tys` の `refined`） | 全 corpus で4件（`batch3/g3` に3件、`batch3/k4` に1件） |
| 負例: `batch3/g3` の処理系の核の篩付きの型引数一件を芯に落として `desugarDiff` | 終了1、`golden/checked-lists: main (fn:50)` の `...app.callee.fnRef.tys[0]` の不一致1件 |
| 基準の書き出し（基準のソースを別の置き場でビルド）を新しい `desugarDiff` で `check_batch3.py` | `g3`・`k4` が `desugarDiff: expected 0, got 1` で失敗した。基準と今回の書き出しの差は、`g3`・`k4` の `corpus.json` の核の型引数の6か所と2か所だけであり、`builtins.json`・`stdlib.json`・網羅性の入力はバイト列が同じである |
| `check_batch3.py --rust-dir <D>/batch3/<群> --report <tmp>` | `blocks` は終了0（`2 inputs, 10 definitions, six entries checked`）。ほかの7群は `surfaceCheck` の未接続の標準本体（`Failure.toResult`・`Log.attribute`・`Result.mapError`・`Scope.checkHost`・`Result.unwrapOr`）と、`k4` の `standard function signature disagrees with its body: Range.checkInteger` で終了1。`desugarDiff` の段は全群で通る。`k4` の `surfaceCheck` の入力は基準と同じバイト列なので、この失敗は本単位の変更に依らない |
| `check_at.py --self-test`・`check_at.py <D>/at-entry`・`check_at.py <D>/at-runtime` | いずれも終了0。`2 accepted, 22 rejected`、`37 inputs, 31 At occurrences matched`、`1 inputs, 1 At occurrences matched` |
| `test_range_sources.py --exports <D>/range-sources --cli target/debug/benitoite --output <tmp>` | 終了1、`surface check mismatches: old-ip, request-errors`。五回目の記録と同じ未接続の標準本体である |
| `runpy` で `test_range_rejections.py` の `run_rejections(<D>/range-sources, <tmp>)` | `status: passed`、`groups: 16`、`definitions: 26`、`nonTopRanges: 56`、`rustRejectsLeanAccepts: 1` |
| `python3 -B formal/tests/test_<群>_exchange.py` | named 13、try 8、batch2 8、batch3 6、batch4 15、batch5 8、extensible 21、width 4、range 9 の計92件がすべて `OK` |
| `python3 -B scripts/check/test_policy.py` | 終了0、`Ran 32 tests`、`OK` |
| `git diff --check` | 終了0 |

指定の差分検査 `git diff 7b68cbd381cd4bd2668564b26ee2800f71e84d64 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` は次の1行である。試験のモジュール（`ir/desugar/tests.rs`。`#![allow(clippy::unwrap_used, ...)]` の下）の中であり、本体の追加はない。

```text
+    let lower = crate::ir::decision::lower_program(&program).unwrap();
```

## 性能

コンパイルの段の所要を、`tools/bench/compare` の codegen の族の short の代表点 `codegen-let-100` と、同じ族の最大の点 `codegen-let-900` で確かめた。入力は同族の生成器で作った。`run` は標準ライブラリを含む全体を型検査・脱糖・判定の木への変換・コード生成してから実行する。`compare/run.py` は git の archive からビルドするため、コミットしていない作業木を状態にできず、別機の写しには `.git` が無い。そこで、基準のソースを `git archive` で取り出して別の置き場で release ビルドし、変更後の release ビルドと同じ入力を交互に20標本ずつ測った（`BENITOITE_DEV_IO_MODE=direct`、出力の照合つき）。

| 点 | 基準の中央値 | 変更後の中央値 | 差 | 比 |
|---|---|---|---|---|
| `codegen-let-100` | 15.0 ms（14.8〜24.1） | 15.1 ms（14.8〜18.5） | +0.0 ms | 1.0026 |
| `codegen-let-900` | 45.3 ms（44.7〜45.7） | 45.3 ms（45.0〜45.7） | +0.0 ms | 1.0007 |

差は退行幅（10% か 2 ms の大きい方）より十分に小さい。作業機の負荷は load average 10〜27（8 コア）で、静かな計算機の条件を満たさない。`codegen-let-100` の最大値のぶれはこの負荷による。CPU プロファイルと段別時間は取っていない。

## test-audit の作成時の関門

| 問い | `call_type_arguments_keep_refinements_until_lowering`（`ir/desugar/tests.rs`）と `assert_erased` の変更 |
|---|---|
| 守る契約 | コア IR の呼び出しの型引数は型検査の篩を残し（A1）、値の型は芯で代入した型であり、独立した検査器を通る。下位 IR には篩が届かない |
| 捕まえる退行 | 脱糖が型引数の篩を再び消す、篩付きの引数で値の型を代入して IR の型に篩を入れる、検査器が篩付きの型引数で誤りを出す、判定の木への変換が篩を下位 IR へ渡す |
| 既存試験で届かない理由 | 既存の `assert_erased` は型引数の篩の不在を要求しており、A1 と逆の契約を固定していた。交換の比較は篩付きの型引数を4件しか含まず、下位 IR とコア IR の検査器を確かめない。`assert_erased` は型引数の位置だけを外し、効果の引数と型引数でない全ての型の検査を残した |
| 差し込み口 | 不要。公開の脱糖・`check_program`・`lower_program` だけを使う |

下位 IR の確認は、利用者の定義 `f` の下位 IR の本体の `Debug` の出力に `Refined(` が無いことで見ている。下位 IR を辿る試験用の走査を新しく作らないためである。同じ形でコア IR の側に `Refined(` があることも確かめ、否定が空の比較で通らないようにした。

交換の書き出しの変更（核の型引数の篩）は、既存の `desugar_export` の比較と Python の比較が守る。新しい試験は加えていない。表層の文脈を持たない位置で篩の層が落ちると、書き出しが `a core type argument refinement must not be dropped` で止まる。

## 編集の範囲の追加

依頼の「やること」が名指しした範囲（脱糖、後の段、交換の書き出し、`formal/DesugarDiff/Main.lean`、設計書 02-06）の中で作業した。判定の木への変換（`ir/decision.rs`）とコア IR の検査器（`ir/check.rs`）は「後の段」として直した。`types/mod.rs` には、三つの段が共有する消去の関数を置いた。判定の中身・主な定理の言明・利用者が書ける形・交換の欄は変えていない。

## 計画からのずれと申し送り

- 脱糖が式の型から合成する型引数（`eq[T]`・`ne[T]` の T、リストの展開の `List.concatenate` の型引数、`try` の `escape` の構成子の型引数、`die` の終了の操作の型引数）は、従来どおり芯で持つ。コードを読んだ限り、Lean の脱糖はこれらの位置でも表層の交換の型を写し、表層の書き出しはそこへ型検査の篩付きの型を書きうる（`binary` の `operand`、`listSpread` の `elem`、`tryResult` の `retArgs`、`tryResultDie` の `ty`）。今回の全 corpus には、これらの位置に篩付きの型が現れる入力が無く、比較は一致した。篩付きの演算子のオペランドや要素型を持つ入力で差が出るかは確かめていない。差が出たら、同じ位置も型検査の型を写すかを判断する必要がある。
- 型検査が記録した型引数は、局所（`TermVar::Local`）や呼び出しの引数（`ArgSlot`）を読む篩を持ちうる。IR はそれをそのまま残す（下位 IR へ移すときに消す）。交換の書き出しは、表層の型引数と同じ規則（Lean の `closeCallResult`・`outerType`）で閉じ、値でない引数や文脈を出た局所を読む層を除く。除いた層は表層の側でも除かれ、Lean の核にも現れない。
- `random_differential` の60秒の予算は、作業機の負荷で基準版でも超える。作業末の work を負荷の低い機械で走らせるか、この失敗を負荷による既知の差として扱うかは、取りまとめの判断に委ねる。
- 未接続の標準本体による失敗（`check_batch3.py` の7群、`test_range_sources.py` の `old-ip`・`request-errors`、`generated-record-property` の見出し）は本単位の範囲の外であり、L.06ad〜ak へ引き渡したままである。`k4` の `Range.checkInteger` の署名と本体の不一致は、基準では `desugarDiff` の段で止まって見えていなかった。入力は基準と同じなので本単位の変更に依らないが、L.06ad〜ak の一覧に入っているかを確かめてほしい。
- 作業末の work、全比較、独立レビューは未実施（取りまとめが行う）。

## 取りまとめの作業末の work（2026-11-22、別機で分けて実行）

基準 `597d2c122`（R50.10 の work の後のコミット。R50-L.06al と本単位をまとめて確かめる）、HEAD `2f303b52892430b80816f1d6f29a6c398a2f1e3e`。手元の機械では走らせず、`work --base 597d2c122` の選ぶ単位を三台の別機へ分けた（振り分けは dry-run の単位の和と一致）。別機 1 では formal_build と統合試験の一部（random_programs を含む）、二回で終了 0、5178 秒。別機 2 では fmt・lint_default・lib_default・source_rules・skill_generated・spec_tally・policy_selftest と統合試験の一部、終了 0、667 秒。別機 3 では 統合試験の残り、終了 0、486 秒。計画からのずれはない。
