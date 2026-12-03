# RV-D10-EN.05 のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 枝 `m014/d10-en` の `b23685436c787d5ab1123da7da548fa57fda5337`（D10-EN.05: 用語の照合の台本 `d10/en/tools/check_terms.py` と修正案 8.4 の項目 7・8、RV-D10-EN.04 の処置と照合による 11 か所の直し、B05 の `d10/en/parts/01-12.part1.md` と `d10/en/batches/B05.md`）
- 基準: `30ff9c87c`（前回のレビューを記録したコミット）。原文は `892867ded` の日本語の章。
- 方法: 読むだけ（`git show/diff/hash-object/rev-parse`、一時の写しでの Python の照合、`python3 -I check_terms.py --self-test` と B01〜B05 への照合）。cargo・lake は走らせていない。レビューは一度だけとした。
- 英訳の確かめ方: `01-12` の L1〜L1434 は、元と英語版の行の数が一致する（1,434 行）。コードのブロックの外で元と違う全ての行を、元と英語版の対にして先頭から末尾まで読んだ。抜き取りではない。規則・数式・Lean のブロックで変わった 125 行は全て読み、機械でも照合した（中2）。決定の印・規範の語・バッククォートの要素・診断の符号・数値も行ごとに照合した。

## 確かめたこと

- B05 の英訳の意味: 規則（V-*・C-*・E-*・P-*・K-*・D-*）の前提と結論、「〜のとき」「〜に限り」「ちょうど一つ」「どの〜も」の量化、`Covers` と構造上の包含の区別、節の添字 S の選び方（`Eff.clauseRange`・`ClauseIxOk`）、`BuiltinOnly`、範囲の具体化（`Ty.instR`・`Ty.instTarget`）、Fail の捕捉（`E_OpFail`・`K_Handle_Fail`）、区間解析の二命題（`NormalSoundness`・`WarningSoundness`）の量化と結論は、どれも元の意味のとおりである。保証を強めた・弱めた箇所はない。Lean の名前は全て元のまま残り、`formal/` の `Clauses` の構成子の一つ（`cons`）を「Constructor of Clauses」と単数で書いたことも Lean の定義と合う。
- 決定の印: 130 個（【決定】【方針】「理由:」）が行ごとに同順で `[Decision]`・`[Provisional]`・`Rationale:` に対応する。大文字の `MUST`・`SHALL`・`MAY` と `should` はない。「なければならない」「てはならない」「てよい」は `must`・`must not`・`may` に対応する。「求める」「に限る」を `must` と訳した行（L124・L190・L587・L597・L600・L607・L953）は、規則の前提の記述であり許容範囲と判断する。
- バッククォートの要素・診断の符号・数値: 元の行の要素が英語版の同じ行から落ちた箇所は 16 行あるが、13 行は同じ要素の重複の統合（`handle` を二度書いたものを一度にしたなど）か、隣の要素との結合（`valContent(O) = T` など）で、落ちではない。残りの 3 行は軽3 に挙げる。E0439・W0401・W0402・W0404 と数値の落ちはない。
- リンク: 相対リンクは全て解決し、既訳の章へのアンカーも解決する。07-04 への暫定のアンカー 4 種は B05.md 3.4 のとおりである。
- 規約: 対象のファイルに、手元の絶対パス、`work/`・`private/` への参照、docs/todo へのリンクはない。
- RV-D10-EN.04 の処置:
  - 中1 の五語は、01-02・01-03・01-04・01-06・01-07・01-09 の指摘の全箇所で用語集の英語に直った。01-03 L299 のアンカーは `#settings-file-checking` になり、B16 への申し送りが処置の記録にある。
  - 軽1〜軽3 は、修正案どおりか、修正案と同じ意味の形に直った。01-06 L500 は元の「多相な型を持ち、エフェクト変数を持ってよい」に合わせ、`have polymorphic types and may have effect variables` とした点も正しい。01-06 L325 の `(the subsequent statements are never executed)` は元の「後の文は実行されない」に当たる。
  - 照合で直した英語版の 6 か所と日本語版の 5 か所は、元を読んで確かめた。01-03 L281 の `there is no settings-file mechanism to specify the root directory` は元の「根のディレクトリを設定ファイルで指定する仕組みは設けない」に合い、直す前の `option to override` より正しい。
  - 日本語版の変更は、注記の追加・削除と訳の元の blob だけで、本文は変わっていない。
  - 訳の元: 日本語版 16 ファイルの先頭の blob SHA-1 は、全て対象版の英語版の `git hash-object` と `git rev-parse HEAD:<path>` に一致する。B02.md・B03.md・B04.md の表の blob も、対象版の英語版と一致する。
- 台本の自己検査: `--self-test` は 4 ケースとも通る。ケース 1 は RV-D10-EN.04 の五語と `builtin` の綴りの誤りを検出し、ケース 2 は複数形・活用・ハイフンを許し、ケース 3 は日本語版の注記の付け違いを検出し、ケース 4 はコードのブロックを飛ばす。検出すべきものを検出し、許すべきものを許すことを確かめている点で、意味のある自己検査である。照合を B01〜B04 の 16 ファイルと B05 に走らせた件数（604＋171 件、B05 の 189 件）は、処置の記録と B05.md に一致する。

## 所見の件数

重 0、中 2、軽 5、情報 3。

## 中

### 中1: 用語集（00-04）の照合の検出を一括で「妥当」とし、日本語版の注記の付け違いが残った

- 場所: 日本語版 `00-04-glossary.md` L245 の「型の整形式」の行の「内部の潜在効果の正規形（canonical form）」「型全体の正規形（canonical form）」（2 か所）、L247 の `ValueMeaning` の行の「正規形（canonical form）の値の形」。
- 問題: 英語版の同じ行（L243・L245）は `normal form of inner latent effects`・`whole-type normality`・`normal-form value shapes` であり、用語集でも「型の正規形」は `normal form`、`canonical form` はフォーマッタの正規形である。RV-D10-EN.04 軽4 で直した 01-06 L87 と同じ付け違いである。照合の Check 2 はこの 3 か所を検出していたが、処置の記録 2.2 の 5 は、00-04 の Check 1 の 48 件と Check 2 の 34 件を「表の構造による」と一括で妥当とした。00-04 の 34 件から 12 件を読んだところ、上の 3 か所のほか、英語版の定義の欄が元の内容を落とした行もあった（軽5）。
- 根拠: 修正案 8.4 の項目 8（無い行はすべて確認し、誤りを直すか、直さない理由を記録する）。用語集は術語の英語の正であり、ほかの章の照合の基準になる。
- 修正案:
  1. 日本語版 00-04 L245 の 2 か所と L247 の注記を `（normal form）` に直す。
  2. 00-04 の Check 1 の `term` 48 件と Check 2 の 34 件を一件ずつ読み、直すか、件ごとの理由を記録する。一括の理由で閉じない。

### 中2: 規則・数式のブロックで、日本語の箇所の外の空白を変えた

- 場所: `01-12.part1.md` のブロックの変わった 125 行のうち、少なくとも 43 行。例えば #1 の L57（`型          A` → `Type        A`。空白 10 個を 8 個にした）、#6 の L306〜L309、#15 の L813・L826・L829、#23 の L1102。#6 の L309（`                | guard(V, ā, i, N)`）は日本語を含まない行だが、先頭の空白を一つ増やした。
- 問題: 修正案の決定 5 と 3.2 は、ブロックの中の日本語以外（記号・識別子・式・空白・行の数と順）を元とバイトで一致させるとしている。担当は、全角の文字と英語の幅の違いを埋めて列を揃えるために空白を足し引きした。意味は変わらず、記号の順も保たれているが、決定の文言とは違う。また B05.md 3.1 は「記号差分 0 件」と書き、空白を変えたことを記録していない。規則名・演算子・識別子の順は、英語の語順に合わせて「のとき」の位置を動かした 33 行を除き、全て元と同じである。
- 根拠: 修正案 第 0 節の決定 5（設計者の決定。問い直さない事項）。B06〜B08 には規則のブロックがさらに多い。
- 修正案: 設計者に次のどちらにするかを尋ね、B06 の前に決める。推す案は 1 である。
  1. 列を揃えるための空白の調整を、日本語を訳した行と、同じブロックの中でその列に揃える行に限って認め、変えた行を回の記録に一覧する（今回の 43 行を含む）。理由: 元の空白のままでは英語版の列が揃わず、規則が読みにくくなる。
  2. 決定 5 の文言どおり、空白を元のバイトに戻す。

## 軽

### 軽1: 原文に無い語の追加と、原文の食い違いの無記録の訂正

- `01-12.part1.md` L528 と L1114: 「内側から数えた番号」「番号で表す形式化」を `de Bruijn indices`・`de Bruijn formalization` と訳した。元のこの 2 行には de Bruijn の語がない（L1185・L1209 は元にある）。
- L1070: 元は「値に操作と継続の場所を、計算に `handle` と `resume` を、継続に `handle` の枠と `drop` の枠を加える」で、英語版の `and continuations to the store` は元にない。
- L834: `(which diverge under E-Super instead of getting stuck)` の `instead of getting stuck` は元にない。L1400 の `so bindings, wildcards, and guards are handled ...` は、元の独立した二文を因果の `so` でつないだ。
- L651: 元は「後述の「型の情報を付けた表層の構文と型付け」」だが、その節は L524 にあり前にある。英語版は `above` と直して訳した。元の誤りを直したことになるが、B05.md 4 に記録がない。
- 根拠: 修正案 1.1（原文にない限定語を補わない）、決定 10（原文の食い違いは元の意味のまま訳して記録する）。B05.md 2 は「書き足した・書き換えた文: 0 件」としている。
- 修正案: L528・L1114 は `indices counted from the inside out`・`In the index-based formalization` とする。L1070 の `and continuations to the store` と L834 の `instead of getting stuck` を削り、L1400 は二文に戻す。L651 は `below` に戻して B05.md 4 に食い違いとして加えるか、`above` のまま「直した食い違い」として記録する（設計者に判断を仰ぐ）。

### 軽2: 意味のずれと読み違えやすい訳

- L343: `quantify over admissible range lists R̄ and type arguments and results with s.inst R̄` は、`type arguments` が術語（型引数）として読め、「型引数についても量化する」と読める。元は「許容される範囲の列について量化し、引数と結果を s.inst R̄ で型付ける」である。修正案: `quantify over admissible range lists R̄ and type the arguments and results with s.inst R̄`。
- L345: `permitted by the same-named effect atom in the end effect` は、何と同じ名前かが落ちた。元は「事象の操作のエフェクトの名前の原子が末尾のエフェクトの中で許す」である。修正案: `permitted by an atom in the end effect named by the effect of the event's operation`。
- L518・L587・L588・L593・L609 の `does not terminate`・`non-terminating` は「必ず抜けない（必ず抜ける文でない）」の意味で、01-06「Terminating statements」の用語に合う。一方、同じ章の L373 は「停止しない」を `Does not terminate` と訳しており、L518 の「本体のブロックが必ず抜けない関数」は「停止しない関数」とも読める。修正案: L518 を `A function whose body block is not a terminating statement`、L587 を `must not be terminating statements` のように、術語の形で書く。
- L1132 の理由の「成り立つ必要がある」を `must still be preserved` と訳した。修正案 1.1 の表は「〜する必要がある」に `must` を使わないとする。修正案: `still needs to be preserved`。

### 軽3: 本文のコードの要素の日本語を英訳したことの無記録

- L752 の `%Format.<基本型名>` を `%Format.<BasicTypeName>`、L1150 の `[制約なしのT] ++ C` を `[unconstrained T] ++ C`、L1191 の `instantiate ((辞書 ++ 値) ++ [κ])` を `instantiate ((dicts ++ vals) ++ [κ])` とした。
- 問題: 修正案 3.1 は表と本文の中のコードの要素を変えないとし、決定 5 が英訳を認めるのはブロックの中の日本語である。三つとも日本語のメタ変数なので英訳は妥当と考えるが、B05.md 3.1 は「バッククォート内 ASCII 識別子 1,207 件すべて欠落 0 件」とだけ書き、変えた要素を記録していない。前回は 01-04 L277 の日本語の文字をそのまま残した。
- 修正案: 本文のコードの要素の中の日本語のメタ変数を英訳してよいかを、修正案 3.1 に一文で定め（推す案は「英訳し、回の記録に一覧する」）、この 3 か所を B05.md に記録する。

### 軽4: 章をまたぐ節名の引用の誤りと、後の回への申し送りの不足

- 英語版の他章の見出しと合わない引用: L578 と L596 の `"Expression and statement types"`（01-06 の見出しは `Types of expressions and statements`）、L1003 の `"Release failures"`（01-10 の見出しは `Release failure`）。
- 後の回で訳す見出しを先に決めた引用: 同じ章の後ろの節（`"Properties to verify"`・`"Acceptance and rejection reasons of mandatory Scope checking"`・`"Range surface evaluation and Result arm selection in interval analysis"`・`"Base interval analysis and soundness"`・`"Domain and covering of operation target ranges"`・`"Core calculus formalization with refinements"`・`"State typing with refinements"`）と、07-04 の `"Exchange format versions"`・`"Correspondence with 01-12"`・`"Stage E1"`、02-05 の `"Post-body checks"`、02-06 の `"Pattern extensions"`。B05.md 3.4 はアンカーだけを申し送り、引用した節名は申し送っていない。
- 修正案: 前者の 3 か所を他章の見出しに合わせる。後者は B05.md 3.4 に「引用した節名」として加え、B06〜B08・B10・B12・B18〜B21 の担当が見出しを同じ語で訳すようにする。

### 軽5: 照合の台本の規則と、残った注記の漏れ

- 台本の緩さ:
  1. 照合は行の中に英語の語が一つあれば通るので、同じ行に術語が二度現れ、一方だけを誤訳した場合を見逃す。修正案: 元の行の出現の数と英語版の一致の数を比べ、少ないときに報告する。
  2. `DOCUMENTED_ALT_TERMS` が用語集にない英語を許している。「処理系」に `language processor`（用語集では「言語処理系」の語）、「エフェクトの包含」に `subeffecting`、「対象構文の評価関係」に `target-fragment evaluation relation`、「問い合わせ」に `query`、「証明書」に `certificate` である。修正案: 用語集にない語を許すなら、出典か理由を台本の注に書くか、外す。なお英語版の用語集 L310 は `target-fragment evaluation relation` を使っており、用語集の中でも揺れている。
- 台本の厳しさ: 「正規形」は単独では常に `canonical form` を求めるので、01-12 で型・効果の正規形を `normal form` と正しく訳した 6 件を検出した。修正案: 「型の正規形」と同じ意味で使う文脈（`Ty.norm`・`Canonical`・潜在効果）では `normal form` も許すか、検出を `ordinary` に分ける。
- Check 2 は注記の付け違いを見つけるが、付け漏れは見つけない。RV-D10-EN.04 軽4 の「選択肢（alternative）」の注記は 01-05 だけに足され、日本語版 01-02 の L687（「パターン（選択肢）」）・L698（2 か所）・L701・L1111 の `match` の選択肢には今も注記がない（L37・L790 は文法の選択肢でふつうの語）。修正案: この 5 か所に注記を付ける（L687 は括弧の統合の細則で `（選択肢、alternative）`）。用語集の術語の日本語が出るのに注記のない行を数える照合を Check 2 に加える。
- 用語集の英語版の定義の要約（中1 の続き）: 英語版 00-04 の定義の欄に、元の内容を落とした行がある。L149（初回リリース版）は「機能の範囲の名前であり」を、L134（冪等性）は「正規形のソースを整形しても変わらないこと」を、L272（組み込みの制約）は「型クラスの制約と同じ位置に書く」を、L354（単相化）は「型パラメータのない関数にすること」を落とした。L216（根のディレクトリ）は「作業ディレクトリには依存しない」を import の文に付けたので、主語が変わった。B01 の産物であり、RV-D10-EN.02 で一行だけを指摘した型の落ちである。修正案: 中1 の 2 の読み直しのときに定義の欄も元と対にして読み、落ちを直す。

## 情報

### 情報1: B05 の速さと品質

270.2 KiB を 10 分 01 秒で訳し、要約は起きなかった。全行を読んだ範囲で、規則の前提と結論・量化・定理の言明・Lean の名前の取り違えはなく、01-12 の英訳としての品質は B03・B04 と同じ水準である。所見は、決定 5 の空白の扱い（中2）と、原文にない語・記録の漏れ（軽1・軽3）が中心である。

### 情報2: 原文の食い違い

B05.md 4 の #1（L110・L1167 と L1143 の表層・Rust への接続の書き分け）は、元を読んで確かめた。英語版 L1143 は `connected to the surface language, Rust language implementation, and exchange`、L1167 は `does not specify a connection to the Rust surface language` であり、元の意味のまま訳されている。軽1 の L651（後述と前述）を加えると、B02〜B05 の食い違いは 6 件になる。

### 情報3: 所要

このレビューは、01-12 の 1,434 行を対にして読むのが大部分だった。規則・判断の説明が詰まった章なので、270 KiB が一回の通読の上限に近いという RV-D10-EN.04 の見立ては変わらない。

## 判定

B06 へ進めてよい。ただし、中2（ブロックの空白）は B06 の規則のブロックの訳し方を決める事項なので、B06 を起動する前に設計者の答えを得ることを条件とする。中1・軽1〜軽5 は、B06 と並行の処置の回でまとめて直せば足りる。中1 の 1 と軽4 の前者の 3 か所は小さな直しなので、B06 の起動の中で直してもよい。

## 次の回の量について

B06 も、01-12 の一回分（L1435〜L2838、271.6 KiB）だけを単独の起動とするのがよい。理由は次の三つである。

1. B06 は区間解析の規則と標準束縛・Range・Result の評価規則、操作の対象の範囲の領域と被覆を含み、B05 より規則のブロックと Lean の写しの割合が高い。中2 の決め方を最初に当てる回でもある。
2. B05 の所見は全て規則の文と記録の細部であり、全行を対にして読まなければ見つからなかった（軽1 の L651、軽4 の節名など）。二回分（約 540 KiB）では、レビューの側で全行を読めない。
3. 単独の起動の所要は約 10 分であり、二回分をまとめても全体の時間はほとんど縮まない。
