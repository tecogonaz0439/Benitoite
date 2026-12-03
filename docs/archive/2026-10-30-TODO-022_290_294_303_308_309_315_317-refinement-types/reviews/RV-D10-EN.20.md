# RV-D10-EN.20 のレビュー

- 日付: 2026-11-29
- 担当: Claude（Opus）
- 対象: 枝 `m014/d10-en` のコミット `db18b4be6431a979297535e6caddd55339a2342f`（D10-EN.20）。内容は次の二つである。
  - RV-D10-EN.19 の処置。`d10/en/parts/07-04.part2.md` の 10 行の修正、`B19.md` の更新、`reviews/RV-D10-EN.19-handling.md`。
  - B20（07-04 L872–L1529）の英訳 `d10/en/parts/07-04.part3.md`（658 行）と記録 `B20.md`。
- 基準: `6adba2f5fc7d8d75772b3d07af9b81c6f1398acb`（RV-D10-EN.19 を記録したコミット）。07-04 の原文は、基準のコミットの `docs/design/07-quality/07-04-formal-semantics.md` である。差分の対象は改造のディレクトリの 5 ファイルだけで、07-04 の本体と日本語版は変わっていない。
- 方法: 読むだけとした。使ったのは `git show/diff/hash-object/log` と、一時の写しでの Python（`python3 -I`）の照合である。
  - 写した `check_terms.py` で `--self-test` を走らせ、`SELF_TEST: OK (23/23 cases passed)` を得た。
  - 部分 2 には Check 1〜7 を `--orig-start-line 455 --orig-end-line 871` で、部分 3 には `872`〜`1529` で出し直した。
  - cargo・lake・`spec_coverage.py` は走らせていない。
- 読んだ範囲:
  - 部分 3: 原文 L872–L1529 の空行でない全行（表の 259 行を含む）を元の行と対にし、全て読んだ。読めなかった行はない。行ごとの読み合わせは三つの範囲（L872–L1093、L1094–L1295、L1296–L1529）に分け、同じモデルの下位の担当が並行して読んだ。中・軽の所見は全て、レビュー担当が原文・英語・01-12 英語版・Lean のソースに当てて確かめた。
  - 部分 2: 処置で変わった 10 行を全て、元の行と対にして読んだ。
  - 同じ概念の英語は、01-12（英語版）・用語集・部分 1/2 と照らした。

## 出力の完全さ

- **行数と見出し:** 658 行で、空行の位置は原文と全て一致する（末尾 L1529 の空行を含む）。見出しは H3 が 6（L881・L931・L939・L987・L995・L1094）、H4 が 1（L1055）で、位置・水準・順序と英語が B20.md 2.2 と一致する。
- **決定の印:** 計 93 である。内訳は `[Decision]` 65、`[Provisional]` 1、`Rationale:` 27 で、行ごとの順序も一致する。
- **表の列数:** 259 行の全てで一致する。
- **日本語の文字の残り:** L1092 のアンカー `#検査` の 1 箇所だけである。`formal/README.md` は英訳の対象外なので、これは正しい。
- **大きさと blob:** 原文は 251,893 B（246.0 KiB）、英語版は 267,585 B（261.3 KiB）、blob は `6004c645abdf12005bd99c70bde3259ed1db122f` である。いずれも B20.md 2.1 と一致する。
- **バッククォートの中身:**
  - 一意な集合は、原文・英語版とも 915 個である。出現数は 1,154 と 1,154 である。
  - 違いは、日本語を含むコード書体 15 種の英訳だけである（`%Format.<型名>`・`{"closed": ["下端", "上端"]}` など）。B20.md 3.1 と Check 3 の 9 行（`added_or_replaced=16`）と一致する。
- **数値:** 算用数字が食い違う行は 23 行で、B20.md 3.1 の (a)〜(c) の列挙と全て一致する。値の変更はない。
- **リンク:** 相対リンクは 7 件ある（L883・L943・L1090・L1092×3・L1116）。
  - 出ていく日本語のアンカー 5 件は英語化され、英訳済みの章の見出しとして実在する。
    - 07-03 の L291 `### Implementation conventions and static checks`
    - 07-03 の L446 `#### Recording and citing results`
    - 01-12 の L395 `### Desugaring from the surface language`
  - L883 のリンク文字 `Compiler testing strategy` は 07-03 の H1 と一致し、L1116 の `Type checker` は 02-05 の H1 と一致する。
  - L1092 の `formal/README.md#検査` は、決めたとおり日本語のままである。
- **引用見出し:** 表の右列の `"…"` の引用 67 件を、01-12 英語版の `#` 見出しと機械で照らした。全件一致した。行ごとの「」と `"…"` の数、「同節」と `Same section` の数も、全行で一致する。

## 確かめたこと

- **Check 1〜7:** 全て B20.md 3.1 と一致する。
  - Check 1: 165 件（term 12・conflict 13・ordinary 140）
  - Check 3: 9 行（added_or_replaced 16）
  - Check 4: 6 件
  - Check 5: 81 件
  - Check 6: 69 件（watch 11・glossary 58）
  - Check 7: 200 件（en_matched 194）
- **前の回で決めた英語:**
  - 「実入口」は 15 箇所全てが `actual entry point`（形容詞の位置では `actual-entry-point`）である。
  - 「全域外」は 6 箇所全てが `wholly-out-of-domain` である。
  - 「網羅性の判定」は 3 箇所全てが `exhaustiveness checking` である。
  - `well-fitting` は 0 件、`traditional` は 0 件である（「従来の」は全て `legacy`）。
  - 連体の「保持」（保持要求・保持対象・保持値・保持した）は `held` である。見出しの引用 `"Held requests and built-in transitions"` は 01-12 の L4567 と一致する。
- **「副次的な通信」:** L977 は原文が「OS の副次的な通信」であり、決めたとおり `secondary OS communication` である。範囲の中のほかの行に、この語はない。
- **情報 5 の三つ:**
  - L872–L874 の表の見出しと `Reference.get`・`Reference.set` の行は、部分 2 の L857–L859 と同じである。
  - L879 の `delta_typed` の段落は、部分 2 の L866 と同じ形である。原文の「検査と射影」に従い、`does not hold vacuously for checking and projection entries` とした。
  - L1098 の主語は `Local provenance and acceptance of At selected indices` で、L647 の引用と同じ語である。
  - RV-D10-EN.19 の行の書き違い（L873→L872、L881→L879）について、B20.md 4 #3 の指摘は正しい。
- **規範の語:** 原文を機械で抽出した行は、B20.md 3.1 の列挙と一致する。
  - 「なければならない」: 5 行（L1015・L1028・L1033・L1049・L1076）
  - 「てよい」: 1 行（L963）
  - 「必要がある」: 1 行（L1013）
  - 「できる」の系: 16 行
  - 「られる（可能）」: 5 行
  - `should`・`shall`、大文字の RFC 2119 の語はない。
  - ただし、英語の `must` は 6 行あり、原文に規範の語のない L1063 に一つ多い（軽6・軽7）。
- **件数と識別子:** 次の件数は、全て原文と一致する。識別子を変えた箇所はない。
  - 583 + 18 + 1 = 602 鍵、10 系統 = 4 + 6、27 宣言、29 定義のうち 25 関数、14 型、1 万件 × 2
  - 版の番号（19・10・8・9・18・2・1）
  - 100,000・1,000,000、53 構成子、七定数、9 組
  - 0・0xD800・0xE000・0x110000、`[0,w−1]`・`[a-d,b-c]`・`[-b,-a]`、`min64`・`max64 + 1`
  - 100 分岐、107 + 2 + 66 = 175、4 + 17 + 3 + 3 + 19 = 46、30 + 1 欄、130 本体、33 場合、97 規則
- **Lean の構成子:** 原文がコード書体の `none`・`some`・`true`・`false`・`null` は、全て保たれている。原文で素の語の none・some・Some・None・true・false も、英語の普通の語にした箇所はない。例外は `other` である（軽4）。
- **時刻:** 記録の時刻と区間は、全て正しい。
  - 開始の 05:05:43 は基準のコミット（04:06:30）の後、終了の 05:25:30 は対象のコミット（05:27:07）の前である。
  - 区間は 167 秒・891 秒・計 1,187 秒である。
  - 単価は 891 秒 ÷ 246.0 KiB = 3.6 秒/KiB である。
  - 残りの見込みは 1.19〜2.23 時間である（0.20 + 0.19 + 0.80、0.35 + 0.38 + 1.50）。
- **規約:** 差分に次のものはない。
  - 手元の絶対パス（`/Users/`・`file:///`）
  - `private/` への参照
  - docs/todo へのリンク
  - 部分 3 の `work/`（L883）は検査の水準の名前 `work/change` であり、`docs/todo` は原文どおりの文字の参照（L985 の `(TODO-362 in docs/todo)`）だけである。
- **確かめていないもの:**
  - `spec_coverage.py` の 935 件
  - Check 5〜7 の各件の結果の行を一件ずつ読み直すこと。該当する行は、全行の読み合わせの中で読んだ。

## RV-D10-EN.19 の処置

- 判定 1〜7 は、全て閉じた。part2 の L15・L235・L247・L253・L255・L257・L265・L393・L395・L414 が修正案どおりになったことを、行ごとに確かめた。
  - 中1: `a successful remainder of 0`
  - 軽1: 主節のある理由の文
  - 軽2: `unprovable cases`・`the explicitly specified Host`・`the main propositions`
  - 軽3: `wholly-out-of-domain failure`
  - 軽4: `HasHttp` を全体の信頼条件の括弧へ移し、`five fields;` とした
  - 軽5: `does not extend to cases where`・`all names with signatures`・`the names of all signatures of`
  - 軽6: `exhaustiveness checking and its soundness`
- 判定 8 も閉じた。
  - 部分 2 の値は、出し直した値と一致する: 417 行、185,234 B、blob `69f2dea7e4a946b0f8d42bc398aa7e9e5196fb3b`、Check 1 110 件・Check 3 2 行・Check 4 7 件・Check 5 107 件・Check 6 75 件（glossary 72）・Check 7 143 件。
  - B19.md 2.1・2.3・3.1・3.5 の更新も、実際の値と一致する。
  - 差分は 10 行だけで、処置で入った新しい誤りはない。
- handling の表の部分の行と原文の行の対応（部分の行 = 原文の行 − 454）は、10 行とも実際の差分と一致する。

## 所見の件数

重 0、中 1、軽 7、情報 5。

## 中

### 中1: L1332 の拒否する対象から Source が抜け、Source が許す側に入った

- 場所: `d10/en/parts/07-04.part3.md` の原文 L1332 の行（部分の L461）。英語は ``rejection of patterns other than Source/wildcard/variable and constructor values plus distinction from ordinary resources``。
- 原文: 「Source・wildcardと変数以外のパターン・構成子値の拒否と通常資源との区別」。
- 問題: 拒否するのは次の三つである（01-12 英語版 L4581。Lean は `ExternalSignatureLeaves.lean` の L398・L423・L431）。
  - `Source` と `SourceScoped` による直接の構築（`handle_not_source`）
  - wildcard と変数以外のパターン（`non_binding_pattern_rejected`）
  - 構成子値（`constructor_value_rejected`）

  英語では Source が「拒否しないパターン」の側に入り、Source による構築を許すと読める。
- 修正案: ``rejection of construction via Source, of patterns other than wildcards and variables, and of constructor values, plus distinction from ordinary resources``。

## 軽

### 軽1: 予算の「超過」を `overflow` と訳した（8 箇所）

- 場所:
  - L971（部分の L100）の `final-Run overflow`・`only an inner scope overflowed`・`if either overflowed`・`At's overflow flag`
  - L973（L102）の `budget overflow`・`the whole overflow`
  - L1098（L227）の `the overflow flag of the final Run`
  - L1112（L241）の `before Scope overflow`
- 問題: 同じ章では、算術の「あふれ」を `overflow` としている（L1118・L1152・L1158・L1166 など）。予算の「超過」は L1090・L1192・L1220 で `exceed(ance)` としており、01-12 も `budget exceedance`・`exceedance flag`（L2881・L2883）である。原文の二つの語に同じ英語を当てたことになる。識別子 `budgetExceeded`・`atExceeded` とも合わない。L1112 は、Range の算術のあふれの警告と同じ文の中にあるので、Scope の予算の超過が算術のあふれと読める。
- 修正案:
  - L971: ``budgetExceeded` from exceedance in the final Run``、``when only an inner scope exceeded its limit and recovered at exit``、``if either exceeded its budget``、``At's exceedance flag``
  - L973: ``if the final Run stopped due to budget exceedance``、``so S indicates exceedance of the whole limit``
  - L1098: ``receives the exceedance flag of the final Run of At analysis (`CheckAccept.atExceeded`)``
  - L1112: ``preservation of Range warnings obtained before the Scope budget is exceeded``

### 軽2: 同じ原文の語に二つの英語を当てた（条件 1）

- **「範囲外」:** L1150（L279）は `out-of-bounds cases`、L1152（L281）は `both-sides out-of-range` である。定理名も `range_out_of_range` である。
  - 修正案: L1150 を `out-of-range cases` にする。
- **「応答器や実行環境の停止」:** L1082（L211）は `responder/environment failure`、L1084（L213）は `responder or execution-environment stops` である。L1082 は「実行」も落ちている。
  - 修正案: L1082 を ``… due to comparison budgets or round limits or responder or execution-environment stops`` にする。
- **Surface.Predicate 系の「判定」:** 次の 4 行は `checks` で、L1459（L588）は `predicate` である。
  - L1453（L582）の `signatures of checks with fixed conditions`
  - L1454（L583）の `check responses`
  - L1466（L595）の `public checks`
  - L1475（L604）の `14 checks`

  01-12 の同じ段落は「内部の判定」を `internal predicates`（L3072）としている。`check` は「検査」（`Refinement.check`・`CheckError`）と同じ語にもなる。
  - 修正案: 4 行を `signatures of predicates with fixed conditions`、`predicate responses on the same fields`、`public predicates`、`actual entry points for 14 predicates and dynamic conditions` にする。「必須の判定」→ `mandatory checking` は 01-12 と一致するので、そのままでよい。
- **関連: 「構成子の判定の関数」:** 部分 1〜3 は `constructor tester functions`（計 12 箇所）とし、01-12 は `constructor-predicate functions`（2 箇所）としている。設計書の章に `constructor tester` の用例はない。上の「判定」を直すなら、B21 の結合で 12 箇所を揃えるか、残す理由を B21.md の「迷った点」に書く。

### 軽3: 別の概念の英語を当てた（6 箇所）

- **L1230（L359）「合併」→ `join`:** 同じ章では、凸包の「合流」を `join` としている（L1154・L1182）。01-12 の同じ文は `union`（L2632）である。
  - 修正案: ``Early return of a function body is covered by the union of the parent's return domain and the return domain of each input in that body's saved list; …``
- **L1366（L495）・L1377（L506）「係数」→ `significand`:** L1366 では「係数」と「仮数」が同じ語になった。L1384 が区別する「96 bit の仮数部と 128 bit の保存係数」とも合わない。01-12 は `mathematical coefficient`（L4142）・`128-bit coefficient storage`（L5309）である。
  - 修正案: L1366 を `single rounding of mathematical coefficients`、L1377 を `Decimal uses coefficient preservation` にする。
- **L1419（L548）「実装の類」→ `implementation kinds`:** 「類」は型クラスである。01-12 は `call class and implementation class`（L3336）である。`kind` は KindTypeSubst の kind と紛れる。
  - 修正案: ``Also returns implementation classes, target types, and dictionary-argument typing``
- **L1393（L522）「核内の decide」→ `core decide checks`:** ここの「核」は Lean のカーネルである（`ProofReplayExamples.lean` の L4・L8「核内の decide で検査する」）。表のほかの行の `core` はコア計算なので、コア計算の decide と読める。01-12 はカーネルを `kernel` としている（L1700・L1706）。
  - 修正案: ``Places in-kernel decide checks on the same 22 raw inputs``
- **L1224（L353）「照合の二つの固定例」→ `Two fixed verification examples`:** 直後の「リテラルを照合した」「Boolean 照合の腕」と同じく、パターンの照合（match）である。
  - 修正案: ``Two fixed matching examples check …``
- **L1076（L205）「書き出しのための観測付きの再検査」→ `Observed re-checking for export`:** 「観測された再検査」と読める。
  - 修正案: ``Re-checking with observations for export must match …``

### 軽4: Lean の形 `other` を英語の普通の語にした（3 箇所、条件 2）

- 場所:
  - L1130（L259）の `from an other Result`
  - L1134（L263）の `for other values originating from arguments`
  - L1136（L265）の `Both constructors of other Results`
- 問題: 原文の other は、具体値の形 `other` である（同じ行の `range_result_not_other`）。英語では「ほかの値」「ほかの Result」と読める。01-12 は、この形をコード書体の `` `other` `` で書いている（L1522・L1524 など）。
- 修正案: ``from an `other` Result``、``for `other` values originating from arguments, captured values, or unknown expressions``、``Both constructors of `other` Results``。直すと、バッククォートの一意集合と出現数が原文と変わる。この差は、素の語のコード書体化の 3 出現として記録する（RV-D10-EN.19 情報 2）。

### 軽5: 主体・向き・因果・掛かり先が変わった（条件 3）

- **L1090（L219）:** 英語は ``When a child process watching resident size fails to enumerate `ps` while running`` で、`ps` で列挙するのが子になった。実際に列挙するのは実行器である（`scripts/check/formal_plan.py` の L3371・L7266 が `process-tree RSS watch failed` を記録する）。子は見張られる側である。
  - 修正案: ``When enumeration with `ps` fails while a child whose resident size is watched is running, the runner stops and reaps the child and logs …``
- **L943（L72）「その次の番号から有効な値の束縛を内側から数える」→ `numbered inward from the next index`:** `inward` は「外から内へ」と読め、向きが逆になる。
  - 修正案: ``active value bindings are counted from the innermost outward, starting at the next index``
- **L1146（L275）:**
  - 「このため、境界での早い return を未知の失敗へ近似する契約で足りる」が ``approximating early return … suffices for the contract`` になった。足りるのは契約である。
  - 同じ文の「未知の型内正常値」は `arbitrary` になった。
  - 修正案: ``permitting unknown in-type normal values and unknown failures …; thus a contract approximating early return at boundaries by unknown failure suffices.``
- **L1210（L339）:** 「元の先行順に戻るため、後続のキーを詰めず」の因果が、`without` の並列に変わった。
  - 修正案: ``Because lists and indices with tags forgotten return to the original preorder, subsequent keys are not compacted, and …``
- **L1114（L243）:** 「`TargetTable` と同じ一つのパスの範囲変数」が `a single path range variable identical to `TargetTable`` になり、変数が表と同一と読める。
  - 修正案: ``by instantiating the same single path range variable as in `TargetTable` into …``
- **L1102（L231）:** 原文では、「入れ子の番号の保護」と「生成した部分型証明書」の両方が「接続する」の目的語である。英語は保護を独立した動詞 `protect` にした。
  - 修正案: ``CheckOuterValuesFree and CheckOuterValuesSound connect protection of nested indices and generated subtyping proof certificates to existing judgments.``
- **L1252（L381）:** ``Placed outside the main theorems, correspondence with Rust … is verified`` は、分詞の主語が correspondence になる。
  - 修正案: ``It is placed outside the main theorems of the body, and correspondence with Rust and `.bnt` is verified against independent expectations.``
- **L1307（L436）:** 原文は「全16sort、七measure、…を別々に確認する例、…」と項目を並べている。英語は ``… across all 16 sorts and seven measures`` とし、16 sort と七 measure を不適格の例の範囲にした。
  - 修正案: ``All 16 sorts, seven measures, examples separately verifying inadmissibility of two eqs comparing Integer and Boolean in Φ and failure of AdmissibleIn on intermediate terms, …``
- **L1308（L437）:** `from sorts, constructor lists, and term arguments` が `relations` に掛かって読める。原文では、sort・構成子列・項の引数は、fieldAtom が節を作る材料である。
  - 修正案: ``From sorts, constructor lists, and term arguments, fieldAtom builds finite clauses that transport atoms in FieldAtom's scope bidirectionally under the relations.``
- **L1358（L487）「Unitに替えた同形の形成を持つ対照」:** `identical formation` になり、「同形」が「同じ形成」に変わった。
  - 修正案: ``a same-shaped contrast, switched to Unit, that has formation``
- **L1372（L501）「同じ順に置く」→ `in that order`:** 列挙した順を指すことになる。
  - 修正案: ``… and callback once in the same order for Map.map``
- **L1473（L602）:** 「閉包の本体を対応で比較する正常値と全 payload を保持する終端観測」は一つの項目である。英語では二つに分かれた。
  - 修正案: ``terminal observations that compare normal values with closure bodies by correspondence and keep all payloads``

### 軽6: 原文にない語・規範の強化と、語の欠落（条件 3）

- **L1063（L192）「解析の深さ除外と段の深さ停止を0件とし」→ `must be 0`:** 原文に規範の語はない。文は「比較の受け入れでは…を要求する」の続きである。
  - 修正案: ``Acceptance requires zero depth exclusions in analysis and zero depth stops in phases, and checks reasons, locations, and consumption of budget stops and unstarted items.``
- **L937（L66）「個別のuses」→ `per-function uses`:** 「関数ごと」は原文にない。
  - 修正案: `individual uses`
- **L1449（L578）:** 原文は「篩付きの型の表層の構文」である。英語は見出しの語 `elaborated` を本文に持ち込んだ。
  - 修正案: ``Handles surface syntax, declarations, and judgment types with refinement types``
- **L1468（L597）:** 「呼出し」は原文にない。
  - 修正案: ``Supplies shape conditions of executed internal pipes from all closed and open surface typing rules``
- **L1499（L628）:** 「関数間の」は原文にない（付くのは L1523 である）。
  - 修正案: ``acceptance examples for range-variable forwarding, standard endpoint built-ins, and aliases``
- **L997（L126）:** 「…の規則を認める」の「認める」が落ち、profile ごとに許す上限が表の中身の説明に変わった。
  - 修正案: ``… are required; base, flow, and width permit only empty tables, range permits Range rules, and domain permits Range and shift rules.``
- **L1288（L417）:** 理由の文の「定義と言明のレビュー」から「定義」が落ちた。
  - 修正案: ``… during proof work, and in reviews of definitions and statements, …``

### 軽7: B20.md の記録が軽6 と食い違う

- B20.md 3.1 の規範の語の一覧は、英語の `must` を原文の 5 行に対応させ、「`may` の誤用は 0 件」と書いた。英語にだけある L1063 の `must` は拾っていない。英語の側の `must`・`may`・`need to`・`can` も機械で一覧にし、原文の規範の語の行と照らす。
- B20.md 2.1 の「書き足した・書き換えた文 0 件」は、軽6 の追加と食い違う。直した後に確かめ直す。
- 軽4 を直すと、3.1 の大章の追加検査の「素の語のコード書体化による追加・欠落は 0 件」「915 個 / 1,154 回で完全一致」も変わる。直した後の値に改める。

## 判断の分かれる点（直さなくてよい）

- L1110・L967 の「全関係定義」→ `all relevant definitions`: 原文は「関係（型付け・評価）の定義」とも読める。07-03 英語版 L169 も同じ英語なので、章をまたいでは揃っている。B23 の候補とする。
- 「主定理」と「中心定理」を、ともに `main theorem(s)` とした（L1160・L1180・L1184・L1188）。部分 2 と同じで、修飾語で区別できる。
- L1154 の「既存の」は `legacy` と `existing` に分かれた。L1192・L1200 の「番号未取得」→ `unidentified`、L1168 の「同時に対応させ」→ `are updated together`、L1312・L1397 の「限定」→ `bounded`（整数の上下限と紛れる）。いずれも意味は大きく変わらない。
- L893 の「その規則を変えずに」→ `without relaxing that rule`: 文脈では妥当である。厳しく取るなら `without changing` にする。
- 日本語を含むコード書体 15 種の英訳: メタ変数・欄の説明であり、英訳は妥当である。`declIndex`・`methodIndex`・`declName` のような camelCase は、実在の識別子と読まれうる。B21 の日本語版では原文の日本語に戻す。L1319 の全角 `｜` も、日本語版では原文のまま保つ。
- L1288 の最後の文「01-12 の写しは…残す」を、セミコロンで理由の文へ入れた。原文では理由の後の独立した文であるが、段落の中の補足とも読めるので、誤りとはしない。

## 情報

### 情報1: B20 の英語版の品質

658 行を全て、元の行と対にして読んだ。機械の照合では、次のものが全て合う: 行、見出し、印、表、リンク、アンカー、識別子の集合、数値。所見は中 1 と軽 7 である。中1 は、規則（拒否する対象）を変えた 1 箇所だけである。規範の語、信頼条件と主定理の前提の区別、否定・条件の向きの誤りは、L1063 の `must` を除いて見つからなかった。

### 情報2: RV-D10-EN.19 の行の書き違い

RV-D10-EN.19 情報 5 には、二つの行の書き違いがあった。B20.md 4 #3 は、それを正しい行に当てて処置した。

- 「L873–L874」の表: 見出しは L872、`Reference` の行は L874 にある。
- 「L881」の `delta_typed` の段落: L879 にある。L881 は見出しである。

### 情報3: B20.md 7 節の容量の合計は、行の和と合わない

合計の欄の `4,436.2 KiB` は、B19.md から引き継いだ値である。行の和は 4,445.0 KiB（試行済みの `01-10` の 12.7 KiB を除くと 4,432.3 KiB）で、どちらとも合わない。07-04 の 4 部分の和 757.6 KiB は、原文の 775,730 B と一致する。残りの時間の見込みには影響しない。

### 情報4: B23 への候補

- `constructor tester functions`（部分 1〜3）と、01-12 の `constructor-predicate functions`（軽2 の関連）。
- 「全関係定義」→ `all relevant definitions`（07-03 と 07-04）。
- B20.md 6 節の 4 行（`legacy`/`traditional`、L799 の「後述」、L1092 の `#検査`、L1292 の「表現の違い」の欄）は、原文で確かめた。L1292 の欄が直後の表にないことは原文の食い違いであり、訳は原文どおりでよい。

### 情報5: B21 への引き継ぎ

B20.md 2.3 の L1294・L1296 の英語と L1526–L1528 の 3 行は、部分 3 の実際の行と一致する。この 3 行と、`Differences in representation` の列見出しの決めは、B21 の起動でそのまま使える。B21 の範囲（L1530–L1877、164,018 B）も B19.md・B20.md と一致する。B21 は部分を結合するので、軽2 の「構成子の判定の関数」のように部分をまたいで揃える語は、結合の前に決めておく。

## 判定

英語版（正）は、次の回 B21 へ進めてよい。B21 の内容は、07-04 L1530–L1877 の英訳、四つの部分の結合による 07-04 本体の英語版への反映、および 07-04 の日本語版の作成である。結合の前に `parts/07-04.part3.md` を直す。直すものは次のとおりである。

1. 中1: L1332 の拒否の対象を、Source による構築・wildcard と変数以外のパターン・構成子値の三つにする。
2. 軽1: L971（4 箇所）・L973（2 箇所）・L1098・L1112 の予算の「超過」を、`exceed`・`exceedance` にする。
3. 軽2: L1150 を `out-of-range` に、L1082 を `responder or execution-environment stops` にする。L1453・L1454・L1466・L1475 の「判定」を `predicate(s)` にする。`constructor tester functions`（部分 1〜3 の計 12 箇所）は、01-12 の `constructor-predicate functions` に揃えるか、残す理由を B21.md に書く。
4. 軽3: L1230 を `union`、L1366・L1377 を `coefficient`、L1419 を `implementation classes`、L1393 を `in-kernel decide`、L1224 を `matching examples`、L1076 を `Re-checking with observations` にする。
5. 軽4: L1130・L1134・L1136 の other を、コード書体の `` `other` `` にする。
6. 軽5: L1090・L943・L1146・L1210・L1114・L1102・L1252・L1307・L1308・L1358・L1372・L1473 の主体・向き・因果・掛かり先を、修正案のとおりに直す。
7. 軽6: L1063 の `must` を除いて要求の文にする。L937 の `per-function`、L1449 の `elaborated`、L1468 の `for executed calls`、L1499 の `inter-function` を除く。L997 の「認める」と L1288 の「定義」を補う。
8. 軽7: 直した後に、部分 3 の Check 1〜7 と大章の追加検査を `--orig-start-line 872 --orig-end-line 1529` で出し直す。B20.md 2.1（大きさ・blob・書き足した文の件数）・3.1（規範の語の英語の側の一覧、バッククォートの集合の差）を更新する。

## 次の回に付ける条件

1. 用語集と違う英語を選びたくなったら、選ばずに止めて問う（前の回から続ける）。用語集にない語は、まず 01-12 の同じ文・同じ概念の英語を `git grep` で探し、それに揃える。同じ章の中で、同じ原文の語に二つの英語を当てない（軽2 の形）。四つの部分を結合するときは、部分をまたいで同じ原文の語の英語を機械で照らす。照らす語は「超過」「判定」「範囲外」「係数」「構成子の判定の関数」「既存の」「従来の」など。選んだ側と理由を B21.md の「迷った点」に書く。
2. 原文の語が別の概念の英語と同じ形にならないかを確かめる（軽1・軽3 の形）。確かめる組は、「超過」と「あふれ」、「合併」と「合流」、「係数」と「仮数」、「類」と「種類」、Lean の「核」とコア計算の「核」、「照合」（match）と「照合」（verification）など。
3. Lean の構成子・定数・具体値の形（`some`・`none`・`true`・`false`・`ret`・`other` など）を、英語の普通の語として訳さない。原文で素の語でも、01-12 の同じ概念がコード書体なら同じ形にする（軽4 の形）。
4. 原文にない語・数・限定語・規範の語を足さない（軽6 の形）。原文の語を落とさない。理由の文は、主節を持つ完全な文にする。原文の並列と因果の向き、行為の主体（誰が列挙するか）、数え方の向き、括弧・分詞の掛かり先、列挙の項目の切れ目を保つ（軽5 の形）。
5. 算術・剰余・除数・あふれ・範囲の端・束縛の番号の文は、数式と規則の意味を英語で読み直し、原文の主張と同じになることを確かめる。拒否・許可の対象の一覧は、01-12 の同じ規則の定理名と照らす（中1 の形）。
6. 「副次的な通信」は、原文に「OS の」「OS が行う」があれば `secondary OS communication`、なければ `secondary communication` とする。語・行・理由を B21.md に書く。
7. 出ていく日本語のアンカーを英語に直し、英訳済みの章の見出しに当てて解決を確かめる。結合した後の 07-04 本体で、章の中のアンカーと引用見出しが全て解決することを、Check 4 と機械の照合で確かめる。`formal/README.md#検査` は日本語のまま保つ。
8. 規範の語は、原文の側（「なければならない」「てよい」「でよい」「必要がある」「できる」「られる（可能）」の活用形を含む）と英語の側（`must`・`may`・`need to`・`can`・`should`・`shall`）の両方を機械で一覧にし、行を照らして全件を記録する（軽7 の形）。数値の差は、語へ開いたもの・範囲の書き方の変更を含めて全件を列挙する。素の語のコード書体化は Check 3 に出ないので、大章の追加検査の集合の差として記す。
9. Check 1・Check 5〜7 の結果を全件読む。用語集の英語が出ていても、原文の語が用語集の概念でない行を拾う。
10. 日本語版を作るときは、次の三つを原文のまま保つ。
    - 英訳したコード書体の中の日本語（部分 2 の 2 件、部分 3 の 15 種）
    - L1319 の全角 `｜`
    - 原文の誤りの扱い（L799 の「後述」、L1292 の「表現の違い」）

    英語版で直した原文の食い違いは、日本語版で写すかを B21.md に書く。
11. 起動の開始と終了の時刻を、分かれた場合も含めて全て記録する。一度の起動で終えられない見込みになったら、区切りのよい所（英訳の完了、結合の完了、日本語版の完了）で止め、残りを B21.md に書く。
