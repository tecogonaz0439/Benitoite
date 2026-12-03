# RV-D10-EN.05 の処置記録

本記録は、`reviews/RV-D10-EN.05.md`（重 0・中 2・軽 5・情報 3、判定「B06 へ進めてよい。ただし中 2 の空白の扱いは設計者の答えが要る」）のすべての所見に対する処置、2026-11-28 の設計者の追加決定の反映、および改訂版 `d10/en/tools/check_terms.py` の B01〜B05 全件再実行結果を記録する。

- 処置日: 2026-11-28
- 作業ブランチ: `m014/d10-en`
- 処置開始時の HEAD: `aa7b8acdc429fe39c1db876f9e2ae5ad0a7f504f`

## 1. 所見ごとの処置一覧

| 区分 | 所見の要約 | 処置 | 変更ファイル |
|---|---|---|---|
| 中 1 | `00-04-glossary.md` の検出（Check 1 `term` 48 件・Check 2 34 件）を一括却下した中に、日本語版 L245（2 箇所）・L247 の `正規形（canonical form）` の誤記と英語版の定義語句の省略が混入 | 全 48 件＋34 件を 1 件ずつ再読した。日本語版 L245（2 箇所）・L247 を `正規形（normal form）` に修正し、英語版 `00-04-glossary.md` の定義省略・語彙揺れ 17 箇所（L134・L149・L216・L225・L226・L227・L230・L258・L272・L310・L311・L336・L337・L347・L348・L349・L354）を補完・統一した。残る 33 件＋14 件の個別理由を下記第 2 節に 1 件ずつ記録した | `docs/design/00-overview/00-04-glossary.md`, `docs/ja/design/00-overview/00-04-glossary.md` |
| 中 2 | B05 の規則・数式ブロックで列揃えのために空白を変えた行（日本語なしの L309 を含む）があり、決定 5 の文面と衝突 | 2026-11-28 の設計者の追加決定を `proposal.md` 第 0 節（決定 5）・第 3.2 節・第 8.4 節（項目 1）へ反映した。B05 で空白を変えた全 37 行（日本語なしの L309 1 行＋連続空白・先頭空白を変えた 36 行）を `batches/B05.md` 3.3b に一覧し、「空白を詰めれば日本語以外が一致する」基準で照合済みとした | `d10/en/proposal.md`, `d10/en/batches/B05.md` |
| 軽 1 | `01-12.part1.md` の書き足し・文統合・原文誤りの先回り修正 6 箇所 | L528 `de Bruijn indices` → `indices`、L1114 `de Bruijn formalization` → `index-based formalization`、L1070 `, and continuations to the store` 削除、L834 `instead of getting stuck` → `(under such a definition, E-Super transitions do not terminate)`、L1400 `, so` を 2 文へ分割、L651 `above` → `below` に戻し原文の誤りとして `batches/B05.md` 第 4 節 #2 に記録 | `d10/en/parts/01-12.part1.md`, `d10/en/batches/B05.md` |
| 軽 2 | `01-12.part1.md` の曖昧・不正確な表現 4 箇所 | L343 `type arguments and results` → `type the arguments and results`、L345 `same-named effect atom in the end effect` → `an atom in the end effect named by the effect of the event's operation`（後続 2 文も原文の「同じ名前の原子」を照合し維持）、L518・L586・L587・L588・L589・L593・L597・L609 の「必ず抜ける／抜けない」をすべて `terminating statement` 系へ統一し「停止する／しない」と区別、L1132 `must still be preserved` → `still needs to be preserved` | `d10/en/parts/01-12.part1.md` |
| 軽 3 | インラインコード内の日本語メタ変数 3 箇所（L752・L1150・L1191）の扱いと記録欠落 | `proposal.md` 3.1 に「インラインコード内の日本語メタ変数は英語メタ変数へ訳してよく、回の記録に一覧する」規則を追記し、`batches/B05.md` 3.3c に 3 箇所を一覧した | `d10/en/proposal.md`, `d10/en/batches/B05.md` |
| 軽 4 | 既訳章の節名参照の不一致 2 箇所と未訳章・未訳部の先決め節名の記録不足 | `01-12.part1.md` L578・L596 を `"Types of expressions and statements"`、L1003 を `"Release failure"` に修正。未訳部・未訳章の先決め見出し 15 件（`01-12` 後半 7 件・`02-05` 1 件・`02-06` 1 件・`07-04` 6 件）を `headings.tsv` に暫定行として登録し、`batches/B05.md` 3.4 に引き継ぎ一覧を記した | `d10/en/parts/01-12.part1.md`, `d10/en/headings.tsv`, `d10/en/batches/B05.md` |
| 軽 5 | `check_terms.py` の見逃し 3 点（同一行重複・過度な緩和・日本語版の英語添え漏れ）と `01-02` 日本語版の `選択肢` 5 箇所の添え漏れ | `check_terms.py` に (a) 出現回数比較（同一期待英訳の消費管理を含む）、(b) `DOCUMENTED_ALT_TERMS` の用語集記載 3 語への縮小、(c) 型・篩文脈の単独 `正規形` 判定、(d) 日本語版の英語添え漏れ検出（Check 2b）を追加し、自己検査を 7 ケースに拡張して全合格を確認。`01-02` 日本語版 L687（2 箇所）・L698（2 箇所）・L701・L1111 に `alternative` を補記し、B01〜B05 全件を再実行した（下記第 3 節） | `d10/en/tools/check_terms.py`, `d10/en/proposal.md`, `docs/ja/design/01-spec/01-02-syntax.md` 他（第 3 節） |
| 情報 1〜3 | `RV-D10-EN.04` 処置の引き継ぎ確認・規則ブロックの 125 行対照・所要時間見直しの妥当性 | 記録を確認済み（追加修正なし） | — |

## 2. `00-04-glossary.md` の検出（中 1）の全件個別点検

### 2.1 修正した項目（計 20 箇所）

- **日本語版（3 箇所）**:
  - JA L245（2 箇所）: `正規形（canonical form）` → `正規形（normal form）`（型の整形式の定義内の「潜在効果の正規形」「型全体の正規形」）
  - JA L247（1 箇所）: `正規形（canonical form）` → `正規形（normal form）`（`ValueMeaning` の定義内の「正規形の値の形」）
- **英語版（17 箇所）**:
  - L134（`idempotence`）: 「正規形のソースを整形しても変わらないこと」の記述を補完（`formatting source in canonical form leaves it unchanged`）
  - L149（`first release †`）: 「機能の範囲の名であり、その範囲を公開する最初の版は `0.0.1`（ソースコードだけの公開）である」を復元
  - L216（`root directory`）: 「作業ディレクトリによらない」の主語が `root directory` に掛かるよう文を分離
  - L225（`string interpolation`）: `constant` → `constant expressions`
  - L226（`format specification`）: `in string interpolation` を補完
  - L227（`formatting`）: 「空白と改行を正規形に揃える」を復元（`formatting source whitespace and line breaks into canonical form`）
  - L230（`standard library`）: `network modules` → `modules performing network operations`
  - L258（`attribute`）: 「処理系やツールへの扱いを示す」を復元（`to indicate how the language implementation and tools handle it`）
  - L272（`built-in constraint †`）: 「型クラスの制約と同じ位置に」を復元（`in the same position as a type class constraint`）
  - L310（`syntactic reachability`）・L311（`evaluation trace`）: `target-fragment evaluation relation` → `evaluation relation for the target fragment`（同章 L309 の見出し語へ統一）
  - L336（`handler table`）: 「処理系が持つ表」「処理系のテスト用」を復元
  - L337（`IO executor †`）: `network requests` → `network operation requests`
  - L347（`resource table`）: `A per-run table` → `A table in per-run state`
  - L348（`base directory`）: `process working directory` → `working directory when the language implementation was launched`
  - L349（`interrupt request`）: `An external request` → `A request from outside the language implementation`
  - L354（`monomorphization`）: 「型パラメータを持たない関数」「Benitoite の処理系」を復元

### 2.2 `00-04-glossary.md` で直さずに残した検出の個別理由

#### Check 1 `term` 残存 33 件（1 件ずつ確認済み）

| 行 | 用語（一致/原文） | 直さない理由 |
|---:|---|---|
| 44 | `型検査` (1/2) | 2 回目は `type error`（型検査の誤り）の慣用英語訳 |
| 49 | `型注釈` (0/1) | 「型注釈のない式」を `unannotated expressions` と表現 |
| 89 | `字句解析` (2/3) | 3 回目は章リンク `[Lexer and parser]`（「字句解析器と構文解析器」の確定章題） |
| 91 | `字句解析` (0/1) | 章リンク `[Lexer and parser]` 内の「字句解析器」への部分一致 |
| 92 | `糖衣` (0/1) | 原文見出し「糖衣、糖衣構文」の両方が英語 1 語 `syntactic sugar` に対応 |
| 94 | `字句解析` (0/1) | 章リンク `[Lexer and parser]` 内の「字句解析器」への部分一致 |
| 95 | `字句解析` (0/1) | 同上 |
| 97 | `字句解析` (0/1) | 同上 |
| 98 | `字句解析` (0/1) | 同上 |
| 134 | `フォーマッタ` (1/2) | 「フォーマッタの整形」を `Formatting` にまとめ、リンク `[Formatter]` で 1 回出現 |
| 138 | `シェバン` (0/1) | 2 回目の見出し語と本文の合計 2 回に対し英語 `shebang` 2 回出現、見出し語列の「シェバンの行」と重複計上 |
| 167 | `範囲の変数` (1/2)・`範囲変数` (0/1) | 見出し語 `range variable` に対して本文は代名詞・短縮形 `variable` で受けており同義 |
| 183 | `実装プラン` (2/3) | 3 回目を代名詞 `the plan` で受けており自然 |
| 199 | `言語の版` (1/2) | 2 回目を `language implementation version` として明示 |
| 217 | `公開の段階` (0/1) | 原文「三つの公開の段階」を `The three levels` と短縮（直前の見出し語が `visibility`） |
| 254 | `選ばれない分岐` (1/2)・`型検査` (0/1) | 見出し語 `unreachable branch` の定義中で `branch that can never be selected` と展開し、「型検査の誤り」を `type error` と訳出 |
| 260 | `組み込みのエフェクト` (1/2) | 見出し語列と本文で `effect` と短縮して受ける構造 |
| 266 | `型注釈` (0/1) | 括弧内の列挙で `annotations` と短縮 |
| 267 | `型パラメータ` (1/2) | `parameterized user type` と形容詞形で表現 |
| 273 | `型クラスの制約` (0/1) | 直前に `type class` があるため `Constraints` と短縮 |
| 274 | `標準ライブラリ` (1/2) | 1 回は章リンク `[Standard library]`、もう 1 回は文脈上 `Benitoite.Trait` として自明 |
| 278 | `型クラスの制約` (0/1) | 直前に `type classes` があるため `each constraint` と短縮 |
| 284 | `表示名` (2/4) | 原文 4 回のうち 2 回を動詞 `display as` で表現 |
| 300 | `末尾位置` (0/1) | 「末尾位置にない呼び出し」を `non-tail call` と訳出 |
| 307 | `型検査` (1/2) | 1 回は `type checking`、もう 1 回は文脈上省略せず `determined by type checking` と 1 回に統合 |
| 317 | `合成ノード` (2/3) | 3 回目は `its origin span` と代名詞化 |
| 318 | `字句解析` (0/1) | 章リンク `[Lexer and parser]` 内の「字句解析器」への部分一致 |
| 333 | `字句解析` (0/2) | 1 回は `lexical error`、1 回は章リンク `[Lexer and parser]` |
| 345 | `呼び出しの枠` (1/2)・`包む枠` (1/2) | 同一セル内で 2 回目を `frame` / `call-frame` として簡潔化 |
| 349 | `中断の印` (0/1) | 原文見出し「中断の要求、中断の印」のうち後者を本文 `the flag recording its receipt` で展開 |

#### Check 2a 残存 14 件（1 件ずつ確認済み）

- JA L51 (`type annotation`): EN L49 は `unannotated expressions` であり意味一致。
- JA L121 (`language implementation`): EN L119 は `The VM` を主語として処理系の責務を述べており意味一致。
- JA L153 (`language implementation`): EN L151 は受動態で主語省略しており意味一致。
- JA L176 (`language implementation`): EN L174 は `Rejecting operations...` で主語省略しており意味一致。
- JA L219 (`visibility level`): EN L217 は `The three levels` と短縮しており意味一致。
- JA L231 (`token`): EN L229 は `lexical errors`（「字句の誤り」）であり意味一致。
- JA L256 (`type checking`): EN L254 は `type error`（「型検査の誤り」）であり意味一致。
- JA L262 (`module`): EN L260 は `under Benitoite.IO` で省略しており意味一致。
- JA L271 (`language implementation` 2 箇所): EN L269 はテスト用ハンドラ表の説明で受動態化しており意味一致。
- JA L275 (`type class constraint`): EN L273 は `Constraints` と短縮しており意味一致。
- JA L276 (`module`): EN L274 は `Benitoite.Trait` と具体名で示しており意味一致。
- JA L280 (`type class constraint`): EN L278 は `each constraint` と短縮しており意味一致。
- JA L335 (`lexical analysis`): EN L333 は `lexical error` であり意味一致。

（注: `00-04-glossary.md` の Check 2b 310 件は、4 列用語表の第 1 列「用語」自身の見出し語および定義欄の相互言及であり、第 2 列「English」が隣列に対訳を掲げる構造のため英語添えは不要。）

## 3. 改訂版 `check_terms.py` の仕様と B01〜B05 全件再実行結果

### 3.1 `check_terms.py` の改訂内容と自己検査

- `d10/en/tools/check_terms.py` に以下 4 点を追加した:
  1. Check 1 を「存在有無」から「出現回数比較（`en_count < orig_count`）」へ変更。さらに同一行で異なる日本語項目が同じ英語訳を要求する場合（例: `型の正規形` と型文脈の単独 `正規形`）に 1 回の英語出現を二重消費しないよう、最長一致順に残数管理を導入。
  2. `DOCUMENTED_ALT_TERMS` を用語集に根拠がある 3 語（`言語処理系`・`公開`・`許可の関係`）へ縮小し、根拠のない緩和（`language processor`・`subeffecting`・`target-fragment evaluation relation`・`query`・`certificate`・`run state` 等）を削除。
  3. 単独の `正規形` を型・効果・篩文脈（`Ty.`・`潜在効果`・`型の整形式`・`ValueMeaning` 等）で `normal form` として照合する文脈判定を追加。
  4. 日本語版の英語添え漏れを検出する Check 2b（`check_ja_missing_annotations`）を追加。見出し・コードスパン・リンクラベル・括弧内・鉤括弧内を除き、非一般語（`ORDINARY_JA_TERMS` 外）の用語集見出し語が裸で現れる箇所を報告。
- 自己検査 `python3 -I d10/en/tools/check_terms.py --self-test`: **`SELF_TEST: OK (7/7 cases passed)`**（新規追加: Case 3 重複出現、Case 4 文脈付き `正規形`、Case 6 Check 2b 添え漏れ検出）。

### 3.2 B01〜B05 全件再実行と修正件数・残存理由

改訂版 `check_terms.py` を B01〜B04 の全 16 章（EN・JA）および B05（`01-12.part1.md` EN）へ実行し、以下の真の不一致・添え漏れを修正した。

- **修正した件数（計 68 箇所：英語版 29 箇所＋日本語版 39 箇所。いずれも語・注記単位で計上）**:
  - 英語版（29 箇所）:
    - `00-04-glossary.md`: 17 箇所（第 2.1 節）
    - `01-02-syntax.md`: 2 箇所（L635 `orphan instances and overlapping implementations`、L840 `functions inside exported interfaces`）
    - `01-07-effects.md`: 7 箇所（L90 `type alias expansion`、L92 `higher-order function`、L100 `modules performing network operations`、L210・L216・L217・L218 `exit status`、L317 `non-zero exit status`・`exit status`）
    - `01-12.part1.md`: 3 箇所（L842 `type class`、L1006 `built-in function`、L1090 `built-in function`）
  - 日本語版（39 箇所）:
    - `00-04-glossary.md`: 3 箇所（L245 2 箇所・L247 `normal form`）
    - `01-02-syntax.md`: 9 箇所（L687 2 箇所・L698 2 箇所・L701・L1111 `alternative`、L301 `wildcard`、L819 `type class`、L1091 `range variable`）
    - `01-03-names-modules.md`: 11 箇所（L51・L73・L78・L217・L248・L259 `type class`、L273 `wildcard`、L291 `dependency`・`language version`、L303・L307 `dependency`）
    - `01-04-types-basic.md`: 3 箇所（L36 2 箇所・L120 `wildcard`）
    - `01-06-type-system.md`: 11 箇所（L271・L273 2 箇所・L277・L281・L653 5 箇所の計 10 箇所 `range variable`、L654 1 箇所 `placeholder`）
    - `01-09-errors.md`: 1 箇所（L48 `runtime error`）
    - `01-11-concurrency.md`: 1 箇所（L88 `interrupt request`）

- **修正後の残存検出数（B01〜B05 全 17 対象）**:

| 対象 | C1 `term` | C1 `ordinary` | C2a | C2b | 残存の主な理由（全件点検済み） |
|---|---:|---:|---:|---:|---|
| `README.md` | 1 | 37 | 6 | 6 | C1: 章題 `Lexer and parser`。C2a: 受動態・目次短縮。C2b: 目次概要セルの既存語（`シェバン`・`ハーネス`・`ベンチマーク`・`言語の版`・`中断の要求`・`型検査器` の部分一致） |
| `00-01-goals.md` | 1 | 25 | 0 | 0 | C1: L100 `lexer`（字句解析器） |
| `00-02-architecture.md` | 1 | 20 | 1 | 6 | C1: L111 `parsers`。C2a: 表セル短縮。C2b: 表セル内の既出語・`型検査器` 部分一致 |
| `00-03-roadmap.md` | 3 | 35 | 4 | 8 | C1: L42 `closed scope arguments`、L92 `Lexer and parser`、L123 `progress, preservation`。C2a/C2b: 表セル短縮・複合語部分一致 |
| `00-04-glossary.md` | 33 | 140 | 14 | 310 | 全 33+14 件の個別理由は第 2.2 節。C2b は 4 列用語表自身の見出し列・相互言及 |
| `01-01-lexical.md` | 15 | 15 | 14 | 15 | C1/C2a: `lexical error` / `lexer`（字句解析の誤り・字句解析器）、`type error`、`sized numeric literal`。C2b: 「シェバンの行」「字句解析器」「構文解析器」の複合語・反復 |
| `01-02-syntax.md` | 5 | 60 | 7 | 18 | C1/C2a: `type error`、`Lexer and parser`、L652「その範囲の式」（一般語）。C2b: EBNF 選択肢（L37・L790）・一般語「その範囲の式」（L654）・複合語「局所構築器」「型検査器」・表内既出語 |
| `01-03-names-modules.md` | 0 | 53 | 11 | 0 | C2a: `type error`・受動態主語省略等 |
| `01-04-types-basic.md` | 6 | 20 | 9 | 0 | C1/C2a: `type error`（型検査の誤り）6 件等 |
| `01-05-data-types.md` | 15 | 24 | 11 | 0 | C1/C2a: `type error`、`parameterized type`、同一文反復短縮 |
| `01-06-type-system.md` | 56 | 106 | 38 | 5 | C1/C2a: `type error`、同一文中の `parameter` / `type class` / `constraint` 反復短縮、L5「等値の型付け」部分一致。C2b: L7「等値の型付け」部分一致、L398 動詞「書式化する」、L406/L424「局所構築器」、L461 反復 |
| `01-07-effects.md` | 5 | 75 | 12 | 1 | C1/C2a: `closed scope arguments`、`type error`、`tail-resumptive`（形容詞形）。C2b: L92「局所構築器」 |
| `01-08-evaluation.md` | 8 | 19 | 5 | 4 | C1/C2a: L28 `untaken branches`（実行時に通らない分岐であり `unreachable branch` ではない）、`non-tail`、`tail-resumptive`、`type error`。C2b: L30「選ばれない分岐」（`untaken` のため添えない）、L95「局所構築器」、L97 動詞「カリー化しない」 |
| `01-09-errors.md` | 1 | 11 | 2 | 0 | C1/C2a: `type error`・`diagnostic` 受動態省略 |
| `01-10-resources.md` | 0 | 4 | 0 | 0 | 検出 0 件 |
| `01-11-concurrency.md` | 6 | 24 | 7 | 0 | C1/C2a: `tail-resumptive`、`type error`、同一文中の反復短縮 |
| `01-12.part1.md`（B05） | 44 | 227 | — | — | `batches/B05.md` 3.2 のとおり（`non-tail` 18 件・同一文短縮・部分一致） |
| **合計（B01〜B05）** | **200** | **895** | **141** | **373** | 残存に真の用語集違反・誤添えなし |

## 4. 更新した英語版 blob SHA-1 と日本語版 L3 の整合

| ファイル | 更新後英語版 blob SHA-1 | 英語版サイズ | 日本語版 L3 更新 |
|---|---|---:|---|
| `docs/design/00-overview/00-04-glossary.md` | `c1ebe9bcdf8eccff9e9bd707e8c6b66a6ec74c9b` | 92,971 B | 済み |
| `docs/design/01-spec/01-02-syntax.md` | `64214d277676c57add81eeddfa16df34746b5478` | 101,813 B | 済み |
| `docs/design/01-spec/01-07-effects.md` | `425b8ebcd4f0ca2cf82ea4a42570f846771222fb` | 46,979 B | 済み |
| `d10/en/parts/01-12.part1.md`（B05 パート） | `252b167ec1599a1f6406c80e94b62935edc3adfd` | 258,257 B | 対象外（B08 で作成） |
