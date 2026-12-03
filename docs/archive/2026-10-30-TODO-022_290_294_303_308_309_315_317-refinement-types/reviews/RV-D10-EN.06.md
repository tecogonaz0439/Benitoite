# RV-D10-EN.06 のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 枝 `m014/d10-en` の `7b54064a4596def5796456ad01ed285da8ce30a6`（D10-EN.06: RV-D10-EN.05 の処置と照合の台本 `d10/en/tools/check_terms.py` の改訂、B01〜B05 への再適用による直し、B06 の `d10/en/parts/01-12.part2.md` と `d10/en/batches/B06.md`）
- 基準: `aa7b8acdc`（前回のレビューを記録したコミット）。原文は `892867ded` の日本語の章。
- 方法: 読むだけ（`git show/diff/hash-object`、一時の写しでの Python の照合、`python3 -I check_terms.py --self-test` と part2 への照合、小さな例での台本の試行）。cargo・lake は走らせていない。レビューは一度だけとした。
- 英訳の確かめ方: `01-12` の L1435〜L2838 は、元と英語版の行の数が一致する（1,404 行）。コードのブロックの外の全ての行を元と英語版の対にし、四つの区間（L1435〜L1800、L1801〜L2150、L2151〜L2500、L2501〜L2838）に分けて、区間ごとに先頭から末尾まで読んだ（同じレビューの文脈を受け継ぐ分担の読み手が並行して読み、所見はこの記録の担当が元と対にして確かめ直した）。抜き取りではない。必要な箇所は `formal/` の定義を読んだ（`matchAlternativesEnv_models`、`eraseArmsAt` など）。

## 確かめたこと

- B06 の英訳の意味: 区間解析の直接引数と固定の定義域、Range・Result の評価規則、Integer64 の加減乗除・剰余・負号、本体の識別と局所環境、束縛の保存と比較・if・短絡・Integer パターン・guard・return の局所規則、土台の解析と健全性、予算の状態・計上・局所走査・式とフロー、別本体の発見、検査全体の駆動、独立入力・独立交換の読者、検査済みの値の小モデル、操作の対象の範囲の領域と被覆は、どれも元の意味のとおりである。定理の表の前提と結論、量化（任意の limits・ctx・fuel・Parameters、「だけ」「〜の場合だけ」「両方」）、否定の向き、上限ちょうどの成否は保たれ、保証を強めた・弱めた箇所はない。ただし、件数の定義の一つで対応が崩れた（中1）。Lean・Rust の識別子、定理の名前、数値（`340282366920938463426481119284349108225`、100,000、1,000,000、53 構成子など）と診断の符号（`E0340`・`W0404`）に落ちと取り違えはない。
- 規則・数式・Lean のブロック: 14 個（`lean` 6、`math` 8）は、開始行・終了行・言語の印と中身の全行が元とバイトで一致する（変えた行 0、空白を変えた行 0）。英語版に日本語の文字は残っていない。B06.md 3.3 の記録と一致する。
- 決定の印と規範の語: 【決定】33・理由 30 が `[Decision]` 33・`Rationale:` 30 に行ごとに対応する。【方針】はない。大文字の `MUST`・`SHALL`・`SHOULD` と `should` はない。L2457 の「必要がある」は `is required` であり、`must` を使っていない。
- 用語集の術語と B05 との揺れ: 到達記録は `evaluation trace`（B06 の 5 か所とも）、対象構文の評価関係は `evaluation relation for the target fragment`（節名の引用は B05 の見出し `Evaluation relation for the interval analysis target fragment`）、構文的な到達可能性は `syntactic reachability`、中心定理・主定理は B05 と同じく `main theorem(s)`、「従来」の `legacy`・`existing` の使い分けも B05 と同じである。範囲の正規形を `canonical form` としたことは、`Range.Canonical` と型の正規形（`normal form`）の区別に合う（B06.md 5）。揺れは軽3 に挙げる。
- 照合の台本: part2 への照合の結果（`term` 4 件）は B06.md 3.2 と一致し、残りの 4 件の理由は妥当である。L2103 の「選択肢」の 3→2 は「その選択肢」を主語に畳んだもので、意味を保つ。
- 節名の引用とリンク: 同章の節名の引用（`Closed target-input evaluation in interval analysis`・`Base interval analysis and soundness`・`Saving and guaranteeing independent inputs in interval analysis`・`Standalone small models of checked values`・`Domain and covering of operation target ranges` など）は、part1・part2 の見出しと一致する。相対リンクは全て解決し、01-03 の `#visibility-first-release` も解決する。07-04 への暫定のアンカー 2 件と `"Exchange format versions"` は `headings.tsv` と一致する。
- 規約: part2 に、手元の絶対パス、`work/`・`private/` への参照、docs/todo へのリンクはない。
- RV-D10-EN.05 の処置:
  - 中1: 日本語版 00-04 L245（2 か所）・L247 は `（normal form）` になった。英語版 00-04 の定義の欄の落ち（L134・L149・L216・L272・L354 など 17 か所）は元を読んで確かめ、いずれも元の内容を戻している。L216 は「作業ディレクトリによらない」が根のモジュール名の解決に掛かるように直った。残りの 33 件＋14 件には件ごとの理由がある。
  - 中2: 設計者の追加決定が `proposal.md` 第 0 節の決定 5・3.2・8.4 の項目 1 に反映され、B05.md 3.3b に空白を変えた 37 行の一覧がある。B06 は空白を変えた行が 0 なので、この決定の適用はない。
  - 軽1: L528・L1114 の de Bruijn の削除、L1070 の書き足しの削除、L834 の `instead of getting stuck` の置き換え（元の「そのような定義では、E-Super の遷移が終わらない」に合う）、L1400 の二文への分割、L651 の `below` への戻しと B05.md 4 #2 の記録を確かめた。
  - 軽2: L343・L345・L1132 の直しと、「必ず抜ける／抜けない」の `terminating statement` 系への統一（L518・L587・L588・L589・L593・L597・L609 など）を確かめた。L587 の `must not be a terminating statement` は元の「必ず抜けないものに限る」に合う。
  - 軽3: `proposal.md` 3.1 にインラインコードの中の日本語のメタ変数の規則が加わり、B05.md 3.3c に 3 か所の一覧がある。
  - 軽4: L578・L596・L1003 の節名が他章の見出しに合い、先決めの見出し 15 件と B06 の 2 件が `headings.tsv` に暫定行として入った。
  - 軽5: 台本の改訂を小さな例で試した。同じ行に「到達記録」が二度あり英訳が一度だけのとき Check 1 は `orig=2, en=1` を報告し、日本語版の注記の漏れは Check 2b が報告する。`--self-test` は 7 ケースとも通る。日本語版 01-02 の「選択肢」には L687（`（選択肢、alternative）`）・L698・L701・L1111 に注記が付いた。
  - 直した 68 か所: 英語版 00-04・01-02・01-07・part1 と日本語版 00-04・01-02・01-03・01-04・01-06・01-09・01-11 の差分を語の単位で全て読んだ。日本語版の変更は注記の追加と訳の元の blob だけで、本文は変わっていない。英語版の直しに新しい誤りは見つからなかった（01-02 L635 の `orphan instances` は用語集の「孤立した実装」に合う）。
  - 訳の元: 日本語版 16 ファイルの先頭の blob SHA-1 は、全て対象版の英語版の `git hash-object` に一致する。part1 の blob（`252b167ec…`）と part2 の blob（`ca580b323…`）も記録と一致する。

## 所見の件数

重 0、中 1、軽 4、情報 3。

## 中

### 中1: 件数の定義で、二つの項目と二つの条件の対応を `or` で崩した

- 場所: `01-12.part2.md` L2600（「区間解析の予算付きの別本体の発見」の `incompleteWhole`・`wholeBudgetSkipped` の段落）。
- 元: 「発見済み未解析の項目はembedded.stopped、残る元定義はReport.stoppedが全体原因の場合だけ加える」
- 英訳: `discovered unanalyzed entries and remaining original definitions are added only when `embedded.stopped` or `Report.stopped` is whole-scoped`
- 問題: 元は「発見済み未解析の項目」には `embedded.stopped`、「残る元定義」には `Report.stopped` が全体原因であることを、それぞれの条件とする。英訳は二つの項目と二つの条件を一つにまとめ、どちらかの条件が成り立てば両方を加えると読める。予算で打ち切った件数の定義であり、読んだとおりに数えると元と違う件数になりうる。
- 修正案: `discovered unanalyzed entries are added only when `embedded.stopped` is whole-scoped, and remaining original definitions only when `Report.stopped` is whole-scoped`

## 軽

### 軽1: 原文に無い語・目的・因果の追加と、規則の範囲を狭めた結合

- L2465: 「Models と正常評価を前提とする」を `assuming only Models and normal evaluation` とした。`only` は元にない（修正案 1.1）。修正案: `only` を削る。
- L2308: 「呼び出し側の作業領域に保持する」の `temporary` は元にない。修正案: `in the caller's working region`。
- L2451: 独立した二文（「…SuccessAt を使う。任意の深さで成功した値に NormalCovered を要求する」）を目的の `to` でつないだ。修正案: 二文に戻す（`…; they require NormalCovered on succeeded values at arbitrary depth`）。
- L2527: 二文（「…連結しても原因を保つ。別の範囲の事象と警告のキーの一致は不可能である」）を `because` でつないだ。B05 の軽1（L1400 の `so`）と同じ型である。修正案: 二文に戻し、`Events in disjoint spans cannot match warning keys.` とする。
- L2193: 独立した文「構造の内部の値から整数の事実を推測しない」を `bindPat` の括弧の中の `without inferring …` に入れたため、Block の束縛全般の規則が `bindPat` だけの規則に狭まって読める。修正案: 括弧の外の独立した文に戻す（`Integer facts are not inferred from structural interiors.`）。
- L2149: 「入口で局所位置を走査して番号列を作らず、入口後に追加した位置だけへ新しい番号を付ける」を `resetRanges` の文に結合したため、主語が入口（`analyzeBase`）から `resetRanges` に移った。RV-D10-EN.05 軽5 の 00-04 L216 と同じ型である。修正案: 別の文に分け、`The entry point does not traverse existing local slots to build an ID list and assigns fresh IDs only to slots added after entry.` とする。

### 軽2: 意味のずれ・条件の強さの変化・語の落ち

- L1465: 「操作はハンドラで差し替えられるため」を `can be intercepted by handlers` とした。「差し替える」は実装の置き換えである。修正案: `Because handlers can replace the implementation of operations`。
- L1522: 「導出の欠落によって正常値の保証を空虚にしないため」の `without missing derivations` は「導出を欠かさずに」とも読める。L1638 は同じ趣旨を `preventing missing derivations from making guarantees vacuous` と訳している。修正案: `so that missing derivations do not make normal-value guarantees vacuous`。
- L1565: 「接頭辞だけを保持できる」の「できる」（許容）を事実の記述にした。修正案: `and can retain only a prefix of slots added thereafter`。
- L1714（例の表の shadow の行）: 「同じ二引数の加算の値」の「同じ」が落ち、新旧の二つの位置を足すとも読める。修正案: `the value of the addition on the same two arguments`。
- L1838: 「一般の積は top とあふれ可能性が真」を `mayFail = true` とした。L1815 は演算のあふれ可能性（overflow possibility）と `mayFail` を区別している。修正案: `general products have top and overflow possibility true`。
- L2111: 「いずれかの選択肢の対応する入口の存在から」を `for any alternative` とした。`any` は全称とも読める。Lean の `matchAlternativesEnv_models` は一つの `alt ∈ alternatives` についての前提であり、存在である。修正案: `for some alternative`。
- L2112: 「腕の共通の束縛数との一致があれば」の「一致」が落ちた（`plus shared binder count of the arm`）。修正案: `plus agreement with the arm's shared binder count`。
- L2220: 「到達記録との一致を要求できないため」を `they cannot match an evaluation trace` とし、「一致を要求できない」を「一致し得ない」に強めた。修正案: `since matching with an evaluation trace cannot be required, they give no unconditional failure guarantee`。
- L2390: 「その警告を別の保存列へ移す」の「別の」が落ちた。修正案: `to the separate saved list`。
- L2564: 「内部の bodyWork_normal では bodyRootKey との開始キーの一致を使い」を `aligns start keys with bodyRootKey` とし、一致を前提として使う側を作る側のように訳した。後半の `constructs that alignment`（本体の公開入口）と主体が重なる。修正案: `Internal bodyWork_normal uses start-key agreement with bodyRootKey`。
- L2621〜L2623（`listSpread`・interpolation・`tryResultDie` の行）: 述部の「独立入力とする」が落ちた。隣の L2617・L2618 は `becomes an independent input` と書く。修正案: 各行の末尾に `, each as an independent input` を加える。
- L2638: 「枠を確保できなければ内部を呼ばず」を `skips body` とした。呼ばないのは `captureIndependent` であり、本体（body）と紛れる。修正案: `does not call captureIndependent`。
- L2677: 「成否によらず元の先行順の接頭辞を取得し」を `on stop` に狭めた。修正案: `acquire a prefix of the original preorder regardless of outcome, and the full list only on completion`。

### 軽3: 同じ日本語の語の英訳の揺れ（part2 の中と part1 との間）

- 「番号」: L1717 の「番号の取得」を `key acquisition`、L1836 の「番号」を `keys` とした。同章のほかの箇所（L1900・L2396 付近など）は index か ID であり、キー（key）は別の語である。修正案: `index acquisition`、`indices`。
- 「対象構文」: L2696 と L2707 だけ `target syntax`（`Target-syntax erasure` など）とし、part1・part2 のほかの全箇所と用語集は `target fragment` である。修正案: `Erasure into the target fragment`、`without changing the target fragment` など。
- 「全値域」「値域」: L2713 だけ `full range`・`within that type's range` とし、ほかの 11 か所（part1 の 4 か所、part2 の 7 か所）は `full domain` である。range は「範囲」の訳語と衝突する。修正案: `full domain`、`within that type's domain`。
- 「保存枠」: L2574・L2637 の `saved slot` は、同じ部の「枠」の訳（`work frame`・`result frame`・`output frames`）と合わず、`slot` は「局所位置」（`local slot`）の訳語と衝突する。修正案: `saved frame`。
- 「引数」: L1934 は同じ行で `Parameter list` と `shift <arg-count> i` を混ぜた。元はどちらも「引数」である。修正案: どちらかに揃える（B06.md 3.3c の記録も合わせる）。
- 「定数倍」: L2211 の `scaling` は、見出し（`Constant scaling`）とほかの箇所の `constant scaling` と合わない。
- 「元環境」: L1943 の `same source environment` は source がソースコードとも読める。L2133 の `same original environment` に揃える。
- L2495: 主語を省いた「…へ範囲を広げる」を `Scope extends to …` とし、大文字の `Scope` が同章の Scope 検査の名前と読める。修正案: `This extends the scope to …`。
- part1 との揺れ: 「標準束縛表」は part1 L1330 付近が `standard-binding table`、part2 が `standard binding table`（9 か所）である。「専用の位置」は part1 L1328 が `dedicated builder positions`、part2 L2193 などが `dedicated slot` である。修正案: B08 で結合するときに part2 の形（`standard binding table`・`slot`）へ揃える。
- 根拠: 用語集が術語の英語の正であり、同章の中で同じ概念に別の語を使わない（AGENTS.md「文章の規範」）。照合の台本は用語集の見出し語だけを数えるので、これらの語の揺れは検出しない。

### 軽4: 記録の数の食い違いと、本文のコード要素への置き換えの無記録

- `RV-D10-EN.05-handling.md` 3.2 は、修正の件数を「計 66 箇所」と書いた後に「合計 68 箇所」と書く。日本語版 01-06 の行は「9 箇所（…合計 11 語）」と書き、箇所と語の数え方が混ざっている。修正案: 箇所の数か語の数のどちらかに揃え、総数を一つにする。
- part2 L2532・L2534・L2566 で、日本語の語「次キー」「番号未取得」を `` `next` ``・`` `unidentified` `` とコードの名前で書いた。どちらも同じ節の `Context.next`・`StopClass.unidentified` に実在し、意味は合う。ただし、元はコード要素ではない日本語の語であり、`proposal.md` 3.1 の「日本語のメタ変数の英訳」の外の置き換えで、B06.md に記録がない。修正案: B06.md 3.3c に「コードの名前で書いた語」として加えるか、ふつうの英語（`next key`・`not yet identified`）にする。

## 情報

### 情報1: B06 の速さと品質

271.6 KiB を 10 分 08 秒で訳した。会話の要約が一回起きた後の回だが、用語集の術語の揺れはなく、揺れたのは用語集にない語（軽3）だけである。規則・数式・Lean のブロックは 14 個とも日本語を含まず、元とバイトで一致した。所見は件数の定義の一か所（中1）を除けば、語の追加・落ちと記録の細部であり、品質は B05 と同じ水準である。

### 情報2: 小さな語の補い

L2829 の「名前の種類を見ず」の `effect-name kinds` は effect を補った。文脈上は正しいが元にない。L2402 の「中心の NormalSoundness・WarningSoundness と既存の主定理」は、中心定理と主定理がどちらも `main` になり区別が消える。直すかは任意である。

### 情報3: 照合の台本の Check 2b の数え方

小さな例で、同じ行の一度目に注記があり二度目に注記がない術語も Check 2b が報告することを確かめた。B08 で 01-12 の日本語版を作るとき、注記を最初の出現だけに付ける書き方なら、2b の残りの検出が多くなる。B08 の担当は、2b の検出のうち同じ段落の二度目以降の出現を、件ごとでなく規則として理由を書いてよいかを先に決めておくとよい。

## 判定

B07 へ進めてよい。中1 は一行の直しなので、B07 の起動の中で直すか、B07 と並行の処置の回で軽1〜軽4 とまとめて直せば足りる。軽3 の語の揺れのうち `target fragment`・`full domain`・番号（index）は、B07 でも同じ語が出るので、B07 の依頼文に訳語を書いておくとよい。

## 次の回の量について

B07（L2839〜L4010、269.2 KiB）も単独の起動とするのがよい。B06 の所見は、全行を対にして読まなければ見つからない一語の落ちと結合（中1、軽1・軽2）であり、二回分をまとめるとレビューの側で全行を読めない。B07 は Scope の局所解析の規則の表を含み、件数・条件の対応（中1 の型）を特に読む。
