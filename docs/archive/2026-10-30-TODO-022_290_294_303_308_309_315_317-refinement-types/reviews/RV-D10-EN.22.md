# RV-D10-EN.22 のレビュー

- 日付: 2026-11-29
- 担当: Claude（Opus）
- 対象: 枝 `m014/d10-en`。基準は `01faaf81c4d882c6e2f0ed18734c3a05d7fc156c`、対象は `833677f7460aa2e786fc981118c37eeb959f15dc`（D10-EN.22b、Codex）。間に `3df4d51777cf2e9fc9117d5bdff80696a801e05a`（D10-EN.22 の途中の出力、Gemini）がある。
- 設計者の決定（2026-11-29）で、08-01・08-02 の英語版は Codex の手直し（28 行）を取り消して Gemini の訳に戻す。そのため 08-01・08-02 の英語版は `3df4d5177`（Gemini の版）を原文と照らし、所見はこの版に対して書いた。Codex の手直しが正しかった点は根拠として添えた。08-04・日本語版 3 章・07-04 の処置は `833677f74` を読んだ。08-01・08-02 の日本語版の `訳の元` の不一致は所見にしていない。08-03 は範囲外（後半で扱う）。
- 方法: 読むだけとした。cargo・lake は走らせていない。`git show/diff/rev-parse/cat-file` と、一時の写しでの `python3 -I` を使った。`check_terms.py` は写しで `--self-test` を実行し、`SELF_TEST: OK (25/25 cases passed)` だった。

# 前半: 07-04 の処置と付録 08-01・08-02・08-04

## 判定と件数

重 0、中 5、軽 9、情報 7。

- **07-04 の処置（RV-D10-EN.21 の判定 1〜10）:** 全て所見どおりに入った。Codex の確かめ直しも正しい。直すのは記録の誤字 1 件だけである（軽9）。
- **08-04 英語版:** 合格。コードブロックは機械で照らし、コメント以外が全てバイト一致した。散文に誤訳はなく、直すのは軽7 の 2 行だけである。
- **08-01・08-02 英語版（Gemini の版）:** このままでは受け入れられない。用語集の違反（中1・中5）、主張の読み違い（中2・中4）、章をまたぐ術語の食い違い（中3）がある。中2・中4・中5 は、Codex の 833677f74 が正しく直していた。
- **日本語版 3 章:** 条件付きで合格。本文は原文から変わっていない。コードブロックも完全に一致する。直すのは注記の範囲の判断（軽8）と、英語版を戻した後の注記の追随（中3・中5・軽9）である。

## 読んだ範囲

- **08-01:** 原文 137 行の空行でない全行を、Gemini の版・Codex の版と行ごとに対にして読んだ。
- **08-02:** 原文 104 行の空行でない全行を、同じく読んだ。
- **08-04:** 日本語を含む散文の全行を原文と行ごとに対にして読んだ（表の行と箇条を含む）。全 150 ブロックは機械で照らした。言語ごとのコメントの記号の位置で行を分け、文字列リテラルは飛ばした。変わった 29 行のコメントは全て目で読んだ。
- **07-04:** `01faaf81c` と `833677f74` の差分 42 行を、全て語の単位で読んだ。主な 13 行（L1017・L1250・L1654・L1664・L1667・L1718・L1730・L1735・L1736・L1747・L1816・L1831・L1855）は、行の全文を原文と照らした。日本語版は Check 2a・2b・2c を出し直し、term の区分の残りを全件読んだ。
- **記録:** `B22.md`・`B22-checks.md`（07-04 の規範の表は抜き取り）・`headings.tsv` の付録の 39 行・`RV-D10-EN.21-handling.md`・`B21.md` の追記・`check_terms.py` の差分の全体を、実物と照らした。

## 1. RV-D10-EN.21 の処置

- **結合:** `01faaf81c` と `833677f74` の両方で、`cat part1 part2 part3 part4` は本体とバイト単位で一致する。部分の blob と大きさは handling 第 2 節と一致する（`45935227…`・186,034 B、`2674b283…`・185,263 B、`0ef0f525…`・267,877 B、`d7dc29c1…`・171,463 B）。本体は 1,877 行・810,637 B・blob `c10befed3208686506fdf0680fe9f3e27a4f115f`。`3df4d5177`→`833677f74` で、07-04 の両版・部分ファイル・台本に変更はない。
- **判定 1〜7（英語版）:** 変わった 42 行は全て RV-D10-EN.21 の修正案どおりで、処置で入った新しい誤りは見つからなかった（写しの向き L1747、armList と widthArmList の役割 L1667、量化の範囲 L1654、三つの理由の並列と `duplicates` L1718、`minimum` の getter L1816、`normative` と `authoritative` の分離、`are not derived` と `does not occur`、表の 8 語と L1536 の `identifiers`、章内 8 行の `visibility boundary` 系、軽5 の 13 行と軽6 の削除、軽7 の 4 行〔L1762 は `non-collecting region`〕）。
- **判定 8〜9（日本語版）:** `訳の元` は `c10befed…` で英語版の blob と一致する。前置きの付いた複合語の注記を抜き取りで確かめた。JA L553 と L1513 は `問い合わせ（proof query）` になった。出し直した値は handling 第 2 節と一致した（Check 2a は 1 件で原文の `（Iris、TLA+）`、Check 2b は 2,683 件、Check 2c は 0 件）。注記しない「契約」「定数」の残りは全て、handling が挙げた言語の外の概念である。
- **`check_terms.py` の Check 2b:** `_has_following_en_annotation` は、直後の全角括弧の「。」より前が英字だけで、しかも対象の術語の英語に一致するときに限り注記済みとみなす。修正案より厳しく、正しい。`prefixed` の区分の判定の順序も正しい。Case 24・25 は正負の対照をともに持つ。
- **Codex の確かめ直し（handling 第 3 節）:** 「軽 5 は 12 行ではなく 13 行」「JA L268 の漢数字の構成子は 1 件」は正しい。誤字が 1 件ある（軽9）。

## 2. 中

### 中1: 08-01（Gemini の版）で、「マーク・スイープ」が用語集と違う `mark-and-sweep` になった

- L23・L88（2 箇所）・L136（2 箇所）の計 5 箇所。用語集の英語版の L122 は `mark-sweep` である。RV-D10-EN.20 の条件 1 に反する。Check 1 に term として 3 行が出て、日本語版の `マーク・スイープ（mark-sweep）` 5 件も Check 2a に付け違いとして出る。
- 修正案: 5 箇所を `mark-sweep` にする（Codex の 833677f74 はこう直していた）。

### 中2: 08-01 L114（Gemini の版）で、「不利か、確かめていない」を「不利かどうかは確かめていない」と読んだ

- 英語: `On the other hand, whether the following are disadvantages for Haskell has not been verified:`。原文: 「一方で、次の点は Haskell に不利か、確かめていない。」
- 続く 4 項目には、不利と分かっている項目（L119）と確かめていない項目（L116〜L118）が混ざり、L121 の結びも不利と断定している。Gemini の訳は全項目が未確認だという主張に変わっている。
- 修正案: `The following points are either disadvantages for Haskell or have not been verified:`（Codex の版のとおり）

### 中3: 08-01 の「言語処理系」と「主要部」が、00-01 英語版・用語集と食い違う（両方の版に共通）

- L90 `core parts of the language processor`、L109 `the language processor's runtime`、L112（Gemini の版は段落の中で `language implementations` と `language-processor side` が混ざる）、L119 `core parts of the language implementation`。
- 用語集は「言語処理系」を略して「処理系」と書く同じ概念とする。00-01 英語版は L50 を `language implementations`、L100 を `Major parts of the language implementation` としている。`core` は「中核」の訳と同じ形になり、「中核」と「主要部」の区別がなくなる。日本語版の `言語処理系（language processor）` 4 件は設計書の中でこの章だけにある。
- 修正案: L90・L119 は `major parts of the language implementation`、L109 は `the language implementation's runtime`、L112 は `language implementations` と `the language-implementation side`。日本語版の 4 件の注記を `（language implementation）` にする。

### 中4: 08-01 L24（Gemini の版）で、「種類の決まったデータ」の前提が落ちた

- 英語: `handles many kinds of structured data such as syntax trees, values, and instructions. … when adding a variant …`。原文: 「構文木・値・命令など、種類の決まったデータを多く扱う。種類を加えたときの処理の漏れを、…」
- 原文の要点は、データの種類があらかじめ決まっていることである（L127 の網羅の検査の根拠につながる）。「種類」に二つの英語を当てることにもなる。
- 修正案: `handles many data items of predefined kinds, such as syntax trees, values, and instructions. … when adding a kind …`（Codex の版のとおり）

### 中5: 08-02（Gemini の版）の見出しと表で、用語集の語を落とした・略した

- L13 と L62（見出し）: 「処理系・基盤の先行事例」→ `Implementation and infrastructure prior art`。用語集の `language implementation` から `language` が落ちた。`headings.tsv` の 08-02 の行は `Language implementation and infrastructure prior art`（Codex の版）なので、英語版を戻すと一致しなくなる。L13 の項目の文は「plugins を実装する」と読める。
- L51: 「HM 型推論」→ `HM type inference`。用語集の英語は `Hindley–Milner type inference` である。
- 修正案: 見出しは `Language implementation and infrastructure prior art` にし、`headings.tsv` と合わせる。L13 の項目は `Languages and libraries consulted for the language implementation, plugins, and distribution`。L51 は `Hindley–Milner type inference`（Codex の版は見出しと L51 をこう直していた）。

## 3. 軽

### 軽1: 08-01（Gemini の版）の文の構造の崩れ

| 行 | Gemini の英語 | 問題 | 修正案（Codex の版） |
|---|---|---|---|
| L3 | `A comparison … forming the rationale for choosing Rust as the implementation language of the language implementation.` | 主節のない句で、「実装言語」と「処理系」が重なる | `This comparison of Rust with Go, Zig, Swift, and Haskell explains why Rust was chosen for the language implementation.` |
| L99 | `… showing how LLM accuracy compares with Rust when writing …` | 比べる相手が「LLM の精度」と「Rust」になる | `… how accurately LLMs write large programs such as language implementations in Haskell compared with Rust.` |
| L101 | `Both benchmarks solve short problems and are distinct from accuracy when writing …` | ベンチマークと精度を同じ種類のものとして並べている | `Both benchmarks use short problems. They do not measure accuracy on large programs such as language implementations.` |
| L125 | `The language implementation is implemented in Rust, and implemented by an LLM.` | 同じ動詞を二度繰り返している | `An LLM implements the language implementation in Rust.` |

### 軽2: 可能の意味の `may`（Gemini の版）

- 08-01 L26: 「処理系を WASM で動かす可能性がある」→ `may be run on WASM`。修正案 `Running the language implementation on WASM is a possibility`。
- 08-02 L99: 「副作用を持ちうる組み込み関数」→ `that may have side effects`。修正案 `that can have side effects`。

### 軽3: 原文で素の語をコード書体にした（Gemini の版）

- 08-01 の L25・L40・L58・L137 の `` `go.*` ``、08-02 の L73 の `` `platform` ``。修正案は素の `go.*`・`the platform`。

### 軽4: 原文にない語で、外部の事実を足した（Gemini の版）

- 08-02 L98: 「ファイルシステム全体を読み取り専用にし」を `mounts the entire filesystem read-only`。修正案 `makes the entire filesystem read-only`。
- 08-02 L49: 「やり方は一つ」を `"One obvious way to do it"`。修正案 `"There is one way to do it"`。

### 軽5: 08-01 の揺れと時制（両方の版に共通）

- 「Landlock の Go 用ライブラリ」に三つの英語（L42・L62・L132）。L62 の `The Go library for Landlock` に揃える。
- L38: `The entire GC is written in-house` → `The entire GC must be written in-house`。
- L119: `The rationale for building …` → `The point of building …`。
- L132: `was not made decisive` → `is not treated as decisive`。

### 軽6: 08-02 の語の追加と主語（両方の版に共通）

- L101: `Official` は原文にない。過去と今後の区別が落ちた。修正案 `The documentation recommends …`、`Referenced as an example showing … . It is also a reference for supplementing this weakness with an OS sandbox`。
- L102: 通信が判定の主体になっている。修正案 `Network access is checked by destination domain through HTTP and SOCKS5 proxies placed outside the sandbox`。

### 軽7: 08-04 の 2 行

- L1285: 規則の記述が読み手への指示に変わった。修正案 `In Benitoite, an effect is declared in a module, and its operations are functions of the module.`
- L1767: 修正案 `` `|>` adds the left-hand value as the first argument ``。

### 軽8: 日本語版の注記の範囲

- `エフェクトハンドラ（handler）` の 3 件（08-02 JA L77、08-04 JA L47・L1778）は、英語版が `effect handler(s)` という複合術語なので `エフェクトハンドラ（effect handler）` にする。
- 08-02 JA L93 の「サーバモードの権限制御」は `権限制御（permission control）` にする。
- 08-04 JA L1531 の「字句構造の規則」は `字句構造（lexical structure）の規則` にするか、proposal 5.1 の根拠の行を記録する。
- 「非純粋」（08-02 JA L53・L72、07-04 JA L825・L939）は、proposal 5.1 の該当行がない。全体に `（impure）` を添えるかを設計者に問い、07-04 と付録で揃える。

### 軽9: 記録

- handling 第 3 節の判定 2 の行の「L1667 の二つの読者」を「L1667 の armList と widthArmList の役割」に直す。
- 英語版を Gemini の版に戻すことで、`B22.md`（第 1 節の担当の表、第 2 節、第 3.2 節、第 3.3 節）・`B22-checks.md`（08-01・08-02 の表）・`headings.tsv` の 08-02 の行・日本語版の英語版に依存する注記が実物と合わなくなる。直した後に作り直し、担当の表に「英語版は Gemini の訳。設計者の決定（2026-11-29）で Codex の 28 行の手直しを取り消し、本レビューの所見で直した」と書く。

## 4. 確かめて問題がなかった点

- **08-04 英語版のコードブロック:** 150 ブロックの囲いの行は全て原文と一致する。変わったのは 29 行のコメントの本文だけで、コメント記号より前のバイト列とコメント記号は全て一致する。` ```text ` の 15 ブロックは原文と全てバイト一致する（`spec_examples.rs` の L667 が読むブロックは変わっていない）。
- **08-04 英語版の散文:** 原文で日本語を含む 319 行を読んだ。原文にない事実・出典・評価の追加、名前・版・日付・URL の綴りの変更はない。原文の食い違い（L5・L9 の「九つの関数型言語」、L1780・L665 の「常に修飾」と例外）は両版に残し、B22.md 第 4 節に記録している。
- **日本語版の本文:** 差分の操作は、英字だけの全角括弧の注記の挿入と、原文の括弧の先頭への `English。` の挿入だけで、削除と置き換えは 0 件である（08-01 は 118 件と 3 件、08-02 は計 45 件、08-04 は 194 件と 4 件。B22.md の数と一致）。
- **日本語版のコードブロック:** 08-04 の 150 ブロックは原文と完全に一致する。設計書の外へのリンクは 3 章ともない。
- **08-04 日本語版の `訳の元`:** `19509e7de5bee6942ecf84dd54280c120f93ffe4` で、英語版の blob と一致する。
- **Check の値と B22.md の記録:** 3 章とも出し直した値と一致する。時刻（開始 09:00:33、終了 09:18:28、17 分 55 秒）も合う。担当の書き分けはコミットの内容と一致する。
- **規約:** 改造の文書の差分に、手元の絶対パス・`work/` と `private/` への参照・docs/todo へのリンクはない。

## 5. 情報

1. 08-04 の Check 2a の 4 件は、原文の言語名の列挙 `（OCaml、F#）` などを注記と誤って読んだもので、正しく残している。`、` を含み固有名だけから成る括弧を注記の候補から外せば、照合の手間が減る。
2. `check_terms.py` の自己検査に、複合術語の英語で注記した形と、`非` の前置きの負の対照がない。軽8 を決めた後に加えるとよい。
3. 08-01 L57 のリンクの文字「GC ガイド」をリンク先の実際の題にしている。許容できる。
4. 08-02 L32 の `文字列補間（string interpolation））` は原文の括弧の中の術語への注記で、今のままでよい。
5. 08-01 JA L47 の「言語の版」、08-02 の Nix・Guix の「ストア」を注記しない判断は、proposal 5.1 の第 3 区分を根拠に挙げており、条件を満たす。
6. 01-06 英語版の L226 は `Hindley-Milner`（ASCII のハイフン）で、00-03・08-02（Codex の版）は en dash である。B23 で揃える候補とする。
7. 07-04 日本語版の「純粋性」4 件に注記がない。軽8 の「非純粋」を決めるときに、あわせて確かめるとよい。

## 判定（前半）

07-04 の処置は閉じてよい。08-04 の英語版は、軽7 を直したうえで B23 へ進めてよい。08-01・08-02 は、設計者の決定どおり英語版を Gemini の版に戻す。そのうえで直すかどうかを設計者が決める所見は、中1〜中5・軽1〜軽6 である。日本語版は軽8 を処置し、「非純粋」の注記は設計者に問う。軽9 の記録は、戻した版から作り直す。

## 次の回に付ける条件

RV-D10-EN.20 の「次の回に付ける条件」1〜11 と、RV-D10-EN.21 の追加の条件を続ける。加えて、次を付ける。

- 英語版を担当の間で引き継いだり、版を取り消して戻したりしたときは、戻した版に Check 1・2a・3 と規範の語の照合をかけ直す。記録の値・担当の表・`headings.tsv` は、残す版の実物から作り直す。
- 「言語処理系」「処理系」「主要部」「中核」は、00-01 英語版の L50・L99・L100 と用語集の英語に機械で照らし、章ごとに別の英語を当てない。
- 日本語版で、英語版が複合術語（`effect handler` など）にしている語は、末尾の術語の英語でなく、複合術語の英語を全体の後に添える。Check 2a が部分一致で通ることを、注記の正しさの根拠にしない。

# 後半: 付録 08-03

- 対象: `32982cd4b38447f6aa33e5a59f11a06ce5c3ad3e`（D10-EN.22c、Codex が 08-03 の英語版と日本語版を作った）。基準は `833677f7460aa2e786fc981118c37eeb959f15dc`。
- 方法: 読むだけとした。cargo・lake は走らせていない。`check_terms.py` は一時の写しで `python3 -I` で動かし、`--self-test` は 25/25 だった。

## 判定と件数

重 0、中 1、軽 9、情報 5。

- **英語版:** 条件付きで合格。原文にない事実・出典・評価の追加は見つからなかった。名前・版・日付・URL の綴りも変わっていない。直すものは、日本語の句読点と括弧が 9 行に残り、そのうち 3 行は訳していないこと（中1）、記述が読み手への指示に変わった行と出どころの帰属が落ちた行（軽1・軽2）、「案」の脱落・意味のぼけ・用語の揺れなどの小さな誤り（軽3〜軽8）である。
- **結合と形:** 合格。八つの部分の結合は本体とバイト単位で一致する。行数・見出し・表の列数・空行・箇条の印・URL 643 出現・相対リンクと引用見出しも全て一致し、全て解決する。
- **日本語版:** 合格。注記を除いた本文は原文と一致し、`訳の元` も英語版の blob と一致する。直すのは、用語集にない複合語の注記の揺れだけである（軽9）。中1 を直すと英語版の blob が変わるので、`訳の元` も追随させる。
- **記録:** 値はおおむね実物と合う。ただし「英語版に残った日本語文字は 0 行」（中1）と、may の 6 件を全て原文の引用とした記述（軽6）は実物と合わない。

## 読んだ範囲

- 英語版: 原文と違う 758 行を全て、原文の行と対にして読んだ。出典の行は URL だけの行を機械で照らし、URL 以外の語を含む L1390 は目で読んだ。原文と同じまま残った 9 行も読んだ。
- 機械の照合: 結合、blob と大きさ、行数、見出しの水準と順序、`headings.tsv`、表の列数、空行、箇条の印、URL の順序と綴り、行ごとの数値、行ごとの英字の語の欠け、日本語の残り（かなと漢字に加えて U+3000〜303F・U+FF00〜FFEF）、規範の語の数。
- 日本語版: 原文との差分を全行で取った。操作は全角括弧の英語の挿入 513 件と、原文の括弧の先頭への `English。` の挿入 17 件だけである。注記 530 件は語ごとの一覧にして全件を読んだ。
- 記録と道具: `B22.md` の冒頭と第 9 節、`B22-checks.md` の 08-03 の節、`headings.tsv` の差分。全照合の値（Check 1 は 101、2a は 11、2b は 215、2c は 0、3 は 12 行 14 件、4 は 0、5 は 16、6 は 23、7 は 159）は全て B22.md と一致した。

日本語版の行番号は英語版と原文の行番号に 2 を足した値である。

## 中

### 中1: 英語版に、訳していない行と日本語の句読点・括弧が 9 行残った。B22.md の記録とも合わない

- 行ごと訳していない: L1638・L1642・L1644（例: 原文 `- PORTICO（Santos-Grueiro。arXiv 2606.22504、2026-06）`）。句読点と括弧だけが原文のまま: L67・L68・L167・L1083・L1086・L1299。
- B22.md 第 9.1 節の「英語版に残った日本語文字は 0 行」は、かなと漢字だけを数えている。
- 修正案:
  - L1638 `- PORTICO (Santos-Grueiro. arXiv 2606.22504, 2026-06)`
  - L1642 `- λ_A (Liu. arXiv 2604.11767, 2026-04)`
  - L1644 `- Governed Execution (McCann. arXiv 2605.01032, 2026-05)`
  - L67 `` `Float` (binary64), `Float32` (binary32) ``、L68 `` `F64`, `F32` ``
  - L167 の二つの欄: `` `effect Database with query : …`, `can Database` `` と `` `handle f () \| query _msg -> resume …`, `expr with h` ``
  - L1083 `Haskell (base)`、L1086 `Kotlin (JVM)`、L1299 `` ✓ (`Downloads`) ``
  - 直した後、該当の部分と本体を作り直し、日本語版の `訳の元` と B22.md 第 9.1 節の表を出し直す。B22.md の記述は「全角の句読点と括弧（U+3000〜303F・U+FF00〜FFEF）を含めて 0 行」に改め、この範囲を照合の検査にも加える。

## 軽

### 軽1: 記述の文が、読み手への指示に変わった

| 行 | 原文 | 英語版 | 修正案 |
|---|---|---|---|
| L113 | 複数のスレッドで使うには `Arc` を使う。 | `Use `Arc` to share across threads.` | `` `Arc` is used to share values across threads. `` |
| L486 | 禁じる（展開が終わらないため。`type` を使うよう示す） | `Prohibited (expansion would not terminate. Use `type` instead)` | `` Prohibited (because expansion would not terminate. It suggests using `type` instead) `` |
| L588 | そのパッケージが公開した名前で使う。 | `Use the names published by that package.` | `They are used through the names that package publishes.` |
| L1521 | 補う（型で決まらなければ最後に定義した型を選ぶ） | `Yes (if the type does not determine it, choose the last type defined)` | `Yes (if the type does not determine it, the last defined type is chosen)` |
| L1588 | ディスクリプタごとの権利は `cap_rights_limit(2)` で絞る。 | `Use `cap_rights_limit(2)` to narrow rights per descriptor.` | `` `cap_rights_limit(2)` narrows the rights of each descriptor. `` |

表の欄の「拡張子を書く」→ `Write the extension`（L660・L669）などは、欄の答えの形として許容できる。

### 軽2: 「〜とする」「〜と述べる」の帰属が落ち、出典の主張が本章の断定になった

- L1169: 修正案 `` The source comments for `rand`'s `StdRng` say "non-portable" and "any future library version may replace the algorithm", indicating that its output is not portable even with a fixed seed. ``
- L1645: 修正案 `It says capability sets restrict effects statically, while governance dynamically ensures that every effect passes a check.`

### 軽3: 「案を検討するための調査」の「案」が落ちた

- L1189: 修正案 `This survey was conducted to consider a proposal to write external function declarations as functions with attributes and no body.`
- L1562: 修正案 `This survey was conducted to consider two proposals: representing the ranges of operation targets (paths, hosts, and ports) on the type side in runtime permission control (TODO-142 in docs/todo), and deriving the effects of external functions from the functions a WASM module imports (TODO-048 in docs/todo).`

### 軽4: L197 の Deno の文書の要旨が崩れた

- 原文「Deno の文書は、`--allow-run` と `--allow-ffi` がサンドボックスの外に出られること、`--allow-write` と `--allow-run` の組み合わせを `--allow-all` と同じに扱うべきことを述べる。」。英語版は意味が定まらず、「述べる」も `warns` に強まった。
- 修正案: `` The Deno documentation says that `--allow-run` and `--allow-ffi` can escape the sandbox, and that the combination of `--allow-write` and `--allow-run` should be treated as equivalent to `--allow-all`. ``

### 軽5: L812 の「独自に」だけが `independently` で、章の中の `custom` と揃わない

- 修正案: `Can custom equality be defined?`

### 軽6: L495 で、原文が日本語で書いた引用を、英語の直接の引用として括った

- 原文「別名は誤りの表示に「出ることも出ないこともある」とする。」。英語版 `It says aliases "may or may not appear" in error output.` は、TypeScript の文書の原文だと読ませる（この文言が出典にあるかは確かめていない）。
- 修正案: `It says aliases may or may not appear in error output.` とし、B22.md の may の記述を「5 件は原文の英語の引用、L495 は原文の日本語の言い換えの訳」に改める。

### 軽7: L1333 の「廃止」を `removed` とした

- 原文「Java の `SocketPermission`（JDK 24 で廃止）」。`removed` は、クラスが削除されたという事実に狭める（同じ節の出典の JEP 486 が扱うのは Security Manager の恒久的な無効化であり、クラスの削除は確かめていない）。
- 修正案: 原文の幅を保ち `(discontinued in JDK 24)` とする。

### 軽8: 小さな崩れ

| 行 | 英語版 | 問題 | 修正案 |
|---|---|---|---|
| L391 | `Removes the indentation of the closing `"""`` | 閉じる区切りの字下げそのものを除くと読める | `` Removed based on the indentation of the closing `"""` `` |
| L582 | `Runs the nested module `main` if present` | Racket の該当の仕組みは submodule と呼ぶ | `` Runs the `main` submodule if present ``（日本語版 JA L584 の注記も追随させる） |
| L1209 | `…states, "The Rust ABI offers no stability guarantees." for `extern "Rust"`.` | 引用の文末の後に句が続き、文が崩れた | `` For `extern "Rust"`, the Rust Reference states, "The Rust ABI offers no stability guarantees." `` |
| L1585 | `Pony's compiler can use `--safe` to restrict…` | コンパイラが `--safe` を使う主体になった | `` With `--safe`, Pony's compiler can restrict which packages can use the C FFI. `` |

### 軽9: 日本語版で、用語集にない複合語の注記の付け方が揃わない

- JA L659 は `モジュール名（module name）` と注記したが、JA L655 の `パッケージ名` には注記がない。JA L292・L293 は `モジュール属性（module attribute）`、JA L940 は `内部属性（attribute）`（英語版 L938 は `inner attributes`）。
- 修正案: 前半の条件（英語版が複合語にしている語は、複合語の英語を全体の後に添える）に揃え、`パッケージ名（package name）`・`内部属性（inner attribute）` とする。判断を B22.md に書く。

## 確かめて問題がなかった点

- **結合と部分:** `cat part1…part8` は本体とバイト単位で一致する。本体は 161,579 B・1,671 行・blob `13d9faf4…`、日本語版は 181,739 B・1,673 行・blob `7b390e34…`。
- **形:** 見出し 35 の水準・順序は原文と `headings.tsv` の 35 行と一致する。表の列数・空行・箇条の印も全行で一致する。
- **URL と固有名:** URL 643 出現は順序・綴りとも一致する。数値の差は B22.md の 9 件と一致する。
- **追加の有無:** 原文にない事実・出典・評価の追加は、軽6・軽7 の表現の強さを除いて見つからなかった。原文の推量（「見られる」「推定」「未確認」）は保たれている。
- **規範の語:** `must` 9・`must not` 2・`may` 6・`may not` 2・`need to` 1・`should`/`shall` 0 で、B22.md と一致する。
- **リンクと引用:** 08-02 JA L47・08-04 JA L47・L666・L668・L1766 の 5 件の相対リンクと、08-04 英語版 L664・L666・L1764 の引用見出し 3 件は解決した。
- **日本語版の本文:** 削除と置き換えは 0 件。Check 2a の 11 件は全て原文の括弧で、新しい注記の付け違いはない。「処理系」は 12 行とも `language implementation`、「エフェクトハンドラ」は 2 件とも `（effect handler）`。
- **規約と時刻:** 改造の文書の差分に、手元の絶対パス・`work/`・`private/` への参照・docs/todo へのリンクはない。09:19:38〜09:42:55 の 23 分 17 秒は合う。

## 情報

1. 「純粋性」の 3 件（JA L1568・L1572・L1624）に注記がない。07-04 と同じ扱いにする。
2. 「契約」の 3 件（JA L1591 の Component Model、JA L1628 の APPA の 2 件）に注記がないのは、言語の外の概念の契約を外す決まりに従っており、条件を満たす。
3. `check_terms.py` を原文の版の用語集（`892867ded`）で動かすと Check 1 の術語は 47 件と多く出る。記録の値は既定の用語集によるもので、台本の既定と記録は合っている。
4. B22.md 第 9.2 節の L1028 の Swift の扱いは、原文の食い違いとして扱うかを設計者が決めるときの材料になる。
5. 出典の見出しの `Sources` と `Sources:` が混ざるのは、原文の「出典」と「出典:」の違いをそのまま保ったものである。

## 判定（後半）

08-03 の英語版と日本語版は、中1・軽1〜軽9 を直し、情報 1 の「純粋性」を 07-04 と同じ扱いにしたうえで B23 へ進めてよい。08-04 の Check 4 と日本語版の 5 件のリンクは、08-03 を置いたことで閉じた。
