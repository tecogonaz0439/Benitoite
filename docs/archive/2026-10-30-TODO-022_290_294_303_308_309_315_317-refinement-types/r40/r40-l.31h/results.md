# R40-L.31h 篩付きの失敗の型で raise して handle で受ける形の実入口の確かめ（Lean）

2026-11-20。基準 B_WORK は `a13d3a0fa9e7476d651b5b9c8e0d4a64dd58be43`（枝 `m014/r40-lean-merge`）、作業末の HEAD も同じである（git の書き込み操作はしていない）。担当は Claude（Opus 5.5 のサブエージェント）。以下の `S/` は `formal/Benitoite/Release/Refinement/Surface/` を表す。R40-L.31g（`../r40-l.31g/results.md`）の続きである。

## 1. 結論

- **`p` を関数の引数 `p: Pos{z | 0 < Pos.n(z)}` とした形では、判断は依頼のとおりである**。(a) raise と handle の失敗の型を `Pos{z | 0 < Pos.n(z)}` と明示した形は受理し、(b) `Pos` と明示した形は拒否し、(c) 宣言の効果 `uses Failure.Fail[Pos]` の下で外へ出す形は、失敗の型を篩付きにすれば拒否し、篩なしにすれば受理する。
- (b) の拒否は、handle の節の戻り値の義務による。閉じない問い合わせは節（経路 `[0, 0, 1, 0, 0, 1, 0]`）の一つだけで、前提は `p` の篩 `0 < Pos.n(p)` の一つ、目標は `0 < Pos.n(error)` である。受けた `error` には事実が無いので、証明書の探索も閉じない。効果の被覆では落ちていない（raise と handle の失敗の型は同じ `Pos`）。
- (c) は R40-L.31g の (e)・(g) と同じ規則（効果の Fail の型引数を正規形の等しさで比べ、篩を外さない）による。`Fail[Pos{z | 0 < Pos.n(z)}]` は `Fail[Pos]` に `failSub` で含まれない。
- **交換の入力の字面どおり `bind p: Pos{z | 0 < Pos.n(z)} <- Pos(n: 1)` と書いた形は、失敗の型によらず四通りとも拒否する**。拒否はこの束縛の注釈の義務による。Lean の検査器では record の構築は値の式（`S/Desugar.lean` 98行の `Expr.valueOf?`）でなく、欄の篩の宣言（`records`）を持たない record の構築の型は篩の無い `Pos` である（`S/CheckInfer.lean` 465・482行）。そのため、束縛の義務は部分型 `Pos ≤ Pos{z | 0 < Pos.n(z)}` の問い合わせになり、前提が無く（経路 `[0, 0, 1, 0]`、前提の数 0）閉じない。束縛を `bind q: Pos <- Pos(n: 1)` と `bind p: Pos{…} <- q` の二段に分けた形も拒否した（一時の探りで確かめ、例のモジュールには置いていない）。
- 証明書: (a) と (c) の受理は、証明書の探索を足した入力（`certified`）でも、論理の証明書を一つも渡さない入力でも成り立つ。拒否の判断は証明書の探索を足した入力で確かめた（探索は検査器の `certificate.check` を通るものだけを渡すので、受理を広げない）。

## 2. 変更したファイル

| ファイル | 内容 |
|---|---|
| `S/FailurePreciseEntryExamples.lean` | 先頭の説明に一段落、末尾（`#print axioms` の前）に第3節の材料と 21件の `#guard` |
| 本書 | 新規 |

公理・信頼条件・主な言明・既存の定理・既存の `#guard` の期待・既存の定義は変えていない。`formal/Benitoite.lean` は R40-L.31g で既にこのモジュールを import している。新しい公開の定義・補題は無い（足した定義はすべて `private`）。

## 3. 入力と判断

交換の入力（依頼の字面）:

```benitoite
record Pos
  n: Integer
end record
function use() -> Pos{z | 0 < Pos.n(z)}
  bind p: Pos{z | 0 < Pos.n(z)} <- Pos(n: 1)
  return handle Failure.raise(error: p) with
    case Failure.raise(error) -> error
  end handle
end function
```

引数の形（失敗の型の判断を確かめる形）は、上の関数の頭と束縛を次に置き換えたものである。

```benitoite
function use(p: Pos{z | 0 < Pos.n(z)}) -> Pos{z | 0 < Pos.n(z)}
  return handle Failure.raise(error: p) with
    case Failure.raise(error) -> error
  end handle
end function
```

(c) の形は、関数の頭に `uses Failure.Fail[Pos]` を足し、本体を `return Failure.raise(error: p)` にしたものである（字面の形では束縛を残す）。

Lean の材料: record は `cons := [("Pos", ⟨"Pos", 0, [Integer]⟩)]`・`conFields := [("Pos", ["n"])]`・`accessors := [("Pos.n", ("Pos", 0))]`、篩 `0 < Pos.n(z)` は `.lt (.integer 0) (.field ⟨"Pos", "Pos", 0, .integer⟩ (.var 0))` である。`Failure.raise(error: p)` は `.call (.raise T E) [some "error"] [0] (.cons p .nil)` で、結果の型 `T` は `Pos{z | 0 < Pos.n(z)}`、失敗の型 `E` を下の表の列で明示する。handle は `.handleFail E Pos{z | 0 < Pos.n(z)} <本体> <節>` で、handle の失敗の型も同じ `E` とした。節の局所は 0 が予約した継続、1 が `error`、2 が `p` である。

| 行（Lean の定義） | 形 | 明示した失敗の型 `E`（raise・handle） | 宣言の効果 | 判断 |
|---|---|---|---|---|
| (a) `handledParam positiveTy` | 引数・handle で受ける | `Pos{z \| 0 < Pos.n(z)}` | なし | **受理**（証明書なしでも受理。問い合わせ4件はすべて閉じる） |
| (b) `handledParam posTy` | 引数・handle で受ける | `Pos` | なし | **拒否**（型付けの段、`rejected`、`type or certificate check failed`、経路 `[0, 0, 1]`）。閉じないのは節の戻り値の問い合わせ（`[0, 0, 1, 0, 0, 1, 0]`、前提1件）だけ |
| (c-1) `escapingParam positiveTy` | 引数・外へ出す | `Pos{z \| 0 < Pos.n(z)}` | `Fail[Pos]` | **拒否**（同上の段・理由・経路）。`failSub` で `[Pos{…}]` は `[Pos]` に含まれない |
| (c-2) `escapingParam posTy` | 引数・外へ出す | `Pos` | `Fail[Pos]` | **受理**（証明書なしでも受理） |
| `handledLiteral positiveTy` | 字面・handle で受ける | `Pos{z \| 0 < Pos.n(z)}` | なし | **拒否**（束縛 `p: Pos{…} <- Pos(n: 1)` の義務） |
| `handledLiteral posTy` | 字面・handle で受ける | `Pos` | なし | **拒否**（同上） |
| `escapingLiteral positiveTy` | 字面・外へ出す | `Pos{z \| 0 < Pos.n(z)}` | `Fail[Pos]` | **拒否**（同上） |
| `escapingLiteral posTy` | 字面・外へ出す | `Pos` | `Fail[Pos]` | **拒否**（同上。最初の問い合わせは経路 `[0, 0, 1, 0]`・前提0件で、探索も閉じない） |

受理の判断は `accepts`（`checkProgramAccepted` に証明書の探索を足した入力で `.ok ()`）と `acceptsUncertified`（証明書を渡さない入力で `.ok ()`）、拒否は `.error (.typing e)` かつ `e.kind == .rejected` に限る。問い合わせの経路・前提の数・閉じたかは、本体の推論が求めた論理の問い合わせ（`guideQueries`）を `queryShapes`・`queriesProved` で読んだ。

## 4. 処理系への申し送り

- 処理系が raise の失敗の型を篩付きのまま選ぶ決定（2026-11-20）は、Lean の (a)（handle で受けて節の `error` を篩付きの戻り値に返す形の受理）と (c-1)（宣言の `Fail[Pos]` の下で外へ出す形の拒否）に一致する。処理系の振る舞いはこの単位では確かめていない（処理系は読んでいない）。
- 交換の入力を字面どおり Lean へ渡すと、`bind p: Pos{z | 0 < Pos.n(z)} <- Pos(n: 1)` で拒否になる。処理系がこの束縛を受理するなら（record の構築の欄の値を事実として持つなら）、Lean と処理系の判断はこの束縛で食い違う。交換試験に使うなら、`p` を引数にした形にするか、Lean 側で record の構築の欄の事実を扱う規則を足すかの判断が要る。この単位では規則を変えていない。

## 5. test-audit の作成時の関門

1. 守る契約: 篩付きの値を raise するとき、失敗の型を篩付きにすれば handle の節の `error` が篩を持って戻り値の義務が閉じ、篩なしにすれば閉じずに拒否すること。外へ出す形では Fail の型を不変に比べること。record の構築に欄の事実が付かないこと（現状の振る舞いの記録）。
2. 失敗させる退行: handle の節の `error` の型を失敗の型から取らない変更（(a) の受理と (b) の問い合わせの guard）、`failSub` を緩める変更（(c-1) の拒否の guard）、`Fail.raise` の引数の部分型を厳しくする変更（(c-2) の受理の guard）、record の構築の型付けを変える変更（字面の形の guard。意図して変えたなら期待を直す）。
3. 既存の検査で捕まらない理由: R40-L.31g の例は篩の型が局所の値か閉じた定数を参照する Integer の篩だけで、record の欄の篩、handle の節の `error` を篩付きの戻り値に返す形、record の構築の束縛を扱わない。`S/FieldAccessorEntryExamples.lean`・`S/FieldCheckerExamples.lean` は欄の篩を実入口で確かめるが、失敗と handle を使わない。
4. 差し込み口: 要しない。本番のコード・規則は変えていない。

## 6. 検査の記録

全ての lake は `LAKE_LOCK_DIR=<共有のロック> <main-repo>/private/tools/lean/remote-lake.sh claude <引数>` を formal/ で実行した（推論サーバ）。

| 検査 | コマンドの引数 | 終了 | 走った時間 |
|---|---|---|---|
| 探り（scratchpad の一時のファイル。判断の値を表示する。4回） | `env lean -M 12288 <scratchpad の探り>` | 1（構文の誤り）、0、0、0 | 4〜25秒 |
| 例の単独検査 | `env lean -M 12288 Benitoite/Release/Refinement/Surface/FailurePreciseEntryExamples.lean` | 0 | 215秒 |
| 既定の build | `build` | 0 | 218秒（`Build completed successfully (2580 jobs).`、`Built Benitoite.Release.Refinement.Surface.FailurePreciseEntryExamples (216s)`） |

実入口を簡約する新しい guard（`failsIncluded` だけの2件を除く19件）には `set_option cbv.maxSteps 2000000 in` を付けた（実入口の式を簡約する `cbv` の段数の上限だけを上げ、検査器の予算 `proofSteps` と判定は変えない。R40-L.31g と同じ扱い）。`#print axioms` の4件は `propext`・`Classical.choice`・`Quot.sound` だけ（`characterCount_not_predicate` は公理なし）であり、`sorryAx` は無い。単独検査の生の出力は 1,527 バイト、SHA-256 は `ea32d0fd04db5892c6c2f949cfaab25006f11262bd4a40ae206af084da31da1e` である。待ちは0〜1秒だった。サーバ側の最大常駐量は測っていない。全比較は走らせていない。
