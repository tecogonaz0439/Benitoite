# RV-D10-EN.08 のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 枝 `m014/d10-en` の `62d675b9e5cbf3401277eb1fc7917e879553bcc9`（D10-EN.08: RV-D10-EN.07 の処置と、01-12 の第 4 部の `d10/en/parts/01-12.part4.md` と `d10/en/batches/B08.md`）
- 基準: `dd4063b95`（前回のレビューを記録したコミット）。原文は `892867ded` の日本語の章。
- 方法: 読むだけ（`git show/diff/hash-object`、一時の写しでの Python の照合、`python3 -I check_terms.py` の part4 への照合）。cargo・lake は走らせていない。レビューは一度だけとした。
- 英訳の確かめ方: `01-12` の L4011〜L5335 は、元と英語版の行の数が一致する（1,325 行）。空行と、全行がバイトで一致したブロックの行を除き、残りの全ての行を元と英語版の対にした。原文の大きさで五つの区間（L4011〜L4153、L4154〜L4426、L4427〜L4892、L4893〜L5124、L5125〜L5335）に分け、区間ごとに先頭から末尾まで読んだ（同じレビューの文脈を受け継ぐ分担の読み手が並行して読み、所見はこの記録の担当が元と対にして確かめ直した）。抜き取りではない。必要な箇所は `formal/` の定義を読んだ（`EvalArms`・`EvalWidthArms`・`EvalResultArms`、`StateTyE` の `matchRun`、`PreparedLeaf.bind_entails`、`decimal_key_compare`、`const_integer_same_value` など）。

## 出力の完全さ

- part4: 1,325 行・289,414 B で、blob SHA-1 は `067406fa819a4f7175ee97664eb542b9abc2a1a9`（B08.md 2 の記録と一致）。末尾の行（L5335 の `List.sort` の `ordered` の段落）は元の末尾の文まで訳している。空行の位置の不一致、見出しの水準の不一致、表の列数の不一致はない。原文の二行続きの空行 8 箇所も保たれている。
- B08.md: 1・1.5・2・3（3.1〜3.4）・4・5・6 の全ての節があり、6 の表は合計の行と参考の行まで終わっている。
- 処置の記録（`RV-D10-EN.07-handling.md`）: 中1・中2・軽1〜4・情報1〜3 の 9 行と、第 2 節の blob と照合の結果の表がある。part1〜3 の blob（`9e26dcae…`・`c90e9b86…`・`e2b8ed65…`）は `git hash-object` と一致する。

## 確かめたこと

- 第 4 部の英訳の意味: 旧判断の適格な入力、篩を読む網羅性と値の意味（`coverage_sound`・`coverage_extension_sound` の前提と結論、「両方とも無条件の拒否を含まない」の `neither`）、標準契約と数値の正常応答（0〜28、`79228162514264337593543950335`、96 bit・128 bit）、閉じた述語の評価と捕捉（強い Kleene の真理値表、`Entails` の 21 構成子、`Refutation`・`EqProof`・`Certificate` の構成子、登録種類の 17 行と分岐の合計 100、`PathTest` の表）、篩の係数と基本操作の計上、条件とパターンからの事実、操作と保存継続の状態、保持要求と組み込みの遷移（`store_reply` の 23 件と 76 遷移の配分）、篩を含む状態の型付け（`FirstFailureHandoff` の結論、`ReportFlow`・`Connection` の三つの場合）、確かめる性質（主定理、`included_guarantees` の 9 前提、`surface_guarantees`、標準モデルの段落の数値 19・143・48・132・87・93 など）は、下の所見を除いて元の意味のとおりである。「どちらか一方」と「両方」、選言と連言、存在と全称、「だけ」、否定の範囲を含む文は、区間ごとに対にして読み、下の中1 と軽2 の L4115 を除いて元と合う。
- 規則・数式・Lean のブロック: 29 個（`lean` 27・`text` 2）の開始行・終了行・言語の印が元と一致する。18 個は全行がバイトで一致する。残る 11 個で変えた 25 行は、全て日本語を含む行である。日本語を含まない行の変更は 0 行で、空白を詰めて比べても違いはない。変えた 25 行は、空白を詰めて比べると、日本語以外の部分（`/--`・`-/`・`sort`・`IO`・規則名・記号式）が全て英語版に残る（順序が変わったのは、英語の語順に合わせた `sort`・`IO`・`op(x̄) k ⇒ N`・`State ∈ ε'` と序数の `1`・`j−1` だけ）。行頭の字下げ（0・2・10・12）も元と一致する。列の空白を変えた行は 0 行であり、B08.md 3.3 の一覧（25 行、列の空白の変更 0 行）と一致する。K-Guard・K-Handle・K-Drop の英訳行とコメントの英訳の意味も合う（L4182・L4327 の語は軽2）。
- 決定の印と規範の語: 【決定】6・【方針】2・理由 14 が `[Decision]` 6・`[Provisional]` 2・`Rationale:` 14 に行ごとに対応する。大文字の `MUST`・`SHALL`・`SHOULD`・`MAY` と `should` はない。定義の文の「必要がある」を `must` にした箇所はない（part4 の `must` は 0 件）。英語版に日本語の文字は残っていない。
- 識別子と数値: ブロックの外のインラインコード 1,886 個は、行ごとに英語版に残っている。書き換えは 3 個だけである（軽4）。数値は、元の「0」を `zero` と書いた 8 行（「0 除算」→ `division by zero` など）を除いて全て残る。
- 見出しと節名の引用: 10 個の見出し（全て H3）は元と水準・順序が一致し、先決めの 7 件は 00-04・B05・B07・`headings.tsv` と一致する。本文の節名の引用（`"Standalone exchange reader for interval analysis"`・`"Handlers"` など）は、part1〜3 の見出しか `headings.tsv` の行に一致する。`headings.tsv` に加えた `03-10` の `型の対応` → `Type correspondence` の一行も確かめた。相対リンク 5 個と外部の URL 1 個は、元と同じ宛先である。
- 照合の台本: `check_terms.py` を part4 へ走らせた結果（`term` 3 件: L4077・L4113・L4957 の「値の項」）は B08.md 3.2 と一致し、三件とも句の境界をまたいだ部分一致の偽陽性という理由は妥当である。ただし、台本は「型・行・範囲・値引数」の「範囲」を拾わない（軽3）。
- 規約: part4・B08.md・処置の記録に、手元の絶対パス、`work/`・`private/` への参照、docs/todo へのリンクはない。造語は見つからなかった。
- RV-D10-EN.07 の処置: 下の「RV-D10-EN.07 の処置」に書く。

## RV-D10-EN.07 の処置

part1〜3 の旧と新の語の差分（part1 1 行・part2 8 行・part3 39 行）を全て読み、処置の表の行番号と一致することを確かめた。

- 中1: L3116 は `When either event sequence contains no lambda or closure, the two sequences are equal.` になり、修正案のとおりである。`EventRel.eq_of_closureFree`・`eq_of_closureFree_right` の片側の前提に合う。閉じた。
- 中2: L3620 は `` `handle` preserves the disjunction of the direct rules for ordinary clauses and the failure clause, and `resume` that of the direct rules … `` になり、修正案のとおりである。閉じた。
- 軽1: 9 箇所（L2939・L3090・L3217・L3320・L3456・L3498・L3634・L3802・L3806）が全て修正案のとおりである。閉じた。
- 軽2: 5 箇所（L3074・L3126・L3384・L3614・L3792）が全て修正案のとおりである。閉じた。
- 軽3: 「後続」は `subsequent`・`remainder`・`tail` に、「実行列」は `execution sequence(s)` に、L3398 は `operation table` に、L2956 は `main development` に、L3880 は `effect validity` に、part2 L2531 は `add/sub/constant scaling` になった。B07.md 1.5 に 5 行が加わり、L3398 と L581 の原文の語の違いは B07.md 4 に記録された。part1〜4 で、元が「後続」の行の `continuation`、元が「実行列」の行の `trace`、単独の `scaling`（`constant scaling` のほか）はどれも 0 件である。一か所の残りがある（軽3 の二つ目）。
- 軽4: L3456 は `needs to be covered`、L3788 は `need to satisfy` になった。閉じた。
- 情報2: L3396 は `` as a list of `RangeIx` `` に戻り、B07.md 3.3 に記録された。閉じた。
- 情報3: 任意の 4 箇所（L3042 `maps … back to`、L3340 `the top level of the core`、L3458 `are the same`、L3788 `classifications of both Float widths`）が直された。地の文の識別子は B23 へ申し送られた。
- 直しで新しく入った誤り: 見つからなかった。part2 L1796 の「0倍」→ `Multiplying by 0` も元の意味に合う。

## 所見の件数

重 0、中 1、軽 4、情報 3。

## 中

### 中1: 「三種類の腕の各6構成子」を、三種類を合わせて 6 構成子と読める形にした

- 場所: `01-12.part4.md` L4989（「篩を含む状態の型付け」の、腕の評価と接続の段落）。同じ型が L5048 にもある。
- 元（L4989）: 「三種類の腕の各6構成子では、skip と偽の guard は元の環境の残りへ進み、…」
- 英訳: `In each of the 6 constructors across the three arm kinds, …`
- 元（L5048）: 「independent_arm_guards と independent_arm_skip は三種類の各構成子を具体に適用する」
- 英訳: `` … concretely apply each of the three constructors. ``
- 問題: `formal/Benitoite/Interval/Eval.lean` の `EvalArms`（L1172）・`EvalWidthArms`（L1204）・`EvalResultArms` は、それぞれ 6 構成子を持つ（計 18）。L4989 の英訳は三種類を合わせて 6 構成子と読め、L5048 の英訳は構成子が三つと読める。どちらも、性質が成り立つ範囲（量化の対象の数）を狭めて読ませる。前回の中1・中2 と同じく、件数と量化を含む文で起きた。
- 修正案（L4989）: `In each of the six constructors of each of the three arm kinds, …`
- 修正案（L5048）: `` … concretely apply each constructor of the three arm kinds. ``

## 軽

### 軽1: 文の結合と、原文に無い因果の追加による主語・範囲の移動

RV-D10-EN.07 軽1 と同じ型である。

- L4154: 独立の文「観測の none と、到達しない右辺の事実を導けない場合を含める。」を、直前の guard の例の文へ `, including …` でつないだ。範囲がその一つの例に狭まる。修正案: `The examples include \`none\` observation and cases where facts of unreachable right-hand sides cannot be derived.` の独立の文にする。
- L4392: 二文目「係数の照合は…再計算する鍵列を用いる」を分詞句 `, checking coefficients with …` にし、照合の主語が再生へ移った。あわせて「欄の簡約を使う場合も」の「も」が `as well` になった。修正案: `Even when field reduction is used, the ordered operation sequence carried by the certificate is replayed under the same limit. Coefficient checking uses key lists recomputed from the actually checked premises and goal.`
- L4533: 独立の文「置換の失敗を既定の観測値へ置き換えて真とする前提を加えない」を `without adding …` で前の文に入れ、主語が `fieldFacts_bind` になった。修正案: `No premise is added that replaces substitution failure with default observation values to make it true.`
- L4541: 独立の文「unknown の型を持つ guard が真を返す場合もこの拒否に含む」を `including cases …` でつなぎ、「拒否」でなく「対照」に掛かる。修正案: `` This rejection also covers cases where a guard of type `unknown` returns true. ``
- L4893: 「両者から `NoStateHandled` を導き」を `` Both derive `NoStateHandled` `` とし、二つの条件が導く主体になった。修正案: `` From both, `NoStateHandled` is derived, stating … ``
- L4914: 独立の文「経路条件・型注釈の一致は、併せて持つ StateTyE の ClosureTy が持つ」を `, as …` でつなぎ、元に無い因果を足した。修正案: `` … are not included in this condition. Path-condition and type-annotation agreement is carried by the accompanying `ClosureTy` of `StateTyE`. ``
- L4945: 独立の文「relative/home の入力と based/secrets の上限は拒否する」を `checkPathIn` の分詞句 `, rejecting …` に入れ、`checkPathIn` の働きに読める。修正案: `Relative/home inputs and based/secrets upper bounds are rejected.` の独立の文にする。
- L4957: 「δ の決定性から」は元では `outcome_typed` の文だけに掛かる。英訳は続く `ground`・`normal_facts` の文を同じ文につないだため、三つ全てに掛かる。修正案: `` By determinism of δ, `outcome_typed` gives the same contract to all actual responses. `ground` yields … `` と文を分ける。
- L4985: 独立の文「ValueRel.other の観測と非変数性だけからは得られない」を `, as they do not follow …` でつなぎ、因果を足した。修正案: `` They do not follow from observation and non-variableness of `ValueRel.other` alone. ``

### 軽2: 意味のずれと語の取り違え

- L4091: 「篩では基底の比較と同じ述語を保ち」を `Refinements preserve the same predicates as base comparisons` とし、「基底の比較と同じ述語」と読める。元は、篩では基底を比較し、同じ述語を保つ意味である。修正案: `For refinements, the construction compares the bases and keeps the same predicates, and …`
- L4115: 「有限列全体に Integer の上限を課さない」を `No Integer upper bound is imposed on all finite lists.` とし、「全ての列に課すわけではない」（部分否定）とも読める。修正案: `No Integer upper bound is imposed on the finite list as a whole.`
- L4182・L4327（コメント）: 「評価不能」「測度の部分評価が不能でも」を `undecidability`・`is undecidable` とした。元は `evalClosed` が `none` を返して評価できないことであり、決定不能性とは別の概念である。修正案: L4182 `This rule does not turn non-evaluability (a \`none\` result) into partial-evaluation success.`、L4327 `… even when partial evaluation of a measure fails. -/`（コメントの行は B08.md 3.3 の表も合わせて直す）。
- L4237: 「加算では左右の列長も照合する」を `and in addition left and right list lengths are also checked` とし、加算の場合に限ることが落ちた。修正案: `…, and for \`add\` the left and right list lengths are also checked.`
- L4362: 「`bind_entails` は元の導出と同じ値置換による仮定列・結論の像を返す」を `… under the same value substitution as the original derivation` とし、元の導出が置換を持つように読める。`PreparedLeaf.bind_entails`（`PreparedLeaf.lean` L24〜27）は、`checkIn` の成功と ν から、`(Γ.facts ++ Φ).map (predBind ν)` から `predBind ν l.predicate` への `Entails` を返す。修正案: `` `bind_entails` returns, from the original derivation, a derivation between the images of the assumption list and the conclusion under the same value substitution. ``
- L4370: 「各要素の判断は」を `homogeneous element judgments` とし、元に無い `homogeneous` を足した。修正案: `each-element judgments return that type's annotation only when the list is non-empty`。
- L4551: 「`OpSig.context` の引数と `resume` の応答型には、いずれも」を `` Both parameters of `OpSig.context` and response type of `resume` `` とし、「二つの引数」と読める。修正案: `` The parameters of `OpSig.context` and the response type of `resume` both use the same instantiation of `od.sigR rs`. ``
- L4555: 「BuiltinArgs と ShapeOk、io_op 又は pathBases_shape から」を `` From `BuiltinArgs` and `ShapeOk` (`io_op` or `pathBases_shape`) `` とし、`io_op`・`pathBases_shape` を `ShapeOk` の言い換えの注記にした。元は出どころを並べており、`pathBases_shape` は `ShapeOk` ではない（L4824）。修正案: `` From `BuiltinArgs`, `ShapeOk`, and `io_op` or `pathBases_shape`, … ``
- L4908: 「実際の値が捕捉元の被検査値を閉じたものであること」を `that the actual value closes the capture-source scrutinee` とし、値が閉じる側になった。`StateTyE` の `matchRun`（`StateTyping.lean` L164）は `∃ vs, v = closeVal cap vs` である。修正案: `that the actual value is the capture-source scrutinee closed under the capture`。
- L4977: 「支持なしの一般の一致は置かない」を `general agreement without support is not assumed` とした。元は、その一般の補題を置かない（示さない）意味であり、仮定の話ではない。修正案: `no general agreement without support is stated`。
- L4989 の末尾: 「各例は、実際の結果の所属に加えて、…誤った所属を否定する」を `Each example refutes, in addition to actual result membership, false membership …` とし、実際の所属まで否定すると読める。修正案: `Each example, in addition to showing actual result membership, refutes false membership in …`
- L5276: 「最小値absolute等の」を `` such as minimum `absolute` `` とし、「最小値に対する absolute」の意味が落ちた。修正案: `` such as `absolute` of the minimum value ``。
- L5313: 「modulo_no_overflowは商の表現外だけでは床剰余を拒否しないことを同じδへ接続する」を `` `modulo_no_overflow` connects to the same δ that out-of-representation quotient alone does not reject floor remainder `` とし、目的語の節がつながらない。修正案: `` `modulo_no_overflow` connects to the same δ the fact that an out-of-representation quotient alone does not reject the floor remainder. ``

### 軽3: 訳語の揺れと、用語集の術語・統一表との衝突

- 「範囲引数」: 同じ `BuiltinArgs` の引数の並びを、L4144・L4150・L5274・L5280（「型・行・範囲引数」）では `scope arguments`、L4118・L4122・L4128・L4951・L5276・L5286・L5305・L5321（「型・行・範囲・値引数」）では `range … arguments` と訳した。part3 も L3678 の 1 件を除き `scope arguments`（14 件）で揃っている。用語集の術語は `scope argument` であり、`check_terms.py` も `range argument` を用語集に反する語とする。ただし「範囲・値引数」と語が分かれると台本は拾わない。修正案: `type/row/scope/value arguments`（L5160 の「範囲パラメータ」は `range parameters` のままでよい）に揃え、B08.md 1.5 の統一表に一行を加える。part1 L566・L592 の「範囲実引数」→ `range arguments` も、同じ語にするかを B09 の結合のときに決める。
- 「本体」の残り: part2 L2733 の理由の「本体の型保存だけから導いたと扱わない」を `derived solely from core type preservation` とした。ここの「本体」は形式化の主部であり、統一表（B07.md 1.5）は `main development` とし、`core` は「核」との衝突のため使わないと定める。RV-D10-EN.07 軽3 が L2956 だけを挙げたため漏れたものである。修正案: `derived solely from type preservation of the main development`。
- 「副次的な通信」「実体」: L4965 を `side channels, physical entities`、L5119 を `physical entities or side channels` とした。英語版の 00-01（L37）は同じ保証の範囲を `underlying entities, side-channel communication` と書く。修正案: 00-01 の語に揃える。
- 「精密な」: L5050 の「精密な return の局所補題」を `The refined local \`return\` lemma` とし、篩（refinement）と紛れる。L5325・L5329 では「篩付き契約」と「精密契約」が同じ文にあり、どちらも `refined contracts` になった。「精密」→ `refined` は part1〜4 で多く使われているので、区別が要る L5050・L5325・L5329 だけを `precise` にするのが小さい直しである。修正案（L5325）: `Refined contracts of safe entry points and precise contracts including result field equalities are checked separately.`

### 軽4: インラインコードの書き換えが記録されていない

- L4251: `` `x≤cut` ``・`` `cut+1≤x` `` を `` `x ≤ cut` ``・`` `cut+1 ≤ x` `` とし、コードの中に空白を加えた。
- L5319: `` `0≤i≤length xs` `` を `` `0 ≤ i ≤ length xs` `` とした。同じ行の `` `length acc=i` `` は元のままである。
- L4669: `` `R/t/ε/Φ` `` を `` `R`/`t`/`ε`/`Φ` `` の四つに分けた。
- 問題: B08.md 3.1 は「バッククォート内 ASCII 識別子 1,649 件すべて欠落 0 件」とし、書式の差 8 件を直したと書くが、この 3 件は残っており記録もない。意味は変えないが、コードの要素はバイトで保つ決まり（`proposal.md` 3.1）の外である。修正案: 三つとも元のコードに戻す。

## 情報

### 情報1: 「適格性」の訳し分けが統一表に書かれていない

part4 は「適格性」を、`Adequate` に当たる「保持値の適格性」「閉性・適格性」「応答の型・適格性」（L4122・L4553・L4874・L4887・L4908・L5125・L5160・L5290 など）で `adequacy`、型・表などで `validity`（L4039・L4933・L5046）、形容詞の「適格な列」「全適格具体化」（L4549・L4711・L4848、`RangesFit` を満たす意）で `admissible` と訳した。どれも formal の名前（`Comp.Adequate`・`Cell.Adequate`・`AdequateResult`）か part3 の訳に合い、意味は正しい。ただし B08.md 1.5 の表は「適格性 → validity」とだけ書き、`Adequate`（adequacy）と区別するとしながら、どの「適格性」が adequacy になるかを書いていない。形容詞の `admissible` は「許容」（admissibility）と同じ英語になる。L4182 の「Bytes の正常性」→ `Bytes validity` も、表の validity と同じ英語になる。表に「保持値・閉包・応答の適格性（`Adequate`）→ adequacy」と「適格な具体化 → admissible」の行を加えるか、B23 の全章照合で決めるとよい。

### 情報2: 第 4 部の速さと品質

274.8 KiB を約 12 分で訳した。ブロックは日本語の 25 行を除いてバイトで一致し、列の空白の変更はない。決定の印・見出し・リンク・数値も合う。用語集の術語の揺れは台本の偽陽性 3 件だけである。所見の多くは、全行を対にして読まなければ見つからない文の結合（`including`・`rejecting`・`as`）と語の掛かり先であり、品質は B05〜B07 と同じ水準である。中1 は、前回と同じく件数と量化を含む文で起きた。RV-D10-EN.07 の処置は、全て閉じた（軽3 の一か所の残りを除く）。

### 情報3: 小さな語の補い

- L5176: 「すべての定義に型が付く」を `yields well-typed definitions for all definitions` とし、同じ語を重ねた。`makes every definition well-typed` とすると読みやすい。
- L5303: 「overflowと算術結果の幅外」を `overflow vs. out-of-width arithmetic results` とし、`vs.` で対比を足した。`overflow and out-of-width arithmetic results` とする。
- L5233（K-Handle の英訳行）: 行の末尾に原文に無い `:` を加えた。記号式は変わっていない。「ほかの何とも等しくない型」→ `fresh types` も意味は合う。
- L4979: `const_integer_same_value` の「定数そのものの等号」の強調が `directly` に移った（`IntervalConnection.lean` L335 は `c = embedConst (…)`）。意味は正しい。
- どれも直すかは任意である。

## 判定

直してから、4 つの部の結合と 01-12 の日本語版の作成へ進む。中1 は二行の直しだが、性質が成り立つ範囲を変えて読ませるので、結合の前に直す。軽1〜軽4 も行が特定できているので、結合の起動の冒頭の処置でまとめて直せば足りる。軽3 の「範囲引数」は part3 L3678 と part1 の「範囲実引数」も含めて統一表へ加え、結合の後の全体の照合で `range … arguments` が残らないことを確かめるとよい。軽4 の三つはコードの要素なので、結合の前に元に戻す。

## 次の回の量について

次の回（B08 の後半）は、4 分割の結合、本体への反映、日本語版の作成（1,085.8 KiB）、`headings.tsv` の登録を含む。処置は軽い直しが大半なので同じ起動の冒頭で行ってよい。日本語版は原文の写しに近く、レビューは結合した英語版の行の数・見出し・ブロックの照合と、日本語版が原文とバイトで一致するか（違いがあればその一覧）を機械で確かめる形が中心になる。
