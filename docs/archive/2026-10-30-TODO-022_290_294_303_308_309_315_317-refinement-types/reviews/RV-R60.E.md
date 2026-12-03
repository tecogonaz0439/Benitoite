# RV-R60.E R60 の群 E（掃除・期待・対応表・文書）と R60.11b の独立レビュー

2026-11-27。対象は枝 `m014/r60.22` の `fafa1151d9b98e502abc77bb84803f164544196e` までの次の単位である。R60.19（`679fc883c..1b1de054a`）、R60.11b（`3684ff403..ca40388f3`）、R60.20（`ca40388f3..b90592a9a`）は統合の枝 `m014/r60-int` に取り込み済み（`2fe725ea4`）。R60.23（`2fe725ea4..203b2ee76`）、R60.21（`203b2ee76..9be347cc0`）、R60.22（`9be347cc0..fafa1151d`）は未取り込みである。計画の正は [r60/detail.md](../r60/detail.md)・[units.md](../r60/units.md)・[signatures.md](../r60/signatures.md)・[checks.md](../r60/checks.md)・[obligations.md](../r60/obligations.md)、各単位の記録は `r60/<単位>/results.md` である。レビューアは Claude（群のレビュー、J-R60-8）。R60-L.01 は対象外である（群 A のレビューで見た）。リポジトリのコードは変えていない。

所見は重 0・中 4・軽 11・情報 10。cargo・lake は走らせていない。読むだけの台本（期待の起草、R60.21 の自己検査、`formal_plan.py` の純 Python の自己検査の一部、参照の照合）を `git archive` で展開した版で走らせた（「確かめたこと」）。

## 結論

- R60.22 の設計書の反映: 02-10 の `data.scope` の欄・値、W0405・W0406・E0481、篩の判定の注記、06-01 の `contracts`・`proofSteps`・`limits`、`bounds` の Top への写しとまとめ、02-04・01-06 の範囲引数の群は、実装（`diag/data.rs`・`diag/render.rs`・`cli/check_report.rs`・`typeck/scope/warnings.rs`・`resolve/scope.rs` ほか）と一致した。群 A〜D の処置から .22 へ出た申し送りと設計者の答え（`bounds` の原子のまとめ、表示の二つの例外、J-R60-5 の群の分け方、範囲パラメータが一つの別名、`data.scope` の構造と Top、E0519 の主文から理由の名前を外す）は、全て対応する節に書かれている。食い違いは 07-04 の「四理由」の残り（軽-5）、別名の群の条件の書き方（軽-8）、存在しない節を引く既存の参照（軽-4）である。
- R60.19・R60.20: 関数・試験の名前、台本の引数、入力と期待は変わっていない。存在しない節を新しく引く行も無い。ただし、根拠を別の意味の節へ向けた行（中-2）、試験がしていない照合を主張する行（中-3）、設計書の術語・現行の性質・設計者の決定の出どころを作業 ID と見なして消した行（軽-1〜3）がある。
- R60.23: 判定の欄が変わっていないことを、独立に起草し直して確かめた（情報 1）。自己検査の確かめ方は妥当である。
- R60.21: 承認済みの期待の全ての符号を覆い、元の診断 JSON の欠落も拒む。ただし、両側とも生じない組 E0519/`atomicCoverOnly`/必須の判定を `same` に数え、自己検査もそれを要求する（中-1）。
- R60.11b: 比べ方を緩めた箇所は無い。どの読者も同じか強い条件で照合する。
- 未達: 台本の単位（.11b・.20・.21・.23）の作業末の `formal_plan.py --self-test` が、どの記録でも終了 0 に届いていない（中-4）。

## 所見

### 中

**中-1 R60.21 の対応表が、両側とも生じない理由の組を `same` に数える**

- 場所: `crates/benitoite/tests/desugar_export/rejection-reasons.json` の行 `{"rustCode":"E0519","rustReason":"atomicCoverOnly","leanReason":"atomicCoverOnly","relation":"same","rustRole":"required"}`。`r60/r60.21/verify_rejections.py` の `SHARED_SCOPE`（`SCOPE_REASONS - {"undeterminedRange"}`）と `check_mapping` の「`E0519` かつ `SHARED_SCOPE` かつ `required` なら `same` を要求する」分岐。`r60/r60.21/results.md`「拒否の理由の対応」の最初の項目。
- 問題: Rust の `ScopeReason::AtomicCoverOnly` を作るのは効果の被覆の経路だけである（`typeck/solve.rs` 4340 行。役割は `effect`）。Lean の受理の段の `acceptRange`（`formal/Benitoite/Release/Refinement/Surface/ScopeAccept.lean` 64〜66 行）は `notCovered`・`unknownSource`・`budgetExceeded` しか返さない。07-04 も「`acceptRange` が返す理由は `notCovered`・`unknownSource`・`budgetExceeded` である。四理由のうち `atomicCoverOnly` は篩付きの受理が返さない理由」と定める（07-04 の「拒否理由の比較は」で始まる段落）。したがってこの行は、どちらの側でも出ない組を「同じ理由」と記録している。units.md の R60.21 の行の弱め方（対応の無い符号を `same` に数える）の形に当たり、K10 が最終の関係状態で同じ表を照合するときに、出現 0 の `same` が一致の数に混ざる。自己検査はこの行を消すと「Lean の受理の段の対応が無い」で失敗するので、誤りを固定している。
- 修正案: 必須の判定の `atomicCoverOnly` の行を外すか `noLeanCounterpart` にし、`SHARED_SCOPE` を `{"notCovered","unknownSource","budgetExceeded"}` にする（効果の被覆の `EFFECT_SCOPE` は今の三つのまま）。results.md の「`same` は … 四理由に限る」を三理由に直し、`same` の数を 3 にする。

**中-2 R60.19 が、関数値の範囲の具体化の根拠を、その規則を書いていない節へ向けた**

- 場所: `crates/benitoite/src/typeck/scoped_calls.rs` 77・234・2194 行、`scoped_calls_tests.rs` 1968 行、`typeck/tests/refinement.rs` 1715・1774・1801 行（いずれも `1b1de054a` で置き換えた行）。
- 問題: 置き換え前は「設計者の決定 Q3。lean/plan.md 第7.2.1節の `E_Fun`」「units の R10b.19」で、利用者の範囲パラメータを持つ関数を値として使う位置では期待型から範囲を一つに決め、決まらなければ Top で広げずに断る、という決定を引いていた。置き換え後の 02-05「Scope の必須判定の入力」は、射影・拡大の必須判定と `scoped_calls` の型制約の接続を定める節で、この規則も `E_Fun` も書いていない（`E_Fun` が設計書に現れるのは 01-12・02-06・07-04 だけ）。refinement.rs 1774・1801 行の「設計書 02-05「Scope の必須判定の入力」の `E_Fun`」は、節に無い語を節のものとして引く。ID を消した結果、根拠の所在が誤った形で残った（units.md の .19 の弱め方「ID だけを消して根拠を失う」）。
- 修正案: 規則を書いている 01-06「範囲付きの不透明標準型」（「期待がない位置を Top で補わず」の段落）と、R60.22 が足した 02-10「診断の内部の表現」の `undeterminedRange` の段落を引く。`E_Fun` は Lean の規則名として「（Lean の `E_Fun`）」の形で節と分けて書く。

**中-3 R60.19 が、試験がしていない照合を試験がすると書いた**

- 場所: `crates/benitoite/src/prelude/tests.rs` 765 行（`REGISTRATION_ONLY` の前のコメント）。
- 問題: 旧文は「名前の対応・header の信頼・非公開の補助は、RV-R40.B 中-5 で一名ずつ照合した」で、人手のレビューで照合した記録だった。新文は「公開名の対応、署名の信頼条件、非公開の補助は、下の試験で個別に照合する」である。下の試験（2171 行からの照合）は、名前の集合の差が表と一致することと、出典・理由が空でないことだけを確かめ、各行の理由の内容（対応・信頼条件・非公開）は確かめない。読み手は、表の理由の文が機械で守られていると誤解する。
- 修正案: 「表の理由の文は人手で照合した。下の試験は名前の集合の差と空でないことだけを確かめる」のように、何を試験が守るかを書く。照合の出どころを残すなら、改造の文書ではなく、照合の観点を文で書く。

**中-4 台本の単位の作業末の `formal_plan.py --self-test` が終了 0 に届いていない**

- 場所: `r60/r60.11b/results.md` 45 行、`r60/r60.20/results.md` の局所の検査の表、`r60/r60.21/results.md`・`r60/r60.23/results.md` の局所検査の表（いずれも終了 2、`timeout exit lost`）。`2fe725ea4` の合わせた版の work（`r60/results.md` の「R60.11b・.20 の取り込み」の節。policy_selftest が他の実行の systemd の scope を数えて失敗）。
- 問題: checks.md 第1節の W-P と第4節は `formal_plan.py --self-test` の終了 0 を求め、units.md の R60.11b の行も同じ検査を完了の条件に置く。どの記録でも `_test_proof_driver` の打ち切りの対照で止まり、その後に走る `_test_comparison_stops`・`_test_surface_verdicts`・`_test_budget_timeout`（.11b と .20 が変えた）まで通った記録が無い。この三つは、このレビューで純 Python のまま単独に走らせて通ることを確かめた（情報 5）が、`--self-test` 全体の終了 0 の代わりにはならない。
- 修正案: 取りまとめが予定している policy_selftest の直し（自分の起動した scope だけを数える）を取り込んだ後、`--self-test` を `ps` と systemd を使える別機で全体として走らせ、.11b・.20・.21・.23 の W-P を一度で閉じる。結果は集約の results.md に記す。

### 軽

**軽-1 R60.19・R60.20 が「設計者の決定」の出どころを消した**

- 場所: `scripts/check/formal_plan.py` 870 行（`_merge`）と 5245 行（`_collect` の文書文字列）の「（設計者の決定、2026-11-26）」、`tools/skill-eval/harnesses.json` の `_comment` の「設計者の決定（2026-10-08）」「（2026-10-09）」（「既定の評価対象の選定」へ置換）、`crates/benitoite/src/proof/closed.rs` 2364 行の「設計者の決定 2026-10-31」。R60.19 の正規表現の第6行が `設計者の決定` を対象に含めた（.19 と .20 で各 5 行）。
- 問題: 決定の主体と日付は作業 ID ではなく、決めた理由の所在である。設計書がその決定を書いていない箇所（並列のビルドの記録の受け入れ、走らせ直しの `--cause`・`--fix`、評価のハーネスの選定、NaN と符号の違う 0 の例）では、消すと「なぜそうするか」の手がかりが無くなる。「既定の評価対象の選定」は誰が選んだかを言わない言い換えである。
- 修正案: 設計書の節で言える行はその節を引き、言えない行は「（設計者の決定、日付）」を戻す。docs/todo の TODO-317 の検索の形から `設計者の決定` を外すか、除外の規則に「決定の主体と日付は残す」を足す。

**軽-2 現行の性質 P1 を理由とする文を消した**

- 場所: `crates/benitoite/src/typeck/decls.rs`（基準の 3902 行「断る側が P1 を満たす」、434 行の「（P1）」）、`typeck/tests/refine_check.rs`（基準の 7955 行）。
- 問題: R60.19 の記録は「現行の設計書で定める原則 `P1`」を除外したと書くが、この 3 行では P1 を消した。3902・7955 行は、篩の付いた実装の対象を断る理由（断れば処理系の受理が Lean の受理に含まれる）を述べていた文で、新文は理由を持たない。434 行は「設計書 02-05「書く位置の検査」」に替わり、受理の包含の性質ではなく書ける位置の規則を引く。
- 修正案: 「断る側が P1（処理系の受理が Lean の実入口の受理に含まれること。07-04「証明する性質」）を満たす」の形で戻す。

**軽-3 07-04 の術語 A1 を造語に置き換えた**

- 場所: `formal/README.md` 46 行、`crates/benitoite/tests/desugar_export/interval/README.md` 107 行（R60.20）。
- 問題: A1 は 07-04 が「この保証の基準を A1 と呼ぶ」と定めた語で、07-04 は「A1 の信頼の範囲」「A1 の限界」を 7 か所で使う。R60.20 はこれを作業 ID と見て「評価関係で仮定する契約」に替えた。リンク先の 07-04 の節は A1 の語のままなので、読み手は同じ概念と分からない。新しい言い方は用語集にも 07-04 にも無い。
- 修正案: 「A1 の信頼の範囲」「A1 の限界」に戻す。

**軽-4 存在しない節 02-10「純粋な Scope の必須の判定」を引くコメントが残る**

- 場所: `crates/benitoite/tests/refinement_domains.rs` 630 行ほか 13 か所。`crates/benitoite/src/diag/data.rs`（`ScopeReason` の文書コメント）と `diag/scope_json.rs`（host の行のコメント）は R60.11a・R60.BC-fix で足した行である。ほかに `typeck/solve.rs`・`typeck/scoped_calls.rs`・`scoped_calls_tests.rs`・`typeck/text.rs`。
- 問題: 02-10 にこの見出しは過去にも無い（`git log -S` で確かめた）。R60.22 は E0519 の節を書き直したが、この参照の受け口を作らず、参照も直していない。R60.19 の照合は追加した行だけを見たので、既存の切れた参照を拾わない。
- 修正案: 02-10「診断の内部の表現」（必須の判定の理由）か「JSON の形式」（`data.scope`）へ直す。下の情報 4 の表の残りの切れた参照（12 件）も同じ機会に直すか、docs/todo の TODO-317 の続きとして挙げる。

**軽-5 07-04 の拒否理由の段落が `undeterminedRange` を反映していない**

- 場所: `docs/design/07-quality/07-04-formal-semantics.md` の「拒否理由の比較は、必須判定と効果上限を分ける」で始まる段落（「四理由のうち `atomicCoverOnly` は」）。
- 問題: R60（BC-fix）は E0519 の理由に `undeterminedRange` を足し、02-10 の「JSON の形式」は五つの値を挙げる。07-04 の「四理由」は Rust の理由が四つであることを前提にしたままで、R60.21 の対応表が `undeterminedRange` を Lean に対応の無い理由としたことも書いていない（AGENTS のレビューの観点 1、章どうしの整合）。
- 修正案: .22 で「Rust の E0519 の理由のうち `atomicCoverOnly` と、範囲引数を決められない `undeterminedRange` は篩付きの受理が返さない」と直すか、R60.22 の「D10 へ渡す変更点」に足す。

**軽-6 K10 への一覧に、R60.19・.20 が変えた比較の入力側のファイルが名指しされていない**

- 場所: `r60/r60.21/results.md`「K10 へ渡す F-CLOSE の影響段」。
- 問題: R60.19 は標準ライブラリのソース `crates/benitoite/src/prelude/stdlib/Trait.bnt` 128 行のコメントを変えた（R60 で標準のソースを変えたのはこの単位だけ）。行の数は同じだが、以後の宣言のバイト位置が変わる。R60.20 は `tests/desugar_export/interval/range-expectations.json` の `source`、`formal/tests/range-exchange/standard-scope-declarations.json` の `about`、`prepare-range.py` の出力の `status` を変えた。どれも説明の文字列だが、標準の書き出し（`named-programs-stdlib.json` など）や比較の入力の指紋に入るなら、再利用の判定が変わる。一覧は `_TIMEOUTS` の `source` と Lean の変更だけを挙げる。R60.19 の記録の「処理系のコード…は変えていない」も、標準のソースの変更を書いていない。
- 修正案: 一覧の「比較の道具と再利用」の行に四つのファイルを足し、指紋と位置に入るかを K10 の確認事項にする。R60.19 の記録に `Trait.bnt` を一文足す。

**軽-7 作業 ID が試験の型の名前に残る**

- 場所: `crates/benitoite/src/typeck/tests/refine_check.rs` 6874 行の `enum TryO068Expected` と、その使用 34 か所。
- 問題: R60.19 の正規表現は英数字の境界を要求するので、識別子の中の `O068`（義務の番号）を拾わない。detail.md 第7節の 9 は「広い検索で 0」を求める。試験の関数名ではない試験内の型なので、読者を壊さずに直せる。
- 修正案: 意味の名前（例 `TryResultExpected`）にするか、残す理由を R60.19 の除外に書く。試験のターゲット名の `l21_json` も作業 ID に由来する（`--test` の名前なので変えない判断なら、除外に書く）。

**軽-8 別名の範囲引数の群の条件が、実装より広く読める**

- 場所: `docs/design/01-spec/01-06-type-system.md` 269 行、`docs/design/02-impl/02-04-resolver.md`「範囲引数の解決」の 2 段落目（「範囲パラメータだけを持つ型の別名では」）。
- 問題: 実装の `AliasDecl::accepts_scope_group`（`syntax/ast.rs` 275 行）は、型パラメータが全て範囲パラメータで、かつ値パラメータ（`type W[range E: endpoint](n: Integer)` の `n`）を持たないことを要求する。設計書の「範囲パラメータだけを持つ」は、値パラメータを持つ別名にも当てはまると読める。
- 修正案: 「型の角括弧のパラメータが全て範囲パラメータで、値パラメータを持たない別名では」と書く。値パラメータを持つ別名の扱い（群に分けない）も一文足す。

**軽-9 表示の二つの例外が、detail.md 第7節の 8 の例外として記録されていない**

- 場所: `r60/detail.md` 第7節の 8、`r60/results.md`。
- 問題: 設計者の答え（[RV-R60.A の処置](RV-R60.A-handling.md)、情報 1）は「detail.md 第7節の 8 の例外として記録し、.22 で設計書に書く」である。R60.22 は 02-10「型の表示」と 03-06「Refinement」に書いたが、段の完了条件の側の記録はどこにも無い。段末の判定で 8 を満たすかどうかが記録から読めない。
- 修正案: 取りまとめが detail.md 第7節の 8 に例外（Lean の合成表の表示器の固定文 `expected refinement`、実行時の期待型の節の範囲変数 `[_]`）と出どころを足すか、段末の results.md に書く。

**軽-10 03-06 の文に余分な空白がある**

- 場所: `docs/design/03-interop/03-06-stdlib.md` 156 行（「扱わない。 異なる起点の」）。
- 修正案: 句点の後の空白を消す。

**軽-11 R60.21 の対応表を、処理系の試験も比較の台本も読まない場所に置いた**

- 場所: `crates/benitoite/tests/desugar_export/rejection-reasons.json`。読むのは `r60/r60.21/verify_rejections.py` だけである（`git grep` で確かめた）。
- 問題: 置き場所はクレートの試験の資料だが、クレートの試験の持ち主が無い。読む台本は `REPO = HERE.parents[3]` と固定のコミットを使うので、改造のディレクトリを `docs/archive/` へ移すと動かない。K10 は最終の関係状態で同じ表を照合する予定であり（units.md）、そのときの読者が決まっていない。
- 修正案: K10 の照合の入口（`formal_plan.py` か `check_named.py` など）に読ませるか、表を改造のディレクトリに置く。どちらにするかを K10 の申し送りに書く。

### 情報

1. **R60.23 の再現**: `fafa1151d` を `git archive` で展開し、`python3 -B scripts/check/formal_plan.py draft-surface-expectations` を走らせた（442 行、未説明 0）。R50.20c の期待と R60.23 の期待を行ごとに比べ、行の順序・`approval`・判定の欄（`approval`・`evidence` 以外の全欄）の差が 0、`evidence` が違う行が results.md の表の 7 行（パスは同じで大きさと SHA-256 だけが違う）、新しい期待の証拠と起草案の証拠の差が 0（群 E の承認の参照を除く）であることを確かめた。.21・.22 はゴールデンを変えていないので、`2fe725ea4` の状態と同じ結果である。自己検査 `verify_expectations.py` は、起草案の全判定欄、各単位の表と開始版からの差分の両方向、旧値から新値へのつながり、最終値と実ファイルを照合しており、判定の欄の変化を見落とす経路は見つからなかった。見込み（85〜90 行）との差は、群 A の型の表示の変更が既存の `.diag.json` を変えなかったことで説明がつく。
2. **R60.21 の再現**: `verify_rejections.py` の git の呼び出し先だけを手元のリポジトリに替えた写しを展開した版で走らせ、5.6 秒で results.md と同じ出力（各版 443 行・符号 208 種・拒否の結び付け 419 行・未結合 0、対応表 246 行・228 符号、`same` 4・`rustNarrower` 1・`noLeanCounterpart` 241）を得た。元の診断 JSON が見つからない行は `require(k in raw)` で失敗するので、落として数える経路は無い。符号の網羅は、承認済みの期待の両版の符号、元の診断と新しい golden の診断の符号、R60 で変えた符号を合わせた集合で確かめている。
3. **R60.11b の比べ方**: 4 か所とも旧と同じか強い条件である。`test_range_rejections.py` は理由の部分一致を `data.scope.reason` の完全一致に、先行順の番号の正規表現を `definition == "sample"`・`definitionKind` が無いこと・整数の `surfacePreorder` の一致に、`knownUpperBound` の文の解析を `known == [bound]` の構造の一致に替えた。`test_range_sources.py` は、同じ符号の診断の `data.scope.reason` に絞った。`_whole_budget_diagnostic` は文の部分一致を `budget` の同じ項目の `scope: whole` と `resource: operations` に替え、二つが別の項目にある形を拒む負例を足した。
4. **R60.19・.20 の機械的な確かめ**: 関数・`#[test]`・`def`・定理の宣言の行の変更は 0（.11b の新しい補助の関数 5 行を除く）。`NN-NN「見出し」` の形の参照は基準の 3,062 件から 3,325 件に増え、存在しない見出しを引く種類は 12 から 11 に減った（新しい切れは 0）。残る切れ（`crates`・`scripts`・`tools`）は、02-10「純粋な Scope の必須の判定」13（軽-4）、07-04「PathBases の発行」3、01-07「エフェクトの包含」2、01-04「Float32」・02-08「別名の展開」・02-03「式」・02-05「typeck::scoped_calls」・01-12「data の変性」と `tools/syntax-measure/` の 3 が各 1 である。
5. **変えた自己検査の単独の実行**: `formal_plan.py` の `_test_surface_verdicts`・`_test_comparison_stops`・`_test_budget_timeout` を、展開した版で関数ごとに呼び、全て通った（外部の道具を使わない部分）。中-4 の代わりにはならない。
6. **枝の基点**: R60.23 の親は `2fe725ea4` で、取り込みの記録 `de5cae69f` を含まない。`git diff de5cae69f m014/r60.22` では `r60/results.md` の 15 行が消えて見えるが、`m014/r60-int` への三方向の取り込みでは保たれる。取り込みの後に、その節が残ることを確かめるとよい。
7. **実際の C16 との照合**: R60.21 は承認済みの期待の鍵で元の診断へ結び付けた表（`c16-start.jsonl`・`c16-end.jsonl`）を作ったが、R50 の 6 回目の C16（`rust.code`・`location` が null の行）に `--c16 --legacy-null` を走らせてはいない（その出力はリポジトリに無い）。detail.md 第7節の 11 は鍵の表で満たし、実際の C16 との照合は K10 の表の「旧台帳と最終の判定」の行に渡っている。
8. **新しいゴールデン 92 件**: 承認済みの期待と routing の目録に無く、K10 が登録を決める（R60.21 の表の最初の行）。.23 の内訳（check の終了 2 が 74、終了 0 が 12、fmt 6）と .21 の既定の CLI の数（拒否 76、受理 16）は同じ 92 件の別の数え方である。
9. **群 E の short（O122）**: 群 E は製品の検査と実行の経路を変えていない（コメント、試験の文字列、標準のソースのコメント 1 行、文書、改造の文書の台本）。checks.md 第1節のとおり段末の一回で兼ねるなら、その理由を段末の results.md に書く。
10. **R60.22 の作業末の work**: 記録では取りまとめの割り当てで、まだ無い。`typeck/text.rs` のコメントを変えたので、W-D の dry-run で Rust の単位が選ばれることを確かめる。

## 確かめたこと

1. **設計書と実装の照合**（R60.22）: 02-10 の `data.scope` の各欄と値の集合を `diag/data.rs` の列挙と `diag/render.rs` の `append_json_data`・`append_json_ranges` と、範囲の構造を `diag/scope_json.rs` と、06-01 の `contracts`・`proofSteps`・`limits`・`observed`・`origins`・`written` を `cli/check_report.rs`・`cli/tools/test_runner/check_report.rs` と、既定値を `vm/mod.rs`（1GiB）・`external/runtime.rs`（燃料 10,000,000,000、64MiB、256MiB）と照らした。W0405 の対象の入口（`typeck/checked_args.rs` 219 行）、W0406 の除外と二つの注記（`typeck/scope/warnings.rs`）、E0474・E0475・E0481・W0405・W0406 の型板の鍵（`diag/codes.rs`）、`@proofSteps(n)` の上限と接尾辞（`syntax/parser/items.rs`）、篩の `{` の改行の扱い（`syntax/newline.rs`）、反例の 4096 バイトと `Bytes.fromList`（`typeck/text.rs`）、NaN と無限大の表示（`types/mod.rs`）、別名の群の幅（`resolve/scope.rs` の `take_alias_argument`）も一致した。食い違いは軽-8 だけである。
2. **申し送りの照合**: R60.22 の表の 22 行を、群 A〜D の処置の .22 宛ての行（A 情報 1、B 情報 2・7、C 軽-4・情報 2・3・4・6、D 中-1・中-2）と各単位の申し送りに照らした。漏れは見つからなかった。B 情報 7（注記の重なり）は「現行の文言なので直さない」と処置の理由が書かれている。用語の候補（IPv4 射影の IPv6、起点の違いの警告、構成子の判定の関数、葉の問い合わせ）は 00-04 に足さず D10 へ渡しており、detail.md 第2節の D10 の境界に合う。設計書の本文に新しい造語は見つからなかった（R60.20 の軽-3 は別）。
3. **R60.19・.20 の差分の読み**: コメント以外の変更行を全て抜き出して読み、試験のラベルの置き換えが選択の条件（`starts_with("arithmetic result: ")` と `matches!` の三つのラベル）と同じ対応であることを確かめた。引いた節の上位（02-05「Scope の必須判定の入力」12 件、02-09「パスの起点の固定と実行の準備」16 件など）の内容を設計書の本文と照らし、中-2 を見つけた。消した記号のうち設計書に現れるもの（`A1`・`P1`・`D1` など）を数え、軽-2・軽-3 を見つけた。
4. **R60.11b**: 差分の全行を読んだ（情報 3）。
5. **R60.23・R60.21**: 台本を読み、展開した版で走らせた（情報 1・2）。Lean の `ScopeAccept.lean` と Rust の `typeck/solve.rs` で `atomicCoverOnly` を作る経路を探した（中-1）。

## 義務と段の完了条件の対応表（群 E の行）

### 義務（obligations.md）

| 義務 | R60 の部分（群 E） | 満たした証拠 | 欠け・残り |
|---|---|---|---|
| O118 | 期待と位置の作業 ID（.19・.20）、閉じた L 段のコメント（R60-L.01） | r60.19 の検索 745 行 → 0、r60.20 の 458 行 → 0、置き換えの表と分類 | `TryO068Expected`（軽-7）。根拠の誤り・消失（中-2・中-3、軽-1〜3）。R60-L.01 はこのレビューの対象外。D10・V10 の部分は残る |
| O122 | 群 E の取り込みの後の short | — | 製品の経路を変えないので段末で兼ねる理由の記録が要る（情報 9） |
| O117（.11b の部分） | 機械向けの値を保ち、読者の結果が同じ | r60.11b の局所の確認（理由 8・先行順の番号 4・既知の上限 8 が一致）、`test_range_sources.py`・`test_range_rejections.py` の終了 0（合わせた版） | `formal_plan.py --self-test` の終了 0（中-4） |

### 段の完了条件（detail.md 第7節）のうち群 E が受け持つ項目

| 条件 | 受け持ち | 状態 | 欠け |
|---|---|---|---|
| 1（第3.1節の 25 項目）の #19 | .19・.20・R60-L.01 | 閉じた（検索 0） | 中-2・中-3、軽-1〜3・7 |
| 1 の #20・#21 | .21 | 閉じた（対応表・C16 の鍵の表・旧台帳） | 中-1。実際の C16 は K10（情報 7） |
| 1 の #23 | .23 | 閉じた（7 行、判定の欄の差 0、独立に再現） | — |
| 1 の #25 | .22 | 閉じた（設計書 10 章・生成 Skill） | 軽-4・5・8・10。作業末の work は未実施（情報 10） |
| 9（作業 ID の残りが 0） | .19・.20・R60-L.01 | 正規表現では 0 | 識別子の中の `O068`（軽-7） |
| 10（`.diag.json` の新旧の記録と再固定の自己検査） | .23 と各単位 | 満たした。103 記録・86 ファイルの差と各単位の表が両方向で一致 | — |
| 11（C16 の拒否の行の結び付け） | .21 | 鍵の表で満たした | 実際の C16 との照合は K10（情報 7） |
| 12（設計書と生成 Skill） | .22 | `gen_skill` の再実行の一致は .22 の記録による（このレビューでは cargo を走らせていない） | 軽-4・5・8・9・10 |
| 13（K10 への一覧） | .21 | checks.md 第5節の 9 行を全て引き継いだ | 軽-6（入力側のファイル 4 つ）、軽-11（対応表の読者） |
| 14（群ごとの short、段末の stage、段末のレビュー） | 取りまとめ | 群 E の short は対象外の理由が未記録。stage と段末のレビューはこれから | 情報 9、中-4（W-P の自己検査） |
| 8（表示の書式の例外） | 取りまとめ・.22 | 設計書には書いた | detail.md 側の例外の記録が無い（軽-9） |

## 作業の外側の時間

2026-11-27 10:21 〜 10:42 JST（約 21 分）。

## 別機に残したもの

無い。手元の一時の領域（Claude の scratchpad）に `fafa1151d` と `679fc883c` の展開、起草案の出力、R60.21 の自己検査の写し、照合の台本を置いた。リポジトリと作業木は変えていない。
