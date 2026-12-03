# RV-D10-B: D10 区分 B（見出しの参照の英語版への移行）のレビュー

レビュー担当: Claude（Opus 5.5）。基準 `c673e6e0fc48c30dbbacbf4e659f7518dbcae1c4`、対象 `202d5f9acf3dfa50416bd2fdb52f44ec896f4364`（変更 1,840、追加 7）。読み取りだけで行った（Python の短い台本と git。`check_headings.py`・`spec_coverage.py` は作業木を変えない読み取りとして実行）。cargo と lake は実行していない。

## 判定

**条件付きで取り込んでよい。** 振る舞いの変更は見つからなかった。ゴールデンの位置の更新は全件、入力のコメントの長さの変化だけで説明できる。直書きの見出しも英語版の見出しと一字一句一致する。一方、行をまたぐ参照などの形で日本語の見出しの参照が 62 件以上残っており、新しい検査 `heading_refs` はこれを検出できず、0 件の不一致のまま通る。この二つ（M1・M2）は同じ枝で直してから取り込むことを推す。M3 は後で直す課題として登録すれば足りる。

件数: 重 0、中 3、軽 4、情報 5。

## 観点 1: 振る舞いを変えていないか（問題なし）

- コメントと文字列以外の変更を全件抽出した。Rust はコメントの中 3,752 箇所、文字列の中 24 箇所、コードの扱い 6 箇所（2 箇所は分類の誤検出、4 箇所は rustfmt の折り返し）。Python は docstring 75・コメント 74・コードの扱い 25（`spec_coverage.py` と `test_policy.py` だけ。個別に判定した）。`.bnt`・`.sh`・`.toml` で変わった行は全て `//` か `#` の行。`.lean` の変更は 0 件。
- 文字列の変更（`generate.rs` の `GRAMMAR_HEADING` ほか、`parser/mod.rs` の 6 見出し、`parser/effects.rs`・`skill_docs.rs`・`spec_examples.rs` の見出し、`EXPECTED_FAILURES` の 3 行、`regenerate-reference.py` の固定表のヘッダ）はどれも正当で、英語版の見出しの行と完全に一致し、前方一致で別の見出しに当たる形もない。
- `test_policy.py` のコード側の変更（Sandbox が全章と README を写す、期待する単位に `heading_refs` を加える、新しい試験）は妥当である。

## 観点 2: ゴールデンの期待の位置（問題なし）

- 変えた入力 `.bnt` ごとにバイト単位の差分をとり、元の offset から新しい offset と列を独立に計算した。変わった位置 1,780 件は全て計算と一致し、編集した入力を指しながら変わらなかった位置 46 件も計算上動かないことと一致した。動くべきなのに動いていない位置は 0 件、行番号の変更は 0 件。
- 符号・文・ラベル・`file` などの値の変更は 0 件（差分として出た 9 件は JSON の NaN の比較による誤検出）。更新した期待は 444 ファイル（`.diag.json` 427、`.stdout` 17）で記録と一致する。
- 標準ライブラリを指す期待は変更の位置より前にあり影響しない。変えたファイルの旧の SHA-256 を固定している箇所は、検査が照合しない出どころの記録だけである。

## 観点 3: 置き換えの正しさ

- `heading-replacements.tsv` の 4,616 行は全て、(章, 旧) の鍵が `headings.tsv` にあり置換先も一致し、置換先は英語版の同じ章の見出しとして実在する。鍵の重複 0 件。
- 置換表を基準版へ当てた後に残る差分（27 ファイル）は、記録された個別の処置か対応表にない 16 件に当たり、記録にない変更はない。16 件のうち 15 件の付け替えはどれも妥当で、削除した 1 件（保管した実装プランの節の参照）は規約に合う。別の章の同名の見出しへの付け替えはない。
- 置換表の行番号は基準版のものである（対象版では 4 行がずれる。情報 I4）。

## 観点 4: 新しい検査 `heading_refs`

- `crates`・`formal`・`scripts`・`tools`・`fuzz` の、`NN-NN「…」`（同じ行の連鎖を含む）と行頭の `// spec:` を、英語版の全章と README のコードブロックの外の見出しと照合する。`.lean` は `--include-lean` のときだけ照合し、設計者の決定と合う。`.lean` を除いて 4,999 件中不一致 0 件、`--include-lean` では 5,804 件中 800 件が不一致で、`heading-lean-deferred.tsv` の 800 行と完全に一致した。`check.sh` の分類と `test_policy.py` の対照は足されている。

### M1（中）日本語の見出しの参照が 62 件（43 ファイル）残っている

- `.lean` を除く 5 つの根で、`headings.tsv` の日本語の見出しと一致する `「…」` を探した（凍結した写しの `tools/syntax-measure/variants/V00/` と規則の呼び名の例を除く）。53 行・62 件が旧のまま残り、参照先が失われている。形は四つ。
  1. 章番号が前の行の末尾にある（`（設計書 01-06` で改行し、次の行が `//「…」）`）。例: `typeck/solve.rs:85,1417,4102`、`typeck/effects/handle.rs:681`、`ir/check.rs:1850`、`ir/desugar/effects.rs:324,392`、`typeck/tests/refinement.rs:5523`、`diag/data.rs:11`、`typeck/calls.rs:515,1547`、`typeck/generate.rs:1441`、`proof/decide.rs:9`、`proof/nnf.rs:16`、`proof/search/mod.rs:1038`、`proof/wide.rs:267`、`typeck/refine_query.rs:125`、`resolve/scope.rs:465`、`diag/scope_json.rs:43`、`typeck/context.rs:2849,3610`、`types/mod.rs:2282`、`tests/desugar_export.rs:3090`、`tests/desugar_export/exchange.rs:4800,7292`、`tests/runtime_builtins.rs:1390`、`typeck/tests/refine_check.rs:14125`、`formal/tests/p1_scope.py:83`、`scripts/check-heap.sh:11`。`typeck/tests/refinement.rs:4133` は章番号も誤っている（正しくは 01-06 の `Effect subsumption`）。
  2. 前の行の英語の参照から続く連鎖。例: `cli/tools/args.rs:2`、`cli/tools/args/tests.rs:2`、`cli/tools/formatter/print.rs:2`、`cli/tools/formatter/tests.rs:2`、`cli/tools/skill/mod.rs:2`、`pipeline.rs:2`、`runtime/report.rs:2`、`tests/test_command.rs:2`、`tests/doc_examples/mod.rs:2`、`typeck/tests/refine_check.rs:3`、`tests/refinement_domains.rs:1332`。
  3. 同じ行の `、「…」`・`の「…」`・`および「…」`・`同「…」`・`本章「…」`。例: `cli/tools/formatter/roles/walk.rs:751`、`ir/desugar.rs:83`、`ir/desugar/exprs.rs:950,1317`、`runtime/mod.rs:39`、`syntax/parser/mod.rs:740`、`typeck/solve.rs:1857`、`typeck/tests/refinement.rs:6450`、`cli/tools/test_runner/mod.rs:129`。
  4. 表の欄: `formal/README.md:290`。
- ほかに、見出しの途中で改行した引用が 2 件ある（`proof/search/atoms.rs:1-2`、`typeck/tests/refine_query.rs:2-3`）。数えると 64 件になる。
- 修正案: 64 件を英語版の見出しへ直す（置換先は `headings.tsv` で全件決まる。4133 行目は章番号も 01-06 に直す）。B-category.md の「鍵に当たらなかった参照」に、この形の件数と処置を加える。

### M2（中）`heading_refs` が M1 の形を通してしまう

- `REFERENCE` は章番号と `「` が同じ行で隣り合う形だけを拾う。参照の総数が 0 でも成功する。`design_headings` が集める見出しの水準と README の章の見出しは照合に使われていない。
- 修正案: (a) コメントの前置きを除いて行を連結してから照合し、章番号と `「` の間の空白・改行・`の` も許す。(b) 章番号を伴わない `「…」` は、日本語版の見出しのうち英語版にない字句と一致したら報告する。(c) 参照の数の下限を設けるか、0 件なら失敗させる。(d) 自己検査に、行をまたぐ形と `同「…」` の対照を加える。

### M3（中）検査方針の正である 07-03 と、検査の単位の一覧が食い違う

- 英語版 07-03 の 382・384 行目の `work`・`change` の単位の列挙と、365 行目からの単位の表に `heading_refs` がない（設計書の本文を変えないという今回の決定による）。AGENTS.md は「検査方針の正は 07-03」とし、`docs/workflow` は `check.sh`・07-03 と同じ変更で保守すると定める。
- 修正案: D10 の枝を取り込むときに 07-03 の表へ `heading_refs` を加えることを登録し、B-category.md にもその旨を書く。

## 観点 5: Skill の再生成と spec_coverage（問題なし）

- `crates/benitoite/skill/` の差分は 0 件。`spec_coverage.py` は基準版で `ERROR` 935 件・終了 1、対象版で 0 件・終了 0。参照のない仕様の節は 210 件から 108 件に減った。

## 観点 6: 記録

- 置換表の 4,616 行（コメント 3,595、印 1,021）、ファイル数 1,391、未対応 16 件、Lean の保留 800 件（759 と 41）、ゴールデン 444 ファイルは全て実物と一致する。追加した文書・表・道具に、手元の絶対パス・`work/`・`private/`・`reference/`・docs/todo へのリンクはない。

### L1（軽）`spec_coverage.py` に、見出しの移行と関係のない振る舞いの変更が二つある

1. `TRAILING_ADR_NOTE` を新設し、完了条件の末尾の `(ADR nnnn, …)` を比較から外した（英語版の 00-03 と `INDEX.md` に ADR の注記はないので、今回の移行には不要。照合を緩める方向の変更）。
2. 自己検査の一時ディレクトリを道具のディレクトリから OS の既定の場所へ移した。
- 修正案: 理由を B-category.md に書く。不要なら 1 を戻す。

### L2（軽）`check_headings.py` の `IGNORED_DIRS` に `.git` がない（`git ls-files` を通すので実害はない）。M2 と同時に直す。

### L3（軽）syntax-measure の凍結した写しの見出しを英語に変えた

- `tools/syntax-measure/bntmeasure/syntax_engine.py` の 6・7 行目と `variants.py` の 5 行目は、写しの日本語の見出しを指している。日本語の見出しに戻すか併記する。

### L4（軽）記録の数の範囲が書かれていない

- 「未対応が 0 件」は道具の正規表現が拾える範囲の数であり、置換表の行番号は基準版のものである。一文ずつ加える。

## 情報

- I1: 基準版では設計書がすでに英語で、コードの見出しは日本語のままだったため、パーサの試験・`skill_docs.rs`・`spec_examples.rs`・Skill の生成器・spec_coverage は見出しを見つけられない状態だった。今回の変更はこれを解消する。
- I2: `generate.rs` の単体試験の入力の英語化は、試験の入力の中だけで閉じており記録にもある。
- I3: `check.sh` は `formal/*.lean` を変えたときも `heading_refs` を選ぶが検査は `.lean` を飛ばす。実害はない。
- I4: 置換表の行番号は基準版のものである。
- I5: `INDEX.md` は最小実行版の節を日本語、初回リリース版の節を英語とする混在の形になった（最小実行版の表は変えない方針による）。
