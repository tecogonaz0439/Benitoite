# RV-D10-EN.12 のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 枝 `m014/d10-en` の `3bb72cb0123fa59958783e993360499058662b13`（D10-EN.12: RV-D10-EN.11 の処置、`check_terms.py` の改訂（Check 1 の `conflict` の語の境界、Check 2a の略記、Check 2b の `paren`、Check 3・Check 4 の追加）、既訳章の日本語版の注記の補いと `起点（path base）` への統一、B12（02-06〜02-08）の英語版と日本語版、`d10/en/batches/B08.md`・`B09.md`・`B10.md`・`B12.md`・`headings.tsv`・`proposal.md`・処置の記録の更新）
- 基準: `a04e33048`（前回のレビューを記録したコミット）。原文は `892867ded` の日本語の章。
- 方法: 読むだけ（`git show/diff/archive/rev-parse`、scratchpad の一時の写しでの Python の照合、写した `check_terms.py` の `python3 -I … --self-test` と、B12 の 3 章および既訳 21 章への Check 1〜4 の実行）。cargo・lake は走らせていない。レビューは一度だけとした。
- 確かめ方: 02-06〜02-08 の英語版は、全行（空行を除く全て）を元の行と対にして節ごとに読んだ。あわせて、行数・空行の位置・見出しの数と水準・決定の印の順序・コードブロック・バッククォートの中身・診断の符号・数・リンクの行き先・引用した見出しの名前・規範の語を、行ごとに機械で照合した。日本語版は、B12 の 3 章の全行と、処置で変わった既訳 8 ファイルの全ての変更行について、注記（`（English）` と、原文の括弧の先頭に足した `English。`）を除くと元（B12 は原文、既訳は処置の前）と一致するかを機械で確かめ、注記の英語が直前の日本語の術語の用語集の英語であるかを全件照合し、注記の多い語の前後の文脈を抜き取って読んだ。

## 出力の完全さ

- 英語版（02-06〜02-08）: 行数と空行の位置は原文と一致する（301・358・475 行）。見出しは 16 件（H1 1・H2 3・H3 12）、22 件（H1 1・H2 3・H3 9・H4 9）、29 件（H1 1・H2 3・H3 18・H4 7）で、位置と水準も一致する（02-08 の水準ごとの数は B12.md の記録と違う。軽3）。決定の印は `[Decision]`・`[Provisional]`・`Rationale:` の計 70・46・93 件で、行ごとの順序も原文と一致する。日本語の文字はない。コードブロックは 02-06 の 1 件（L139–142）がバイト一致し、02-07 の 3 件（L216–223・L229–235・L321–325）は日本語を英訳した 10 行（L217–219・L221・L230・L231・L233・L322–324）だけが違い、揃えの空白を変えた 4 行（L230・L322–324）は B12.md 3.3 の表と一致する。列の揃えは原文と同じ位置（`;` は 26 桁目、`|` は `::=` の `=` の下）に保たれている。02-08 にコードブロックはない。
- 日本語版（02-06〜02-08）: 303・360・477 行（先頭の注意書きと空行の 2 行を含む）。注記を除くと、先頭の注意書きの行を除く全行が原文と一致する。コードブロックの 4 件はバイト一致する。足した注記は 551・362・830 件（計 1,743 件）で、B12.md の記録と一致する。注記の英語は、原文に元からある括弧（`C-Match`・`0 ≤ k < m`・`DAG`・`weight-balanced tree`・規則名など）を除き、全て直前の日本語の術語の用語集の英語と一致する。
- 「訳の元」の blob: `docs/ja/design/` の全 25 ファイルで、英語版の `git rev-parse 3bb72cb01:docs/design/<章>` と一致する。
- 既訳の日本語版の処置: 変わった 8 ファイル（01-06・01-07・01-12・02-01〜02-05）は行数が処置の前と同じで、全ての変更行は、注記を除くと処置の前と一致する。注記以外の変更は 02-05 JA L759 の軽4 の戻し（`単一化（unification）を行う` → `単一化（unification）する`）と訳の元の行だけである。`起点（base）` → `起点（path base）` は 36 箇所（01-06 2・01-07 10・01-12 22・02-03 1・02-04 1）で、残りの `起点（base）` は 0 件である。括弧の中の補いは 01-12 +10・02-01 +22・02-02 +10・02-03 +32・02-04 +41・02-05 +4 の計 +119 件で、処置の記録と一致する。
- `headings.tsv` は 598 行（見出しの行 597。519 行から、02-06 の暫定 3 行を B12 の確定 67 行に置き換え、未訳章の暫定 15 行を追加）。キーの重複はない。B12 の 67 行は原文と英語版の見出しに順に一致する。
- 02-05 の英語版の処置: `parts/02-05.part1.md` と `part2.md` を単純に連結すると英語版とバイト一致する。

## 確かめたこと

- 自己検査: 写した `check_terms.py` で `python3 -I check_terms.py --self-test` は `SELF_TEST: OK (17/17 cases passed)`。
- B12 の Check の数: 既定の用語集で走らせると、Check 1 は `term=16/16/52`・`conflict=4/2/2`、Check 2a は 0、Check 2b は `standalone=3/4/10`・`paren=0/1/0`・`compound=34/25/13`、Check 2c は 0、Check 3 は `missing=0`・`added=20（9 行）/3（2 行）/8（7 行）`、Check 4 は 0・0・1 件（02-08 L146）で、B12.md 3.1・3.2 に一致する。`conflict` の 8 件は全て「目的と範囲」などの一般の用法である。Check 3 の `added` の 31 件は全て原文の素の記号・式をコード書体にしたものである。
- standalone と paren の 18 件: 全件を英語版の対応行と読んだ。02-06 JA L162・02-07 JA L104（`superclass`）、02-06 JA L198・02-08 JA L455（一般の句の「呼び出しの情報」）、02-06 JA L271、02-07 JA L39・L337–339、02-08 JA L205・L215・L289・L395・L412・L457 は、英語版が別の語形・別の表現を取る箇所であり、説明は妥当である。02-08 JA L249・L323・L339 の「中断の印」は中1 で扱う。
- 02-06〜02-08 の英訳: 規則・決定・数値（16 バイト・96 バイト・32 バイト・1 GiB・2,500・40,000・20 段・130・65,535・65,536・600,000・2,400,000・262,144・1,048,576・4,194,304・64 MiB・4,194,304 命令・命令の番号 15・91〜95・Δ = 3・Γ = 2・出典の巻と頁など）、診断の符号（E0609・L0112・R0602）、識別子、【決定】【方針】と理由の付け方は全て元と合う。誤訳で規則の向きが変わる箇所はなかった。所見は、用語集から外れた英語（中1・中2）と、意味の小さな追加・狭め（軽1）である。
- 規範の語: 「なければならない」4 行（02-06 L104・L171、02-08 L11・L449）は全て `must`、「てよい」は 02-06 L42（3 箇所）・L178・L239・L262 で `may`、能力・可能性は `can`／`cannot`、02-07 L271 の「必要がある」は `needs to` である。大文字の RFC 2119 の語と `should` はない。
- 引用した見出しの名前: B12 の 3 章が `"…" in [章](…)` と `"…" above/below` の形で引く 167 件は、02-08 L146（原文も見出しではなく L149 の導入の文を指す。B12.md 4 #4 に記録済み）を除き、引用先の英語版の見出しか `headings.tsv` の行に実在する。既訳章から B12 の章を名前で引く箇所も全て実在する。
- アンカー: 既訳章から B12 の章へ入るアンカーは全て英語版の見出しに一致する。B12 の章から出るアンカーは、既訳章へ 2 件・B12 の章どうし 1 件が一致し、未訳章への 1 件（02-08 L436 → 03-07 `#log-and-sourcelocation`）は `headings.tsv` の暫定行と一致する。未訳章（02-09 L302・03-06 L419・07-04 L843）から B12 の章へ入る日本語のアンカー 3 件は、B12.md 3.4 に記録されている（英語版の木では今は切れている）。日本語版の既訳章へのリンクは全て解決する（未訳章への日本語版のリンクは、02-05 までと同じく、その章を訳すまで行き先がない）。
- 既訳 21 章の申し送りの件数: 直した台本で出し直すと、Check 1 の `conflict` は 20 章で計 67 件、Check 2b の `paren` は 00 部 37 件（00-01 は行数の差のため台本が止まり、処置の記録の 13 件は確かめていない）・01-01〜01-11 162 件・01-12 128 件・B09 1 件・02-05 1 件、`standalone` は 01-01〜01-11 8 件・01-12 34 件・B09 28 件・02-05 14 件で、処置の記録の第 2 節と一致する。
- `conflict` の語の境界: 一時の写しで、原文「範囲の検査は一つの範囲で行う。」と `The check uses one scope.` は `conflict`、「範囲付き原子の種類。」と `Scoped atom kinds.` は検出なし、「範囲付き原子と、その範囲。」と `Scoped atoms and their scope.` は `conflict` になることを確かめた。意図どおりに動く。
- 規約: 差分に、手元の絶対パス、`work/`・`private/` への参照、docs/todo へのリンクはない（`TODO-` の一致は改造のディレクトリ名だけである）。`git diff --stat a04e33048 3bb72cb01` の 26 ファイルは、`reviews/RV-D10-EN.10-handling.md` を除き依頼の許可範囲の中にあり、この 1 ファイルも依頼文の情報4 の決定（処置の記録の件数を純増に直す）で求めた変更である。

## RV-D10-EN.11 の処置

- 中1: 閉じた。02-05 L523 は `estimated so as never to fall below the memory of the created values, …`、L150 は `` `finalize`-equivalent finalization `` になった。Check 3 は欠落と置き換えの両方を出し、自己検査の Case 16 がある（盲点は軽4）。
- 中2: 閉じた。L557・L585・L899 は `scoped atom kinds`・`same-named scoped atoms`・`Scoped opaque value types` になり、`range-indexed` は英語版に残っていない。`conflict` の判定は語の境界の `scope`／`scopes` だけに一致し、「範囲付き」を除く。自己検査の Case 13 がある（正の例の assert がない。軽4）。
- 中3: 閉じた。`_mask_ja_excluded_regions` は日本語を含まない括弧だけを伏せ、日本語を含む括弧の中の出現を `paren` として出す。Case 6 の更新と Case 14 がある。前回挙げた 02-01 L138、02-02 L27、02-03 L182・L285、02-04 L188・L257・L276、01-12 L23・L1132 を含む +119 件が補われ、B09.md 3.2 と処置の記録の件数は台本の出力と一致する。
- 軽1: 閉じた。L634・L685・L844 は `must`、能力の 9 行は `can`／`cannot` になった。
- 軽2: 閉じた。L104・L495・L753 はレビューの修正案のとおりになり、L289 は決定どおり英語版を保って B10.md 4 #2 に記録した。
- 軽3: 閉じた。L428・L504 の引用名、01-04 へのリンクの文字 4 箇所、02-10 へのリンクの文字 3 箇所が揃った。ただし、追加した Check 4 を 02-05 に当てると別のリンクの文字の揺れが残る（軽5）。
- 軽4: 閉じた。JA L759 は原文どおりで、B10.md に既知の例外として記録された。
- 軽5: 閉じた。設計者の決定どおり、日本語版の注記は全て `起点（path base）` になり、英語版は変えていない。`ALLOWED_JA_ANNOTATION_ABBREVS` と Case 15 があり、proposal.md 5.1 と B08.md 1.5 の記述は決定に合う。
- 軽6: 閉じた。B10.md 4 の旧 #1 は削られ、2・3.1 の件数は台本の出力と一致する。
- 情報1: 閉じた。`base_eq` は 4 箇所とも `base` になり、10 種の対応の表が B08.md 1.5 と B10.md 3.3 にある。
- 情報2: 閉じた。B10.md 4 #3 に記録された。
- 情報3: 申し送りの一覧に加えられた。
- 情報4: 閉じた。`ALLOWED_INDEP_NEXT` の重複は消え、RV-D10-EN.10-handling.md の件数は純増に直った。

## 所見の件数

重 0、中 2、軽 5、情報 4。

## 中

### 中1: 「中断の印」を用語集にない `interrupt flag` と訳した

- 場所: 英語版 `docs/design/02-impl/02-08-vm.md` L102（`interrupt flags`）、L247（`checks the interrupt flag`）、L321、L337、L411。日本語版 `docs/ja/design/02-impl/02-08-vm.md` L104・L413（`中断の印（interrupt request）`）と L249・L323・L339（注記なし）。
- 問題: 用語集は「中断の要求、中断の印」をまとめて `interrupt request` とし、定義に「それを受けたことを表す印」を含める。既訳の 02-01 は L135 で同じ「中断の印」を `interrupt request flag`、L143 で `The flag indicating receipt of an interrupt request` と訳している。02-08 だけが `interrupt flag` という用語集にない語を使い、章の間で揃わない。日本語版も、英語版の行に `interrupt request` が別にある L104・L413 にだけ注記を付け、L249・L323・L339 には付けていないので、同じ語の注記が章の中で揃わない。B12.md 5 は担当の判断で訳し分けたと記録しているが、術語の英語を新しく決めるのは設計者の判断であり（AGENTS.md「文章の規範」）、依頼文の止める条件（用語集と違う訳語）にも当たる。
- 修正案: 英語版の 5 行を、02-01 に揃えて `interrupt request flag`（L102 は `reads the interrupt request flag`）にする。日本語版 L249・L323・L339 の「中断の印」に `（interrupt request）` を添える。B12.md 5 の該当の項目を、この処置に合わせて書き直す。`interrupt flag` を術語として残したい場合は、設計者に問い、用語集に行を足してから使う。

### 中2: 「処理系の制限」を `language implementation limit` と訳した（用語集は `implementation limit`）

- 場所: 英語版 `docs/design/02-impl/02-07-bytecode.md` L340（見出し `### Language implementation limits`）、L342（`a language implementation limit diagnostic`）、L351（`the language implementation limit category`）、L353（`language implementation limit L0112`）。`headings.tsv` の `02-07	3	処理系の制限	Language implementation limits`。
- 問題: 用語集は「処理系の制限」を `implementation limit` とする（00-04 の英語版 L364 も同じ）。英語版は「処理系」→ `language implementation` を語ごとに当てたため、術語に語を足した形になった。英語版が用語集の英語を含むので、Check 1 と Check 2a（日本語版の注記は `implementation limit`）はこの形を見逃す。次の回（B13）の 02-10 は「処理系の制限」を見出し（L493「処理系の不具合と処理系の制限の報告」）と表（L180・L341）で使い、02-11 L46・06-01 も使うので、ここで揃えないと章の間で二つの英語になる。英語版の中にこの見出しへのアンカーはまだない。
- 修正案: L340 を `### Implementation limits`、L342 を `an implementation limit diagnostic`、L351 を `the implementation limit category`、L353 を `implementation limit L0112` にし、`headings.tsv` の行も直す。B12.md に処置を記録する。用語集の術語に語を足した形（`language` を前に足すなど）を機械で拾うため、次の回から、用語集の英語の直前に別の語が付いた出現を一覧にして読む照合を加えるとよい。

## 軽

### 軽1: 英語版の意味の追加・狭め（7 箇所）

- 02-06 L90: 元「束縛せずに頭とする名前」を `unbound head names` と訳した。`unbound` は「解決されていない名前」とも読める。修正案: `head names used directly without binding`。
- 02-06 L131: 元「閉じた式の表と隠れた範囲の値への移し替えはコード生成で行う」を `Lowering closed expression tables and hidden range values is performed by code generation` と訳した。表そのものを移すように読める。修正案: `Lowering into closed expression tables and hidden range values is performed by code generation`。
- 02-06 L275: 元「節には join・検査・成功・失敗を、辺には制御移動を数える。Join/Jump と、束縛や要素の取り出しの Let も含める。」の後の文は、節と辺のどちらの数に含めるかを限っていないが、英語版は `edges count control transfers, including Join/Jump and Let …` と辺の数に限った。修正案: `…; edges count control transfers. The counts also include Join/Jump and Let for bindings and element extraction.`（02-07 L353 の要約も同じ数を引く）。
- 02-08 L229: 元「同じ対象の組でも 1 回目は成分を調べるため」は、値を自分自身と比べる組でも先に同一性で打ち切らないことを述べる。英語版の `the first visit of any pair still inspects its components` はこの点を落とした。修正案: `Because even a pair of the same object has its components inspected on the first visit, …`。
- 02-08 L280: 元「読み出しから書き込みまでの間にほかのタスクがセルを操作しなかったときと一致する」に、英語版は `an atomic read-modify-write` という元にない語を足した。修正案: `observable behavior matches the case where no other task operated on the cell between the read and the write`。
- 02-08 L418: 元は「子のタスクの終わりを待たない。子のタスクも同じ手順で止まる。」の二文であるが、英語版は `because` でつないで理由にした。L169 の表の括弧と同じ趣旨なので意味は変わらないが、元にない接続である。修正案: `… do not await child tasks; child tasks also stop by the same procedure.`
- 02-08 L426: 元「中断の手順の途中で二度目の中断の要求を受けたとき」を `A second interrupt request received mid-shutdown` と訳し、実行時エラーなどで止める途中まで含むように読める。修正案: `A second interrupt request received during the interrupt shutdown procedure`。

### 軽2: 英語版の文の形の誤り（3 箇所）

- 02-08 L421: `wait that task` は「待たせる」の訳として文法が合わない。修正案: `make that task wait and advance other tasks`。
- 02-06 L117: `bodies of `with`, `lazy`, and `handle` bodies and clauses are not in tail position` は「本体」が重なる。修正案: `` `with` and `lazy` blocks and `handle` bodies and clauses are not in tail position ``。
- 02-06 L289: 同じく `bodies of `use`, `lazy`, and `handle` bodies and clauses` が重なる。修正案: `` the bodies of `use` and `lazy` and the bodies and clauses of `handle` ``。

### 軽3: B12.md の記録の誤り

- 2 の表の 02-08 の見出しは `H3 19・H4 6` とあるが、原文も英語版も H3 18・H4 7 である。修正案: `29（H1 1・H2 3・H3 18・H4 7）` に直す。
- 2 の「英語版で原文から書き足した・書き換えた文: 0 件」は、軽1 の L280・L418 と合わない。修正案: 軽1 の処置の後に件数を書き直す。
- 5 の「中断の印」の訳し分けの項目は、中1 の処置に合わせて書き直す。

### 軽4: `check_terms.py` の Check 3・Case 13 の盲点

- 場所: `d10/en/tools/check_terms.py` の `check_backtick_identifiers`（`if orig_has_ja_bt: continue`）、自己検査の Case 13、`_has_non_scoped_han_i` の docstring。
- 問題: (1) Check 3 は、原文の行に日本語を含むバッククォートが一つでもあると、その行の `added` を全て出さない。一時の写しで、原文「`` `名前#関数` と `finalize` を使う。``」と英語 `` `name#function` and `finish` are used. `` を照合すると、`missing=('finalize',)` は出るが `finish` は出ない。B12 の該当の 6 行（02-06 L137・L173・L281、02-07 L27・L78、02-08 L199）は読んで問題がなかった。(2) Case 13 のコメントは「単独の `範囲` と `scope` は `conflict` になる」と書くが、正の場合の assert がない（動作は正しいことを上で確かめた）。(3) `_has_non_scoped_han_i` の docstring は `閉じた範囲`・`範囲変数` も除くと書くが、正規表現は `範囲付き|有効範囲|範囲引数` だけを除く。
- 修正案: (1) 日本語を含むバッククォートの要素だけを照合から外し、ASCII の要素の `added` は出す。自己検査に上の例を足す。(2) Case 13 に、`範囲の検査` と `scope` の組が `conflict` になる assert を足す。(3) docstring を実装に合わせる。

### 軽5: Check 4 を 02-05 に当てるとリンクの文字の揺れが残り、扱いが B12 と違う

- 場所: 英語版 `docs/design/02-impl/02-05-typechecker.md` L720・L880（`[Core calculus](…)`）、L777（`[Diagnostics](…)`）、L1059・L1090（`[Formal semantics](…)`）。
- 問題: 今回追加した Check 4 を 02-05 に当てると 14 件が出る。L46・L474 は前回確認した既知の 2 件であるが、残りは、同じ章へのリンクの文字が `Core calculus and desugaring` と `Core calculus`、`Diagnostics engine` と `Diagnostics`、`Formal semantics and verification` と `Formal semantics` に分かれていることによる。原文はこれらの行で `[コア計算]`・`[診断]`・`[形式意味論]` と短く書いている。B12 では同じ形の短いリンクの文字（02-06 L90 `[コア計算]` など）を英語版で章題に揃え、原文の食い違いとして B12.md 4 #1〜#3 に記録したので、章によって扱いが違う。処置の記録は Check 4 を 02-05 に当てた結果を載せていない。
- 修正案: 02-05 の 5 行も B12 と同じく章題（`Core calculus and desugaring`・`Diagnostics engine`・`Formal semantics and verification`）に揃え、B10.md 4 に原文の短いリンクの文字として記録する。Check 4 を既訳の全章に当てた件数を処置の記録に載せ、02-05 以外の残りは B23 へ申し送る（情報2）。

## 情報

### 情報1: 原文の食い違い（B12.md 4 への追加の候補）

原文 02-07 L140 は「命令の種類ごとの番号と、分岐表とハンドラの記述の符号化は、処理系の実装で定め、本章では定めない」とするが、同じ章の L57 は `BuilderNew=91` 〜 `BuilderLength=95`、L105 は `EXT A B C`（番号 15）と命令の番号を定めている。英訳は元どおりで正しい。決定 10 に従い、原文を直さずに B12.md 4 に記録するとよい。

### 情報2: B23 への申し送りの一覧に加える候補

- 既訳の 00 部と 01-01〜01-11 の Check 2a の残り: 直した台本で 00-02 1・00-03 4・00-04 14・01-01 14・01-02 7・01-03 11・01-04 9・01-05 11・01-06 38・01-07 12・01-08 5・01-09 2・01-11 7 の計 135 件が出る。処置の前（`a04e33048`）の同じ章でも同数であり、今回の変更による増減はない。処置の記録の第 2 節の申し送りの一覧には Check 2a の残りが 02-01 と 01-12 の分しかない。
- 英語版の全体のリンクの文字の揺れ: 01-03 へのリンクが `Names, scopes, and modules`（22 件。00-04 など）と章題の `Names, scope, and modules`（51 件）に分かれる。01-06 へのリンクに `Type system, "Type aliases (first release)"`（01-02 L1089・01-07 L27）という形がある。軽5 の Check 4 を既訳の全章に当てて一覧にするとよい。
- 未訳章から B12 の章へ入る日本語のアンカー 3 件（02-09 L302・03-06 L419・07-04 L843）は B12.md 3.4 にあるが、申し送りの一覧にも載せておくと拾い漏れがない。

### 情報3: 許可範囲の外に見えるファイル

`reviews/RV-D10-EN.10-handling.md` は依頼文の「書くのは次だけ」の一覧にないが、同じ依頼文の情報4 の決定（処置の記録の件数を純増に直す）が求めた変更であり、変更は件数と説明の 1 行だけである。問題はない。

### 情報4: 02-06〜02-08 の英語版の品質

3 章の全行を元と対にして読んで、規則の向きや数値・符号を変える誤訳はなかった。行・見出し・決定の印・コードブロック・リンクの行き先・引用名は機械の照合でも全て合い、日本語版も注記を除いて原文とバイト一致する。所見は、用語集にない英語を担当が自分で決めた 2 語（中1・中2）と、意味の小さな追加・狭め（軽1）に限られる。

## 判定

英語版（正）は、次の回（B13: 02-09〜02-11）へ進めてよい。次の回の冒頭で、次のものを直す。

1. 中1 の英語版 5 行（02-08 L102・L247・L321・L337・L411）と日本語版の注記 3 箇所（JA L249・L323・L339）、B12.md 5。
2. 中2 の英語版 4 行（02-07 L340・L342・L351・L353）と `headings.tsv` の 1 行。02-10 が同じ術語を見出しと表で使うので、B13 の訳より先に直す。
3. 軽1・軽2 の英語版 10 行（02-06 L90・L117・L131・L275・L289、02-08 L229・L280・L418・L421・L426）と、軽5 の 02-05 の 5 行（L720・L777・L880・L1059・L1090）、B10.md 4 への記録。
4. 軽3 の B12.md の記述、軽4 の台本と自己検査の例、情報1 の B12.md 4 への記録、情報2 の申し送りの追加。
5. 英語版を直した 02-05・02-06・02-07・02-08 の日本語版の「訳の元」の blob を埋め直す。

## 次の回の量について

B12 は 210.9 KiB の 3 章を一回で訳し、会話の要約はなく、規則を変える誤訳はなかった。通常の章を約 200〜300 KiB まとめる量は続けてよい。ただし、今回の主な所見は、担当が用語集にない英語を自分で決めたこと（中1）と、用語集の英語に語を足した形を機械の照合が拾えなかったこと（中2）である。次の回は (1) 用語集と違う英語を選びたくなったら止めて問う（B12.md 5 のような「迷った点」で済ませない）、(2) 用語集の術語の英語の直前に別の語が付いた出現（`language implementation limit` の形）を機械で一覧にして読む、(3) Check 4 を新しく訳した章だけでなく既訳の全章にも当てて結果を記録する、の三つを条件とする。B13 の 02-09・02-10 は「中断の要求」「処理系の制限」「処理系の不具合」を多く使うので、(1)・(2) を特に守る必要がある。
