# RV-D10-EN.13 のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 枝 `m014/d10-en` の二つのコミット。`1ff8e2539e26f120f3f6eaae49d38e08a4473584`（D10-EN.13: RV-D10-EN.12 の処置、02-09 の両版、02-10 の英語版）と `dd315a098539daf9f5911e831a1380c532e720f4`（D10-EN.13b: 前の成果の確認、02-10 の英語版の 6 行の直し、02-10 の日本語版、02-11 の両版、`d10/en/batches/B13.md`・`headings.tsv`）。
- 基準: `f84e4c9d5`（RV-D10-EN.12 を記録したコミット）。原文は `f84e4c9d5` の日本語の章（B13 の 3 章は `892867ded` と差分 0 行）。
- 方法: 読むだけ（`git show/diff/archive/rev-parse/ls-tree`、scratchpad の一時の写しでの Python の照合、写した `check_terms.py` の `python3 -I … --self-test` と、B13 の 3 章・処置した 02-05〜02-08・既訳 27 章への Check 1〜5 の実行）。cargo・lake は走らせていない。レビューは一度だけとした。
- 確かめ方: 02-09〜02-11 の英語版は、全行（空行を除く全て）を元の行と対にして節ごとに読んだ。あわせて、行数・空行の位置・見出しの数と水準・決定の印の順序・コードブロック・バッククォートの中身（二重のバッククォートを含む）・診断の符号・数値・リンクの行き先・アンカー・規範の語を、行ごとに機械で照合した。日本語版は、差分の操作列（difflib）で、先頭の注意書きの行を除く全行について、原文との差が注記（`（English）` と原文の括弧の先頭の `English。`）の挿入だけであることを確かめ、注記の英語が直前の日本語の術語の用語集の英語であるかを全件照合した。

## 出力の完全さ

- 英語版（02-09〜02-11）: 行数と空行の位置は原文と一致する（489・540・130 行）。見出しは 21（H1 1・H2 3・H3 17）・21（同）・10（H1 1・H2 3・H3 6）件で、位置・水準・順序も一致する。決定の印は `[Decision]`・`[Provisional]`・`Rationale:` が 59/39/28・48/25/15・14/12/6 件で、行ごとの順序も原文と一致する。日本語の文字は残っていない。コードブロックは 02-10 の 8 件だけで、全てバイト一致する。診断の符号は全行で一致する。バッククォートの中身は、二重のバッククォートを正しく扱って照合すると、原文のコード要素の欠落は 02-09 L291 の `s`（軽1）だけであり、02-10 L85・L105・L227・L387 の Check 3 の `missing=1, added=18` は B13.md 3.2 のとおり台本の誤検出である。日本語を含むインラインのコードの英訳 9 行 14 箇所は B13.md 3.3 の一覧と一致する。数値の差は 20 行あるが、全て「2 乗」→ quadratic、「2倍」→ double、「16 進数」→ hexadecimal、「除数0」→ division by zero、「一行目」→ line 1、リンクの文字の `03-10` → 章題、などの表記の差であり、値の変更はない。
- 日本語版（02-09〜02-11）: 491・542・132 行（先頭の注意書きと空行の 2 行を含む）。先頭の注意書きの行を除く全行で、原文との差は注記の挿入だけである。注記は 679・555・174 件（計 1,408 件）で、B13.md 2 の記録と一致する。注記の英語は、直前の日本語の術語の用語集の英語と全て一致する。例外は 02-10 JA L42 の `正規形（normal form）`（用語集は「正規形」= canonical form、「型の正規形」= normal form）だけであり、これは既知の B23 の申し送りの 6 と同じ扱いになる（情報3）。ただし、注記そのものが誤っている箇所が 3 か所ある（中1・中2）。
- 「訳の元」の blob: `docs/ja/design/` の全 28 ファイルで、`git rev-parse dd315a098:docs/design/<章>` と一致する。
- 大きさと blob: 原文 106,209・96,815・25,136 B（計 228,160 B）、英語版 94,846・90,600・22,699 B（計 208,145 B）、日本語版 118,401・106,474・28,741 B（計 253,616 B）、英語版の blob `a7244632…`・`2b0cf498…`・`59f88196…`、日本語版の blob `29f775b6…`・`3b24de98…`・`190497d9…`。全て B13.md 2 の表と一致する。
- `headings.tsv`: 598 行から 652 行になった。内訳は、B13 の暫定 15 行を確定 52 行に置き換え、未訳章の暫定 17 行（03-09 4・03-10 1・06-01 7・06-04 3・06-09 1・07-03 1）を加え、02-07 の行を `Implementation limits` に直したものである。（章, 日本語の見出し）の重複はない。B13 の 52 行は、原文と英語版の見出しに順に一致する。暫定の 17 行の日本語の見出しは、未訳章の原文に H3 として全て実在する。
- 02-10 の英語版の 6 行の直し（D10-EN.13b）: `1ff8e2539` と `dd315a098` の差は L71・L99・L116・L169・L300・L302 の 6 行だけで、B13.md 1 の表と一致する。02-09 の英語版は D10-EN.13b で変わっていない。

## 確かめたこと

- 自己検査: 写した `check_terms.py` で `python3 -I check_terms.py --self-test` は `SELF_TEST: OK (18/18 cases passed)` となった。
- B13 の Check の件数: 既定の用語集で走らせると、Check 1 は `term=17/29/3`・`conflict=3/7/3`・`ordinary=79/70/39`、Check 2a は 0・0・0、Check 2b は `standalone=7/1/2`・`paren=0/0/0`・`compound=5/36/1`、Check 2c は 0・0・0、Check 3 は `missing=0/1/0`・`added=10（7 行）/27（10 行）/1（1 行）`、Check 4 は 0・0・0、Check 5 は 43・47・9 件となった。全て B13.md 3.1・3.2 と一致する。
- Check 4 の既訳全 27 章: 計 69 件（0 件は 13 章）で、B13.md 3.6 の表と章ごとに一致する。B12 の処置の後の 73 件から減った 4 件（00-03・01-03・02-02・02-04 で各 1 件）も表の差と合う。
- 処置した 02-05〜02-08 の Check の件数は、処置の記録の第 2 節と一致する（02-05 の Check 4 は 3、02-08 は 1）。
- アンカー: B13 の英語版から出るアンカーは 23 件である。内訳は、既訳章と B13 の章どうしの 8 件、`headings.tsv` の暫定行に一致する 15 件で、切れたものはない。既訳章から B13 の章へ入るアンカーは、英語版・日本語版とも全て解決する。未訳章から入る日本語のアンカー 4 件（03-06 L243・L373、06-01 L371、07-04 L843）は、B13.md 3.4 に記録されている。日本語版の相対リンクのうち行き先のないものは、未訳の 03・06・07 部へのものだけである。
- 規範の語: 「てはならない」は 02-11 L92 の 1 行だけで、`must not` と訳されている。「てよい」は 02-09 L137・02-10 L304・02-11 L22 で `may` と訳されている。02-09 L298 の「確かめなくてよい」は `do not need to` である。「必要がある」は 02-09 L137・L298・02-10 L71 で `needs to` であり、02-09 L381 の「使えればよい」は `only need to` である。`should`・`shall` と大文字の RFC 2119 の語はない。
- 02-09〜02-11 の英訳: 規則・決定・数値（4 MiB・k = 1・2^30・2^24・64 KiB・1 MiB・16 MiB・64 個のスレッド・1,000 回・512 KiB・256 MiB・10^10・100,000・10,000・16・549,697,585・約 18.2 倍・10 ms・32 要素・20 段/10 段・50 件・4096 バイト・8 件・40 個・2,000 文字・65,536 など）、診断の符号、識別子、Wasmtime の版と出典、【決定】【方針】と理由の付け方は全て元と合う。規則の向きを変える誤訳はなかった。所見は、用語集の英語を別の概念に当てたこと（中1・中2）、意味の小さな追加・弱め（軽1）、訳語の揺れ（軽3・軽4）である。
- 担当が判断を書いた語:
  - 「時計の起点」→ `clock origin`（02-09 L71・L463、02-11 L109）は妥当である。用語集の「起点」（`path base`）はパスの基準の種類であり、ここは単調な時計の基準時刻なので別の概念である。用語集の「根」の定義も「起点」を一般の語として使っている。日本語版がここに注記を付けなかったことも正しい。
  - 「言語のハンドラで処理した呼び出しの情報」（02-11 L124）は、「［通常の `Process.exit` と、言語のハンドラで処理した呼び出し］の情報」と読むのが正しく、用語集の「呼び出しの情報」（call stack）ではない。英訳と注記を付けなかった判断は妥当である。
  - 「処理系のテスト」→ `compiler tests` は、07-03 の既訳の章題 `Compiler testing strategy` に揃えたもので、妥当である。
  - 02-10 の 6 行の直しは全て原文に近づいている。L300・L302 は原文が「修正案を当てた後の行」であり、`lines with suggestions applied` で正しい。L94・L283 は原文が「置き換えを当てた後の行」であり、`replacements applied`・`post-replacement line` のままで正しい。L116 の条件の構造の直しも原文と合う。L99 の直しには軽1 の注がある。
- Check 5 の 99 件（B13.md 3.5）: 全件を英語版の対応行と読んだ。L280 の `language implementation limits` は主語と動詞であり、02-10 L168 の `host patterns matching` と 02-11 L81 の `parameters tail-calls` も語の境の重なりで、担当の判断は妥当である。ただし、02-09 L395・L423 の `dedicated/public + error type` は、前に語を足した形ではなく、用語集の † 語 `error type` を別の概念（Rust のエラー型）に当てた箇所である（中2）。これを除く 97 件の判断は妥当である。
- 規約: 差分に、手元の絶対パス、`work/`・`private/` への参照、docs/todo へのリンクはない（`TODO-` の一致は、改造のディレクトリ名と、02-10 L540 の原文どおりの「TODO-273 in docs/todo」の文字だけである）。書いたファイルは、D10-EN.13 が 17、D10-EN.13b が 6 で、全て二つの依頼文の「書くのは次だけ」の範囲の中にある。

## RV-D10-EN.12 の処置

- 中1: 閉じた。02-08 L102・L247・L321・L337・L411 は `interrupt request flag`（L102 は `reads the interrupt request flag`）になり、英語版の全章に `interrupt flag` は残っていない。日本語版の「中断の印」は 5 箇所全てに `（interrupt request）` が付いた（830 → 833 件）。B12.md 2・3・5 も処置に合わせて書き直された。
- 中2: 閉じた。02-07 L340・L342・L351・L353 は `Implementation limits`・`an implementation limit diagnostic`・`the implementation limit category`・`implementation limit L0112` になり、`headings.tsv` の行も直った。英語版の全章に `language implementation limit` と旧アンカー `#language-implementation-limits` は残っていない。02-10 L180 の引用名 `"Implementation limits" in the same chapter` も一致する。条件 2 の Check 5 と、自己検査の Case 18 が加わった。
- 軽1: 閉じた。7 箇所とも修正案のとおりである（02-06 L90・L131・L275、02-08 L229・L280・L418・L426）。
- 軽2: 閉じた。02-06 L117・L289、02-08 L421 は修正案のとおりである。
- 軽3: 閉じた。B12.md の見出しの数 `H3 18・H4 7`、大きさ・blob・注記数（計 1,746）、Check の件数、第 5 節が処置の後の事実に合う。
- 軽4: 閉じた。`orig_has_ja_bt` の除外は消え、Case 16 に `` `名前#関数` と `finalize` を使う。`` の組が加わった（`missing=("finalize",)`・`added=("finish","name#function")`）。Case 13 に、正の場合の assert（`(1, "範囲", "conflict")`）が加わった。docstring は実装に合う。ただし、二重のバッククォートの誤検出は残っている（軽5）。
- 軽5: 閉じた。02-05 の 5 行（と `parts/02-05.part2.md`）のリンクの文字は章題に揃い、B10.md 4 #4 に記録された。part1 と part2 を連結したものは本体の blob `58217b84…` と一致する。既訳 24 章の Check 4 の 73 件も記録された（B13 の後は 69 件）。
- 情報1: 閉じた。B12.md 4 #5 に記録された。
- 情報2: 閉じた。処置の記録の第 2 節の申し送りの一覧に、Check 2a の 135 件、Check 4 の 73 件、未訳章からの日本語のアンカー 3 件が加わった。
- 情報3・情報4: 処置不要として確認された。

## 所見の件数

重 0、中 2、軽 6、情報 5。

## 中

### 中1: 02-09 L80 の「相対パスを解決する起点」を `path base` と訳した

- 場所: 英語版 `docs/design/02-impl/02-09-runtime.md` L80（`The base directory is the path base for resolving relative paths.`）。日本語版 `docs/ja/design/02-impl/02-09-runtime.md` L82（`相対パスを解決する起点（path base）である`）。
- 問題: ここの「起点」は一般の語（始まりの点）である。用語集の英語版は「基準のディレクトリ」を `The starting point for resolving relative paths` と定義し、`path base` を「root・cwd・home・work・tmp のどれかを表す、基準のディレクトリの種類」と定義している。英語版の文は「基準のディレクトリは path base である」と述べることになり、用語集の二つの定義と食い違う。テストの実行器で実行ごとに与える基準のディレクトリは、五つの起点のどれかではない。日本語版も同じ注記を付けたので、一般の語を術語として示している。B13.md 5 は「時計の起点」を一般の語として扱ったが、同じ判断をこの行に当てていない。
- 修正案: 英語版 L80 を `The base directory is the starting point for resolving relative paths.` にする。日本語版 L82 の `（path base）` を外す。B13.md 3.2・5 に、この行を一般の語の「起点」として加える。

### 中2: 用語集の † 語 `call stack`・`error type` を、別の概念に当てた

- 場所:
  - (a) 英語版 02-09 L23（原文「処理系のスタックを使い果たさないよう」→ `so as not to exhaust the language implementation's call stack`）と L94（原文「処理系の呼び出しスタックに値の深さを対応させない」→ `the language implementation's call stack`）。
  - (b) 英語版 02-09 L395（原文「専用の誤りの型で返す」→ `returns a dedicated error type`）と L423（原文「公開の誤りの型がない」→ `lack a public error type`）。日本語版 02-09 L397・L425 の `誤りの型（error type）`。
- 問題:
  - (a) 用語集の `call stack †`（「呼び出しの情報」）は、VM がデータとして持つ呼び出しの枠とレジスタの全体である。L23・L94 は Rust の関数のスタック（処理系の自身のスタック）を指し、VM のデータのスタックとは逆の側の概念である。設計書はこの二つを区別する（02-01 の見出し `Function calls and the language implementation stack`、02-08 L225 の `the language implementation's stack`）。同じ章の L15・L59・L183・L269 の `call stack` は VM の側を指すので、L23・L94 と混ざる。
  - (b) 用語集の `error type †`（「誤りの型」）は、型検査器が報告済みの誤りの箇所に置く、どの型とも単一化する型である。L395・L423 の「誤りの型」は Wasmtime・Rust の誤りの型であり、別の概念である（L421 は `Rust error types` と書き分けている）。日本語版は注記で用語集の語に結び付けたので、誤りが明示された。原文も用語集の語を別の意味で使っており、原文の食い違いでもある（情報3）。
  - Check 5 は前に語が足された形を一覧にするだけなので、用語集の語を別の概念に当てた箇所は拾えない。(b) の 2 件は一覧に出たが、「Rust 側のエラー型」として妥当と判断された。
- 修正案:
  - (a) L23 を `so as not to exhaust the language implementation's stack`、L94 を `so value depth does not correspond to the language implementation's stack` にし、02-01・02-08 に揃える。
  - (b) L395 を `returns a dedicated Rust error type for each`、L423 を `also lack a public Rust error type` にする。日本語版 L397・L425 の `（error type）` を外す。B13.md 4 に、原文が「誤りの型」を Rust のエラー型の意味で使っていることを記録する（原文は直さない）。

## 軽

### 軽1: 英語版の意味の小さな追加・弱め・形の変更（9 箇所）

- 02-09 L354: 元は「書き込みが失敗するのは…場合などに限られる」であるが、英語版は `occur primarily in cases such as` で、「限られる」を弱めた。修正案: `write failures are limited to cases such as a pipe whose reader has already closed`。
- 02-09 L393: `Peak heap statistics therefore include` の `therefore` は元にない。修正案: `therefore` を除く。
- 02-09 L429: 元は「入れ子に呼ばず、…ホストのスタックを残す」の並列であるが、英語版は `Because …, sufficient host stack remains` と因果にした。修正案: `The VM and reference interpreter do not nest Rust calls for language calls, leaving the host stack this call needs.`
- 02-09 L291: 元は「上限 ÷ `s` のバイト数」で、コードは `s` だけであるが、英語版は散文を含めて `` `limit / byte length of s` `` を一つのコードにした。修正案: `` checks whether `n` exceeds the limit divided by the byte length of `s` ``。
- 02-10 L55: 元の「その効果に対応する入口を案内する」を `tailoring examples to the effect` と訳したため、「入口を案内する」が落ちた。修正案: `…, guiding to the entry point corresponding to each effect`。
- 02-10 L61: 元は「確定した番号は JSON に残す」であり、`preorder` は元にない（L65・L373 とは整合する）。修正案: `preserving the resolved number in JSON`。または、元の「番号」が先行順の番号を指すことを B13.md 5 に記録して残す。
- 02-10 L151: 元は「英大文字 1 文字」であり、`ASCII` は元にない。修正案: `one uppercase letter`。
- 02-10 L201: 元は「型の値域に由来する前提」であり、`solely` は元にない。修正案: `Premises derived from a type's value domain`。
- 02-10 L99: D10-EN.13b の直しの `a language implementation chapter` は、部の題 `Implementation design`（`02-impl/`）と揃わず、読みにくい。修正案: `each requested by a specification chapter or an implementation design chapter`。

### 軽2: 英語版の文の形・曖昧さ（3 箇所）

- 02-09 L164: 元「要求を処理する部品（要求と応答の方式では、外側の実行器が呼ぶ処理）」を `the handler called by the outer executor` と訳した。言語のハンドラ・ハンドラ表と紛れる。修正案: `the processing invoked by the outer executor`。
- 02-09 L316: `OOM resilience of OS kills, stop reporting, or unwinding itself is not guaranteed` では「OS の強制終了」が OOM 耐性の対象のように読める。修正案: `nor is resilience against OS forced termination, or OOM tolerance of stop reporting or unwinding itself, guaranteed`。
- 02-10 L157: 区分の名前「読み込みと字句」を `Loading and lexical` と訳したため、形容詞で終わっている。修正案: `Loading and lexing`（または `Loading and tokens`）。

### 軽3: 元にない `standalone` を足し、用語集の `standalone mode` と紛れる（6 箇所）

- 場所: 02-09 L302（「独自ストア」→ `the standalone store`。02-08 L473 は `the interpreter's own store`）、02-09 L387・02-11 L23（「run 単独」→ `standalone run`）、02-10 L349・L497（「既存の診断の JSON Lines」→ `standalone diagnostic JSON Lines`）、02-11 L7（「スクリプトを埋め込んだ実行ファイル」→ `standalone executables with embedded scripts`）。
- 問題: 用語集の `standalone mode`（スタンドアロンモード）は初回リリース版の実行の形である。`standalone run` は「スタンドアロンモードの run」とも読める。L349・L497 は「既存の」を別の語に置き換えている。
- 修正案:
  - 02-09 L302: `the interpreter's own store`。
  - 02-09 L387: `while a lone run invocation has its own owner`。
  - 02-11 L23: `a lone run invocation has a dedicated owner`。
  - 02-10 L349: `existing diagnostic JSON Lines`。
  - 02-10 L497: `Existing diagnostic JSON Lines format is unchanged.`
  - 02-11 L7: `executables with embedded scripts`。

### 軽4: B13 の中の訳語の揺れ（4 語）

- 「実行系」: 02-09 L5・L7 の `execution system` と、L77・L393・L431 の `external-function runtime`（02-08 L247 は `the runtime`）。修正案: L5・L7 を `(runtime, limits, and interruption)` にする。
- 「解放待ち」: 02-09 L77・L387・L393 の `deferred destruction queue` と、02-11 L90 の `pending releases`。修正案: 02-11 L90 を `deferred destruction queue` にする。
- 「見張り」: 02-09 L77・L387・L419 の `watchdog` と、02-11 L90 の `watcher`。修正案: 02-11 L90 を `watchdog` にする。
- 「転送」: 02-09 では一貫して `flush`（「出力の最後の転送」→ `final output flush`）であるが、02-11 L86 は `writer-thread forwarding`・`the final transfer`。修正案: `go through writer-thread flushing and completion waiting …, waiting for the final flush to complete …`。

### 軽5: 照合の台本の盲点（Check 3 と Check 5）

- 場所: `d10/en/tools/check_terms.py` の `BACKTICK_SPAN_RE`・`check_backtick_identifiers`・`check_prefixed_glossary_terms`。
- 問題:
  - (1) Check 3 は二重のバッククォート（``` ``…`…`…`` ```）を単一のバッククォートの組として区切る。そのため 02-10 の 4 行で見かけ上の差（`missing=1`・`added=18`）が出て、B13.md 5 は台本を直さずに記録した。誤検出が恒常的に混ざると、本物の欠落を読み落とす。B14 の 03-06 は 925 行で、バッククォートを含む行が 475 ある。
  - (2) Check 3 は、原文のコード要素が英語版で散文を含む大きなコードに吸収された場合を拾えない（軽1 の 02-09 L291）。
  - (3) Check 5 は、前の一語が停止語の一覧にあると読み飛ばす。また、用語集の語を別の概念に当てた形（中2）は対象の外である。
- 修正案:
  - (1) コードの区切りを CommonMark の規則（同じ数のバッククォートで閉じる）に合わせる。自己検査に 02-10 L85 の形を足す。
  - (2) 原文のコード要素が英語版の大きなコードの一部になった場合を `merged` として出す。
  - (3) 用語集の英語（特に † 語と `path base`・`call stack`・`error type`・`standalone`）が英語版の行にあり、原文の同じ行に対応する日本語の術語がない出現を一覧にする照合を加える（中2 (a) はこれで拾える）。

### 軽6: B13.md の記録の不足

- 1・6: D10-EN.13 の所要時間が記録されていない（「コミット記録外のため合算しない」）。B13 の単価と全体の見直しは、後半の 9 分 54 秒だけに基づいている。修正案: 取りまとめの記録から D10-EN.13 の起動の時刻を補うか、B13 の単価を「後半のみ」と明記して、見込みの計算から外す。
- 2: 「英語版で原文から書き足した・書き換えた文: 0 件」は、軽1 の語の追加と合わない。修正案: 軽1 の処置の後に書き直す。
- 3.2・5: 中1・中2 の処置（一般の語の「起点」と、Rust の「誤りの型」）を追記する。

## 情報

### 情報1: B13 の英語版と日本語版の品質

3 章の全行を元と対にして読んで、規則の向き・数値・符号・識別子を変える誤訳はなかった。行・見出し・決定の印・コードブロック・アンカー・規範の語は、機械の照合でも全て合う。日本語版も、注記を除いて原文とバイト一致する。所見は、用語集の英語を別の概念に当てた 3 語（中1・中2）と、意味の小さな追加と訳語の揺れに限られる。担当は「用語集と違う英語を選びたくなった」場合には止まる条件を守ったが、逆の向き（用語集の日本語を一般の意味で使った原文に、用語集の英語を機械的に当てる）には同じ注意が向いていない。

### 情報2: Check 4 の申し送りの件数の更新

処置の記録（RV-D10-EN.12-handling.md 第 2 節の 4）の 73 件は、B13 の後に 69 件になった（B13.md 3.6）。B23 は B13.md 3.6 の表を最新の起点として使うとよい。処置の記録の側にも、B13.md 3.6 が上書きすることを一行添えると拾い漏れがない。

### 情報3: 原文の食い違い（B13.md 4 への追加の候補）

- 02-09 L395・L423 の「誤りの型」は、用語集の「誤りの型」（型検査器の置き換えの型）と別の、Rust の誤りの型を指す（中2 (b)）。
- 02-09 L94 の「処理系の呼び出しスタック」と L23 の「処理系のスタック」は、02-01 の「関数の呼び出しと処理系のスタック」と語が揃っていない（中2 (a)）。
- 02-10 JA L42 の `正規形（normal form）`: 用語集は「正規形」を canonical form、「型の正規形」を normal form としている。範囲の正規形を normal form とするのは英語版の本文と合うが、B23 の申し送りの 6（正規形の注記の統一）に 02-10 L40 を加えるとよい。

### 情報4: B23 への申し送りに加える候補

- Check 5 を既訳の 24 章にも当てて読む。02-05〜02-08 だけでも 207・35・28・61 件あり、未読である。02-06〜02-08 の 124 件を抜き取ったところ、`language implementation limit` の形の誤りはなかった。
- 軽5 (3) の逆の向きの照合（用語集の英語があって、原文に対応する日本語がない行）を、既訳の全章に当てる。

### 情報5: 次の回の量

B14 は 03-01（24,823 B、134 行）と 03-06（153,054 B、925 行）で、計約 173 KiB である。B13（222.8 KiB）は二つの起動に分かれた。03-06 はバッククォートを含む行が多いので、軽5 (1) の台本の直しを先に済ませておくと、Check 3 の結果を信頼できる。

## 判定

英語版（正）は、次の回（B14: 03-01・03-06）へ進めてよい。次の回の冒頭で、次のものを直す。

1. 中1 の英語版 02-09 L80 と日本語版 02-09 L82 の注記。
2. 中2 の英語版 02-09 L23・L94・L395・L423 と、日本語版 02-09 L397・L425 の注記。B13.md 4 に原文の食い違いを記録する。
3. 軽1・軽2 の英語版 12 行（02-09 L164・L291・L316・L354・L393・L429、02-10 L55・L61・L99・L151・L157・L201）。
4. 軽3 の英語版 6 行（02-09 L302・L387、02-10 L349・L497、02-11 L7・L23）と、軽4 の英語版 02-09 L5・L7、02-11 L86・L90。
5. 軽5 の台本の直し（二重のバッククォート、コードの吸収、逆の向きの照合）と自己検査の例。軽6 の B13.md の記述と、情報2・情報3 の記録。
6. 英語版を直した 02-09・02-10・02-11 の日本語版の「訳の元」の blob を埋め直す。

## 次の回に付ける条件

1. 用語集と違う英語を選びたくなったら、選ばずに止めて問う（前の回から続ける）。
2. 逆の向きにも注意する。原文が用語集の日本語（起点・誤りの型・呼び出しの情報・中断の印など）を一般の意味や別の概念で使っている箇所に、用語集の英語と日本語版の注記を機械的に当てない。そう判断した箇所は、B14.md の「迷った点」に語・行・理由を全て載せる。
3. 軽5 (3) の照合（用語集の英語が英語版の行にあり、原文の同じ行に対応する日本語の術語がない出現）を章ごとに機械で一覧にして読み、B14.md に載せる。
4. 二重のバッククォートを正しく扱うように Check 3 を直してから、03-06 に当てる。誤検出を「既知」として残さない。
5. 起動が二つに分かれた場合も、両方の起動の開始と終了の時刻を B14.md に記録する。
