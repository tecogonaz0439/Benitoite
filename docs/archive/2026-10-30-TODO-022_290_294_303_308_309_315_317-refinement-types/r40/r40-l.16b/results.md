# R40-L.16b 条件の事実の証明書の番号の重なりを直す（Lean）

2026-11-20。Claude（Opus 5.5 のサブエージェント）が行った。基準 B_WORK は `4a50127f2c7628aa5fc44d8d0e52056e69f93cf3`、作業枝は `m014/r40-lean-merge` である。git の書き込み操作はしていない。公理・信頼条件・主な言明は変えていない。以下の `S/` は `formal/Benitoite/Release/Refinement/Surface/` を表す。

## 1. 結論

- 条件の枝の事実の証明書の番号を、真の枝が足しうる事実の数の上限 w を基に振り直した（`CheckInfer.factIndex`）。真の枝は従来どおり `1 + i`、偽の枝は `1 + o + max(w, 1) + i` から振る（o は外側の事実の数、i は外側の事実を含めた枝の事実の列での位置）。w が 1 以下なら番号は従来と同じである。
- `if`・`else if` の枝の型の結合（`joinType`）の部分型の問い合わせを、規則の位置の番号 0・1 から、規則の位置の子 3 の番号 0・1 へ移した。番号 1 が真の枝の最初の事実と重なっていたためである。
- R40-L.14g で証明書付きでも断っていた2形（"conjunction in else if" の (C else if) と (C 入れ子)）は、証明書なしでは従来どおり拒否し、証明書付きでは実入口が受理する。同じ位置と番号を共有する問い合わせは無くなった。
- 既存の例で期待が変わったのはこの2形だけである。字で鍵を書いた交換の例を含め、ほかの `#guard` は入力も期待も変えずに通った（1回目の build で失敗したのはこの2形の `#guard` だけ）。
- 既定の `lake build`・A-L・主な言明の照合は通った（第6節）。

## 2. 重なっていた箇所（やること1）

条件の規則の位置 I（`.ite`・`.elseIf`・`.ifOnly` の位置）と and・or の位置 P で外部の鍵を読む箇所は次のとおりである。閉じた側 `S/CheckInfer.lean` と開いた側 `S/CheckOpenInfer.lean` は同じ形である。

| 読む箇所 | 位置 | 変更前の番号 |
|---|---|---|
| `boolHints`・`factsHints` の条件の型から `Boolean` への部分型 | I（and・or では P） | 0 |
| `branchFacts`・`boolHints` の真の枝の事実（外側の事実を含めた列の i 番目） | I・P | `1 + i` |
| 同じく偽の枝の事実 | I・P | `1 + o + 1 + i` |
| `trueFacts`・`factsHints`（R40-L.16 の and の版）の真の枝の事実 | I（左辺が and なら P） | `1 + i` |
| `condition` が and の版を持つときの偽の枝（外側の事実だけ） | I | `1 + o + 1 + i` |
| `joinType`（`.ite`・`.elseIf` の枝の型の結合） | I | 0（左から右）、1（右から左）。内側の層は I に子 0 を足した位置 |
| and の版の右辺から b への部分型、false の篩 | P に子 3・子 2 | 0 |

偽の枝の始まり `1 + o + 1` は真の枝が事実を一つだけ足すことを前提にしており、次の場合に重なる。

1. **and の条件で外側の事実がある場合**（R40-L.14g の (C else if)・(C 入れ子)）: 真の枝は外側の事実 o 個と and の事実 n 個（`trueFacts`）を持ち、番号 1 から `o + n` を使う。偽の枝の外側の事実の証明は番号 `o + 2` から始まるので、n ≥ 2 かつ o ≥ 1 のとき、真の枝の `o + 2` 番目以降と偽の枝の先頭が同じ番号になる。(C else if) では位置 `[0,0,1,1,0,2]` の番号 3 に、真の枝の `i < n` と偽の枝の `not (i < 0)` が乗っていた。o = 0 なら偽の枝に事実の証明が無いので重ならない（(C else if 事実なし) が受理だった理由）。else のない if は偽の枝を持たないので重ならない。
2. **篩が連言の条件**（読んで確かめた。再現の例は作っていない）: 関係を付ける候補の `branchFacts` は条件の型の篩を連言で分けて（`Ty.refinementPredicates`）一つずつ足す。`Boolean{v | A and B}` のような型の条件では、真の枝が事実を二つ足し、偽の枝も同じ篩を偽で開いた事実を持つので、外側の事実が無くても真の枝の2番目と偽の枝の最初の事実が同じ番号 `o + 2` になる。比較の結果の篩（`predicateIff`）は or なので一つであり、この場合に当たらない。
3. **`joinType` の右から左の部分型**（読んで確かめた。再現の例は作っていない）: I の番号 1 は、外側の事実があるか条件の型に篩があれば真の枝の最初の事実の証明が使う。左の枝の型から右の枝の型への部分型が通らず、左の枝の型が篩を持つとき、`joinType` は右から左の部分型を I の番号 1 で読み、事実の証明書を受け取る。その証明書は前提とゴールが違うので通らず、既定の候補なら通る結合が通らなくなりうる。番号 0 の `joinType` の左から右の部分型は、条件の型から篩の無い `Boolean` への部分型（篩を外すだけで論理の問い合わせを作らない）と同じ番号だったが、後者が問い合わせを作らないので実際には重ならない。

and・or の位置 P は一つの枝の事実だけを読む（and は真、or は偽）ので、枝どうしは重ならない。旧候補（`branchFactsLegacy`）は事実を一つだけ足すので重ならない。腕の guard は番号付きの事実の証明を作らない。

## 3. 新しい振り方と補題（やること2）

`S/CheckInferCertificates.lean`（閉じた側と開いた側が共有する）:

- `factIndex (outer width : Nat) (value : Bool) (i : Nat) := 1 + (if value then 0 else outer + max width 1) + i`
- `factIndex_ne_zero`: 枝の事実の番号は 0 を使わない。
- `factIndex_injective`: 同じ枝の別の事実は別の番号を持つ。
- `factIndex_true_ne_false`: `i < outer + width` なら、真の枝の番号 i は偽の枝のどの番号とも一致しない。
- `foldl_length_le_succ`: 一歩ごとに高々一つを足す畳み込みの長さの上限。

`S/CheckInfer.lean`・`S/CheckOpenInfer.lean`:

- `factsWidth certs t`: 旧候補では 1、関係を付ける候補では `t.refinementPredicates.length`。`branchFactsLegacy`・`branchFacts`・`boolHints` はこの w で番号を決める。
- `trueFacts` は与えた事実の数 `extra.length` を w とする（真の枝だけなので番号は従来と同じ `1 + i`）。`factsHints` に引数 `width` を足し、`condition` は and の版の事実の数（版の型 b の F1 … Fn の数）を、and の位置の版は左辺の版の事実の数か `factsWidth` を渡す。
- `.ite`・`.elseIf` は `joinType` に `child path 3` を渡す。if・else if の子は 0・1・2 だけであり、子 3 は条件の規則の位置で他の生成者が使わない（and の版の子 3 は and の位置 P のもので、P は I の子 0 の下にある）。ハンドラの節の `joinType` は変えていない。
- 私的な補題 `branchFacts_length`（枝の事実の列の長さ ≤ o + `factsWidth`）、`trueFacts_length`（≤ o + `extra.length`）と、これらと `factIndex_true_ne_false` から、`boolHints` と `condition` の and の版で真の枝の番号が偽の枝の番号と一致しないことを示す `boolHints_true_ne_false`・`trueFacts_ne_false` を置いた。

この補題は条件の枝の事実どうしと番号 0 についての性質であり、推論の全ての生成者の鍵が互いに異なることは示していない（R40-L.13f の第5節の残る重なりは変えていない）。健全性の証明は `logicCertificates` を任意の関数として扱い鍵の振り方に依存しないので、主な言明・健全性の定理は変えていない。

## 4. 直した例と各形の判断（やること3）

`S/ExpectedBranchEntryExamples.lean` だけを直した（`#guard` 41件から44件）。

| 形 | 証明書なし | 証明書あり（変更前） | 証明書あり（変更後） |
|---|---|---|---|
| (C else if) `return if i < 0 then 0 else if 0 <= i and i < n then List.at(xs: xs, i: i) else 0 end if` | 拒否（変化なし） | 拒否（同じ位置と番号の二つの問い合わせ） | **受理** |
| (C 入れ子) `return if 0 <= n then if 0 <= i and i < n then List.at(…) else 0 end if else 0 end if` | 拒否（`#guard` を足した） | 拒否（同じ理由） | **受理** |
| (C else if 事実なし)・(C 対照 else if の偽の枝)・ほかの (A)〜(G) | 変化なし | 変化なし | 変化なし |

- 2形の `slotConflict` の `#guard` を `accepted true` に置き換え、両形に「同じ位置と番号を共有する問い合わせが無い」（`sharedSlots` が空）の `#guard` を足した。(C 入れ子) には証明書なしの拒否の `#guard` も足した。使わなくなった非公開の `slotConflict` を消した。
- 例の証明書は探索（全ての位置に仮の証明書を渡して問い合わせを集め、同じ位置と番号の全ての問い合わせで核の検査を通る証明書だけを渡す）で作るので、新しい鍵に自動で合う。入力の鍵を字で直した例は無い。
- 字で鍵を書いた例（`Exchange/CheckedDataEntryExamples` など）と、条件の事実の証明書を探索で渡す例（`AndConditionEntryExamples`・`DependentValueMergeEntryExamples`・`SafeGetEntryExamples` など）は、変えずに全て通った。偽の枝の番号が動くのは w ≥ 2 の条件だけであり、`joinType` の鍵を字で書いた例は無かった。

## 5. 設計書（やること4）

`docs/design/01-spec/01-12-core-calculus.md` の「有限の案内と独立検査」の `logicCertificates` の段落に、枝の事実の番号の式（`factIndex`）、w の決め方、`joinType` の位置（子 3 の番号 0・1）、理由、補題を加えた。

## 6. 検査

lake は全て推論サーバの包み `remote-lake.sh claude …` で、`formal/` で走らせた。

| コマンド | 結果 |
|---|---|
| `build Benitoite.Release.Refinement.Surface.CheckInfer Benitoite.Release.Refinement.Surface.CheckOpenInfer` | 1回目は補題の証明の `dsimp` の誤りで終了1。直した2回目は終了0（`run=18s`） |
| `build`（1回目、`/usr/bin/time -l`） | 終了1。`ExpectedBranchEntryExamples` の `slotConflict` の `#guard` 2件（564・568行）だけが失敗し、表示は `false`、`sharedSlots` は `[]`。ほかのモジュールは成功。`run=1036s`、1037.47 real。記録は 379,049 バイト、SHA-256 `1e70e18dc8a1afc254a50d760575941ba5cdf4a9f8cb7daea1e6d43af731c5cd` |
| `env lean -M 12288 Benitoite/Release/Refinement/Surface/ExpectedBranchEntryExamples.lean`（期待を直した後） | 終了0、44件の `#guard` が全て `true`。`run=328s`。記録は 4,012 バイト、SHA-256 `6155559dbb41e033ff7f69bd5af5bc7ea59d4c5626cbcc7abccccbf960835839` |
| `build`（作業末の既定の build、`/usr/bin/time -l`） | 終了0、`Build completed successfully (2580 jobs).`、`Built …ExpectedBranchEntryExamples (332s)`、本モジュールの `true` は44件。`declaration uses 'sorry'` は0件。`run=334s`、334.83 real。記録は 363,841 バイト、SHA-256 `cf6310d4c9518e3eea59fc0b03ab0dcbcb6bc566f3ce8fd160c058cafe6acf10` |
| `env lean -M 12288 <改造>/r40/r40-l.16b/axioms.lean`（A-L） | 終了0、`A-L PASS: 5 modules, 4314 declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]`。主な定理12件と足した補題も同じ集合以下（`factIndex` は公理なし）。[axioms.log](axioms.log) |
| `python3 <改造>/r40/r40-l.16b/statements.py`（R40-L.08b の台本を写し、BASE を B_WORK に） | 終了0、`PASS`。[statements.log](statements.log) |

最大常駐量は推論サーバ側で測っていない（手元の `time` は ssh の包みだけを測る）。一つのコマンドの最長は1回目の build の約17分である。`git diff --check` は終了0。全比較は走らせていない。

## 7. 処理系の R50（証明書の書き出し）への申し送り

1. **枝の事実の鍵の新しい規則**: `if`・`else if`・else のない `if` の規則の位置を I、外側の事実の数を o、外側の事実を含めた枝の事実の列の位置を i（0 から）とする。真の枝の事実は I の番号 `1 + i`、偽の枝の事実は I の番号 `1 + o + max(w, 1) + i` である。w は次のとおり。
   - 条件が and の版を持つ: 版の型 `Boolean{v | not (v = true) or (F1 and … and Fn)}` の事実の数 n。
   - そのほか（関係を付ける候補）: 条件の型の篩を連言で分けた数（比較の結果の型なら 1）。
   - 旧候補: 1。
   条件の and・or の位置 P で左辺の事実を読む番号も同じ式である（and は真の枝、or は偽の枝だけ）。
2. **変わる鍵**: w ≤ 1 の条件（比較を一つ置く if など）の鍵は従来と同じである。変わるのは、and の条件を持つ if・else if の偽の枝（外側の事実の証明）と、篩が連言の条件の偽の枝だけである。R40-L.16 の申し送りの「真の枝の事実は I の番号 `1 + k`」は変わらない。
3. **`joinType` の鍵**: `if`・`else if` の枝の型の結合の部分型は、I に子 3 を足した位置の番号 0（真の枝の型から偽の枝の型へ）と番号 1（逆向き）である。内側の層は、その位置から `inferLe` と同じ子 0・1 で下りる。処理系が I の番号 0・1 に結合の証明書を書き出すと、Lean は条件の型の部分型（番号 0）と真の枝の最初の事実（番号 1）の証明書として読む。
4. **写せる行**: (C else if)・(C 入れ子) は Lean が「証明書なしでは拒否し、証明書付きで受理する」形になった。処理系が証明書の書き出しなしに受理する扱いは、R40-L.13f の申し送りの3と同じく、R50 の証明書の書き出しで閉じる食い違いとして扱える。

## 8. 未確認の範囲

- 第2節の2（篩が連言の条件）と3（`joinType` の右から左の部分型）は読んで確かめた重なりであり、実入口で断る例を作って再現していない。直した後の番号は第3節の補題で重ならない。
- R40-L.13f の第5節の残る重なり（`inferLe` の内側の位置と同じ規則の子の位置など）は扱っていない。
