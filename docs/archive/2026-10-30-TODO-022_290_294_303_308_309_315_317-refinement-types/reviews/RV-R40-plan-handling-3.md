# RV-R40-plan-3 の処置

2026-11-19。[RV-R40-plan-3](RV-R40-plan-3.md)（ChatGPT Pro、三回目、不可。重は所見1）の全所見を受けて、R40 の詳細の下書きを直した（再開3）。作業ディレクトリは `<repo>`（ブランチ `m014/r40-plan`、基準 `4dd1aebfbdab91ca438b925dedb2de15ea3b8b5d`）。処理系・形式化・設計書・plan と前回までの処置の文書を変えず、git の書き込み操作と Lean・処理系のビルドもしていない。detail.md と units.md が 100 KB に近づいたので、detail.md の第10節を [r40/judgments.md](../r40/judgments.md)、units.md の群 L を [r40/units-lean.md](../r40/units-lean.md) へ分けた。

所見の事実の主張は、レビューが挙げたファイルと行を読み直して確かめた。`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/`、`tests/` は `crates/benitoite/tests/` を指す。

## 要約

| 所見 | 重さ | 処置 | 主に直した節 |
|---|---|---|---|
| 1 | 重 | 受ける | 群 X の範囲を定め直した（units 群 X、judgments J-R40-15、detail 第3.2節・第4節・第7.1節・第7.2節）。篩の現れる出力の位置を列挙し、R40.35 を .35a〜.35c に分け、R40.14 ほか標準を精密にする単位の完了条件に既存の交換試験を名指しした。Lean は R40-L.11c を足した |
| 2 | 中 | 受ける | units-lean R40-L.11b を、復号から実入口の受理・拒否までの一続きの完了条件にした |
| 3 | 中 | 受ける | reach.py の表を「字面による参照候補の棚卸し」に位置づけ直し、上への近似の主張を外した。入力源の種類と出力の位置を数える台本 positions.py を足した（results 第10.1節） |
| 4 | 中 | 受ける。さらに全ての Lean の単位を突き合わせた | units-lean R40-L.12a・.12b と、参照先を切り替える全ての単位の触るファイル |
| 5 | 軽 | 受ける | R40.03 の取り込みを「.06b と .35a〜.35c の後」に統一した（units 共通の指示14・R40.03・R40.06b、detail 第6.2節、obligations 申し送り1） |
| 6 | 情報 | 受ける | results の ids.py の説明を限定し、起動単位と証拠の保存先を分割後の完全な ID に直した（obligations O080 ほか） |

反論した所見は無い。

## 所見1【重】標準の型の変更が利用者の型へ波及する経路

- **確かめた事実**: `tests/desugar_export/batch3.rs:212` の `export_batch4_checked_lists` は `batch4/checked-lists.bnt` を書き出す。この入力の21行目 `nonempty` の結果、25行目 `mapped` の引数と結果、29行目 `nonemptySummary` の引数が `NonEmptyList.NonEmptyList[Integer]` を持つ。交換の書き出しは、利用者の定義の header を `decl_types` の Scheme から出し（`exchange.rs:2769`）、式の型を `expr_types` から出す（`expression_ty`・`node_ty`・`annotation`。`exchange.rs:1008`〜`1045`。`node_ty` の呼び出しは12か所で、let の束縛・match の照合の値・return と match の注釈・リストの型などに当たる）。型引数は `type_args` から出す（`targs`、`exchange.rs:1085`）。篩型は `Surface::ty`（961行）で版の外になり、利用者の定義は `outOfScope` になる（2832・2840行）。名前を持つ固定の入力は全ての定義が `inScope` であることを要求する。レビューの読みのとおりである。
- **追加で確かめた事実**: R40 の精密な結果の型は、別名の展開に限らず、精密にする標準の関数の呼び出しの式の型（`expr_types`）にも現れる。通常の交換試験の入力では、`batch3/range.bnt` と `interval/` の8入力が Range の射影を、`named.rs` が `List.map` を、生成器の入力（`tests/random_programs/generator.rs` の `generate_formal`）が `List.length`・`List.map` を、derive の例が `Map.fromList`・`Property.integer` を呼ぶ（results 第10.1節）。区間の書き出し（`export_interval_identity`・`export_interval_manifest`）も同じ `Surface` の型の出力を通る（`record_origins` の印）。
- **処置**: 受ける。群 X の範囲を「R40 による標準の型・契約の変更によって、既存の交換の入力の署名・局所の型（式の型）・型引数・区間の材料に現れる篩を扱う」と定め直した。実装の形は、`Surface::ty` が全ての型の位置で `Ty::Refined` を篩型の行として出す一様な形とし、R50 に残すもの（record の欄の篩の取り出しの定義〔`getter_definition` の停止〕と data の宣言の record 全体の篩、`Refinement.check` の値〔`RefineCheck`〕、依存する関数の型、外部の宣言、全 corpus の書き出しと全比較）を群 X の依頼文に名指しした。R40.35 を、.35a（標準の宣言の header と組込みの表）、.35b（利用者の header・式の型・型引数・区間の材料。`export_rejects_refined_type` は利用者が篩型を書いた入力を受ける試験へ置き換え、R50 に残す三つの形の拒否の試験は保つ）、.35c（既存の通常の交換試験の入力に、R40 の標準の変更を試験用の写しで先に当てて、出力が版の内に留まることの確認）に分けた。R40.14 の完了条件に `batch3::export_batch4_checked_lists` を名指しし、標準の署名を精密にする各単位に、影響する既存の交換試験を名指しした（units の各単位と checks 第1節）。Lean は、利用者の位置の篩型を持つ入力が実入口まで通ることの局所確認 R40-L.11c を足した。篩を消す・入力を単純にする・試験を外す案は置いていない。

## 所見2【中】L.11b の完了条件

- **確かめた事実**: `formal/SurfaceCheck/Main.lean:85` は `prepare input b s operators` の後、86行で `outside` が空であることを、87行で構成子・record・実装名の表の検査を要求し、93行の `timedCheck prepared.input prepared.accept prepared.materials` が40行の `checkProgramAccepted` を呼ぶ。`formal/Benitoite/Exchange/BuiltinAgreement.lean:167` の `standardCheck` は primitive の署名を比べ、通常の標準関数の header は `Exchange/CheckInput.lean:393` で `trustedFuns` に変わる。レビューの読みのとおりである。
- **処置**: 受ける。R40-L.11b の完了条件を、(1) R40.34・.35a が出す JSON と同じ入力の復号、(2) `CheckInput.prepare` の成功、(3) `outside` が空で構成子・record・実装名の検査の成功、(4) その `Prepared` の `input`・`accept`・`materials.program` を `checkProgramAccepted` へ渡す、(5) 新しい契約を使うプログラムの受理と契約を越える主張の拒否、の一続きにした。代表は通常の標準関数（`List.map` の精密な header → `trustedFuns`）と精密な組込み（`List.head`）の二つとし、通常の標準関数の変換後の header と合成表の宣言の対応の局所例を別に置いた。述語を一つ変えた入力の署名の不一致の負例は、交換表の一致の負例として残し、過剰な主張の拒否とは別の行にした。利用者の位置は R40-L.11c で同じ一続きを確かめる。

## 所見3【中】reach.py の位置づけ

- **確かめた事実**: `tests/desugar_export.rs` の通常の試験 `export_interval_manifest` は `interval::export_interval_manifest` を呼び、`tests/desugar_export/interval.rs:51` が `generator::generate_formal(seed)` の生成ソースを書き出す。生成器 `tests/random_programs/generator.rs` は reach.py の検索集合の外にあり、1610・1611・1619・1620行の型板に `List.length(rest)` がある。batch3 の `include_str!` は `testdata/traits/monad2-*.bnt` などの検索集合の外のファイルも読む。レビューの読みのとおりである。
- **処置**: 受ける。detail 第7.1節と results 第8.1節の表を「字面による参照候補の棚卸し」と位置づけ直し、上への近似の主張を外した。台本 [r40/plan-scripts/positions.py](../r40/plan-scripts/positions.py) を足し、通常の交換試験の入力源を、直接の文字列（.rs の中のソース、20）、同梱のファイル（139）、`include_str!` で読む同梱の外のファイル（5。どれも R40 が変える型・関数を使わない）、パスで読むファイル（4）、生成器の型板（1）に分けて列挙し、R40 が変える標準の型（利用者の header の NonEmptyList）と関数の呼び出し（式の型・型引数の候補）を数えた（results 第10.1節）。型検査の後に出力される型の位置は、交換の書き出しのソースを読んで分類した（detail 第7.2節）。実際の到達は R40.35c の試験で確かめる。

## 所見4【中】L.12b の触るファイル

- **確かめた事実**: `L/StandardModelCollectionRows.lean:266` に `case p309 => exact PureRow.string .p309 .fromCharacters rfl rfl rfl` がある。さらに `L/StandardModelCollectionInputs.lean:733`（`PureRow.Satisfiable.string`）、`L/StandardModelScoped.lean`、`L/SurfaceStandardSupport.lean` にも p309 の行ごとの場合がある。参照先を切り替える他の行（p262・p261・p263・p256・p265・p125・p135・p129・p295・p298・p276・p275・p274・p273・p278・p291・p284・p290・p293・p289・p286）も、同じ4ファイルに行ごとの場合を持つ（`grep -l "case pNNN =>"`）。本体の行（b016・b020・b025・b032・b017）の場合は `L/StandardModelDeclarations.lean`・`StandardModelProgram.lean`・`StandardModelWellFormed.lean` にある。
- **処置**: 受ける。R40-L.12a を下層の署名と応答の定理の準備まで、R40-L.12b を provider・signature の切り替え・行ごとの場合の4ファイルの接続・実表と実入口の局所例までにし、L.12b の見込みを 60〜90 分にした。参照先を切り替える全ての Lean の単位（.03a、.03b2・.04x2・.05x2・.06x2、.12b）の触るファイルに4ファイルを、本体の参照先を切り替える単位（.01b・.02a・.02b1）の触るファイルに3ファイルを足し、units-lean の冒頭に「行ごとの場合を持つファイル」の表を置いた。

## 所見5【軽】R40.03 の取り込みの時期

- **処置**: 受ける。R40.03 の取り込みを「R40.06b と R40.35a〜.35c の取り込みの後」に統一した。R40.06b の先行の検査で R40.03 の標準の宣言を試験用に使うこと（作業木へ写して在庫の試験を走らせる）と、R40.03 のコミットを計画の枝へ取り込むことを別の行為として書き分けた（units R40.03・R40.06b・共通の指示14、detail 第6.2節の並行の表、obligations の申し送り1）。

## 所見6【情報】ids.py の範囲

- **処置**: 受ける。results 第8.3節と第10.3節の説明を「`R40…` で始まる表記と、それに直接続く `・.nn`・`、.nn` についての ID の存在照合」に限定し、独立した `.nn`・範囲の末尾・証拠の保存先・依存の向きは検査しないと書いた。obligations の O080（`Lean .01a〜.02b`、保存先 `r40-l.02b/`）など、起動単位と証拠の保存先を分割後の完全な ID に直した。

## 見込み

群 X の広がり（.35 を三つに分けた分と .35b・.35c）、R40-L.11c、R40-L.12b の接続、参照先を切り替える Lean の単位の触るファイルの追加を入れて、detail 第11節を積み上げ直した。必ず行う分は 43時間15分〜71時間、推す案の組合せは 56時間30分〜93時間15分（R40-L.08c を含めると上端 95時間15分）である。
