# RV-D10-EN.18 のレビュー

- 日付: 2026-11-29
- 担当: Claude（Opus）
- 対象: 枝 `m014/d10-en` のコミット `4d06d302d7c748ff565473e75b1b44981d01a7b9`（D10-EN.18）。内容は次の三つである。
  - RV-D10-EN.17 の処置。設計者の決定による「副次的な通信」→ `secondary communication` を含む。
  - 07-04 の 21 見出しの英語と `headings.tsv`。
  - B18（07-04 L1–L454）の英訳 `d10/en/parts/07-04.part1.md`、`B18.md`、`RV-D10-EN.17-handling.md`。
- 基準: `4d8e1706e87eed8fcf54336f3ff93ff90aff64dd`（RV-D10-EN.17 を記録したコミット）。07-04 の原文は `docs/design/07-quality/07-04-formal-semantics.md` の L1–L454 で、`892867ded` からの差分が 0 行であることを確かめた。既訳章の原文は `892867ded` の章である。
- 方法: 読むだけとした。`git show/diff/rev-parse/grep/ls-tree/cat-file` と、scratchpad の一時の写しでの Python の照合を使った。写した `check_terms.py` で `python3 -I … --self-test` を走らせ、`SELF_TEST: OK (23/23 cases passed)` を得た。B18 の部分に Check 1〜7 を `--orig-start-line 1 --orig-end-line 454` で出し直し、処置した 6 章（07-01・07-02・07-03・02-05・06-01・01-12）にも Check 1〜7 を出し直した。cargo・lake・`spec_coverage.py` は走らせていない。レビューは一度だけとした。
- 確かめ方: 部分の英語版は、原文 L1–L454 の空行でない全行（表の行を含む）を元の行と対にして、節ごとに読んだ。あわせて、行数、空行の位置、見出し、決定の印の順序、表の列数、リンクの行き先、アンカー、バッククォートの中身の集合、数値、規範の語、日本語の文字の残りを機械で照合した。同じ概念の英語は、01-12（英語版と `892867ded` の原文）の同じ文と照らした。処置で変わった英語版の行は、全て元の行と対にして読んだ。日本語版の変わった行は、注記を除いて原文と照合した。

## 出力の完全さ

- 部分の英語版の行数と見出し: 454 行で、空行の位置は原文と全て一致する（末尾の L454 の空行も保たれている）。見出しは 6（H1 1・H2 3・H3 2）で、位置・水準・順序が一致する。コードブロックは原文・英語版とも 0 である。
- 決定の印: `[Decision]` 13・`[Provisional]` 0・`Rationale:` 19 で、行ごとの順序も一致する。L25 の 2 連の `理由:` も保たれている。
- 表の列数: 22 行（L217–L226・L422–L433）の全てで一致する。
- 日本語の文字の残り: 0 件である。
- 大きさと blob: 原文 180,482 B、英語版 186,088 B で、blob は `fd39ee4017502c01886790a8ece087c6b2bbeb03` である。いずれも B18.md 2.2 と一致する。
- バッククォートの中身: 一意な集合は原文・英語版とも 1,068 で、欠落も追加もない。出現数は 1,264 と 1,265 で、差は L91 の素の語 `data` のコード書体化の 1 件である。
- 数値: 差は全て、漢数字を算用数字にしたもの（B18.md の 12 行）、序数・語へ開いたもの（L244「第2欄」→ second、L429「4遷移」→ Four）、範囲の書き方の変更（L250「0〜255」→ `0..255`）、綴りの変更（L308・L310「行9」→ `row9`）、語順による位置の移動（L316「At2」→ `2 At`）であり、値の変更はない。
- リンク: 相対リンクは 10 で、行き先のファイルは全て原文と一致する。L5 で二つのリンクの順が入れ替わっているが、文の語順の変更による。出ていく日本語のアンカー 2 件は、英語のアンカーに直った（L15 は `02-05#scope-and-guarantees-of-interval-analysis`、L107 は `01-12#refinement-coefficients-and-primitive-operation-accounting`。どちらも英語版の見出しとして実在する）。
- `headings.tsv`: 860 行から 871 行になった。07-04 の 21 行は原文の出現順に並び、見出しの文字と水準も原文と一致する。既存の暫定 10 行は、英語を変えずに並べ替えただけである。（章, 日本語の見出し）の重複も、章の中の英語の見出しの重複もない。
- 既訳章から 07-04 へ入るアンカー: `docs/design/` の 19 件（00-04 L309・L310、01-12 L23・L100・L343・L344・L345・L978・L2696・L2729、02-05 L140、02-10 L229、03-06 L272・L303・L881、06-06 L141、07-01 L100、07-03 L169・L173）が全て新しい見出しで解決し、B18.md 3.3 の一覧とも一致する。既存の暫定行を変えていないので、既訳章の修正は要らない。設計書の外から入る 10 件（AGENTS.md・workflow の 2 ファイル・formal/README.md）は、B18.md 6 の表と一致する。

## 確かめたこと

- B18 の Check 1〜7: 全て B18.md 3.1 と一致する。Check 1 123 件（term 10・conflict 12・ordinary 101）、Check 3 0 行、Check 4 5 件（部分の中では引用先がまだない見出しへの引用。L21・L27・L117・L159 と L31）、Check 5 65 件、Check 6 71 件（watch 11・glossary 60）、Check 7 132 件（en_matched 131）。Check 1 の term と conflict の 22 件の行と内訳も、B18.md 3.2 のとおりである。
- 処置した 6 章の Check 1〜7: handling 第 2 節の表と全て一致する。ただし、01-12 の Check 4 の値は記録の時点が違う（情報3）。
- 規範の語: 「なければならない」は L107 の 1 行 2 箇所で `must`。「てよい」の系は L39・L209・L374 の 3 行。「必要がある」は L42・L44 の 2 行で `needs to`。「できる」の系は L64・L70・L82・L87・L101・L107・L165・L242・L262・L290 の 10 行。以上は B18.md 3.1 と一致し、`may` の誤用はない。`should`・`shall` と大文字の RFC 2119 の語はない。原文の「得る」は 40 行あるが、全て「取得する」の意味であり、可能の意味のものはない。
- 「副次的な通信」: L153 は `isolation of underlying entities and secondary communication`、L252 は `isolation of secondary communication` である。原文はどちらも「OS の」を伴わないので、決定どおりである。同じ行の「実体」は `underlying entities`、「情報フロー制御」は `information-flow control` で、00-01・01-12・07-01 と揃う。
- 07-04 の 21 見出し: 原文の見出しの意味と合い、既訳章の同じ概念の英語とも揃っている（起点 → `path bases`、書式付き補間 → `formatted interpolation`、別本体 → `separate bodies`、信頼条件 → `trust conditions`、処理系 → `language implementation`。共通の H2 は決定 4 のとおり。H1 は README の章題 `Formal semantics and verification` と一致する）。
- 部分の英訳の品質: 定理の言明・前提・結論の取り違えはなかった。規則の向きを変える誤訳は、中1 の 1 箇所だけである。Lean の名前空間・モジュール名・定理名・ファイル名（`Exchange/ProofRecheckSound.lean` など）、件数（14 判断・76 枝・80 構成子・46 規則・444/458 行・25/75 条件など）、上限（40,960、倍率 10・1）、理由の文字列（`comparisonStepsExhausted` など）は全て元と一致する。L228 の 23 件、L278 の 76 構成子、L316 の 80 構成子、L382 の 46 規則、L449 の 19 型、L451 の 19 行の内訳の合計も原文どおりである。
- 原文の食い違いの記録（B18.md 4）: L107・L25・L453 の 3 件は妥当であり、訳でも意味を変えていない。
- 日本語版: 変わった行は 07-01 JA L74 と 06-01 JA L260 の注記だけで、注記を除くと原文 L72・L258 と一致する。「訳の元」の blob は、`docs/ja/design/` の全 43 ファイルで `git rev-parse 4d06d302d:docs/design/<章>` と一致する。処置した 7 章の大きさ・blob は、handling 第 2 節と B01・B08・B10・B16・B17 の表と一致する。
- 時刻: 開始 02:49:01 は基準のコミット（02:46:40）の後、終了 03:08:25 は対象のコミット（03:09:56）の前である。区間は 434 秒・64 秒・557 秒・計 1,164 秒で、単価は 557 秒 ÷ 176.3 KiB = 3.2 秒/KiB である。いずれも記録どおりである。
- 規約: 差分に、手元の絶対パス、`work/`・`private/` への参照、docs/todo へのリンクはない（`docs/todo` の一致は原文どおりの文字の参照だけである）。書いたファイルは 22 で、依頼文の「書くのは次だけ」の範囲の中にある。07-04 の本体と日本語版は変えていない。
- 確かめていないもの: `spec_coverage.py` の 935 件と、B18.md 7 の見込みの表の根拠は確かめていない。

## RV-D10-EN.17 の処置

- 中1（判定 1）: 閉じた。00-01 L37、01-12 L4965・L5119 は決定どおりに直った。両章の日本語版は L3 の blob だけが変わった。`docs/design/` に `side-channel` は残っていない。改造のディレクトリの一時の部分ファイルには残る（情報2）。
- 軽1〜軽4（判定 2）: 閉じた。13 箇所を元の行と対にして読み直し、全て修正案どおりで、新しい誤りはなかった。B17.md 4 #7 と、Check 1（07-03 19 件）・Check 5（07-02 7 件）の記録も、出し直した値と一致する。
- 軽5（判定 3）: 閉じた。2 箇所は `（built-in effect）` に直った。Check 2a は 0 件で、B16.md・B17.md 5 に行がある。
- 軽6（判定 4）: 閉じた。B17.md 3.1 は「できる」の系 47 行、「てよい」の系 6 行になった。
- 判定 5・判定 6: 閉じた。02-05 L920 は `cascading diagnostics` に直り、`derived diagnostic` の残りはない。blob と表の更新は上のとおりである。
- 情報1・3・4・5: 確認済みである。21 見出しの先決め、暫定行の保持、アンカーの英語化、時刻の書き分けは全て行われた。ただし、B19・B20 の「副次的な通信」の形の注意を「次の回に付ける条件」4 に書く。

## 所見の件数

重 0、中 1、軽 5、情報 5。

## 中

### 中1: L209・L334 の Lean の構成子 `some` を英語の数量詞に読み、条件の意味が変わった

- 場所: `d10/en/parts/07-04.part1.md`。L209: `requiring value conditions on some ordinary-value slots of Γ`（原文は「Γ の some の通常値の位置に値の条件を要求する」）。L334: `some type slots include continuations as well, and all some slots of snapshots in type-annotation predicates are handled …`（原文は「some の型の位置には継続も含み、型注釈の述語にある snapshot の全 some slot は …」）。
- 問題: 原文の some は、文脈の項目が `Option.some` である位置を指す。L209 の英語は「Γ の通常値の位置の一部に」と読める。全ての `some` の位置に要求する条件が、存在の条件に変わる。L334 も「いくつかの型の位置」と読める。01-12 の同じ文は、`some` をコード書体にして訳している（L4914 は ``requires value conditions at ordinary-value `some` slots of Γ``、L3314 は ``at all slots of Γ having a `some` type, including continuation slots``）。
- 修正案: 01-12 に揃える。L209 は ``requiring value conditions at ordinary-value `some` slots of Γ`` とする。L334 は ``Slots having a `some` type include continuations as well, and all `some` slots of snapshots in type-annotation predicates are handled via References and Pred.bind_congr.`` とする。コード書体にすると、Check 3 は `added_or_replaced` を 2 行報告する。素の語のコード書体化（RV-D10-EN.17 の先例）として B19.md に記す。

## 軽

### 軽1: 01-12 と同じ概念の英語が揺れている（造語 `well-fitting` を含む）

- 「適格な具体化・範囲列」→ `well-fitting`: L402（3 箇所）・L404・L408・L418。L119 の「適格な入力」も同じ語である。01-12 は、同じ「全ての適格な具体化」を `all admissible instantiations` とする（`TelBodyTy` の同じ文を含め 8 箇所）。01-12 の見出し「旧判断の適格な入力」は `Well-formed legacy inputs` である。`well-fitting` は `docs/design/` のどこにもない語で、依頼文の「造語を作らない」にも合わない。修正案: L402・L404・L408・L418 は `admissible`（`all admissible (closed) instantiations`、`admissible range lists`）、L119 は `well-formed inputs` とする。
- 「保持」→ `held` と `retained` の混在: 01-12 の見出しは「保持要求と組み込みの遷移」→ `Held requests and built-in transitions` で、本文も `held request/target/endpoint` に揃っている。部分では、保持要求・保持対象・保持端点・保持した絶対対象が 13 箇所（L157・L238・L246・L248（3）・L252・L264・L268・L328・L370・L378・L392）で `retained` になっている。一方、L149 の保持対象は `held targets` である。修正案: これらを `held` に揃える。「保持済みの本体」（L72 など、`retained bodies`）は別の語なので残す。
- 「実入口」→ `real entry point`: 部分の 5 箇所（L70・L93・L101・L105・L111 付近）。01-12 は、同じ「実入口」を `actual entry point` とする（17 箇所中 14 箇所）。02-05 L884 には `real entry points` が 1 箇所あり、既訳章の中でも分かれている。修正案: 07-04 は 01-12 の `actual entry point` に揃える。02-05 L884 は B23 で揃える。

### 軽2: 原文にない語の追加（3 箇所）

- L31 の ``preservation of typing, adequacy, range closedness, observation shape, and resource-table well-formedness for all permitted responses``: 原文は「許すすべての応答の型・適格性・範囲閉性・観測の形・資源表の整形式」で、「保存」はない。修正案: ``typing, adequacy, range closedness, observation shape, and resource-table well-formedness of all permitted responses``。
- L318 の `over all well-fitting closed range lists of matching kinds`: 原文は「種類の合う全ての閉じた範囲列」で、「適格」はない。修正案: `over all closed range lists of matching kinds`。
- L246 の `the six entries—two checks, two projections, two widenings—`: 原文は「チェック・射影・拡大の六項目」で、内訳を書いていない。修正案: `the six entries of checks, projections, and widenings`。
- B18.md 2.2 の「書き足した・書き換えた文 0 件」も、直した後の状態に合わせて確かめる。

### 軽3: 理由の文の論理と文法、文頭の `Scope`

- L101 の理由: 原文は「採る候補と判定は全候補を検査した場合と同じであり、受理の後の候補の検査は判定を変えない」で、二つの理由を並べている。英語は ``Because the adopted candidate and verdict match …, checking candidates after acceptance does not change the verdict.`` で、因果の向きが逆になった。修正案: ``Rationale: The adopted candidate and verdict are the same as when all candidates are checked, and checking candidates after acceptance does not change the verdict.``
- L89 の理由: ``Rationale: Because … whereas …, so inputs are not rejected …`` は、文として成り立っていない。修正案: ``Rationale: The language implementation writes both equality and key flags on key type parameters, whereas the standard table writes only the key flag; this avoids rejecting inputs over different encodings of the same constraint.``
- L52 の `Scope covers desugaring …`: 原文は「対象は…」である。本章では `Scope` がモジュールと解析の名前でもあるので、文頭で紛れる。修正案: `The targets are desugaring and constraints of …`。

### 軽4: 用語集の英語 `range` を別の概念に当てた（逆の向き）

- 場所: L410 の `hold vacuously over that range`。原文は「その範囲だけ空に成り立つ」（その限りで）であり、操作の対象の範囲（用語集の `range`）ではない。Check 1 は通るが、逆の向きの誤用である。修正案: `hold vacuously only to that extent`。

### 軽5: B18.md の記録の漏れ

- 3.1 の数値の照合: 差の列挙が「漢数字 12 行と L310・L429」だけになっている。L244（第2欄 → second）、L250（0〜255 → `0..255`）、L308（行9 → `row9` が 2 箇所）、L316（At2 → `2 At`）が漏れている（値の変更はない）。
- 3.1 の規範の語の一覧: 「られる」（可能）の L27「見つけられる」→ `To catch` と、L64「得られる」→ `obtainable` が載っていない。修正案第 1.1 節の表は「〜られる」を `can` の系に含めている。
- 修正案: 二つの一覧に追記する。次の回からは、抽出の語に「られる」（受け身でなく可能のもの）を含める。

## 情報

### 情報1: B18 の英語版の品質

454 行を全て元の行と対にして読み、定理の言明・前提・結論・反例の向き、信頼条件と主定理の前提の区別（受理を主定理の前提に入れないこと、`TargetAgreement` を構成の主定理の前提に入れないことなど）、件数と識別子を変える誤訳は中1 の 1 箇所だけだった。機械の照合では、行・見出し・印・表・リンク・アンカー・識別子の集合が全て合う。記録の件数は、軽5 を除き、全て出し直した値と一致した。

### 情報2: 結合済みの一時の部分ファイルが残り、`side-channel` の旧の英語を含む

`d10/en/parts/01-12.part1.md`〜`part4.md` と `02-05.part1.md`・`part2.md` は、結合後も追跡されている。`01-12.part4.md` の L955・L1109 には `side-channel communication` が残る。修正案第 8.3 節は「結合・検証してから…一時パートを削除する」としている。B21 の結合の後か B23 で、これらを消すかどうかを取りまとめが決める。それまでは、`git grep` の結果を読むときに部分ファイルを除く。

### 情報3: 処置の記録の 01-12 の Check 4 は、見出しの表の更新前の値である

handling 第 2 節の表は、01-12 の Check 4 を 20 件としている。これは更新前の `headings.tsv`（4d8e1706e）で出した値と一致する。21 見出しを加えた後の値は 15 件である（07-04 の確定見出しへの 5 件が解決した）。誤りではないが、どの時点の値かを書き分けるとよい。

### 情報4: 全章で揃える候補（B23）

- 「エラー型」: 部分は L312・L336 で `failure type(s)` とした（用語集の `error type †` との衝突を避けるため）。一方、01-12 は Fail の「エラー型」を `error type` としている（L1143・L1159・L1171 など）。07-04 の選び方の方が用語集と紛れないので、B23 で 01-12 の側を揃えるかを決める。
- 「従来の署名形成」: 01-12 L3934・L3936 は `legacy signature formation`、部分の L404・L406 は `traditional signature formation` である。L404 の原文は同じ文で「旧系」と「従来の」を区別しているので、部分の訳し分けにも理由がある。全章でどちらに揃えるかを B23 で決める。
- 07-04 の見出し「区間解析の独立交換の読者」→ `Standalone exchange reader …` は既存の暫定行で、用語集の `standalone mode` と語を共有する（Check 6 の watch）。01-12 と 02-05 は「独立入力」を `independent input` とする。見出しを変えるなら、01-12 L2696・07-03 L169 と同じ起動で直す必要がある。今回は変えなくてよい。

### 情報5: 次の回 B19（07-04 L455–L871）の注意

- 範囲: 175.1 KiB。見出しは 5 つ（L637・L655・L683・L703・L793）で、全て確定行にある。
- 「副次的な通信」: L836・L849 は、どちらも原文が「OS の副次的な通信」である。決定どおり `secondary OS communication` とする。B20 の L977 も同じ形である。B18.md 5 と handling の「同じ英語を適用する」は、`secondary communication` と読めるので注意する。
- 出ていく日本語のアンカー 4 件は、次の英語に直す。L763: `01-03#visibility-first-release`。L843: `02-08#value-representation` と `02-09#memory-management`。L849: `07-01#what-each-mechanism-guarantees`。
- B20 は「形式化で仮定するもの」（L793〜）の途中の表（L872）から始まる。B19 の終わりの段落と表の見出しの訳は、B20 の起動で読み直せるように B19.md に記す。

## 判定

英語版（正）は、次の回 B19（07-04 L455–L871）へ進めてよい。部分の英語版はまだ本体へ入っていないので、次の回の冒頭で `parts/07-04.part1.md` を直してから B19 を訳す。直すものは次のとおりである。

1. 中1: L209・L334 の `some` を、01-12 L4914・L3314 の形に直す。
2. 軽1: 同じ概念の英語を 01-12 に揃える。L119・L402・L404・L408・L418 の `well-fitting` を `admissible`（L119 は `well-formed`）にする。保持の 13 箇所を `held` にする。実入口を `actual entry point` にする。B19 以降もこの英語で訳す。
3. 軽2: L31・L318・L246 の追加を除く。
4. 軽3: L101・L89 の理由の文と、L52 の文頭を直す。
5. 軽4: L410 を `only to that extent` にする。
6. 軽5: B18.md 3.1 の数値の差と規範の語（「られる」）の一覧を補う。
7. 直した後に、部分に Check 1〜7 と大章の追加検査を出し直し、B18.md 2.2（大きさ・blob）・3 を更新する。

## 次の回に付ける条件

1. 用語集と違う英語を選びたくなったら、選ばずに止めて問う（前の回から続ける）。用語集にない語は、まず 01-12 の同じ文・同じ概念の英語を `git grep` で探し、それに揃える（軽1 の形）。01-12 にない新しい英語の術語を作らない。迷ったら止めて問う。01-12 と 02-05 で既に分かれている語は、選んだ側と理由を B19.md の「迷った点」に書く。
2. Lean の構成子・定数（`some`・`none`・`true`・`ret` など）を英語の普通の語として訳さない。原文で素の語でも、01-12 の同じ文がコード書体なら同じ形にする（中1 の形）。
3. 原文にない語・内訳・限定語を足さない（軽2 の形）。理由の文は、原文の並列と因果の向きを保つ。文頭に `Scope` などモジュール名と同じ語を一般の語として置かない。
4. 「副次的な通信」は、原文に「OS の」「OS が行う」があれば `secondary OS communication`、なければ `secondary communication` とする。B19 の L836・L849 は前者である。語・行・理由を B19.md に書く。
5. 出ていく日本語のアンカー 4 件（情報5）を英語に直し、`parts/` の段階で解決を確かめる。部分の中の引用見出しが別の部分にある場合は、Check 4 の件数と行を記す。
6. 規範の語は、「なければならない」「てよい」「でよい」「必要がある」「できる」「られる（可能）」を、活用形（「てよく」「でよく」「てもよく」「でき、」「できた」）を含めて機械で一覧にし、件数と行を全て記録する。数値の差は、語へ開いたもの・範囲の書き方の変更を含めて全件を列挙する（軽5 の形）。
7. Check 1・Check 5〜7 の結果を全件読む。用語集の英語が出ていても、原文の語が用語集の概念でない行（軽4 の形）を拾う。
8. 部分の出力は `d10/en/parts/07-04.part2.md` に書き、`check_terms.py` は `--orig-start-line 455 --orig-end-line 871` で当てる。一度の起動で終えられない見込みになったら、部分の英語版を書き終えた所で止め、残りを B19.md に書く。起動の開始と終了の時刻を、分かれた場合も含めて全て記録する。
