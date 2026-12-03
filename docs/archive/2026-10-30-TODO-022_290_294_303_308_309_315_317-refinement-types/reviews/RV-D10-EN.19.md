# RV-D10-EN.19 のレビュー

- 日付: 2026-11-29
- 担当: Claude（Opus）
- 対象: 枝 `m014/d10-en` のコミット `48a11e7dc6113f45b8207135e854cf7cae3326c3`（D10-EN.19）。内容は次の二つである。
  - RV-D10-EN.18 の処置。`d10/en/parts/07-04.part1.md` の 27 行の修正、`B18.md` の更新、`reviews/RV-D10-EN.18-handling.md`。
  - B19（07-04 L455–L871）の英訳 `d10/en/parts/07-04.part2.md`（417 行）と記録 `B19.md`。
- 基準: `0139c7b07aa58e63c58658085a0997e2c9bc2905`（RV-D10-EN.18 を記録したコミット）。07-04 の原文は、基準のコミットの `docs/design/07-quality/07-04-formal-semantics.md`（1,877 行・775,730 B）である。差分の対象は改造のディレクトリの 5 ファイルだけで、07-04 の本体と日本語版は変わっていない。
- 方法: 読むだけとした。`git show/diff/hash-object/log` と、一時の写しでの Python の照合を使った。写した `check_terms.py` で `python3 -I … --self-test` を走らせ、`SELF_TEST: OK (23/23 cases passed)` を得た。部分 1 には Check 1〜7 を `--orig-start-line 1 --orig-end-line 454` で、部分 2 には `455`〜`871` で出し直した。cargo・lake・`spec_coverage.py` は走らせていない。
- 読んだ範囲: 部分 2 は、原文 L455–L871 の空行でない全行（表の 51 行を含む）を元の行と対にして全て読んだ。標本読みはしていない。部分 1 は、処置で変わった 27 行を全て元の行と対にして読んだ。同じ概念の英語は、01-12（英語版と `892867ded` の原文）・用語集・部分 1 と照らした。

## 出力の完全さ

- 行数と見出し: 417 行で、空行の位置は原文と全て一致する（L586–L587・L591–L592 の連続空行と、末尾 L871 の空行を含む）。見出しは H3 が 5 つ（L637・L655・L683・L703・L793）で、位置・水準・順序と英語が `headings.tsv` の確定行と一致する。
- 決定の印: `[Decision]` 20・`[Provisional]` 3・`Rationale:` 8 の計 31 で、行ごとの順序も一致する。
- 表の列数: 51 行の全てで一致する。日本語の文字の残りは 0 件である。
- 大きさと blob: 原文 179,337 B（175.1 KiB）、英語版 185,184 B、blob `167c7f8f4a88d1635fa101820042268d538288b4`。いずれも B19.md 2.1 と一致する。
- バッククォートの中身: 一意な集合は原文・英語版とも 1,138、出現数は 1,360 と 1,360 である。違いは、日本語を含むコード書体 2 件（L823 `%Format.<基本型名>`、L847 の三欄の説明）の英訳だけで、B19.md と一致する。
- 数値: 算用数字が食い違う行は 8 行（L707・L711・L715・L727・L751・L779・L783・L791）で、全て「除数0」→ `zero divisor`、「全ビットが1」→ `all-ones` のように語へ開いたものである。漢数字（十四・十一・二十五など）は全て値を保っている。値の変更はない。
- リンク: 外部 1 件（L705）は元のとおりである。出ていく日本語のアンカー 4 件は英語化された（L763 `01-03#visibility-first-release`、L843 `02-08#value-representation`・`02-09#memory-management`、L849 `07-01#what-each-mechanism-guarantees`）。4 件とも英訳済みの章の見出しとして実在する（01-03 L240、02-08 L17、02-09 L19、07-01 L45）。リンクの文字は各章の H1（`Names, scope, and modules`・`Virtual machine`・`Runtime`・`Security model`）と一致する。
- 01-12・02-05・01-05 の引用見出し（`Closed target-input evaluation in interval analysis`・`Surface checking and acceptance with refinements`・`Core calculus formalization with refinements`・`Syntax`・`Operators`・`Surface-to-local Scope analysis correspondence`・`Result laws and concrete examples of two-argument dictionaries`・`Post-body checks`・`Exhaustiveness checking`）は、全て英語版の見出しとして実在する。

## 確かめたこと

- B19 の Check 1〜7: 全て B19.md 3.1 と一致する。Check 1 は 110 件（term 11・conflict 6・ordinary 93）、Check 3 は 2 行（added_or_replaced 2。L823・L847）、Check 4 は 7 件、Check 5 は 107 件、Check 6 は 74 件（watch 3・glossary 71）、Check 7 は 143 件（en_matched 136）。Check 1 の term と conflict の 17 件の行と内訳も B19.md 3.2 のとおりである。conflict の 6 件は全て「受理・比較・警告・信頼の範囲」（`scope`）であり、操作の対象の範囲（`range`）を別の語にした行はない。
- Check 4 の 7 件: 部分の行と原文の行の対応（L193=原文 L647、L237=L691、L238=L692、L243=L697、L245=L699、L341=L795、L401=L855）と、引用先の見出しの位置（L19・L54・L881・L1094・L1789）は、B19.md 3.3 のとおりである。L647 の引用先 L1098 が見出しではなく【決定】の段落であることも、原文で確かめた。
- Check 7 の非一致 7 件（L551・L685・L836×2・L837・L849×2）: B19.md 5 の判断は妥当である。L551 の「問い合わせ」→ `query` は、01-12 の同じ会計の文（L3850 など）と同じ英語である。
- 規範の語: 機械の抽出で、「なければならない」は L731 の 1 行（`must`）、「てよい」の系は L479・L836 の 2 行（`may`）、「必要がある」は 0 行、「できる」の系は 17 行、「られる（可能）」は 7 行（受け身の L549 は除く）であり、B19.md 3.1 と一致する。`may` の誤用、`should`・`shall`、大文字の RFC 2119 の語はない。
- 「副次的な通信」: L836・L849 は、原文がどちらも「OS の副次的な通信」であり、決定どおり `secondary OS communication` になっている。
- 前の回で決めた英語: 「実入口」は部分 2 の全てで `actual entry point` である。「適格な具体化」は `admissible instantiation(s)` で、`well-fitting` はない。「保持要求・保持対象・保持した endpoint」などの連体の「保持」は全て `held` である。
- Lean の構成子・定数: 原文がコード書体の `true`・`some`・`none` は全て保たれている。原文が素の語の L577 `true`・L715 `false`・L832 `none`・L870 `none` は、英語の普通の語として訳した箇所がない。
- 規則・件数・識別子の取り違え: 部分 2 の全行で、定理の名前、前提と結論の向き、信頼条件と主定理の前提の区別を変える誤訳は、中1 の 1 箇所だけだった。件数（458・444 行、80・47・16 行、28 署名、31 = 30 + 1 条件、18 + 1 + 10 欄、74 + 11 + 12 = 97 規則、23 宣言 × 2 = 46 行、27 = 23 + 4 宣言、14 実行、53 構成子、10 構成子、105）は全て原文と一致する。
- 時刻: 開始の 03:34:58 は基準のコミット（03:27:28）の後、終了の 03:53:24 は対象のコミット（03:54:36）の前である。区間は 289 秒・685 秒・計 1,106 秒、単価は 685 秒 ÷ 175.1 KiB = 3.9 秒/KiB で、全て記録どおりである。B20（L872–L1529）251,893 B（246.0 KiB）と B21（L1530–L1877）164,018 B（160.2 KiB）の大きさ、7 節の残りの見込み 1.35〜2.46 時間の合計も、記録どおりである。
- 規約: 差分に、手元の絶対パス（`/Users/`・`file:///`）、`work/`・`private/` への参照、docs/todo へのリンクはない。`docs/todo` が現れるのは、原文どおりの文字の参照 2 件（L521・L651 の `(TODO-nnn in docs/todo)`）だけで、01-12 の書き方と同じである。B19.md 4 #2 の原文の食い違い（L799 の「後述」の引用先 L655 が前にある）と、6 節の `formal/README.md` L286 の `## 構成` は、原文で確かめた。
- 確かめていないもの: `spec_coverage.py` の 935 件。

## RV-D10-EN.18 の処置

- 判定 1（中1）: 閉じた。L209 は ``requiring value conditions at ordinary-value `some` slots of Γ``、L334 は ``Slots having a `some` type include continuations as well, and all `some` slots …`` になり、01-12 L4914・L3314 と一致する。
- 判定 2（軽1）: 閉じた。
  - `well-fitting` は部分 1 から消え、L119 は `well-formed inputs`、L402（3 箇所）・L404・L408・L418 は `admissible` になった。
  - 保持の 13 箇所は `held` になった。原文の行ごとに「保持」と `held` の数を照らし、`held` が「保持」でない語に入った箇所はないことを確かめた（L157 の「保持する」→ `hold`、L328 の「保持する」→ `preserved` など、動詞の箇所は元の訳のままである）。`retained bodies`（L72）も残っている。
  - 「実入口」は 5 箇所（L70・L93・L101・L105×2）が `actual entry point` になった。原文の「実入口」は L1–L454 にこの 5 箇所しかない。RV-D10-EN.18 の「L111 付近」は位置の書き違いであり、handling の行の方が正しい。
- 判定 3〜5（軽2〜軽4）: 閉じた。L31・L246・L318・L52・L89・L101・L410 は、全て修正案どおりである。新しい誤りはない。
- 判定 6（軽5）: 閉じた。B18.md 3.1 に、数値の差の 6 行と「られる（可能）」の 6 行（L27・L64・L111・L211・L292・L300）が加わった。原文の機械の抽出でも、この 6 行だけである。
- 判定 7: 閉じた。部分 1 の 454 行・186,022 B・blob `901cf1058053436b81a06c2f576ae1faadb9dc2f`、Check 1 124 件・Check 3 0 行・Check 4 5 件・Check 5 64 件・Check 6 71 件・Check 7 132 件は、出し直した値と一致する。handling の表の 27 行・各行の番号も、実際の差分と一致する。
- 情報 1〜5: 確認済みである。情報 5 の 4 アンカーと `secondary OS communication` は、部分 2 に入っている。

## 所見の件数

重 0、中 1、軽 6、情報 5。

## 中

### 中1: L711 の「剰余0の成功」を `success of modulo 0`（0 による剰余の成功）と訳し、意味が逆になった

- 場所: `d10/en/parts/07-04.part2.md` の原文 L711 の行（部分の L258）。英語は ``independent examples distinguish minimum-value quotient overflow from success of modulo 0``。
- 原文: 「最小値の商のあふれと剰余0の成功を区別する独立例を含む」。
- 問題: 原文の「剰余0」は、剰余の結果が 0 であることを指す（最小値を −1 で割ると商はあふれ、剰余は 0 で成功する）。`modulo 0` は「0 を法とする剰余」すなわち除数 0 と読める。同じ段落では除数 0 を警告の原因（`zero-divisor`）としているので、英語は「除数 0 の剰余が成功する」という、段落の規則と矛盾する主張になる。
- 修正案: ``independent examples distinguish overflow of the minimum-value quotient from a successful remainder of 0``。

## 軽

### 軽1: L707 の理由の文に主節がない

- 場所: 原文 L707 の行。英語は ``Rationale: In addition to local interval and warning guarantees, to match child normal values and reached events at the same occurrences and compose them over whole expressions.``。
- 問題: 不定詞の句だけで終わっており、文として成り立っていない（RV-D10-EN.18 軽3 の L89 と同じ形）。原文は「〜に加え、子の正常値と到達した事象を同じ出現で対応させて式全体へ合成するためである」で、因果の向きは一つである。
- 修正案: ``Rationale: Beyond guarantees of local intervals and warnings alone, child normal values and reached events are matched at the same occurrences and composed over whole expressions.``。

### 軽2: 原文にない語の追加（3 箇所）

- L701 の ``never treating missing guides or unprovable obligations as success``: 原文は「案内のない場合と証明できない場合を成功としない」で、「義務」はない。`obligation` は用語集の「篩の義務」（`refinement obligation †`）と紛れる。修正案: ``never treating missing guides or unprovable cases as success``。
- L849 の ``effective host/port of any explicit Host header``: 原文は「明示された Host の実効 host/port」で、「任意の」と「ヘッダ」はない。修正案: ``effective host/port of the explicitly specified Host``。
- L719 の ``leaves the statements and axioms of the two main propositions unchanged``: 原文は「中心命題の文面と公理は変えない」で、「二つの」はない。ほかの行では原文の「中心二命題」を `two main propositions` としており、この行だけが原文にない数を足している。修正案: ``leaves the statements and axioms of the main propositions unchanged``。
- B19.md 2.1 の「書き足した・書き換えた文 0 件」も、直した後の状態に合わせて確かめる。

### 軽3: L709 の「全域外の失敗」から「全」が落ち、同じ段落の中で英語が揺れている

- 場所: 原文 L709 の行。``add_always_overflows_sound shows out-of-domain failure when normal arguments are obtained``。
- 問題: 原文は「全域外の失敗」である。同じ段落の「全域外の判定」と L727 の「全域外」は `wholly-out-of-domain` と訳しているのに、ここだけ `out-of-domain` になった。`always_overflows`（常にあふれる）の言明が、一部があふれる場合と区別できなくなる。
- 修正案: ``shows wholly-out-of-domain failure when normal arguments are obtained``。

### 軽4: L868 の `HasHttp` の掛かり先が変わった

- 場所: 原文 L868 の行。``… and the record constructor of `Http.ClientRequest` (five fields: `ModelHttp.clientRequestDecl`, via `HasHttp`).``。
- 原文: 「…と `Http.ClientRequest` のレコードの構成子（五つの欄。`ModelHttp.clientRequestDecl`）を宣言したどのプログラムについても全体の信頼条件を満たす（`HasHttp`）」。
- 問題: 原文の `HasHttp` は「これらを宣言したプログラムについて全体の信頼条件を満たす」の全体に付く。英語では、レコードの構成子の括弧の中に入った。また、`five fields:` のコロンの後に `clientRequestDecl` を置いたので、それが五つの欄の名前の一覧に読める。
- 修正案: ``It has the entries in the table below and, for any program declaring constructors `Ok` and `Err` of `Result`, the two constructors `InvalidUrl` and `Scope` of `Http.RequestCheckError`, and the record constructor of `Http.ClientRequest` (five fields; `ModelHttp.clientRequestDecl`), satisfies full trust conditions (`HasHttp`).``。

### 軽5: 読み違えやすい英語（2 箇所）

- L847 の ``This guarantee holds along normal type-checked program paths and does not justify a host passing invalid values to internal raw calls.``: 原文は「…経路の保証であり、ホストが内部の raw 呼び出しへ不正な値を渡した場合まで正当化しない」で、保証が及ぶ範囲の限定である。英語の `does not justify a host passing` は「ホストが不正な値を渡すことを是認しない」とも読める。修正案: ``This is a guarantee along normal type-checked program paths and does not extend to cases where a host passes invalid values to internal raw calls.``。
- L469 の `covering all signed names` と `all signed names of the synthesized table`: 原文は「署名を持つ全名前」「合成表の全署名の名前」である。`signed names` は「署名した（電子署名の）名前」とも読める。修正案: `all names with signatures`、`the names of all signatures of the synthesized table`。

### 軽6: 「網羅性の判定」の英語が章の中で揺れている

- 場所: 原文 L689 の表の行は ``exhaustiveness decision and its soundness``。L699 は ``Exhaustiveness checking is defined as …``、部分 1 の L29 も `exhaustiveness checking` である。
- 問題: 同じ原文の語「網羅性の判定」に二つの英語を当てている。01-12 の同じ語（L657）と用語集の「網羅性の検査」は `exhaustiveness checking` であり、`exhaustiveness decision` は 01-12 に 0 件である。
- 修正案: L689 を ``exhaustiveness checking and its soundness`` にする。

## 判断の分かれる点（直さなくてよい）

- L645 の ``Lean requires home, so Rust's Error and R0302 when home is unbound lie outside that model's guarantees``: 原文は「Lean の home は必須であり、…はその模型の保証外」で、並列の「であり」を `so`（因果）にした。原文の意味からは因果の読みが自然なので、誤りとはしない。条件 3 を厳しく当てるなら `, and` にする。
- L685 の ``The stage 2 formal verification consists of …``: 原文は「形式検証の段階 2 の形式化は」で、「形式化」が「形式検証」に吸収された。意味は変わらない。
- L823・L847 のコード書体の中の日本語の英訳（Check 3 の 2 行）: 前者はメタ変数、後者は欄の説明であり、英訳は妥当である。B21 の日本語版では原文の日本語に戻す。

## 情報

### 情報1: B19 の英語版の品質

417 行を全て元の行と対にして読んだ。規則の向き、信頼条件と主定理の前提の区別（受理を主定理の前提に入れないこと、`TargetAgreement` の唯一の欄、`CompletedSimulationResponseContract` と親の契約の使い分けなど）、件数と識別子を変える誤訳は中1 の 1 箇所だけだった。機械の照合では、行・見出し・印・表・リンク・アンカー・識別子の集合が全て合う。記録の件数・大きさ・blob・時刻は、全て出し直した値と一致した。

### 情報2: Check 3 は、原文で素の語の識別子をコード書体にした追加を報告しない

RV-D10-EN.18 中1 の修正案は、部分 1 の L209・L334 の `some` のコード書体化で Check 3 が `added_or_replaced` を 2 行報告すると見込んだ。実際は 0 行である。`check_terms.py` の Check 3 は、英語版だけにある識別子のうち、原文の行に素の語として現れるものを `added` に数えないためである（L1360–L1364）。記録（handling・B18.md の 0 行）は道具の出力と一致しており、誤りではない。この形の追加は大章の追加検査（バッククォートの一意集合と出現数）でしか見えないので、次の回からも素の語のコード書体化は集合の差として記す。

### 情報3: 動詞・名詞の「保持」は `retention`・`retained` で訳している

連体の「保持要求・保持対象・保持した endpoint」は全て `held` である。一方、名詞・動詞の「保持」は、L644「GC と待つ IO の保持」→ `retention`、L729「保持項目数」→ `retained items`、L765「保持数」→ `retained counts`、L841・L843（2 箇所）・L847・L851 の「対象・要求の保持」→ `retention` である。01-12 も `retention` を 29 回使っており、決定（連体の「保持」は `held`）とは食い違わない。B23 で全章を照らすときの参考に記す。

### 情報4: 全章で揃える候補（B23）

- 「従来の」: 部分 2 は L559「従来の型・効果の支持」・L573「従来の計算」を `legacy` とし、部分 1 は L404・L406 で `traditional` とした。RV-D10-EN.18 情報4 の「従来の署名形成」と同じ論点として、B23 で決める。
- L799 の「後述の『篩を含む形式化の信頼条件』」: 引用先 L655 は前にある（B19.md 4 #2）。訳は原文どおり `below` だが、英語版を本体へ入れると誤った方向を指す。原文の誤りとして、B21 か B23 で取りまとめが扱いを決める。

### 情報5: B20 への引き継ぎ（B19.md 2.3）

2.3 の L857 の表の見出し、L868・L870 の英語、L977 の `secondary OS communication` は、B20 の起動でそのまま使える。次の三つも、B20 で同じ英語を使うべき箇所として依頼文に加えるとよい。

- L873–L874 の表の行は、L857–L859 と同じ見出しと `Reference.get`・`Reference.set` の行（`Mutable cells`・`Store rules`）である。
- L881 の段落（「`delta_typed` は検査と射影の項目について空に成り立たない…」）は、L866 と同じ形の文である（`does not hold vacuously for checking entries …`）。
- L1098 の【決定】の段落の「At の選択添字の局所の由来と受理」は、L647 が `"Local provenance and acceptance of At selected indices"` として引用している。B20 の訳は、この英語と同じ語にする。

## 判定

英語版（正）は、次の回 B20（07-04 L872–L1529）へ進めてよい。部分の英語版はまだ本体へ入っていないので、次の回の冒頭で `parts/07-04.part2.md` を直してから B20 を訳す。直すものは次のとおりである。

1. 中1: L711 の `success of modulo 0` を ``a successful remainder of 0`` の形に直す。
2. 軽1: L707 の理由の文を、主節のある文に直す。
3. 軽2: L701 の `obligations`、L849 の `any … header`、L719 の `two` を除く。
4. 軽3: L709 の `out-of-domain failure` を `wholly-out-of-domain failure` にする。
5. 軽4: L868 の `HasHttp` を、全体の信頼条件を満たすことの括弧へ移し、`five fields:` のコロンをセミコロンにする。
6. 軽5: L847 の `does not justify` の文と、L469 の `signed names`（2 箇所）を直す。
7. 軽6: L689 の `exhaustiveness decision` を `exhaustiveness checking` にする。
8. 直した後に、部分 2 に Check 1〜7 と大章の追加検査を `--orig-start-line 455 --orig-end-line 871` で出し直し、B19.md 2.1（大きさ・blob）・3 を更新する。

## 次の回に付ける条件

1. 用語集と違う英語を選びたくなったら、選ばずに止めて問う（前の回から続ける）。用語集にない語は、まず 01-12 の同じ文・同じ概念の英語を `git grep` で探し、それに揃える。同じ章の中で同じ原文の語に二つの英語を当てない（軽6 の形）。01-12 と 07-04 の部分で既に分かれている語は、選んだ側と理由を B20.md の「迷った点」に書く。
2. Lean の構成子・定数（`some`・`none`・`true`・`false`・`ret` など）を英語の普通の語として訳さない。原文で素の語でも、01-12 の同じ文がコード書体なら同じ形にする。
3. 原文にない語・数・内訳・限定語・ヘッダ名などの補いを足さない（軽2 の形）。「全」「常に」「ちょうど」のような量化の語を落とさない（軽3 の形）。理由の文は主節を持つ完全な文にし、原文の並列と因果の向きを保つ（軽1 の形）。括弧の中の定理名・条件名は、原文と同じ句に掛ける（軽4 の形）。
4. 算術・剰余・除数・あふれ・範囲の端の文は、数式の意味を英語で読み直して、原文の主張と同じになることを確かめる（中1 の形）。
5. 「副次的な通信」は、原文に「OS の」「OS が行う」があれば `secondary OS communication`、なければ `secondary communication` とする。B20 の L977 は前者である。語・行・理由を B20.md に書く。
6. 出ていく日本語のアンカーを英語に直し、`parts/` の段階で英訳済みの章の見出しに当てて解決を確かめる。部分の中の引用見出しが別の部分にある場合は、Check 4 の件数と行を記す。情報5 の三つ（L873–L874、L881、L1098）は、部分 2 の英語に揃える。
7. 規範の語は、「なければならない」「てよい」「でよい」「必要がある」「できる」「られる（可能）」を、活用形を含めて機械で一覧にし、件数と行を全て記録する。数値の差は、語へ開いたもの・範囲の書き方の変更を含めて全件を列挙する。素の語のコード書体化は Check 3 に出ないので、大章の追加検査の集合の差として記す（情報2）。
8. Check 1・Check 5〜7 の結果を全件読む。用語集の英語が出ていても、原文の語が用語集の概念でない行を拾う。
9. 部分の出力は `d10/en/parts/07-04.part3.md` に書き、`check_terms.py` は `--orig-start-line 872 --orig-end-line 1529` で当てる。一度の起動で終えられない見込みになったら、部分の英語版を書き終えた所で止め、残りを B20.md に書く。起動の開始と終了の時刻を、分かれた場合も含めて全て記録する。
