# R40-L.07: リストのリテラルの局所確認と、局所の変数を挟む tail(append) の確認

2026-11-19。完了（結果は「受理しない」）。Claude（Opus 5.5 のサブエージェント）が行った。この単位は新しい例のモジュールと `formal/Benitoite.lean` の import の一行だけを足し、既存の規則・表・本体・証明を変えていない。

## 結論

- **J-R40-5 の案 A の目標は、今の Lean の実入口では成り立たない。** `bind a: List[Integer]{v | List.length(v) = 2} <- [1, 2]` を `CheckAccept.checkProgramAccepted` は受理せず、リテラルの束縛の位置 `[0,0,1]` で型付けの拒否（`rejected`）になる。値の要素・値でない要素・局所の変数の要素・引数の位置（逆変の位置）のどれでも同じである。空のリテラル `[]` だけは受理する（長さ 0 を受理し、1 を拒否する）。単位の完了条件「受理しないなら J-R40-5 を案 B に戻す」に当たる。
- **追加の確かめ: 局所の変数を挟む形は受理する。** `bind a <- List.append(xs: xs, x: 1)`、`bind t <- List.tail(xs: a)`、Some の腕で `same(xs: xs, ys: ys)`（`ys` の篩 `L(ys) = L(xs)`、逆変の位置）を、核が再検査する証明書を渡した実入口が受理する。長さを越える主張（`L(ys) = L(xs) + 1`）は拒否する。局所の変数を挟まない `List.tail(xs: List.append(xs: xs, x: 1))` は拒否する（Rust の R40.07 の行と一致）。

## リテラルを受理しない理由（規則と義務）

`CheckInfer` の `.list` の `exprAs` は、目標が `.refined (.list u) pred` のとき規則 `E_ListRefined` の案内を作る（`S/CheckInfer.lean` 518 行）。要素を書いた順に束縛し（値の要素も値でない要素も `inferExprsFuel … .related` で束縛の列に入る）、含意の義務

`Entails ((bindParams Γ as).facts ++ liftMany k Φ) ((liftRef k pred).open (.listValue (Val.toTermSlots (boundVars k))))`

の証明を `logicProof certs … path 0 goal` で作る（`S/Rules.lean` 828 行の `E_ListRefined` の第4前提）。`[1, 2]` では、推論の問い合わせ（位置 `[0,0,1,0]`）の目標と前提は次のとおりで、`#guard` でも確かめた。

- 目標: `List.length(listValue [some (var 1), some (var 0)]) = 2`
- 前提: `var 0 = 2`、`var 1 = 1` と、両者の Integer の範囲の四つ

この義務を閉じる手段が今の検査器に無い。

1. `logicProof` の既定（証明書が無いとき）は、同じ前提を探し、無ければ目標が `Pred.closedTrue` なら閉じた葉（`BuiltinLemma.closed`）、そうでなければ `CheckPropositional.candidate` を使う（`S/CheckInferCertificates.lean` 26〜37 行）。`Pred.evalClosed` は `p.WF 0 ∧ p.Sorted [] none` を前提にする（`ClosedEvaluation.lean` 141 行）。目標は束縛の変数をスロットに持つので `WF 0` を満たさず、評価は `none` になる（`#guard … literalGoal.evalClosed.isNone`）。
2. 証明書を渡しても閉じない。線形化は測度 `listLength (listValue …)` を鍵（原子）として扱い値に評価しない。登録済みの補題（`BuiltinLemma`）のうち、`closed`・`lengthNonnegative` は `closedTrue` を要し、`measured` は両辺が閉じた観測であること（`sameClosedObservation`）を要し、`valueSlotTransfer`・`fieldAtom` はデータの欄の移送である。変数のスロットを持つ `listValue` の長さの等号を出す補題は無い。
3. 義務そのものは意味の上では成り立つ。`Term.observe` は観測できないスロットを `none` として残し、`(len (listValue [some (var 1), some (var 0)])).observe (fun _ => none) = some (.integer 2)` である（`#guard` で確かめた）。止まっているのは閉じた評価の門（`WF 0`）と補題の表であり、規則 `E_ListRefined` の健全性ではない。
4. 空のリテラルの目標 `List.length(listValue []) = 0` は閉じているので、閉じた葉で閉じる。

受理させるには、(a) 変数のスロットを持つ `listValue` の長さの補題（例: `List.length(listValue slots) = slots.length`。健全性は `observeSlots` が長さを保つことから示せる見込み）を `BuiltinLemma` と `BuiltinSchema.candidates`・`PreparedLeaf.checkRaw` に足すか、(b) 閉じた評価の門を変える必要がある。どちらも核の補題の表・既存の規則の検査を変えるので、この単位の範囲（新しい例のモジュールだけ）の外であり、停止条件（既存の規則・表を触る）に当たる。実装していない。

## 追加の確かめ（tail と append）の入力と結果

入力は Rust の R40.07 の `list_append_closing_rows_follow_lean_entry` の行と同じ表層の形にした（引数名は標準の宣言の公開名 `xs`・`x`。依頼文の `value:` ではない）。束縛の型は処理系の交換の書き出し（`tests/desugar_export/exchange.rs` の `prepare_binding_type`・`expression_ty`）と同じく、注釈の無い束縛では型検査が推論した型を書いた。書き出しが通常の型へ落とすのは通常名の算術の結果だけなので、全ての引数が値の `List.append(xs: xs, x: 1)` の束縛は精密な型 `List[Integer]{v | L(v) = L(xs) + 1}`、`List.tail(xs: a)` の束縛は `Option[List[Integer]]{r | tailPredicate(r, a)}`、値でない引数を持つ `List.tail(xs: List.append(…))` の束縛は通常の `Option[List[Integer]]`（R40-L.11c の `tailAppendJson` の束縛と同じ）とした。

```
function same(xs: List[Integer], ys: List[Integer]{v | List.length(v) = List.length(xs)}) -> Unit
  ()
end function
function probe(xs: List[Integer]) -> Unit
  bind a <- List.append(xs: xs, x: 1)
  bind t <- List.tail(xs: a)
  match t with
    case Option.None -> ()
    case Option.Some(ys) -> same(xs: xs, ys: ys)
  end match
end function
```

| 入力 | Lean の定義 | 期待（Rust の R40.07） | 実入口の結果 |
|---|---|---|---|
| 局所の変数を挟む形（上） | `localDef true`・`sameDef false` | 受理 | 受理 |
| 同じ形で `ys` の篩を `L(ys) = L(xs) + 1`（長さを越える主張） | `localDef true`・`sameDef true` | （Rust の表に無い対照） | 拒否（rejected） |
| `a`・`t` の束縛の型を通常の型にした形 | `localDef false`・`sameDef false` | （対照） | 拒否（rejected） |
| 挟まない形 `bind t <- List.tail(xs: List.append(xs: xs, x: 1))`、Some の腕で `same(xs: xs, ys: ys)` | `directDef true` | 拒否（E0474） | 拒否（rejected） |
| 挟まない形で Some の腕を `bind zs: List[Integer] <- ys` | `directDef false` | 受理（tailAppendBase の形） | 受理 |

局所の変数を挟む形が受理される経路: `List.append` は全ての引数が値なので、R40-L.13a〜.13d の値の呼び出しの経路で依存先を `xs` に置き換えた `appendPredicate`（p255）を持ち、束縛 `a` の事実 `L(a) = L(xs) + 1` になる。`List.tail(xs: a)` も値の引数なので `tailPredicate(r, a)`（p267）を持つ。照合は対象を新しい変数として加え、Some の腕に `constructorIs(対象, Option.Some)` と `L(ys) = L(someField(対象))` を残す（R40-L.11c の記録と同じ）。`same` の引数の義務 `L(ys) = L(xs)` は、`L(ys) = L(欄)`、`tailPredicate` の Some の枝 `L(欄) = L(a) - 1`、`L(a) = L(xs) + 1` の連鎖で閉じる。

局所の変数を挟む形で `t` の束縛の型を通常の型にすると関係が無くなって拒否するので、受理は束縛の型が精密な型を運ぶことに依る。処理系の書き出しが `bind a <- …`・`bind t <- …` の型として推論した精密な型を書くことは、上の `exchange.rs` の読みによる（書き出しを実行して確かめてはいない）。

### 証明書について（R50 への申し送り）

等号の連鎖の含意は、検査器の既定の候補（`CheckPropositional.candidate`）が作らない（R40-L.11c の記録: 線形制約の非負結合を探索しない）。例のモジュールは R40-L.02b2 の `NonEmptyListEntryExamples` と同じく、推論の問い合わせを集めて証明書を探し、核の `Certificate.check` を通ったものだけを `logicCertificates` に渡す。探索は、二つの原子の矛盾と、線形の事実を係数1で四つまで足して全係数0・負の上限になる組である（前例の二つ・三つの結合を広げた）。核の検査を通らない候補は none のままで、義務を省いていない。「長さを越える主張」は、この探索でも証明書が見つからず拒否になる。R50 の全比較では、処理系の書き出しがこの含意の証明書を `logicCertificates` に入れるか、Lean の既定の候補が線形の連鎖を閉じる必要がある（証明書なしの同じ入力は拒否になる。「完了条件と検査」の最後の行）。

## 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/ListLiteralEntryExamples.lean`（新規） | リテラルの局所確認と、追加の確かめの `#guard`。標準表は `StandardModel.builtins` を cbv で不透明にし、`List.append`（p255）・`List.tail`（p267）の参照だけを `rfl` の補題で開く（`ListLengthEntryExamples`・`NonEmptyListEntryExamples` と同じ形） |
| `formal/Benitoite.lean` | 上のモジュールの import の一行（`ValueCallEntryExamples` の後） |
| `r40/r40-l.07/results.md`・`axioms.lean`（新規） | 本書と A-L の台本 |

既存の規則・表・本体・証明は変えていない。触るファイルの外の変更は無い。

## `#guard` の一覧

全て `ListLiteralEntryExamples.lean` にあり、実入口は `CheckAccept.checkProgramAccepted (certifiedInput defs) accept (source defs)` である。`rejected` は `.error (.typing e)` かつ `e.kind == .rejected`（打ち切りの `unknown` でない）、`rejectedAt … p` はさらに `e.path == p` を要求する。

| `#guard` | 判定 |
|---|---|
| 問い合わせ `[0,0,1,0]` の目標が `literalGoal`（`L(listValue [some (var 1), some (var 0)]) = 2`） | 真 |
| `literalGoal.evalClosed.isNone` | 真 |
| `(len (listValue [some (var 1), some (var 0)])).observe (fun _ => none)` が `some (.integer 2)` | 真 |
| `accepted [("use", literalDef 2 [1, 2])]`（案 A の目標） | 偽。`#guard_msgs` で失敗の文「Expression / false / did not evaluate to `true`」を記録 |
| `rejectedAt [literalDef 2 [1, 2]] [0,0,1]` | 真 |
| `rejectedAt [literalDef 3 [1, 2]] [0,0,1]` | 真 |
| `rejectedAt [literalDef 2 [1, block 2 end block]] [0,0,1]`・同じ 3 | 真・真 |
| `rejectedAt [literalDef 2 [x, x]] [0,0,1]`・同じ 3 | 真・真 |
| `accepted [literalDef 0 []]` | 真 |
| `rejectedAt [literalDef 1 []] [0,0,1]` | 真 |
| `rejected [same(L(ys)=L(xs)), same(xs: xs, ys: [1, 2]) with L(xs)=2]`（逆変の位置） | 真 |
| 同じで `L(xs) = 3`、及び `L(ys) = L(xs) + 1` | 真・真 |
| `accepted [篩の無い same, same(xs: xs, ys: [1, 2])]`（対照） | 真 |
| `accepted [sameDef false, localDef true]` | 真 |
| `rejected [sameDef true, localDef true]` | 真 |
| `rejected [sameDef false, localDef false]` | 真 |
| `rejected [sameDef false, directDef true]` | 真 |
| `accepted [sameDef false, directDef false]` | 真 |

## 完了条件と検査

コマンド中の `<lake-locked>` は `<repo>/private/tools/lean/lake-locked.sh`、`<locks>` は依頼で指定した共有ロックの置き場である。Lean の作業場所は `<repo>/formal`。

| 確認 | コマンド | 結果 |
|---|---|---|
| 開始版の既定 build | `/usr/bin/time -l env LAKE_LOCK_DIR=<locks> <lake-locked> claude build` | 済み。`Build completed successfully (2553 jobs).`、`[lake-locked] wait=0s run=0s rc=0`、外側 0.61 秒。依頼の「.lake はまだ無い」と異なり生成物が既にあった。変更前の確認 |
| 例のモジュールの単一ファイルの検査（1回目） | `LAKE_LOCK_DIR=<locks> <lake-locked> claude env lean -M 12288 Benitoite/Release/Refinement/Surface/ListLiteralEntryExamples.lean` | 終了1。要素のあるリテラルの受理の4件が偽、局所の形の2件が cbv の手数の上限（`simp` failed: maximum number of steps exceeded）。外側 28.11 秒、最大常駐量 2,649,473,024 バイト |
| 同（2回目。`cbv.maxSteps 8000000`、問い合わせの一時表示） | 同上 | 終了1。局所の形の5件は全て成功、要素のあるリテラルの受理の4件だけ偽。問い合わせの目標と前提を表示。外側 29.94 秒、最大常駐量 2,846,064,640 バイト |
| 同（3回目。結果どおりの `#guard` へ直した後） | 同上 | 済み。終了0、`[lake-locked] wait=0s run=32s rc=0`、外側 31.59 秒、最大常駐量 2,841,608,192 バイト |
| 作業末の既定 build | `/usr/bin/time -l env LAKE_LOCK_DIR=<locks> <lake-locked> claude build` | 済み。終了0、`✔ [2552/2554] Built Benitoite.Release.Refinement.Surface.ListLiteralEntryExamples (51s)`、`Build completed successfully (2554 jobs).`、`[lake-locked] wait=0s run=55s rc=0`。外側 54.56 秒（`/usr/bin/time -l` の real）、最大常駐量 3,117,973,504 バイト。新しいモジュールからの警告は無い |
| A-L | `LAKE_LOCK_DIR=<locks> <lake-locked> claude env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.07/axioms.lean` | 済み。終了0、`A-L PASS: 2 modules, 2114 declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]`。`#print axioms` の12件（`preservation`・`steps_preservation`・`progress`・`step_sound`・`initial_typing`・`step_target_sound`・`reachable_target_sound`・`reachable_target_sound_event`・`effect_soundness`・`effect_soundness_noLamNames`・`CheckAccept.checkProgramAccepted_sound`・`HasTypeQ.E_ListRefined`）も同じ三つだけ。`[lake-locked] wait=5s run=1s rc=0`、外側 6.19 秒、最大常駐量 2,601,975,808 バイト。[記録](axioms.log) |
| 証明書なしの同じ入力（申し送りのための確認） | 例のモジュールを一時の写し（取りまとめの手元の一時領域。リポジトリに置かない）にし、`#guard` を外して `checkProgramAccepted (input defs) accept (source defs)`（`logicCertificates` が空）の結果を表示し、`env lean -M 12288 <写し>` で実行 | 終了0、`[lake-locked] wait=0s run=17s rc=0`。局所を挟む形 `some (true, [0, 1, 1])`（rejected）、その長さを越える主張 `some (true, [0, 1, 1])`、`[1, 2]` の長さ2 `some (true, [0, 0, 1])`、空のリテラルの長さ0 `none`（受理） |

全比較（`scripts/check-formal.sh`）・Rust の検査・`scripts/check.sh` は依頼どおり未実施である。単位の四条件（units-lean.md の冒頭）の (1)〜(3) は、この単位が標準表の参照先を切り替えないので該当しない。(4) の実入口の局所確認は上の `#guard` である。

## 公理と言明の監査

公理・信頼条件を足していない。主な言明（07-04 の一覧）・既存の定理の前提と結論を変えていない（変えたファイルは新しい例のモジュールと import の一行だけである）。A-L の結果は上の表に写した。

## 試験の作成時の関門（test-audit）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** Lean の実入口 `checkProgramAccepted` の受理の範囲のうち、リストのリテラルを長さの篩付きの位置に置く形（J-R40-5）と、精密な `List.append`・`List.tail` の結果を局所の変数を挟んで使う形（P3 行18）の判定である。処理系（R40.07・R40.15）の受理がこの範囲に収まること（P1）を判断する独立の基準になる。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 閉じた評価の門や補題の表を変えてリテラルの長さを閉じられるようになったとき（`#guard_msgs` の中の受理と `rejectedAt` が変わり、J-R40-5 の判断を見直す合図になる）。値の呼び出しの経路・`closeCallResult`・照合の事実・`tailPredicate`・`appendPredicate` の参照先が変わって局所の形の受理や越える主張の拒否が変わったとき。拒否の位置が別の義務へ移ったとき（`rejectedAt` の位置）。
3. **既存のテストがその失敗を捕まえないのはなぜか。** この作業木に、リテラルを篩付きの位置に置く実入口の例と、局所の変数を挟む tail(append) の例は無い。R40-L.11c（別の作業木）の `tailAppendJson` は挟まない形だけで、`lengthMapLocalJson` は `List.map`・`List.length` の形である。R40-L.02b2 の例は `NonEmptyList` の公開名を通る。各形は受理と拒否の対を同じ表に置いた。
4. **本番のコードが必要としない差し込み口を要するか。** 要しない。公開の実入口と既存の `logicCertificates` の欄だけを使い、規則・検査器・表を変えていない。証明書の探索は例のモジュールの非公開の補助で、核の再検査を通るものだけを渡す。

## 計画からのずれと申し送り

- **J-R40-5**: 単位の完了条件に従い、案 B に戻すことを取りまとめと設計者に申し送る。案 A を保つなら、上の (a) の補題を足す Lean の単位（核の補題の表の変更なので設計者の判断が要る）を先に置き、その後に R40.15 のリテラルの行を足す。R40.15 のリテラルの行は、Lean の受理が確かめられるまで処理系に足さない（P1）。detail.md 第3節（199 行・316 行）の「受理すると見込む」は、この結果で「今の実入口は断る」に改める必要がある（この単位の触るファイルの外なので直していない）。A6 の「List と String は空リテラルの長さで止まる」のうち、空のリテラル `[]` の長さ 0 は今の実入口が受理する。
- **局所の変数を挟む形**: Rust の R40.07 の受理と Lean の受理が一致した（証明書を渡した実入口）。R40.07 の results.md の「同じ入力の Lean の `#guard` は無い」はこの単位で埋まる。ただし受理は、例のモジュールが渡す線形の連鎖の証明書に依る。証明書なし（`logicCertificates` が空）の同じ入力は、`use` の本体の位置 `[0,1,1]` で拒否（rejected）になる（「完了条件と検査」の最後の行）。R50 の全比較で処理系の受理と揃えるには、処理系の書き出しがこの含意の証明書を `logicCertificates` に入れる必要がある（または Lean の既定の候補に線形の結合の探索を足す。後者は検査器の変更）。
- **依頼文の引数名**: 依頼文の `List.append(xs: xs, value: 1)` は、標準の宣言の公開名（`appendSignature` の `["xs","x"]`、処理系の `List.bnt`）に合わせて `x:` とした。
- **git の索引**: 控えの patch に新しいファイルを含めるため、作業中に一度 `git add -N`（索引への intent-to-add の記録）を実行し、気付いてすぐ `git rm --cached` で索引を元の状態（新しいファイルは未追跡）に戻した。作業ファイルは変えていない。依頼の「git の書き込み操作をしない」に反したので記録する。控えの patch は `git diff` と `git diff --no-index` で作り直した。
- 控え: `<repo>/work/m014/r40-lean/checkpoints/R40-L.07-01.patch`（取りまとめの手元の作業領域。本書の根拠ではない）。
