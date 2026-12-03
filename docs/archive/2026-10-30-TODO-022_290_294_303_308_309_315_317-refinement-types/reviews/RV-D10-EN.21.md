# RV-D10-EN.21 のレビュー

- 日付: 2026-11-29
- 担当: Claude（Opus）。英語版（前半）と日本語版（後半）を別の担当が並行して読んだ。
- 対象: 枝 `m014/d10-en` のコミット `d441541df789807e147071f2b10f4c869fd5bbb6`（D10-EN.21）。基準は `f4b70dc095f379dceeded3414e6b79b3f4c3a73b` である。D10-EN.21 は次をした。
  - RV-D10-EN.20 の処置
  - B21 の英訳 `d10/en/parts/07-04.part4.md`
  - 四つの部分の結合による `docs/design/07-quality/07-04-formal-semantics.md`（英語版、正）
  - 日本語版 `docs/ja/design/07-quality/07-04-formal-semantics.md`
  - 記録 `d10/en/batches/B21.md`
- 方法: 読むだけとした。cargo・lake は走らせていない。`git show/diff/hash-object`、一時の写しでの `python3 -I`、写した `check_terms.py`（`--self-test` は `SELF_TEST: OK (23/23 cases passed)`）を使った。

# 前半: 英語版

- 範囲: RV-D10-EN.20 の処置、部分 4 の英訳、結合、`B21.md` の英語版の記録。
- 読んだ範囲:
  - 部分 4: 原文 L1530–L1877 の空行でない全行を、元の行と対にして読んだ。読めなかった行はない。読み合わせは三つの範囲（L1530–L1689、L1690–L1729、L1730–L1877）に分け、同じモデルの下位の担当 3 名が並行して読んだ。下位の担当の中の所見は全て、レビュー担当が原文・英語・用語集・01-12 英語版・Lean のソースに当てて確かめた。確かめて退けた所見もある（判断の分かれる点の 1）。
  - 部分 1〜3: 処置で変わった 62 行（部分 1 は 7 行、部分 2 は 7 行、部分 3 は 48 行）を全て、語の単位の差分と元の行で読んだ。主な 25 行は、行の全文を原文と照らした。
  - Check 1・3〜7 は、部分 1〜4 と章全体に出し直した。

## 判定と件数

重 0、中 5、軽 8、情報 4。

- RV-D10-EN.20 の判定 1〜8 は、全て所見どおりに閉じた。
- 結合はバイト単位で正しい。
- 部分 4 には中 5 件がある。規則の向き 1、対象 2、量化 1、識別子 1 である。

英語版は、下の「判定」の 1〜8 を直したうえで B22 へ進めてよい。

## 出力の完全さ（結合）

- **結合:** `cat part1 part2 part3 part4` は本体とバイト単位で一致する（`cmp` で差 0）。
  - 部分の blob は B21.md 2.1 と一致する: `881d6e58…`・`fc4c6fae…`・`ff1c75e3…`・`264ca010…`。
  - 本体は 1,877 行・810,351 B・blob `40096bec30ee739316ed4c64f38486544b51eb56` で、B21.md と一致する。
- **形:** 次のものは原文と全て一致する。
  - 空行の位置: 不一致 0
  - 見出し: 21 個。水準も一致する。
  - 決定の印: 計 169（`[Decision]` 105・`[Provisional]` 6・`Rationale:` 58）。行ごとの順序も一致する。
  - 表: 547 行の列数
  - 日本語の残り: L1092 の `formal/README.md#検査` だけである。
- **headings.tsv:** 07-04 の 21 行（ファイルの L851–L871）は、本体の見出しと水準・順序・綴りまで一致する。この回の差分に headings.tsv は含まれない。
- **リンク:**
  - 出ていく相対リンクは 22 件で、ファイルとアンカーは全て解決する。
  - 設計書の章から 07-04 へ入るリンクに、壊れたものはない。
  - 設計書の外の 4 ファイル（`AGENTS.md`・`docs/workflow/` の 2 ファイル・`formal/README.md`）から日本語のアンカーへ入るリンクが、計 10 件ある。B21.md 6 節のとおり B23 の担当である。
- **Check の値:** 出し直した値は、部分 4 も章全体も B21.md 3.1 と一致する。
  - 部分 4: Check 1 は 103（8/8/87）、Check 3 は 0、Check 4 は 6、Check 5 は 74、Check 6 は 84（9/75）、Check 7 は 145。
  - 章全体: Check 1 は 502（41/39/422）、Check 3 は 11 行（18）、Check 4 は 7、Check 5 は 325、Check 6 は 299（34/265）、Check 7 は 620。
  - 部分 2 の値（110・2・7・107・75・143）は、処置の前と変わらない。
- **バッククォートの中身:** 部分 4 は、一意な集合が 889 と 889、出現数が 1,203 と 1,207 である。章全体は 3,470 と 3,470、4,981 と 4,993 である。
  - 出現数の差は次の 12 件で、B21.md と一致する: `data` +1、`some` +3、`other` +7（素の語のコード書体化）、`die` +1（見出しの引用）。
  - 集合の違いは、日本語を含むコード書体 17 種の英訳だけである。
- **規範の語（章全体）:** 次の四つの組は、原文の行と英語の行が全て一致する。
  - 「なければならない」7 行と `must` 7 行・13 出現
  - 「てよい」系 7 行（うち見出し名 2）と `may` 5 行
  - 「必要がある」3 行と `need to` 3 行
  - `should` と `shall` は 0 件である。
  - ただし、英語の `cannot` には原文にない可能の意味を足した行がある（軽2）。
- **規約:** 改造の文書の差分に、手元の絶対パス（`/Users/`・`file:///`）、`work/` と `private/` への参照、docs/todo へのリンクはない。本体の `work/`（L883）は検査の水準の名前である。`docs/todo` は文字の参照だけである。
- **時刻:** 開始の 06:47:19 は基準のコミット（05:43:50）の後、終了の 07:06:49 は対象のコミット（07:08:07）の前である。区間の 277・376・157・215 秒、小計 748 秒、全体 1,170 秒は正しい。単価は 376 秒 ÷ 160.2 KiB = 2.3 秒/KiB である。容量の和 4,445.0 KiB と、残りの見込み 0.99〜1.88 時間も合う。

## RV-D10-EN.20 の処置

- 判定 1〜7 は、部分 3 の 40 行が修正案どおりになった。原文の各行を語の差分で全て確かめた。処置で入った新しい誤りは見つからなかった。
  - 予算の「超過」は 13 行で、全て `exceed` 系である。算術の「あふれ」は 23 行で、全て `overflow` である。混ざった行はない。
- 判定 3 の「構成子の判定の関数」の統一は、15 行・17 箇所で handling の表・B21.md 2.3 と一致する。
  - 原文の「構成子の判定の関数」「構成子の判定」「判定同値」の 16 行と照らした。散文の `tester` は 0 件である。
  - 01-12 英語版の用法（`constructor-predicate functions`（L3396）・`predicate equivalence`（L3733））と一致する。
  - 別の概念に及んだ箇所はない。L823 の「01-06 の規則を写した判定の関数」は `decision functions` のまま正しく残っている。
- 部分 1・2 の各 7 行は、`constructor tester` の統一（3 行と 6 行）と、結合の前の横断の統一（4 行と 1 行）を合わせたものである。後者（L109 `limit exceedances`、L292 `` `other` ``、L404・L406 `legacy`、L767 `out-of-range`）はいずれも正しい。
- 部分 3 の残りの 2 行（L1045 `takes the union of`、L1154 `existing`）も正しい。部分 3 の 48 行 = 処置の 46 行 + 横断の 2 行は、差分と一致する。
- 判定 8: B20.md 2.1・3.1・3.4 の更新は、部分 3 を出し直した値（Check 5 は 80、バッククォートは 1,157）と一致する。handling の 46 行の時点の blob `38cc975c…` は、コミットされていない中間の状態なので確かめられない。

## 中

### 中1: L1747 で、写しの向きが逆になった

- 英語は ``Copies 01-12 "Model of `die`".``。原文は「01-12「die のモデル」を写しとする」。
- 問題: 原文は、Lean の定義を正とし、01-12 の節をその写しとする意味である。英語では、この形式化が 01-12 を写したと読める。「写しとする」は章に 7 行あり、逆なのは L1747 だけである。
- 修正案: ``01-12 "Model of `die`" is the copy.``（または ``Copied to 01-12 "Model of `die`".``）

### 中2: L1667 で、Integer64 の armList が EvalWidthArms を作ることになった

- 英語: ``producing EvalWidthArms derivations from existing armList for Integer64 and widthArmList for the six widths``。原文: 「Integer64 は既存の armList、六種は widthArmList から EvalWidthArms の導出を作る」。
- 問題: `formal/Benitoite/Interval/EvalClosed.lean` の L857 の `armList` は `ClosedRun (EvalArms …)`、L894 の `widthArmList` は `ClosedRun (EvalWidthArms …)` を返す。原文も二通りに読めるが、英語は事実と違う読みに決めている。
- 修正案: ``evaluating with existing armList for Integer64 and producing EvalWidthArms derivations from widthArmList for the six widths``

### 中3: L1654 で、量化の範囲が保存の対象になった

- 英語: ``Preserves arbitrary budgets and depths, warning locations, syntactic reachability, and saving of independent inputs.``。原文: 「任意の予算と深さ、警告位置・構文的な到達可能性・独立入力の保存を保つ」。
- 問題: 「任意の予算と深さ」は保証の量化の範囲である（01-12 英語版の同じ節も ``under arbitrary depth, operation-count, and retention limits`` と書く）。
- 修正案: ``For arbitrary budgets and depths, preserves warning locations, syntactic reachability, and saving of independent inputs.``

### 中4: L1718 の定数の本体の文で、01-12 より広い理由の並列が因果に変わった

- 原文: 「定数式の種類の制限、実行時エラーと `Map.fromList`・`Set.fromList` の重複の検査をせず、R を保つので `return`・`try` を含む本体にも型が付き、宣言の型に使う位置の型の変数を許すので、01-06 より広い。」
- 問題: 原文は広い理由を三つ並べている。英語では (3) の主語が `preserving R` になり、(1) は主節に掛からない分詞句になった。「重複」は `duplicate keys` に狭まり、Set に合わない。
- 修正案: ``…keeping C and R of the use site. This is broader than 01-06: there are no constant-expression kind restrictions and no checks for runtime errors or duplicates in `Map.fromList`/`Set.fromList`; because R is preserved, bodies containing `return`/`try` also type-check; and declared types may use type variables of the use site.``

### 中5: L1816 で、識別子 minimum を普通の語にした

- 英語: ``checks in the default build a minimal local Entails countermodel with actual getter patterns, …``。原文: 「実際のgetterパターン・欄宣言・Γ/Φを持つminimumの局所Entails反モデル」。
- 問題: `minimum` は CheckedInteger の欄 `minimum` の getter である（`StandardSafeFieldGap.lean` の L24 `minimumRef`）。「最小の反モデル」に変わり、主張の内容が変わった。
- 修正案: ``a local Entails countermodel for the `minimum` getter with actual getter patterns, field declarations, and Γ/Φ``（素の `minimum` のままでもよい）

## 軽

### 軽1: 「規範」が、部分 4 だけ `authoritative` になった

- L1530 の `Authoritative judgments`、L1544 の `not authoritative rules`、L1646 の `current authoritative judgments`。部分 1〜3 は「規範」を `normative` とし、部分 4 は「正とする」を `authoritative` としているので、「規範」と「正」が同じ英語になる。
- 修正案: `Normative judgments`、`are not normative rules`、`the current normative judgments`。

### 軽2: 原文にない可能の意味を足した。両側の規範の語の照合にも漏れがある

- L1767・L1768: 原文「導かない」が `cannot be derived` になった（L1764 は `are not derived`）。修正案: `are not derived`。
- L1853: 原文「…起きないことは結論しない」が `cannot occur` になった。修正案: `does not occur`。
- B21.md 3.2 の原文の側の一覧に、L1728・L1773 の「書けない」と L1766 の「導けない」が入っていない。英語の `cannot` 11 行を原文の行と照らしていない。

### 軽3: 部分 4 の中で、同じ原文の語に二つの英語を当てた・予約した語を使った

| 行 | 原文 | 英語 | 揃える先 |
|---|---|---|---|
| L1654 | 種類付きの腕 | `typed arm rules` | `kinded arm rules`（L1664 の `kinded arms`） |
| L1718 | 網羅性の交換 | `coverage exchange` | `exhaustiveness exchange` |
| L1687 | 範囲付きの 13 項目 | `with ranges` | `13 scoped entries`（L1604・L1631 の `scoped`） |
| L1650 | 非空区間の値域 | `Value bounds` | `value domain` |
| L1698 | 定理は持たない | `is held` | `there is no capture-prohibition theorem about desugaring output`（`held` は連体の「保持」に予約した語） |
| L1762 | 独自ストア | `dedicated stores` | `custom stores`（「専用」が `dedicated`、L1749・L1750 の「独自」は `custom`） |
| L1747 | 標準メソッドと exit の識別名 | `canonical names` | `identifiers`（L1760 の「正の名前」と同じ英語になる） |
| L1761 | 定数の適格性 | `admissibility of Refinement constants` | `validity of Refinement constants`（L159 の `constant validity`） |

### 軽4: 部分をまたぐ揃いの漏れ

- 「公開境界」: `public boundaries`（L410・L1248・L1395）と `visibility boundary/boundaries`（L763・L1703・L1754）が混ざっている。どちらかに揃える。
- 部分 3 の L1017: 「従来の min64・max64」が `conventional` である。L1154 は「既存の `Release.min64`」→ `existing`。修正案 `existing min64 and max64`。同じ行の「既存の JSON の数のまま」から「既存の」が落ちた。修正案 `remain existing JSON numbers`。
- 部分 3 の L1134: 「従来の任意の正常整数と未知の失敗の導出を保つ」の「従来の」が落ちた。修正案 ``Legacy arbitrary normal-integer and unknown-failure derivations are retained …``。
- 章をまたぐもの（B23 の担当）: 07-03 英語版の L173 は、同じ原文を `generated constructor-tester functions` としたままである。07-04 の L1065 は `constructor-predicate functions` に直したので、二つの章で食い違う。

### 軽5: 主体・掛かり先・構造が変わった

- L1773: レビューを受けるのは変更である。修正案 ``…are updated in the same change, and the change undergoes the review in …``。同じ行の理由の文は ``Rationale: This is so that Lean checking finds syntax gaps inside the scope and unformalized syntax does not grow silently outside it.``
- L1855: 文が崩れた。修正案 ``modulo_no_overflow connects to the same δ the fact that floor remainder is not rejected merely because the quotient is unrepresentable.``
- L1831: 修正案 ``the same finite constructor table, which declares all five modes, applied to P``
- L1664: 修正案 ``Traversal of kinded arms and of all arms of recognized Results``、``with original keys and an environment that forgets outer integer facts``
- L1668: 「許す」が落ちた。修正案 ``sets correspondence conditions for original operations that allow many-to-one correspondence``
- L1707: 「にも」が落ちた。修正案 ``the rule that also accepts `record` as a lowercase name``
- L1747: 修正案 ``requiring the result types, and requiring that the effects be covered by ε``
- L1730: 修正案 ``only for the methods the type class declares and for its superclasses``
- L1742: 修正案 ``rejecting earlier versions with a request to regenerate them``
- L1735・L1736: 修正案 ``rejecting unsigned operands even when the value is zero``
- L1657: 修正案 ``soundness of the analysis functions passed as arguments``
- L1704: 修正案 ``Rejections of known malformed inputs to … are …``

### 軽6: 原文にない語を足した

- L1746: 見出しの欄の ``Lower IR and bytecode metadata …`` の `Lower` は原文にない。
- L1751: ``adding no assumptions to main theorems of the body`` の `main` は原文にない。

### 軽7: 要確認（原文の読みが二通りあるもの）

- L1754: 修正案 ``The extraction API itself does not execute the examples.``
- L1713: 修正案 ``In Refinement, which has captures, E_Lam applies …``
- L1762: 「同じ区間」は回収しない区間と見られる。02-09 英語版の語（`non-collecting region`）に揃える。
- L1705: 修正案 ``in-body tables … in the Rust implementation``

### 軽8: B21.md の記録

- 3.3 の `scope argument(s)` の記述を、「初稿の X を Y に直した」の形にする。実際の本文は 6 行とも用語集どおりの `scope arguments` である。
- 5 節「4 パートをまたいで揃えた語」は、横断の照合が全て済んだと読める。軽1・軽4 の外れが残っているので、直した後に追記する。
- 07-03 L173 の章をまたぐ食い違い（軽4）を、6 節の B23 への申し送りに加える。

## 判断の分かれる点（直さなくてよい）

1. 下位の担当が「`range` にすべき」とした L1823 ほか 6 行の `scope arguments` は退けた。用語集の英語版 L154・01-12 英語版（19 箇所）・部分 1〜3 と同じ語である。
2. 「中心定理」と「本体の主定理」は、ともに `main theorem(s)` である。修飾語で区別できるので残してよい。L1662 の読みにくさは B23 で章全体を `central theorems` にするかを決める。
3. L1738 の `merged Schemes`、L937 の `merged`。名詞の連体形の `merged` は自然な英語で、「合流」の `join` とも紛れない。
4. L1745 の `dedicated retention targets`（原文は「保持対象」ではない）。同じ行の `Per-block` と L1737 の `node` の違いは、02-06 で確かめてから B23 で決める。
5. L1473 は RV-D10-EN.20 の修正案のとおりである。厳しく取るなら ``terminal observations that keep normal values (comparing closure bodies by correspondence) and all payloads``。
6. L101 の「従来の順に選び」→ `in the previous order` は、旧版の意味の「従来」ではないので `legacy` にしなくてよい。

## 情報

1. B21 の英語版の品質: 結合・形・リンク・識別子・数値・印・表は、機械の照合で全て合う。部分 4 の英訳の所要は 6 分 16 秒（2.3 秒/KiB）で、B18〜B20 の 3.2〜3.9 秒/KiB より速い。所見の多さとの関係は判断できない。
2. 一時の写しの共用: レビューの途中で、作業用の一時のディレクトリの補助の台本が、ほかの担当に書き換えられた。照合の入力は `cmp` で git の内容と一致することを確かめた。結果への影響はない。
3. 部分ファイルは残してある。B22 で部分 3・4 を直すときは本体も同じ変更で直し、結合のバイト一致を確かめ直す。
4. L1667 の原文は二通りに読める（中2）。設計者による原文の見直しの候補として B23 へ渡す。

# 後半: 日本語版

- 範囲: 日本語版 `docs/ja/design/07-quality/07-04-formal-semantics.md`（1,879 行、807,708 B）の全文。照らした相手は、原文（f4b70dc09。892867ded とバイト単位で一致）、結合後の英語版、用語集の日本語版、既存の日本語版（07-03・01-12・02-05）、`B21.md`・`proposal.md` 第 4.2・5・5.1・8.4 節・RV-D10-EN.20 の条件 10。
- 照合: `check_terms.py` の写しで Check 2a・2b・2c・7 を出し直した。

## 判定と件数

**条件付きで合格。** 本文は原文から変わっておらず、コードブロック・条件 10・`訳の元`・リンクにも問題はない。直す必要があるのは注記の付け漏れと記録の誤りである。重 0・中 2・軽 3・情報 3。

## 確かめて問題がなかった点

1. **本文は原文から変わっていない。** 先頭の 2 行を除き原文と行ごとに差分を取った。差分の操作は全て挿入で、英字だけの全角括弧の注記 1,785 件、原文の括弧の中に入れた `English。` 27 件、L1094 の `../` の追加 1 件だけだった。注記の合計 1,812 件は B21 の数と一致する。削除と置き換えは 0 件。英語版で書き足した・書き換えた文の反映は 0 件で、B21 第 2.1 節と合う。見出し・コード書体・リンク文字・「」の引用の中に注記はない。
2. **コードブロックはない。** 原文・英語版・日本語版のいずれにも 0 個である。
3. **条件 10 の三つは原文のまま保たれている。** 日本語を含むコード書体は 17 種・18 出現で、原文と出現の列まで一致する。L1321（原文 L1319）の全角 `｜`、L801 の「後述」、L1294 の「表現の違い」も原文のまま。L1747 の「die のモデル」もバッククォートなしで保っている。
4. **注記の英語は用語集と合っている（軽 2 の 1 件を除く）。** 1,812 件のうち 1,772 件は直前の術語の用語集の英語と一致する。残る 39 件は `正規形（normal form）` で、用語集と 01-12 の日本語版の用法に合う。二重括弧 0 件、Check 2c は 0 件。Check 2a の 1 件は原文に元からある `（Iris、TLA+）` である。
5. **`訳の元` は全て一致する。** 07-04 の `40096bec30ee739316ed4c64f38486544b51eb56` は結合後の英語版の blob と一致する。日本語版のファイル 44 件全ての `訳の元` が、対応する英語版の d441541df の blob と一致する。日本語版がまだない英語版の章は付録の 4 件だけで、B22 で扱う。
6. **リンクは全て解決する。** 相対リンク 23 件で壊れ 0 件。設計書の中のリンク 21 件（アンカー付き 11 件は日本語の見出しの GFM のアンカーで解決）、英語版へのリンク 1 件、設計書の外へのリンク 1 件（L1094 の `../../../../formal/README.md#検査`。`../` が 1 段増えている）。
7. **記録の数は実物と一致する（軽 3 の点を除く）。** 大きさ・blob・見出し 21 件・注記 1,812 件・相対リンク 23 件、Check の数（2a 1、2b 2,930、2c 0、Check 7 620）。B21.md と `RV-D10-EN.20-handling.md` に、手元の絶対パス・`work/`・`private/`・docs/todo へのリンクはない。

## 中

### 中 1: 前置きの付いた複合語と「〜器」「〜性」の複合語に注記を付けていない

- proposal 5.1 の表は、`型検査器`・`型の整形式性` などについて「複合語全体の後に添える」と定めている。01-12 の日本語版もこの決まりで、`全構成子（constructor）`・`各構成子（`・`二構成子（`・`保存継続（continuation）`・`四名前空間（namespace）`・`型検査器（type checker）` に注記を付けている。07-04 の日本語版は、同じ形に一つも注記を付けていない。同じ章の中でも、数字が前に付いた形（`全53構成子（constructor）` など 21 件）には付けている。Check 2b は、これらを `term_compound` として中途の挿入と同じ扱いにするので、検出できない。
- 付けていない箇所（日本語版の行。英語版の同じ行に対応する英語があることを確かめた）:
  - `型検査器`: L52（2）、L832、L891、L959、L985、L1681、L1692、L1693
  - `型の整形式性`: L834（2）
  - `全構成子`: L143、L175、L441、L481、L531、L559、L1315、L1353、L1376、L1674
  - `各構成子`: L89、L304、L1833
  - 漢数字の付いた構成子: L143、L268（2）、L274（2）、L1315、L1387、L1833（2）
  - `単一構成子`: L1288、`両構成子`: L1138
  - `保存継続`: L35、L191、L310、L312、L392、L433（2）、L817、L1268、L1408、L1618、L1699
  - `残継続`: L222、L278
  - `四名前空間`: L171、L406、L437（2）、L1400、L1401、L1402
  - `全ストア`: L125、L1329、`有限ストア`: L392、L400、L1408、`空ストア`: L400、L609、L1491
  - `外部証明書`: L573、L1312、`有限証明書`: L571、`生証明書`: L553、`全証明書`: L1305、L1307
  - `公開モジュール`: L139、L1336、`同モジュール`: L173、L254、L477、L1757
  - `公開診断`: L527（2）、`内部診断`: L1440、`全診断`: L449
  - `専用構築器`: L35、`局所構築器`: L1256
  - `生成ラムダ`: L121、`各到達記録`: L785、`各選択肢`: L1716（2）、`全タスク`: L1749、`全問い合わせ`: L1513
- 修正案: 01-12 の日本語版に揃え、複合語の全体の後に、末尾の術語の用語集の英語を添える。proposal 5.1 が挟まないと定める `不変性`・`正規化不変性` などは除く。`応答契約`・`七定数` などは中 2 の処置に従う。再発を防ぐため、`check_terms.py` の Check 2b で、前置きの漢字・数（全・各・旧・両・単一・漢数字）や「〜器」「〜性」の後に助詞が続く形を、`compound` から別の区分に分けて出すことを勧める。

### 中 2: 「契約」「定数」の注記の範囲を B21 で独自に狭めており、01-12 の日本語版と proposal 5.1 と食い違う

- Check 2b の `term:standalone`・`term:paren` のうち `契約` 78 件と `定数` 73 件。例: L139「`delta_typed` と同じ形の契約（`StandardModel.PureRow`）」、L209「δ の応答の契約」、L595「絶対範囲の契約」、L605「return の契約」、L1246「七定数」、L252「不透明型（opaque type）の定数」。
- 問題: B21 第 5 節は、注記を「Benitoite の関数の契約」と「トップレベルの `const`」に限った。しかし proposal 5.1 の表は、`契約`・`定数` を「術語（原則全出現）」とし、「英語版の対応行に該当語がある出現に添える」と定めている。151 件はいずれも英語版の同じ行に `contract`／`constant` がある。01-12 の日本語版は同じ概念に注記を付けている。07-03 で外したのは、テストの境界の「契約」と Rust・Python の定数で、どちらも言語の概念ではないので今回とは場合が違う。
- 修正案: 01-12 に揃え、言語・形式化の概念を指す「契約」と値の「定数」に `（contract）`・`（constant）` を添える。外すのは、07-03 と同じく言語の外の概念（開発道具の契約〔L1751 の 6 件〕、Rust・Lean の実装内部の定数、版の定数）に限る。

## 軽

### 軽 1: 原文の括弧が続く術語に注記を付けていない（Check 2b が見落とす形）

| 行 | 今の形 | 修正案 |
|---|---|---|
| L9 | `処理系（Rust）` | `処理系（language implementation。Rust）` |
| L15 | `処理系（Rust の VM とランタイム）` | `処理系（language implementation。Rust の VM とランタイム）` |
| L246 | `旧構成子（パスとホストは…）` | `旧構成子（constructor。パスとホストは…）` |
| L467 | `全構成子（` に続く原文の括弧 | `全構成子（constructor。` で始める |
| L1740 | `ファイル単位のエフェクトの宣言（docs/todo の TODO-206 の追加部分）` | `ファイル単位のエフェクトの宣言（file-level effect declaration。docs/todo の TODO-206 の追加部分）` |

- 原因: `check_terms.py` の `check_ja_missing_annotations` は、術語の直後の文字が `（` なら、括弧の中身によらず注記済みとみなす。修正案（道具）: 直後の括弧の中身が英字の注記（`（English）` または `（English。`）であるときだけ注記済みとみなす。

### 軽 2: L553 の `問い合わせ（query）` が用語集の英語と違う

- 用語集の英語は `proof query †` で、ほかの日本語版でも `問い合わせ（proof query）` を使っている。英語版の L551 は `a query` で、Check 2a に合わせるために用語集と違う英語を付けたと読める。
- 修正案: 日本語版は `問い合わせ（proof query）` にする。英語版の L551 を `a proof query` にそろえる。L1513 の `全問い合わせ` には中 1 に従って `（proof query）` を添える。

### 軽 3: B21.md の日本語版の記録に誤りがある

- 「`定数` はトップレベル `const` 宣言を指す 11 行（L48・…・L1769・L1781）」とあるが、原文の L1781 に「定数」はない。注記した行は原文の番号で 10 行・16 出現である。
- 「`属性` は … L1703・L1706・L1707 … に限って注記した」とあるが、注記したのは原文の L1703（日本語版 L1705）だけである。
- 第 5 節は原文の行番号、第 3.3 節は日本語版の行番号で書いており、区別していない箇所がある。
- 第 3.1 節の「全 `term_standalone`・`term_paren` 165 件は一般・外部・見出し語の正当な無注記」は、151 件が中 2 の判断によるもので、一般の語とは言えない。
- 修正案: 数と行を直し、行番号が原文と日本語版のどちらかを明記する。第 3.1 節の Check 2b の説明を、中 2 の処置の結果に合わせて書き直す。

## 情報

1. L709・L1674 の `対象構文の評価関係` に注記がない。英語版では語の間に別の語が入るため、Check 2a に合わせて付けていない。B21 第 3.3 節に理由が記録されており、今のままでもよい。
2. L847 の `正規形（canonical form）` は endpoint の数値の正規形を指し、英語版の `numeric canonical form` と一致する。直す必要はない。
3. 注記しなかった `字句`（lexical の意味）・`属性`（`dataTypes` のメタデータ）・`証明書`（TLS）・`根`（木やリポジトリの根）・`問い合わせ`（DNS）・`解放`（複合語）は妥当である。

# 判定（次の回に直すこと）

英語版（正）は B22 へ進めてよい。B22 の範囲は付録 `08-01`〜`08-04`（EN と JA、270.1 KiB。`08-04` の 150 のコードブロックは、コメントだけを英訳する）である。B22 の起動の初めに、次を直す。英語版は部分ファイルと本体の両方を直し、結合のバイト一致を保つ。

1. 英語版の中1: L1747 を ``01-12 "Model of `die`" is the copy.`` にする。
2. 英語版の中2〜中5: L1667（armList は EvalArms、widthArmList は EvalWidthArms）、L1654（``For arbitrary budgets and depths, preserves …``）、L1718（三つの理由を並列にし `duplicates`）、L1816（`minimum` の getter の反モデル）。
3. 英語版の軽1: L1530・L1544・L1646 の「規範」を `normative` にする。
4. 英語版の軽2: L1767・L1768 を `are not derived`、L1853 を `does not occur` にする。B21.md 3.2 に、原文の側の「書けない」「導けない」と、英語の `cannot` 11 行を原文の行と照らした結果を加える。
5. 英語版の軽3: 表の 8 行の用語を揃える。
6. 英語版の軽4: L1017（`existing` 二箇所）と L1134（`Legacy`）を直し、「公開境界」を章の中で一つの英語に揃える。07-03 L173 は B23 で揃える旨を申し送る。
7. 英語版の軽5〜軽7: 軽5 の各行を修正案のとおりに直す。軽6 の `Lower`・`main` を除く。軽7 の 4 行は、原文と 02-09 で読みを確かめてから直す。
8. 日本語版の中 1・中 2: 前置きの付いた複合語と `型検査器`・`型の整形式性` に注記を添え、「契約」「定数」の注記の範囲を 01-12 の日本語版と proposal 5.1 に揃える。
9. 日本語版の軽 1・軽 2: 原文の括弧に `English。` の形で注記をまとめ、`check_terms.py` の Check 2b を直す。L553 を `問い合わせ（proof query）` にし、英語版の L551 を `a proof query` にする。
10. 記録（英語版の軽8・日本語版の軽 3）: 直した後に、部分 3・4 と章全体の Check 1・3〜7、バッククォートの集合、規範の語の両側の一覧、日本語版の Check 2a・2b・2c を出し直し、B21.md の 2.1・3.1〜3.3・5 節・6 節と日本語版の記録を更新する。英語版を直したので、日本語版の `訳の元` を新しい blob にする。

# 次の回に付ける条件

RV-D10-EN.20 の「次の回に付ける条件」1〜11 を続ける。加えて、次を付ける。

- 「写しとする」「正とする」の文は、向き（どちらが正か）を、文ごとに原文と照らす（英語版の中1 の形）。
- 量化の範囲（「任意の〜について」）を、保つ・示す対象の列挙に混ぜない（英語版の中3 の形）。
- 横断の照合では、照らす語の一覧に「規範」と「正」、「公開境界」、「種類付き」、「範囲付き」、「値域」、「独自」と「専用」、「識別名」と「正の名前」、「定数の適格性」を加え、全章で機械で照らす。
- 日本語版の注記は、proposal 5.1 の表と 01-12 の日本語版の方針から外れる判断を、回ごとに独自に足さない。外す場合は proposal 5.1 の該当行を根拠に挙げ、該当行がなければ止めて問う。
