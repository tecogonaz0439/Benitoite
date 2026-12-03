# RV-D10-EN.07 のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 枝 `m014/d10-en` の `46af958b1d2030e4751054ef7aaa7b4203d36e8f`（D10-EN.07: RV-D10-EN.06 の処置と、B07 の `d10/en/parts/01-12.part3.md` と `d10/en/batches/B07.md`）
- 基準: `c8283aaac`（前回のレビューを記録したコミット）。原文は `892867ded` の日本語の章。
- 方法: 読むだけ（`git show/diff/hash-object`、一時の写しでの Python の照合、`python3 -I check_terms.py` の part3 への照合）。cargo・lake は走らせていない。レビューは一度だけとした。
- 英訳の確かめ方: `01-12` の L2839〜L4010 は、元と英語版の行の数が一致する（1,172 行）。コードのブロックの外の全ての行と、ブロックの中の変えた行を元と英語版の対にし、四つの区間（L2839〜L3130、L3131〜L3420、L3421〜L3720、L3721〜L4010）に分けて、区間ごとに先頭から末尾まで読んだ（同じレビューの文脈を受け継ぐ分担の読み手が並行して読み、所見はこの記録の担当が元と対にして確かめ直した）。抜き取りではない。必要な箇所は `formal/` の定義を読んだ（`EventRel.eq_of_closureFree`・`eq_of_closureFree_right`、`HasTypeCQ.inv_handle`、`HasTypeCQ.inv_escape`、`ValueApprox` など）。

## 出力の完全さ

起動が利用量の上限の誤りで終わったため、最初に出力が途中で切れていないかを確かめた。切れている箇所はない。

- part3: 1,172 行・284,303 B で、blob SHA-1 は `1a96885895ff1adfe9ff74cf22328b60ead5c3dc`（B07.md 2 の記録と一致）。末尾の行（L4009 の `CoreAssumptions.sig_scoped` の段落）は元の末尾の段落を最後の文（`opSignaturesWF` の射影）まで訳している。末尾の空行の位置も元と一致する。空行の位置の不一致、見出しの水準の不一致、表の列数の不一致はない。
- B07.md: 1・1.5・2・3（3.1〜3.4）・4・5・6 の全ての節があり、6 の表は合計の行と参考の行まで終わっている。B06.md と同じ節の構成に 1.5 を加えた形である。
- 処置の記録（`RV-D10-EN.06-handling.md`）: 中1・軽1〜4・情報1〜3 の 8 行と、第 2 節の blob と照合の結果の表がある。part1 の blob `5d87378a…` と part2 の blob `8fce6df6…` は `git hash-object` と一致し、B05.md・B06.md の表も同じ値に更新された。
- part1・part2 の直し: 語の差分を全て読み、処置の表に書いた全ての直しが入っていることを確かめた（下の「RV-D10-EN.06 の処置」）。

## 確かめたこと

- B07 の英訳の意味: Scope の局所解析の状態・予算と忘却・表層からの対応、必須の判定の受理と拒否の理由（四つの理由と `nonAbsoluteReason` の順）、プログラム全体の受理、At の成功値、接続定理の表、Result の法則、構築器の六節（数値 16,777,216・1,073,741,824・255・256 を含む）、篩を含むコア計算の形式化（StandardModel の 166・107・2・66・175 行、`V_OpR`・`C_MethR`、TypeSubstTyping の 78 構成子、`V_Const` の数値 `79228162514264337593543950335`・28）、閉じた評価で成功が示された検査の消去（only when の四条件、無限実行の同値）、篩の正規形と制約の読み方、ScopeModels の 17 行・14 API・25 条件と 75 条件、篩を含む表層の検査と受理（位置と番号の表 L3820〜L3830）、篩を含む定義とプログラムの適格性は、下の所見を除いて元の意味のとおりである。
- 規則・数式・Lean のブロック: 19 個（全て `lean`）の開始行・終了行・言語の印が元と一致する。16 個は全行がバイトで一致する。日本語のコメントを持つ 3 個（#3・#10・#19）は変えた 7 行がコメントだけで、空白を詰めて比べると日本語以外の部分（`/-`・`-/`・`/--`・`` `V_Op` ``・`` `C_Meth` ``）は一致する。列の空白を変えた行は 0 であり、B07.md 3.3 の一覧（7 行）と一致する。コメントの英訳の意味も合う。
- 決定の印と規範の語: 【決定】29・理由 24 が `[Decision]` 29・`Rationale:` 24 に行ごとに対応する（元の「理由：」の全角も含めて数えた）。【方針】はない。大文字の `MUST`・`SHALL`・`SHOULD` と `should` はない。英語版に日本語の文字は残っていない。
- 識別子と数値: 元のインラインコードは、行ごとに全て英語版に残っている（落ちは 0）。L3396 の一件だけが書き換えである（情報2）。
- 見出しと節名の引用: 20 個の見出しは元と水準・順序が一致し、先決めの 5 件は 00-04・B05・`headings.tsv` と一致する。本文の節名の引用（`"State typing with refinements"` など）は、part1〜3 の見出しか `headings.tsv` の暫定行に一致する。Markdown のリンクはない。
- 照合の台本: `check_terms.py` を part3 へ走らせた結果（`term` 3 件: L3554・L3682・L3692）は B07.md 3.2 と一致し、三件とも部分一致の偽陽性という理由は妥当である。L3554 の「範囲引数」は別名の引数の並びであり、`scope argument` で用語集に合う。
- 規約: part3・B07.md・処置の記録に、手元の絶対パス、`work/`・`private/` への参照、docs/todo へのリンクはない。
- RV-D10-EN.06 の処置:
  - 中1: part2 L2600 は、二つの項目にそれぞれの条件を置く二つの節に分かれ、修正案のとおりになった。
  - 軽1: L2149（主語を `The entry point` に戻した二文）、L2193（独立の文）、L2308（`temporary` の削除）、L2451（`; they require`）、L2465（`only` の削除）、L2527（二文）を確かめた。
  - 軽2: 13 項目 15 行が全て修正案のとおりである（L2111 の `for some alternative` など）。
  - 軽3: part1 L1328・L1343・L1365 と part2 の該当行が統一表の語になった。旧表記（`standard-binding`・`target syntax`・`full range`・`saved slot`・`key acquisition`・`dedicated builder position`・`source environment`）は part1〜3 に 0 件である。ただし、一か所の残りがある（軽3 の最後）。
  - 軽4: RV-D10-EN.05-handling.md 3.2 の総数が 68 箇所（英語版 29・日本語版 39）に揃い、01-06 の行も 11 箇所になった。part2 L2532・L2534・L2566 はふつうの英語（`next key`・`next-key consumption`・`unacquired indices`）に戻った。
  - 情報2: L2829 は `name kinds`、L2402 は `The central NormalSoundness and WarningSoundness, existing main theorem premises and conclusions` になり、中心と主定理の区別が戻った。
  - 情報3: `proposal.md` 8.4 の項目 8 に、同じ行・段落の二度目以降の出現も注記の対象とする規則が加わった。

## 所見の件数

重 0、中 2、軽 4、情報 3。

## 中

### 中1: 「どちらか一方」の条件を「両方」に変え、言明を弱めた

- 場所: `01-12.part3.md` L3116（「篩を含むコア計算の形式化」の、資源表を伴う構成の `EventRel` の段落の末尾）。
- 元: 「どちらか一方の事象列にラムダも閉包も含まれないときは、二つの列が等しい」
- 英訳: `When neither event sequence contains a lambda or closure, the two sequences are equal.`
- 問題: 元は、片方の事象列に閉包がなければ二つの列が等しいと述べる。英訳は両方の列に閉包がないことを前提にしており、定理を弱めて読ませる。`formal/Benitoite/Release/Refinement/Surface/PredicateSimulationEvents.lean` には、左だけを前提にとる `EventRel.eq_of_closureFree`（L108）と、右だけを前提にとる `EventRel.eq_of_closureFree_right`（L122）がある。
- 修正案: `When either event sequence contains no lambda or closure, the two sequences are equal.`

### 中2: `handle` の入力の選言を、連言として読める形にした

- 場所: L3620（「篩の正規形と制約の読み方」の、計算の 16 構文の入力の段落）。
- 元: 「handle は通常節と失敗節、resume は変数又は場所と生の型又は正規形の各直接規則の選言を保つ」
- 英訳: `` `handle` preserves ordinary clauses and failure clauses, and `resume` preserves the disjunction of direct rules for variable or location and raw or normalized type. ``
- 問題: 「各直接規則の選言」は `handle` にも掛かる。`formal/Benitoite/Release/Refinement/ComputationInputs.lean` の `HasTypeCQ.inv_handle`（L112〜L124）の結論は、通常節の枝と失敗節の枝の `∨` である。英訳は `handle` が両方の節を保持すると読め、反転の結論を強める。RV-D10-EN.06 中1 と同じ型（項目と条件の対応、and と or）である。
- 修正案: `` `handle` preserves the disjunction of the direct rules for ordinary clauses and the failure clause, and `resume` that of the direct rules for variable or location and raw or normalized type. ``

## 軽

### 軽1: 原文に無い因果の追加と、文の結合による主語・範囲の移動

RV-D10-EN.05 軽1（L1400 の `so`）と RV-D10-EN.06 軽1（L2149・L2193・L2527）と同じ型である。

- L3456: 「被覆される必要があり、内側の範囲変数を含む原子は同名の Top の原子で覆う」を `…, so atoms containing inner range variables are covered …` とし、因果を足した。修正案: 二文に分け、`Atoms containing inner range variables are covered by a Top atom of the same name.` とする（`must` の扱いは軽4）。
- L3498: 「内側は非空であり、このコードの等式には…追加前提は要らない」を `Because the inner list is non-empty, …` とした。修正案: `The inner list is non-empty, and this code equality needs no additional body range-upper-bound premise.`
- L3806: 「種類列の既定値は空であり、通常の検査は範囲深さ0を用いる」を `…, so ordinary checking uses range depth 0` とした。修正案: `and ordinary checking uses range depth 0`、または二文に分ける。
- L3217: 理由の「空の列の適合は種類列の空性と同値であり、空と非空の規則で同じ適合を要求するためである」を `…, so the empty and non-empty rules require the same fit.` とした。修正案: `…, and the empty and non-empty rules require the same fit.`
- L3320: 独立した文「C_Let などで WF・Sorted の形成を別に要求しない」を `without separately requiring … in C_Let and the like` として前の文に入れ、「要求しない」の主語が規則から `Declared.typeSubst` の証明へ移った。修正案: 二文に戻し、`` `C_Let` and the like do not separately require `WF` and `Sorted` formation. `` とする。
- L3802: 独立した文「範囲引数の個数と種類は別に検査する」をセミコロンで前の文へつなぎ、「範囲許容を真とする構成」だけの規則に読める。修正案: `The count and kind of scope arguments are checked separately.` の独立した文に戻す。
- L3634: 主語は `canonical_function` で `Holds` は入力だが、`` `Holds`, representing a scoped or opaque core, returns … `` で `Holds` が返す側になった。修正案: `` From `Holds` representing a scoped or opaque core, it returns an opaque-type constant or `checked`, `checkedRequest`, or `checkedAt`. ``
- L2939: 「前提は表の健全性・出現の受理・表層の具体の評価だけであり」を `Its premises are only …` とした。`Its` は直前の `accepted_check_connection` を指すが、この系は直前の文で名前の全件性と `acceptProgram` の成功を前提にとるので、読むと矛盾する。元は節の接続定理について述べる。修正案: `The premises of these theorems are only …`
- L3090: 「公開名を上書きした独自の内部構成でも、その検査自体を拒否しない」を `Even custom internal configurations overriding public names do not reject checking itself.` とし、構成が拒否の主体になった。修正案: `Checking itself is not rejected even for custom internal configurations overriding public names.`

### 軽2: 意味のずれと語の取り違え

- L3074: 「括弧を除いたリテラルの条件」を `parenthesized literal conditions` とし、括弧付きの条件に読める。修正案: `literal conditions with parentheses stripped`。
- L3126: 「完成表の署名と純粋な応答だけを内部行のない完成表のものにした元の表」を `an original table taking only signatures and pure responses from the completed table without internal rows` とし、元の表がその二つの欄だけを持つと読める。元は、二つの欄だけを差し替えた表である。修正案: `an original table obtained from the completed table by replacing only its signatures and pure responses with those of the completed table without internal rows`。
- L3614: 「`inv_escape` は元の戻り先と同じ値を保持する」を `preserves the same value as the original return target` とし、一つの物に読める。`HasTypeCQ.inv_escape`（`ComputationInversion.lean` L34）は `R = some r` と `HasTypeVQ … v r` の両方を返す。修正案: `` `inv_escape` preserves the original return target and the same value. ``
- L3384: 「幅を持つ整数の区間」を `bounded-width integer interval` とし、「幅が有界な区間」と読める。元の「幅」は整数の型の幅であり、`ValueApprox.integer (kind : IntKind) (interval : Interval kind)` に合う。L3386 の `that width's domain` ともつながらない。修正案: `integer interval with its width`。
- L3792: 「全ての true 入力に対して外部の証明書や探索なしに raw 検査できる葉を生成する」を `… without external certificates or search for all `true` inputs` とし、量化が `search` の目的語に読める。修正案: `` for all `true` inputs, generates leaves checkable by raw checking without external certificates or search ``。

### 軽3: 訳語の揺れと、用語集の術語との衝突

- 「後続」（依存列の残り）: L3608 `continuations`、L3610 `continuation body`・`continuation telescope`、L3612 `continuation relation`・`into the continuation`。用語集の「継続（continuation）」と同じ語になり、同じ節に本物の継続（継続の型付け、継続型）が出る。L3610 には `two-step tail` もあり揺れている。修正案: `the remaining telescope`・`the tail`・`subsequent …` のどれかに揃える。
- 「実行列」: L3566 `finite execution traces Execution`、L3578 `lengths of execution traces`、L3696 `an execution trace`。用語集の「到達記録（evaluation trace）」と紛れる。修正案: `execution sequence(s)`。
- 「操作の表」: L3398 だけ `operator table opPrim`、L3513 は `operation table` とした。元は両方とも「操作の表」である。part1 L581 と part3 L3068 は元が「演算子の表」なので `operator table` で合う。L3398 は、元の語の違いを英訳で揃えたことになり、決定 10（元の意味のまま訳して記録し、直さない）に合わない。修正案: `operation table opPrim` とし、章の中で「操作の表」と「演算子の表」が同じ `opPrim` を指すことを B07.md 4 に原文の食い違いとして記録する。
- 「本体」: L2956 の「本体の主定理の外にある小証明」を `outside the main theorems of the core` とした。ここの「本体」は形式化の主部であり、`core` は「核」の訳語と衝突する。修正案: `outside the main theorems of the main development`。
- 「適格性」と「許容」: L3880 の「効果の適格性」を `effect admissibility` とした。同じ段落の「既存の許容判定」も admissibility であり、L3802・L3808 などでは admissibility は「許容」（`admits`・`admitsR`）の訳である。修正案: `effect validity`（L3884 の「変性の適格性」→ `variance validity` と同じ形）。
- 処置の漏れ: part2 L2531（「加算・減算・定数倍はあふれ」）に `add/sub/scaling` が残る。統一表（B07.md 1.5）は単独の `scaling` を使わないと定める。RV-D10-EN.06 軽3 が L2211 だけを挙げたため漏れたものである。修正案: `add/sub/constant scaling`。

### 軽4: 定義の文の「必要がある」を `must` にした

- L3788: 「and/or/not は全ての子の条件を満たす必要がある」を `` `and`/`or`/`not` must satisfy the condition on all children `` とした。`ValueSlot.retainableAt` の定義の説明である。
- L3456: 「全ての内側の具体化で被覆される必要があり」を `it must be covered under all inner instantiations` とした。節の規則の前提の説明である。
- 問題: `proposal.md` 第 0 節の表（2・3）は、定義の文の「〜する必要がある」に `must` を使わず `needs to` とすると定める。B06 の L2457 の「必要がある」も `is required` とした。修正案: L3788 は `need to satisfy the condition on all children` または `require the condition on all children`、L3456 は `it needs to be covered under all inner instantiations`。L3342 の「閉じていなければならない」→ `must` は表のとおりである。

## 情報

### 情報1: 出力の完全さと B07 の速さ

上限の誤りで最後の応答は失われたが、part3・B07.md・処置の記録はどれも最後まで書かれ、blob も記録と一致する。269.2 KiB を約 13 分で訳した。用語集の術語の揺れはなく（台本の偽陽性 3 件だけ）、ブロックはコメントの 7 行を除いてバイトで一致した。所見の多くは、全行を対にして読まなければ見つからない接続の語（`so`・`because`・`without`）と条件の対応であり、品質は B05・B06 と同じ水準である。中1・中2 は一語の違いで定理の向きが変わる型であり、B06 の中1 と同じく、件数・選言・「どちらか一方」を含む文で起きた。

### 情報2: L3396 の「`RangeIx` の列」を `` `List RangeIx` `` に書き換えた

`Val.fnRef … (rs : List RangeIx := [])` と一致し、L3144 の元も `List RangeIx` と書くので、意味は正しい。ただし、日本語の語をコード要素へ取り込んだ置き換えであり、`proposal.md` 3.1 の「日本語のメタ変数の英訳」の外で、B07.md に記録がない（RV-D10-EN.06 軽4 の後半と同じ型）。B07.md 3.3 に記録するか、`as a list of RangeIx` とする。

### 情報3: 小さな語の補いと地の文の識別子

- L3340 の「芯の最上位が継続型でない」の `outermost constructor` は `constructor` を補った。L3458 の「…の被覆は同じである」の `remain unchanged` は、「互いに同じ」とも読める元を「従来と同じ」の読みに決めた。L3788 の「Float二幅の分類」の `both Float classifications` は「二幅」が落ち、L3733 の `both Float widths` と合わない（`classifications of both Float widths`）。L3042 の「宣言の依存列へ戻す」の `returns … back to` は「写す」と読みにくい。どれも直すかは任意である。
- 元が地の文に裸で書いた識別子（`opEff`・`none`・`WF` など）に、英語版はバッククォートを付けている（元のインラインコード 2,484 個に対して英語版は 3,286 個）。B06 から続く書き方で、意味は変えない。B07.md 3.1 の「識別子 2,283 件の欠落 0 件」は、元のバッククォートの落ちだけを数えており、加えた側は数えていない。B23 の全章照合で、地の文の識別子を囲むかを一つの規則にしておくとよい。

## 判定

直してから B08 へ進む。中1・中2 はどちらも一行の直しだが、定理の言明の向きを変えるので、B08 の結合の前に直す。軽1〜軽4 も行が特定できているので、同じ処置の回でまとめて直せば足りる。軽3 の「後続」「実行列」「操作の表」は B08（Part 4）にも出うるので、統一表（B07.md 1.5）へ加えておくとよい。処置は B08 の起動の冒頭で行ってもよい。

## 次の回の量について

B08 は Part 4（274.8 KiB）の英訳に加えて、4 分割の結合・日本語版の作成・本体の反映を含む。英訳は単独の起動とし、全行を対にして読めるようにするのがよい。今回の中1・中2 は、選言と「どちらか一方」の一語で起きたので、Part 4 の定理の表と反転の補題の段落を特に読む。
