# R10b.38c5 行き先の規則の一般化

以下の最初の記録はP3レビューの処置前の結果である。最終の実装・表・検査の結果は末尾の「P3 のレビューの処置」を正とする。特に旧「unchecked boolean」の条件(a)の説明と旧「pattern binding」の説明は、F4で訂正した。

## 基準と範囲

B_WORK は `f3efc0c83d32e3134eb053ab5c2dc6c1f7fa1720` である。開始時の HEAD と一致し、差分は無かった。git の書き込み操作・ネットワークの利用・work の実行は行わない。基準の実行ファイルは `git archive` から一時ディレクトリへ展開したソースを `--offline` でビルドした。`private/AGENTS.md` は無かった。

正とした文書は設計案第3.4節・第4.2節の3と7・第5節・L1〜L3・L5・L6、段2の補足1〜10、段3の追加の判断と段4の性能の対策である。依頼の写しと detail.md 第4.0節・units.md の当該節に食い違いは無かった。作業の B_WORK と検査の割り当てには依頼の補足を使う。

## 変更したファイル

| ファイル | 理由 |
|---|---|
| `crates/benitoite/src/typeck/solve/layers.rs` | 書き出す型引数・リストの要素型の類へ、義務付きの流れとP3の条件を満たす行き先の層を採る。外側から内側へ決める依存を作る |
| `crates/benitoite/src/typeck/context.rs` | 第三相のリストの型の選び直しを第二相へ統合し、外側の引数スロットの文脈を要素の義務へ渡す処理だけを残す |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 完了条件の表を追加し、段2の重点表のq12〜q14の行を残して期待を受理へ変える |
| `r10b/r10b.38c5/results.md` | この単位の結果 |

固定署名、Lean、標準の組み込みの表、Solver・Bodyの欄、スタックの上限は変更していない。

## 規則とP1・P3

対象は既存の `Body::type_args` が保持する型引数と、リストの要素型のセルである。呼び出しの結果の等号だけを手掛かりにすると、関数値の署名から射影した結果まで対象になり、署名の結果の篩を置き換えてしまう。既存の型引数の記録から選ぶことで、それらの合成した型を除く。

`Equal` と `Base` が合わせた後の類に対して、パターンの型と共有していないこと、入る全てのFlowがcheckedであること、固定の型の類でないことを確認する。checkedは生成済みの同じ両側・理由の義務があることを表す。行き先から層を選んでも元の流れの義務を全て第三相で検査する。

固定の層への距離を幅優先で求め、距離が減る辺だけを行き先の規則の依存にする。型引数が複数の位置に現れるときも依存を循環させず、q13の外側のwrapから構成子、リストへ決める。固定の類の層は直接読む。固定の注釈も流れの出どころへ依存させると、元の入力の辺と循環して層を落としてしまうためである。残る行き先への適合も第三相の元の義務で検査する。

Leanの `Surface/CheckOpenInfer.lean` の `E_ConCall` は書き出した型引数tsを構成子の全引数の型へ代入して `valTysInfo` で検査する。`E_CallDirect` はその型引数で具体化した署名を `valTelInfo` で検査し、結果の部分型を `coerceExpr` / `exprAs` で検査する。`E_List` は明示したtで全ての要素を `valTysInfo` で検査する。第二相が決めた型を型引数・要素型と全ての義務が共有するので、これらの規則と対応する。逆変の位置は既存の `decompose_fn`、不変の位置は既存の等号を使う。

篩の材料が無い本体の関門、自明な義務の省略、J-R10b-7の選択、不変の位置の演算子の層の選択、ブロックの局所の範囲の処理は保つ。

## test-auditの作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 型検査の公開の入口から、行き先で明示の型引数・要素型を選べる形の受理、P3・義務の覆い・逆変・不変の位置の拒否を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 内側から先に決めてq13を断る、義務の無い流れに行き先の層を付ける、注釈の無い束縛やパターンを強める、関数の引数の比較を順方向にする、Referenceの層を忘れる場合に失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 段2の重点表はq12〜q14の旧来の拒否を固定し、一般化の条件と逆変・不変の組み合わせを扱っていない。指定の新しい表を型検査の入口に一つ置く。段2の表の行も指定に従って残す。別の層には試験を足さない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。全て文字列の入力をcheck_filesへ渡し、本物の前段と型検査を通す。

## 完了条件と局所の検査

全てのコマンドは `<repo>` の根で実行した。依存は取得済みのものだけを使い、cargoには `--offline` を付けた。ソケットに関わる既知の失敗と、負荷による時間上限の再実行は区別して以下に記す。

## 設計案からのずれと申し送り

実装途中に、呼び出しの結果の射影の変数を型引数と誤認した版で、既存の拒否の試験4件が受理になった。`type_args` の実際の型引数だけを選ぶ処置を行った。試験の期待は変えていない。

取りまとめが行う事項は、全入力の再比較、拒否から受理へのLeanの根拠の確認、sandboxの外のwork、P3のOpusレビュー、確保量・スタック・性能の再確認である。

## 全入力の終了状態・診断全文の比較

`r10b.38c2/capture.py` を基準のdebugの実行ファイルとこの段のdebugの実行ファイルに一度ずつ用いた。対象は探り・testdata・性能の入力の2,681本で、timeoutは両側0本である。標準出力・標準エラー・終了状態の全文を比較した。testdataと性能の入力には差が無い。

差は124本で、拒否から受理が19本、拒否の診断の変化が105本、受理から拒否は0本である。同じ表示の型を並べるE0401（primary/secondaryのlabelとnotesでexpectedとfoundが同じ）は両側0件であり、増えていない。以下の表の位置は1始まりの行:列で、範囲の終端も記す。全文の大きさとSHA-256は末尾に記す。

受理へ移る行はいずれも第3.4節と第4.2節7の同じ規則による。Leanの実入口に渡す明示の型引数・要素型と、それらの型で行う全引数・全要素の検査の対応を行ごとに示す。tryを通る行は既存の成功型の射影を使い、tryの新しい規則は足していない。引数の無い構成子では全引数の検査は空である。

| 入力（r10bからの相対パス） | 基準 → この段 | Leanの実入口での根拠 |
|---|---|---|
| [r10b.25/probes/c-t10.bnt](../r10b.25/probes/c-t10.bnt) | E0474@5:33–5:57 → 受理 | 第3.4節・第4.2節7。E_CallDirect / E_TryResult: wrapのTをPosとし、引数5を検査する。tryの成功型はそのTである |
| [r10b.25/probes/c-t11p.bnt](../r10b.25/probes/c-t11p.bnt) | E0474@2:33–2:59 → 受理 | 第3.4節・第4.2節7。E_ConCall / E_TryResult: Okの成功型をPosとし、引数5を検査する |
| [r10b.25/probes/c2-run1.bnt](../r10b.25/probes/c2-run1.bnt) | E0474@7:11–7:23<br>E0474@11:11–11:28 → 受理 | 第3.4節・第4.2節7。E_ConCall: 呼び出しの引数Result.Ok(3)の成功型をPosとし、3を検査する。Errorの成功型は引数に現れない |
| [r10b.27/probes/c-q08.bnt](../r10b.27/probes/c-q08.bnt) | E0474@5:10–5:22 → 受理 | 第3.4節・第4.2節7。E_ConCall: WrapのTをPosとし、引数1を検査する |
| [r10b.28c/probes/c-h01.bnt](../r10b.28c/probes/c-h01.bnt) | E0474@5:33–5:39 → 受理 | 第3.4節・第4.2節7。E_CallDirect / coerceExpr: 束縛の注釈からT=Posを選び、5をTへ検査する |
| [r10b.28c/probes/c-h03.bnt](../r10b.28c/probes/c-h03.bnt) | E0474@5:10–5:16 → 受理 | 第3.4節・第4.2節7。E_CallDirect / coerceExpr: returnの型からT=Posを選び、5をTへ検査する |
| [r10b.28c/probes/c-h04.bnt](../r10b.28c/probes/c-h04.bnt) | E0474@8:11–8:17 → 受理 | 第3.4節・第4.2節7。E_CallDirect / valTelInfo: 外側の引数の型からT=Posを選び、5をTへ検査する |
| [r10b.28c/probes/c-h07.bnt](../r10b.28c/probes/c-h07.bnt) | E0474@5:10–5:33 → 受理 | 第3.4節・第4.2節7。E_CallDirect / E_List: T=Posを選び、[1,2]の全要素とd=3を検査する |
| [r10b.28c/probes/c-h11.bnt](../r10b.28c/probes/c-h11.bnt) | E0474@5:10–5:23 → 受理 | 第3.4節・第4.2節7。E_CallDirect / valTelInfo: T=Posを選び、x=1とy=2の両方を検査する |
| [rv-c-probes/l21.bnt](../rv-c-probes/l21.bnt) | E0474@36:47–36:50 → 受理 | 第3.4節・第4.2節7。E_List / valTysInfo: 外側からList[Pos]、Posの順に要素型を選び、1とm:Posを検査する |
| [rv-c2-probes/i03.bnt](../rv-c2-probes/i03.bnt) | E0474@11:10–11:21 → 受理 | 第3.4節・第4.2節7。E_ConCall: mkのreturnのNoneのTをInteger{n<v}とする。Noneは引数が無いので検査は空である |
| [rv-c2-probes/j03.bnt](../rv-c2-probes/j03.bnt) | E0474@14:25–14:36 → 受理 | 第3.4節・第4.2節7。E_ConCall / E_CallDirect: dのNoneのTをInteger{v=n}とする。引数の無いNoneの検査とmkのdの検査が通る |
| [rv-c2-probes/k05.bnt](../rv-c2-probes/k05.bnt) | E0474@11:10–11:24 → 受理 | 第3.4節・第4.2節7。E_ConCall: mkのreturnのSomeのTをInteger{v=n}とし、引数nをその関係で検査する |
| [rv-c3-probes/e16.bnt](../rv-c3-probes/e16.bnt) | E0474@11:10–11:24 → 受理 | 第3.4節・第4.2節7。E_ConCall / Ty.LeQ.forget: mkのSomeのTをInteger{v=n}とする。戻るOptionの共変の位置でIntegerへ流せる |
| [rv-e-probes/p/e19.bnt](../rv-e-probes/p/e19.bnt) | E0401@23:31–23:47 → 受理 | 第3.4節・第4.2節7。E_CallDirect / valTelInfo / rawTyEq: Reference.newのT=Monthを選び、3について1<=3<=12を検査する。Reference.getも同じTで、monthの引数に適合する |
| [rv-e-probes/p/g10.bnt](../rv-e-probes/p/g10.bnt) | E0401@7:31–7:47 → 受理 | 第3.4節・第4.2節7。E_CallDirect / valTelInfo / rawTyEq: Reference.newのT=Monthを選び、3について1<=3<=12を検査する。結果のReferenceの不変のTは同じMonthである |
| [rv-e-probes/p/q12.bnt](../rv-e-probes/p/q12.bnt) | E0474@16:14–16:28 → 受理 | 第3.4節・第4.2節7。E_ConCall / E_List / E_CallDirect: Okの型引数List[Pos]、リストの要素型Posを選び、1を検査する |
| [rv-e-probes/p/q13.bnt](../rv-e-probes/p/q13.bnt) | E0474@16:40–16:63 → 受理 | 第3.4節・第4.2節7。E_CallDirect / E_ConCall / E_List: wrapのA=Result[List[Pos],String]を先に選び、内側のOkと[1]も同じ位置の型で検査する |
| [rv-e-probes/p/q14.bnt](../rv-e-probes/p/q14.bnt) | E0474@16:48–16:62<br>E0474@16:64–16:78 → 受理 | 第3.4節・第4.2節7。E_List / E_ConCall: 外側の要素型Result[List[Pos],String]から内側のList[Pos]とPosを選び、1と2の両方を検査する |

新しく受理した19本は全て `target/debug/benitoite run --diagnostics=json <入力>` でも終了0となった。出力はc2-run1が `3` と `e`、e19が `m3`、q12とq13が `need got 1`、ほかは空である。宣言の契約を破る出力は無かった。

診断だけが変わる行は、行き先の型で明示の型引数・要素型を決めた結果、外側の結果の比較から、入力の引数・要素の不成立の義務へ位置が移るものが中心である。複数の引数が不成立なら個々に報告し、成立する義務からの重複は消える。義務を削除した結果ではない。Referenceの型引数の選択が通ると、その後の不変の比較へE0401の位置が移る。各行の規則と、最終の診断が指すソースの行を併記する。

| 入力 | 基準の符号と位置 → この段の符号と位置 | 設計案の規則と診断の対象 |
|---|---|---|
| [r10b.25/probes/c-t10r.bnt](../r10b.25/probes/c-t10r.bnt) | E0474@5:33–5:58 → E0474@5:45–5:47 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind n: Integer{v &#124; 0 < v} <- try wrap(x: -5) or return` |
| [r10b.25/probes/c-t11.bnt](../r10b.25/probes/c-t11.bnt) | E0474@2:33–2:60 → E0474@2:47–2:49 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind n: Integer{v &#124; 0 < v} <- try Result.Ok(-5) or return` |
| [r10b.25/probes/c-t12.bnt](../r10b.25/probes/c-t12.bnt) | E0474@2:33–2:133 → E0474@2:37–2:38 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind n: Integer{v &#124; 0 < v} <- try r &#124;> Result.mapError(r: _, f: lambda(error) return Integer.toString(error) end lambda) or return` |
| [r10b.25/probes/c-t16r.bnt](../r10b.25/probes/c-t16r.bnt) | E0474@3:10–3:22 → E0474@3:20–3:21 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(n)` |
| [r10b.25/probes/c2-d05r.bnt](../r10b.25/probes/c2-d05r.bnt) | E0474@2:10–2:22 → E0474@2:20–2:21 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(n)` |
| [r10b.25/probes/c2-run2.bnt](../r10b.25/probes/c2-run2.bnt) | E0474@7:11–7:24<br>E0474@11:11–11:28 → E0474@7:21–7:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`match f(Result.Ok(-3)) with` |
| [r10b.27/probes/c-q07.bnt](../r10b.27/probes/c-q07.bnt) | E0474@5:10–5:22 → E0474@5:20–5:21 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Wrap.Wrap(0)` |
| [r10b.28c/probes/c-h02.bnt](../r10b.28c/probes/c-h02.bnt) | E0474@5:33–5:39 → E0474@5:37–5:38 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- idT(0)` |
| [r10b.28c/probes/c-h05.bnt](../r10b.28c/probes/c-h05.bnt) | E0474@8:11–8:18 → E0474@8:15–8:17 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`need(n: idT(-5))` |
| [r10b.28c/probes/c-h08.bnt](../r10b.28c/probes/c-h08.bnt) | E0474@5:10–5:33 → E0474@5:24–5:25 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return first(xs: [1, 0], d: 3)` |
| [r10b.30/probes/c5-f03.bnt](../r10b.30/probes/c5-f03.bnt) | E0401@6:45–6:61 → E0401@8:19–8:21 | 第3.4節・第4.2節7。Reference.newの型引数を選んだ後の不変の型の比較で拒否。`bind rs <- [r2, r1]` |
| [r10b.30/probes/c5-f08.bnt](../r10b.30/probes/c5-f08.bnt) | E0474@5:11–5:30 → E0474@5:27–5:28 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`need(o: Option.Some([1, x]))` |
| [r10b.30/probes/c5-f09.bnt](../r10b.30/probes/c5-f09.bnt) | E0474@2:41–2:55 → E0474@2:53–2:54 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind r: Option[Integer{v &#124; 0 < v}] <- Option.Some(x)` |
| [r10b.30/probes/c5-f13.bnt](../r10b.30/probes/c5-f13.bnt) | E0474@2:10–2:19 → E0474@2:16–2:18 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return [n, ..ys]` |
| [r10b.31/probes/c-g01-rvd-r31run.bnt](../r10b.31/probes/c-g01-rvd-r31run.bnt) | E0480@4:6–4:35<br>E0401@15:44–15:67 → E0480@4:6–4:35 | 第3.4節・第4.2節7。型引数の選択に由来する二次のE0401が消え、宣言の形成のE0480は残る。`r: Reference[Integer{v &#124; n < v}]` |
| [r10b.32/probes/c-h11-reference-run.bnt](../r10b.32/probes/c-h11-reference-run.bnt) | E0401@7:63–7:88 → E0474@7:84–7:87 | 第3.4節・第4.2節7。Reference.newの型引数を選び、その入力の義務で拒否。不変の比較を省いていない。`bind c: Reference[List[Integer]{v &#124; 0 < List.length(v)}] <- Reference.new(value: [1])` |
| [r10b.32/probes/c-h12-generic-id.bnt](../r10b.32/probes/c-h12-generic-id.bnt) | E0474@11:53–11:63 → E0474@11:60–11:62 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind ys: List[Integer]{v &#124; 0 < List.length(v)} <- idT(x: xs)` |
| [rv-c-probes/e02.bnt](../rv-c-probes/e02.bnt) | E0474@29:33–29:42 → E0474@29:40–29:41 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- idT(x: 0)` |
| [rv-c-probes/e03.bnt](../rv-c-probes/e03.bnt) | E0474@29:33–29:39 → E0474@29:37–29:38 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- idT(0)` |
| [rv-c-probes/e04.bnt](../rv-c-probes/e04.bnt) | E0474@29:33–29:48 → E0474@29:46–29:47 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- two(a: 1, b: 0)` |
| [rv-c-probes/e05.bnt](../rv-c-probes/e05.bnt) | E0474@29:33–29:48 → E0474@29:40–29:41 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- two(b: 0, a: 1)` |
| [rv-c-probes/e06.bnt](../rv-c-probes/e06.bnt) | E0474@29:10–29:27 → E0474@29:23–29:26 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return two(a: 1, b: g())` |
| [rv-c-probes/e07.bnt](../rv-c-probes/e07.bnt) | E0474@29:41–29:55 → E0474@29:53–29:54 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Option[Integer{v &#124; 0 < v}] <- Option.Some(0)` |
| [rv-c-probes/e09.bnt](../rv-c-probes/e09.bnt) | E0474@29:33–29:50 → E0474@29:47–29:48 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- idT(x: idT(x: 0))` |
| [rv-c-probes/e10.bnt](../rv-c-probes/e10.bnt) | E0474@30:33–30:42 → E0474@30:40–30:41 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- idT(x: z)` |
| [rv-c-probes/e11.bnt](../rv-c-probes/e11.bnt) | E0474@29:33–29:41 → E0474@29:33–29:34 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- 0 &#124;> idT` |
| [rv-c-probes/e13.bnt](../rv-c-probes/e13.bnt) | E0474@29:33–29:50 → E0474@29:46–29:49 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- snd(a: 1, b: g())` |
| [rv-c-probes/e14.bnt](../rv-c-probes/e14.bnt) | E0474@29:10–29:27 → E0474@29:17–29:20 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return snd(b: g(), a: p)` |
| [rv-c-probes/e15.bnt](../rv-c-probes/e15.bnt) | E0474@29:39–29:87 → E0474@29:60–29:86 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: List[Integer{v &#124; 0 < v}] <- List.map(xs: [0], f: lambda(value) return value)` |
| [rv-c-probes/l04.bnt](../rv-c-probes/l04.bnt) | E0474@36:40–36:49 → E0474@36:46–36:48 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind ys: List[Integer{v &#124; 0 < v}] <- [1, ..xs]` |
| [rv-c-probes/l19.bnt](../rv-c-probes/l19.bnt) | E0474@36:47–36:50<br>E0474@36:52–36:55 → E0474@36:53–36:54 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind ys: List[List[Integer{v &#124; 0 < v}]] <- [[1], [0]]` |
| [rv-c-probes/l20.bnt](../rv-c-probes/l20.bnt) | E0474@36:47–36:50<br>E0474@36:52–36:55 → E0474@36:53–36:54 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind ys: List[List[Integer{v &#124; 0 < v}]] <- [[1], [x]]` |
| [rv-c-probes/l28.bnt](../rv-c-probes/l28.bnt) | E0474@36:41–36:55 → E0474@36:53–36:54 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind o: Option[Integer{v &#124; 0 < v}] <- Option.Some(x)` |
| [rv-c-probes/l29.bnt](../rv-c-probes/l29.bnt) | E0474@36:49–36:63<br>E0474@36:65–36:79 → E0474@36:77–36:78 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind ys: List[Option[Integer{v &#124; 0 < v}]] <- [Option.Some(1), Option.Some(0)]` |
| [rv-c-probes/w06.bnt](../rv-c-probes/w06.bnt) | E0474@29:33–29:48 → E0474@29:40–29:41 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- two(a: x, b: m)` |
| [rv-c-probes/w07.bnt](../rv-c-probes/w07.bnt) | E0474@29:33–29:48 → E0474@29:46–29:47 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- two(a: m, b: x)` |
| [rv-c-probes/w09.bnt](../rv-c-probes/w09.bnt) | E0474@29:33–29:66 → E0474@29:50–29:51 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- idT(x: if c then x else m end if)` |
| [rv-c-probes/w10.bnt](../rv-c-probes/w10.bnt) | E0474@29:39–29:53 → E0474@29:50–29:51 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: List[Integer{v &#124; 0 < v}] <- idT(x: [m, x])` |
| [rv-c-probes/w11.bnt](../rv-c-probes/w11.bnt) | E0474@29:33–29:62 → E0474@29:59–29:60 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- two(a: m, b: two(a: m, b: x))` |
| [rv-c-probes/w12.bnt](../rv-c-probes/w12.bnt) | E0474@29:41–29:63 → E0474@29:60–29:61 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Option[Integer{v &#124; 0 < v}] <- idT(x: Option.Some(x))` |
| [rv-c-probes/w15.bnt](../rv-c-probes/w15.bnt) | E0474@29:33–29:57 → E0474@29:40–29:56 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- idT(x: pick(a: m, b: x))` |
| [rv-c-probes/w19.bnt](../rv-c-probes/w19.bnt) | E0474@29:33–29:47 → E0474@29:33–29:34 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- 0 &#124;> two(b: 1)` |
| [rv-c-probes/w20.bnt](../rv-c-probes/w20.bnt) | E0474@29:33–29:54 → E0474@29:45–29:46 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- 1 &#124;> two(b: 0) &#124;> idT` |
| [rv-c-probes/z03.bnt](../rv-c-probes/z03.bnt) | E0401@5:45–5:61 → E0401@6:34–6:45 | 第3.4節・第4.2節7。Reference.newの型引数を選んだ後の不変の型の比較で拒否。`bind r2: Reference[Integer] <- keep(r: r1)` |
| [rv-c2-probes/n01.bnt](../rv-c2-probes/n01.bnt) | E0401@2:45–2:61 → E0401@3:34–3:36 | 第3.4節・第4.2節7。Reference.newの型引数を選んだ後の不変の型の比較で拒否。`bind r2: Reference[Integer] <- r1` |
| [rv-c2-probes/q06.bnt](../rv-c2-probes/q06.bnt) | E0474@11:41–11:69 → E0474@11:53–11:68 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind o: Option[Integer{v &#124; 0 < v}] <- Option.Some(1 &#124;> pick(b: 0))` |
| [rv-d-probes/c11b.bnt](../rv-d-probes/c11b.bnt) | E0474@5:15–5:29 → E0474@5:27–5:28 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return H.Mk(Option.Some(0))` |
| [rv-d-probes/p09.bnt](../rv-d-probes/p09.bnt) | E0474@11:11–11:24 → E0474@11:16–11:17 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`need(n: g(o: o, d: 1))` |
| [rv-d-probes/q03.bnt](../rv-d-probes/q03.bnt) | E0474@4:10–4:24 → E0474@4:22–4:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(n)` |
| [rv-d-probes/q04.bnt](../rv-d-probes/q04.bnt) | E0474@3:10–3:24 → E0474@3:22–3:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(n)` |
| [rv-d-probes/q05.bnt](../rv-d-probes/q05.bnt) | E0474@3:10–3:24 → E0474@3:22–3:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(n)` |
| [rv-d-probes/q06.bnt](../rv-d-probes/q06.bnt) | E0416@2:52–2:61<br>E0474@3:10–3:24 → E0416@2:52–2:61<br>E0474@3:22–3:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(n)` |
| [rv-d-probes/q07.bnt](../rv-d-probes/q07.bnt) | E0474@5:10–5:24 → E0474@5:22–5:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(m)` |
| [rv-d-probes/q08.bnt](../rv-d-probes/q08.bnt) | E0474@4:10–4:24 → E0474@4:22–4:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(n)` |
| [rv-d-probes/q09.bnt](../rv-d-probes/q09.bnt) | E0474@3:10–3:24 → E0474@3:22–3:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(n)` |
| [rv-d-probes/q10.bnt](../rv-d-probes/q10.bnt) | E0474@6:10–6:24 → E0474@6:22–6:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(n)` |
| [rv-d-probes/q11.bnt](../rv-d-probes/q11.bnt) | E0474@4:10–4:24 → E0474@4:22–4:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(n)` |
| [rv-d-probes/r06.bnt](../rv-d-probes/r06.bnt) | E0474@5:10–5:23 → E0474@5:21–5:22 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Box(value: 0)` |
| [rv-d-probes/r22.bnt](../rv-d-probes/r22.bnt) | E0474@7:36–7:55 → E0474@7:41–7:42 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind p: P[Integer{v &#124; 0 < v}] <- P(x: 0, n: 0, m: 1)` |
| [rv-d-probes/r25.bnt](../rv-d-probes/r25.bnt) | E0474@11:11–11:17 → E0474@11:15–11:16 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`need(n: P.x(q))` |
| [rv-d-probes/r31run.bnt](../rv-d-probes/r31run.bnt) | E0480@4:6–4:35<br>E0401@15:44–15:67 → E0480@4:6–4:35 | 第3.4節・第4.2節7。型引数の選択に由来する二次のE0401が消え、宣言の形成のE0480は残る。`r: Reference[Integer{v &#124; n < v}]` |
| [rv-d-probes/y01.bnt](../rv-d-probes/y01.bnt) | E0442@2:13–2:28<br>E0474@3:10–3:22 → E0442@2:13–2:28 | 第3.4節・第4.2節7。成功する構成子の検査のE0474が消え、tryの誤り型のE0442は残る。`bind n <- try r or return` |
| [rv-d-probes/y01b.bnt](../rv-d-probes/y01b.bnt) | E0442@2:13–2:18<br>E0474@3:10–3:22 → E0442@2:13–2:18 | 第3.4節・第4.2節7。成功する構成子の検査のE0474が消え、tryの誤り型のE0442は残る。`bind n <- try r` |
| [rv-d-probes/y07.bnt](../rv-d-probes/y07.bnt) | E0474@3:10–3:22 → E0474@3:20–3:21 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(n)` |
| [rv-d-probes/y08.bnt](../rv-d-probes/y08.bnt) | E0474@4:10–4:22 → E0474@4:20–4:21 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(n)` |
| [rv-d-probes/y09.bnt](../rv-d-probes/y09.bnt) | E0474@6:10–6:22 → E0474@6:20–6:21 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(n)` |
| [rv-d-probes/y10.bnt](../rv-d-probes/y10.bnt) | E0474@3:10–3:22 → E0474@3:20–3:21 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(n)` |
| [rv-d-probes/y11.bnt](../rv-d-probes/y11.bnt) | E0474@5:17–5:25<br>E0474@6:10–6:22 → E0474@5:17–5:25<br>E0474@6:20–6:21 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(n)` |
| [rv-d-probes/y12.bnt](../rv-d-probes/y12.bnt) | E0474@3:10–3:24 → E0474@3:22–3:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(n)` |
| [rv-d-probes/y13.bnt](../rv-d-probes/y13.bnt) | E0474@2:10–2:26 → E0474@2:20–2:25 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(try r)` |
| [rv-d-probes/y14.bnt](../rv-d-probes/y14.bnt) | E0474@3:10–3:36 → E0474@3:20–3:35 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(List.length(xs))` |
| [rv-d-probes/y15.bnt](../rv-d-probes/y15.bnt) | E0474@4:10–4:23 → E0474@4:20–4:22 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(xs)` |
| [rv-d-probes/y16.bnt](../rv-d-probes/y16.bnt) | E0474@5:10–5:22 → E0474@5:20–5:21 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(k)` |
| [rv-d-probes/y19.bnt](../rv-d-probes/y19.bnt) | E0474@3:10–3:35 → E0474@3:32–3:33 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(Option.Some(n))` |
| [rv-d-probes/y20.bnt](../rv-d-probes/y20.bnt) | E0474@3:10–3:26 → E0474@3:20–3:25 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(n + 1)` |
| [rv-d-probes/y21.bnt](../rv-d-probes/y21.bnt) | E0474@3:10–3:26 → E0474@3:20–3:25 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(n - 1)` |
| [rv-d2-probes/d01.bnt](../rv-d2-probes/d01.bnt) | E0474@4:10–4:24 → E0474@4:22–4:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(b)` |
| [rv-d2-probes/d05.bnt](../rv-d2-probes/d05.bnt) | E0474@2:10–2:35 → E0474@2:32–2:33 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Result.Ok(Option.Some(n))` |
| [rv-d2-probes/d06.bnt](../rv-d2-probes/d06.bnt) | E0474@2:10–2:20 → E0474@2:18–2:19 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Pair(m, n)` |
| [rv-d2-probes/d08.bnt](../rv-d2-probes/d08.bnt) | E0474@3:10–3:24 → E0474@3:22–3:23 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(n)` |
| [rv-d2-probes/d09.bnt](../rv-d2-probes/d09.bnt) | E0474@2:10–2:61 → E0474@2:22–2:60 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(lambda(x: Integer) return n end lambda)` |
| [rv-d2-probes/d11.bnt](../rv-d2-probes/d11.bnt) | E0474@2:41–2:55 → E0474@2:53–2:54 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind r: Option[Integer{v &#124; 0 < v}] <- Option.Some(n)` |
| [rv-d2-probes/d13.bnt](../rv-d2-probes/d13.bnt) | E0474@3:12–3:26 → E0474@3:24–3:25 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Option.Some(x)` |
| [rv-d2-probes/d14.bnt](../rv-d2-probes/d14.bnt) | E0474@5:10–5:17 → E0474@5:15–5:16 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return g(x: n)` |
| [rv-d2-probes/d15.bnt](../rv-d2-probes/d15.bnt) | E0474@5:10–5:20 → E0474@5:18–5:19 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return Box.Box(n)` |
| [rv-d2-probes/h09.bnt](../rv-d2-probes/h09.bnt) | E0401@5:78–5:95 → E0474@5:92–5:94 | 第3.4節・第4.2節7。Reference.newの型引数を選び、その入力の義務で拒否。不変の比較を省いていない。`bind r: Reference[function(a: Integer, b: Integer{v &#124; a <= v}) -> Unit] <- Reference.new(f2)` |
| [rv-e-probes/p/a01.bnt](../rv-e-probes/p/a01.bnt) | E0474@12:33–12:51 → E0474@12:41–12:43<br>E0474@12:48–12:50 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- pick(a: -5, b: -6)` |
| [rv-e-probes/p/a02.bnt](../rv-e-probes/p/a02.bnt) | E0474@12:11–12:29 → E0474@12:19–12:21<br>E0474@12:26–12:28 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`need(n: pick(a: -5, b: -6))` |
| [rv-e-probes/p/a03.bnt](../rv-e-probes/p/a03.bnt) | E0474@12:10–12:28 → E0474@12:18–12:20<br>E0474@12:25–12:27 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`return pick(a: -5, b: -6)` |
| [rv-e-probes/p/a07.bnt](../rv-e-probes/p/a07.bnt) | E0474@12:41–12:59<br>E0454@13:44–13:67 → E0474@12:49–12:51<br>E0474@12:56–12:58<br>E0454@13:44–13:67 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`need(n: List.fold(xs: xs, initial: 1, f: lambda(acc, v) return v))` |
| [rv-e-probes/p/a08.bnt](../rv-e-probes/p/a08.bnt) | E0474@12:41–12:72 → E0474@12:61–12:63<br>E0474@12:68–12:70 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind o: Option[Integer{v &#124; 0 < v}] <- Option.Some(pick(a: -5, b: -6))` |
| [rv-e-probes/p/a09.bnt](../rv-e-probes/p/a09.bnt) | E0474@15:40–15:49 → E0474@15:46–15:48 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind xs: List[Integer{v &#124; 0 < v}] <- mk(a: -5)` |
| [rv-e-probes/p/a10.bnt](../rv-e-probes/p/a10.bnt) | E0401@12:44–12:77 → E0474@12:66–12:68<br>E0474@12:73–12:75 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind r: Reference[Integer{v &#124; 0 < v}] <- Reference.new(pick(a: -5, b: -6))` |
| [rv-e-probes/p/a11.bnt](../rv-e-probes/p/a11.bnt) | E0474@12:33–12:55 → E0474@12:45–12:47 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind y: Integer{v &#124; 0 < v} <- idT(pick(a: -5, b: 1))` |
| [rv-e-probes/p/e17.bnt](../rv-e-probes/p/e17.bnt) | E0474@30:12–30:32 → E0474@30:29–30:31 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`month(n: first(xs: ms, d: 13))` |
| [rv-e-probes/p/j01.bnt](../rv-e-probes/p/j01.bnt) | E0401@16:30–16:46 → E0401@18:15–18:17 | 第3.4節・第4.2節7。Reference.newの型引数を選んだ後の不変の型の比較で拒否。`bind rs <- [r1, r2]` |
| [rv-e-probes/p/j02.bnt](../rv-e-probes/p/j02.bnt) | E0401@16:30–16:46 → E0401@18:19–18:21 | 第3.4節・第4.2節7。Reference.newの型引数を選んだ後の不変の型の比較で拒否。`bind rs <- [r2, r1]` |
| [rv-e-probes/p/j06.bnt](../rv-e-probes/p/j06.bnt) | E0401@16:30–16:46 → E0401@21:50–21:51 | 第3.4節・第4.2節7。Reference.newの型引数を選んだ後の不変の型の比較で拒否。`case [a, ..rest] -> Reference.set(reference: a, value: n)` |
| [rv-e-probes/p/l03.bnt](../rv-e-probes/p/l03.bnt) | E0474@18:49–18:64 → E0474@18:61–18:63 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind xs: List[Option[Integer{v &#124; 0 < v}]] <- [Option.Some(-3)]` |
| [rv-e-probes/p/l06.bnt](../rv-e-probes/p/l06.bnt) | E0474@21:43–21:45<br>E0474@22:43–22:61<br>E0474@24:33–24:41 → E0474@21:43–21:45<br>E0474@22:44–22:54<br>E0474@24:33–24:41 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`case [b, ..rest] -> need(n: Box.x(b))` |
| [rv-e-probes/p/q02.bnt](../rv-e-probes/p/q02.bnt) | E0474@16:40–16:64 → E0474@16:59–16:61 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind r: Result[List[Pos], String] <- wrap(x: Result.Ok([-1]))` |
| [rv-e-probes/p/q04.bnt](../rv-e-probes/p/q04.bnt) | E0474@16:14–16:29 → E0474@16:25–16:27 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`firstOk(r: Result.Ok([-1]))` |
| [rv-e-probes/p/q05.bnt](../rv-e-probes/p/q05.bnt) | E0474@17:14–17:32 → E0474@17:28–17:30 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`firstOk(r: Result.Ok([n, -1]))` |
| [rv-e-probes/p/q06.bnt](../rv-e-probes/p/q06.bnt) | E0474@17:14–17:27 → E0474@17:24–17:26 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`firstOk(r: Result.Ok(xs))` |
| [rv-e-probes/p/q09.bnt](../rv-e-probes/p/q09.bnt) | E0474@16:48–16:62<br>E0474@16:64–16:79 → E0474@16:75–16:77 | 第3.4節・第4.2節7。行き先で選んだ型引数・要素型への入力の義務で拒否。`bind rs: List[Result[List[Pos], String]] <- [Result.Ok([1]), Result.Ok([-1])]` |

## 完全名での完了条件

```
cargo test --offline -p benitoite --lib -- --exact typeck::tests::refine_check::destination_rule_follows_lean
```

```text
test typeck::tests::refine_check::destination_rule_follows_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 1.17s
```

この試験を基準のソースにも加えて実行し、指定の6入力がE0474で失敗することを確認した。c5-k04は基準でも受理する。新しい表の行は次のとおりで、各行のソース内コメントにもLeanの規則名を記す。

| 行 | Leanの規則・確かめる境界 | 期待 |
|---|---|---|
| q12 | E_ConCall・E_List・E_CallDirect。引数位置のOk([1]) | 受理 |
| q13 | E_CallDirect・E_ConCall・E_List。外側のwrapを先に選ぶ | 受理 |
| q14 | E_List・E_ConCall。リストの要素の構成子の内側 | 受理 |
| c-h01 | E_CallDirect・coerceExpr。束縛の注釈からidTのTを選ぶ | 受理 |
| c-h03 | E_CallDirect・coerceExpr。returnの型からidTのTを選ぶ | 受理 |
| c-h04 | E_CallDirect・valTelInfo。外側の引数の型からidTのTを選ぶ | 受理 |
| c-h02 | E_CallDirect・valTelInfo。T=Posへ渡す0が不成立 | E0474 |
| c5-k04 | E_List・valTysInfo・joinType。既存の値の項を使う合流 | 受理 |
| unchecked boolean | E_CallDirect・valTelInfo。idT(true)の引数は篩の義務を持たず、Tへfalseの層を採れない（条件a） | E0474 |
| unannotated binding | E_Let・E_List。bind xs <- [1]の後のidT(xs)とneed(xs)で、共有するxsの型を強めない（条件b） | E0474 |
| pattern binding | PatTy.P_Con・E_CallDirect。Optionから束縛したList[Integer]をidTでList[Pos]へ強めない（条件b） | E0474 |
| slot contravariant weaker | E_ConCall・E_CallDirect・Ty.LeQ.fn。行き先のOption[function(x:Integer{v<n})->Unit]のnは前の引数のスロット。値の関数の引数はv<=n | 受理 |
| slot contravariant stronger | 同上。値の関数の引数はv<n-1 | E0474 |
| local contravariant weaker | E_ConCall・E_CallDirect・Ty.LeQ.fn。同じOptionの型引数の関数型が外側の局所nを参照し、値の引数はv<=n | 受理 |
| local contravariant stronger | 同上。値の関数の引数はv<n-1 | E0474 |
| invariant reference | E_CallDirect・rawTyEq。Reference[Integer{0<=v}]とReference[Integer{0<v}]の異なる層 | E0401 |

段2の重点表も、q12〜q14の行を削らず期待を受理へ変え、完全名で実行した。

```
cargo test --offline -p benitoite --lib -- --exact typeck::tests::refine_check::layers_follow_sources_after_cores
```

```text
test typeck::tests::refine_check::layers_follow_sources_after_cores ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 5.46s
```

## 局所のビルド・静的検査とlib

| コマンド | 出力の行 |
|---|---|
| `cargo build --offline -p benitoite --all-targets` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 12s` |
| `cargo clippy --offline -p benitoite --all-targets -- -D warnings` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 35s` |
| `cargo fmt --all -- --check` | `出力なし・終了0` |

途中の `cargo test --offline -p benitoite --lib typeck::` は、最終の本番の変更で次の結果だった。

```text
test result: ok. 520 passed; 0 failed; 2 ignored; 0 measured; 1452 filtered out; finished in 88.53s
```

libの全件は、依頼で指定された次の6件だけを除いて実行した。

```sh
cargo test --offline -p benitoite --lib -- \
  --skip runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once \
  --skip runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit \
  --skip runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write \
  --skip runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry \
  --skip runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes \
  --skip runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

```text
test result: ok. 1935 passed; 0 failed; 33 ignored; 0 measured; 6 filtered out; finished in 105.17s
```

## 反例の台本

```sh
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh <repo>/target/debug/benitoite
```

```text
column=now
misses=0
```

expected.tsvに載る入力の受理・拒否・先頭の診断の符号は変わらなかったため、nowとnow_diagnosticの変更は0行である。.25〜.30の探りの変化は上の全文比較の表に全件を記した。層の材料と同じ規則で明示の型引数を選べるようになった結果であり、第一相の待ち・pending_join・decide_joinsの順序は変更していない。

## 確保量

13統合試験の中の `cargo test --offline -p benitoite --test call_allocations -- --nocapture` に相当する実行で次を得た。

| 入力 | 基準f3efc0c83 | この段 | 差 |
|---|---:|---:|---:|
| 20,000定数 | 479,637,567バイト | 479,637,567バイト | 0 |
| 5,000定数・1,000診断 | 253,711,548バイト | 253,711,548バイト | 0 |

```text
20000 constants: 25.880098709s, 479637567 allocated bytes
5000 constants, 1000 diagnostics: 3.592377459s, 253711548 allocated bytes
```

## 13の統合試験

最初に指定の13ターゲットをまとめて実行した。cargoはgoldenの失敗で後続のターゲットを実行しないため、未実行のターゲットを別に実行した。2回目はrandom_programsの時間上限で後続が実行されず、残り5ターゲットを3回目で実行した。省略したターゲットは無い。

```sh
cargo test --offline -p benitoite --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs --test call_allocations --test refinement_domains --test skill_docs -- --nocapture
cargo test --offline -p benitoite --test named_arguments --test scoped_calls --test scope_annotations --test vm_handlers --test random_programs --test refinement_domains --test skill_docs -- --nocapture
cargo test --offline -p benitoite --test scoped_calls --test scope_annotations --test vm_handlers --test refinement_domains --test skill_docs -- --nocapture
```

| ターゲット | 出力の行 |
|---|---|
| `call_allocations` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 30.30s` |
| `checked_args` | `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.06s` |
| `coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.30s` |
| `declarations` | `test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 23.08s` |
| `desugar_export` | `test result: ok. 57 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.35s` |
| `golden` | `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 82.15s` |
| `named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.95s` |
| `random_programs` | `test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 70.94s` |
| `refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.05s` |
| `scope_annotations` | `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.22s` |
| `scoped_calls` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.40s` |
| `skill_docs` | `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s` |
| `vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 23.17s` |

goldenは842入力を全て実行し、失敗はnetworkの10入力のDirect/Requestのソケットの拒否（`Operation not permitted (os error 1)`）に限られた。残り832入力に失敗は無い。`testdata_components_match_their_text` も成功した。既知の10入力は次のとおりである。

- `testdata/network/address-in-use.bnt`
- `testdata/network/redirect.bnt`
- `testdata/network/respond-twice.bnt`
- `testdata/network/routes-and-post.bnt`
- `testdata/network/status-above-range.bnt`
- `testdata/network/status-below-range.bnt`
- `testdata/network/status-informational.bnt`
- `testdata/network/todo194-json-parse-server.bnt`
- `testdata/network/todo198-cancelled-accept-reregisters.bnt`
- `testdata/network/unanswered-exchange.bnt`

random_programsの初回は、300入力・不一致0件だが70.940848秒となり、60秒の上限で失敗した。releaseの試験のビルド等と負荷が重なっていた。入力数・上限を変えず、ビルドの終わった状態で同じターゲット全件を単独で再実行した。開始直後にreleaseの最後のスタック試験だけが短時間重なった。次の結果で、時間上限も満たした。

```sh
cargo test --offline -p benitoite --test random_programs -- --nocapture
```

```text
programs: 300, counterexamples: 0, elapsed: 53.683327625s, per program: 178.944425ms, gc-stress: false, coverage: {"alternative": 114, "bind-pattern": 51, "boolean": 1105, "closure": 151, "constant": 185, "data": 521, "dictionary": 22, "division-zero": 11, "force": 178, "function": 202, "guard": 114, "handler-state": 85, "if": 563, "integer": 2255, "lambda": 230, "lazy": 183, "list": 592, "list-pattern": 114, "match": 511, "nested-handle": 86, "no-resume": 31, "non-tail-resume": 24, "option": 724, "overflow": 11, "pair": 104, "range": 114, "record": 275, "record-update": 90, "recursion": 129, "reference-get": 129, "reference-new": 44, "reference-set": 129, "reference-update": 44, "result": 335, "string": 590, "tail-resume": 42, "trait": 22, "triple": 112, "try-option": 51, "try-result": 51}
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 53.68s
```

## スタックの10完全名

各行について次のコマンドを一件ずつ実行した。ignoreの有無にかかわらず同じ指定を使った。

```sh
cargo test --offline --release -p benitoite --lib -- --exact <完全名> --include-ignored
```

| 完全名 | 出力の行 |
|---|---|
| `pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 0.02s` |
| `pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 1.05s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_branches` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 0.20s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 0.04s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_operators` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 0.16s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_records` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 2.95s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 3.97s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_recursive_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 0.20s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 17.20s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_lists` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 17.45s` |

Solver・Bodyの欄やスタックの上限を変えていない。第二相の追加の状態は既存の箱の中のClassと、ヒープの列・表に置いた。

## 確保の3完全名

各行について次を実行した。

```sh
cargo test --offline -p benitoite --test call_allocations -- --exact <完全名> --nocapture
```

| 完全名 | 出力の行 |
|---|---|
| `ordinary_calls_and_returns_allocate_only_for_capacity_growth` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.56s`<br>`fib(18): 59 allocations; fib(22): 59 allocations` |
| `long_constant_chain_has_bounded_check_allocations` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 8.87s`<br>`20000 constants: 8.866023375s, 479637567 allocated bytes` |
| `repeated_constant_diagnostics_share_bounded_origin_work` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 1.36s`<br>`5000 constants, 1000 diagnostics: 1.360682917s, 253711548 allocated bytes` |

## 最後のビルドと静的検査

逆変の表をOptionの型引数に置く形へ整えた後、次も実行した。本番の処理は変えていない。

| コマンド | 出力の行 |
|---|---|
| `cargo build --offline -p benitoite --all-targets` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.82s` |
| `cargo clippy --offline -p benitoite --all-targets -- -D warnings` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.05s` |
| `cargo fmt --all -- --check` | `出力なし・終了0` |
| `cargo build --offline --release -p benitoite --bin benitoite` | `Finished `release` profile [optimized] target(s) in 40.07s` |

## 指定の6入力の時間

依頼の指定に従い、基準とこの段のreleaseの実行ファイルで `check <入力>` を測った。全ての版・入力を一度ずつ起動した後、入力ごとに基準→この段を交互に7回ずつ実行した。標準出力・標準エラー・終了状態も暖機で一致を確認した。計測はPythonの `time.perf_counter_ns` から子プロセスの終了までで、標本ごとに新しく起動した。ほかのビルド・検査・エージェント作業は重ねなかった。

依頼は94本と呼んでいるが、実際の配置は94シナリオのディレクトリに117本の.bntがある。全文の比較には117本全てを含め、時間の比較には指定の6シナリオの各1本を使った。入力は既存のtools/bench/compareの生成物をそのまま使い、専用の入力生成器は作っていない。

| 入力 | 基準の中央値ms | この段の中央値ms | 比 |
|---|---:|---:|---:|
| `functions-args-1000-0` | 30.474 | 30.159 | 0.9897 |
| `interval-flow-256` | 19.378 | 19.244 | 0.9931 |
| `higher-0-300` | 33.456 | 33.490 | 1.0010 |
| `classes-300` | 45.673 | 45.899 | 1.0049 |
| `interval-http-256` | 42.888 | 42.238 | 0.9848 |
| `interval-range-256` | 47.585 | 47.572 | 0.9997 |

6入力とも10%を超える遅れは無い。測定値の小さな差は実行のばらつきと区別できず、改善とは判断しない。群Cの前の版との比較はこの依頼の対象ではなく、段4からの申し送りを変える結論は出していない。

| 入力 | 基準の7標本ms | この段の7標本ms |
|---|---|---|
| `functions-args-1000-0` | 31.026, 29.930, 30.539, 30.540, 30.144, 30.372, 30.474 | 30.159, 30.014, 30.136, 30.259, 30.630, 30.011, 30.878 |
| `interval-flow-256` | 19.593, 19.049, 19.378, 19.442, 19.233, 19.408, 19.227 | 19.711, 19.244, 19.851, 19.011, 19.899, 19.156, 18.909 |
| `higher-0-300` | 33.209, 33.101, 33.467, 33.183, 34.700, 33.456, 33.729 | 33.622, 33.126, 32.842, 33.490, 34.162, 32.905, 34.156 |
| `classes-300` | 45.361, 47.597, 45.517, 45.592, 45.738, 47.118, 45.673 | 47.536, 46.994, 45.484, 45.121, 45.899, 46.320, 45.023 |
| `interval-http-256` | 43.269, 42.888, 42.998, 42.829, 42.239, 44.420, 42.349 | 42.113, 42.238, 42.096, 43.705, 42.433, 41.653, 43.285 |
| `interval-range-256` | 47.585, 47.207, 47.756, 48.866, 47.565, 48.063, 47.358 | 47.147, 47.572, 48.164, 47.381, 47.699, 47.201, 47.597 |

測定機の情報は `macOS-27.2.1-arm64-arm-64bit`、`arm64` である。実行ファイルのSHA-256は基準 `9c7f33eee454021e1b26e0b9d4e36b4e1fa1e2f1d359b523f0fbfc90fda34f64`、この段 `cc60d7751cabf960bd042cf801133e3aa029c5cf30f5b7d6fe2dc80dc63ca32e` である。

| 入力の相対パス | SHA-256 |
|---|---|
| `target/bench/compare/inputs/functions-args-1000-0/shared-f4444ab0d83c3f9f/main.bnt` | `958efba8d73b73ee8eef7caa8f93dda2c1f33282416345ebcea11a4a3654b060` |
| `target/bench/compare/inputs/interval-flow-256/shared-510c93f64387f81f/main.bnt` | `96794840f36412a8905937464d1027372db7a7b7a49c73727de4054ed528d5ae` |
| `target/bench/compare/inputs/higher-0-300/shared-42b85f8fd9c14cf4/main.bnt` | `687cdb723237bb12672abb6379b7f3fb7b701ff9b26186c2c520d5885987e0d9` |
| `target/bench/compare/inputs/classes-300/shared-f0984801a3f71e10/main.bnt` | `34289c37c68bd1a610a60b5e7447ae92d621a672ba6ac0fc19b6ebceab92d355` |
| `target/bench/compare/inputs/interval-http-256/shared-20b72703f9fffd54/main.bnt` | `ca11bf64634998a99954d967de7ea655b22ea89bcc449a9f29ed4122e139f294` |
| `target/bench/compare/inputs/interval-range-256/shared-a53ae0b3aef46ecf/main.bnt` | `e3563b1d4a41ef4576e03be8a9ef507f7445a4eefc3417db50f8bf09448d2611` |

測定の台本は次の処理である。`base` は基準のarchiveからビルドしたreleaseの実行ファイル、`current` は `<repo>/target/release/benitoite`、`inputs` は上の6本である。各subprocessには90秒の上限を付けた。

```python
for name in names:
    for state in (base, current):
        run([state, "check", inputs[name]])  # 出力・終了状態を照合し、一度起動する
for name in names:
    for _ in range(7):
        for state in (base, current):
            started = time.perf_counter_ns()
            subprocess.run([state, "check", inputs[name]], capture_output=True, timeout=90)
            samples[name][state].append((time.perf_counter_ns() - started) / 1e6)
# 各7標本のstatistics.medianを表へ写す。
```

## 共通の指示9のgrep

```sh
git diff f3efc0c83d32e3134eb053ab5c2dc6c1f7fa1720 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

該当0行、grepの終了1（出力なし）である。本番のコードの理由を書く対象も無い。

## 最終の申し送り

この担当の指定の完了条件と局所の検査は済んだ。実装の規則を追加して受理を広げた箇所は設計案第3.4節だけである。リストの値の項を使う合流は段2の実装を維持した。全入力の比較に受理から拒否は無い。既存のspecialize_list_slotsの型の選択と型の書き換えは第二相へ統合し、第三相には文脈の調整だけを残した。旧処理との診断の変化と受理への変化は全124本の表に含めた。

計画の補足は、明示する型引数の取得元をBodyの既存のtype_argsへ限定したことと、外側から内側へ決める順を固定の層への最短距離で与えたことである。どちらも合成した型を強めず、全ての入力の義務を保つための実装である。新しい待ちの集合は足していない。Solver・Bodyの欄、固定署名、Lean、組み込みの表、上限は変えていない。

本番の差分は+194/−153行、試験の差分は+129/−3行である。削除した試験は無く、既存の期待の変更は指定されたq12〜q14の3行だけである。20分を超えた個別のコマンドは無い。gitの書き込み操作は行っていない。

この担当では未実施で、取りまとめが行うものは、全入力の再比較と差の一致の確認、受理へ移った19本のLeanの根拠のレビュー、sandboxの外のwork、P3の観点のOpusレビュー一回、確保量・スタック・性能の再確認である。ネットワークの既知の失敗をこの担当の成功に数えていない。

## 生の記録の大きさとSHA-256

大きい全文・ログは一時の出力として扱い、本文のコマンド・入力の一覧・行ごとの結果と、次の大きさ・ハッシュを根拠の記録とする。台本と小さい出力の内容は本文にも記した。

| ファイル名 | バイト数 | SHA-256 |
|---|---:|---|
| `r10b38c5-base-capture.json` | 3065497 | `236a1443830ee05c92ba4dbf0ef88341a9bf413f0d442f6106cc82da9fd92d3e` |
| `r10b38c5-base-capture.log` | 56 | `92d2502f3bf40dd5eabb43f188e6abdce4ecf59937984257eb02d230ebb32192` |
| `r10b38c5-base-debug.log` | 4772 | `312955c149abd4924e64c1ebc906e93c0efecf7a754bb3b9a632afc6e532589e` |
| `r10b38c5-base-destination-final.log` | 6252 | `5f516069261282e33a23fd48f33fd6a84652de3c95ede8803f970f6764acd18c` |
| `r10b38c5-base-destination-final2.log` | 6251 | `fc68d2bb9e7771f377d44f187be26da5690b42dde559b324596cde941174fa12` |
| `r10b38c5-base-destination.log` | 8359 | `a3426f018c3747d1d0cd0801c288bf19dfdf5cc37589fdc36026c3c8643276bb` |
| `r10b38c5-base-release.log` | 4762 | `8024e2340178e74ef7038066420b0a2cb82abb184e1085207aea4126dc0e248d` |
| `r10b38c5-build-final.log` | 291 | `d3df7a889705d4fe6032d3938a3671bb5db294ad979877c60f1d0f6fb4d067c3` |
| `r10b38c5-build-final2.log` | 237 | `05d35e4e8a9c31612a7bfe7be207b258bc42dab6022295857a16c3c4fa07b49a` |
| `r10b38c5-build.log` | 291 | `61c44c7e6c21ce60ba15594514cab1e1345416ae1a4e5e37f5289f26e8e08d17` |
| `r10b38c5-clippy-final.log` | 236 | `f52253db54343f8266cc1b30ace2ca3c45937f9afc2155456aa4ff1020b0f642` |
| `r10b38c5-clippy.log` | 4216 | `47d7d3a1ff0a7a1c46ed8022835023447497c4ceeb4e5e8b0a939d511c7f462f` |
| `r10b38c5-current-capture.json` | 3055095 | `9d8a92015d95605310ebc523c5c5352e42fee5160faef19c8058f1c4b0e5e3d7` |
| `r10b38c5-current-capture.log` | 55 | `9e65f4b272d51ab4e7756930fde73f52964b123226f82a3d623957483daf6718` |
| `r10b38c5-debug.log` | 879 | `2f23949ba557fedc60e287ef391797d09f036f62e42eeb14880ed222be0acfcb` |
| `r10b38c5-destination-final.log` | 473 | `d5b218e9b81d15c0eba192efac66edccccb2aee9e2a853b9cb4ab343130150ba` |
| `r10b38c5-destination-final2.log` | 505 | `727a74a07b974ba052bd353ad1efa7ea822152f6bf4e80ffb7b3491d194cf85e` |
| `r10b38c5-destination.log` | 1725 | `495bf646db0bca91d88fc95c44d173fa7138315e0866392fb6f47140025c8bdf` |
| `r10b38c5-differences.json` | 144890 | `6784549d0888a73039e00ca59b6f501467a9d1f82faf2e87ab551afbb0c02f41` |
| `r10b38c5-exact-alloc-results.json` | 283 | `8312d2f80df94136c93a0f3c7ca36994221ade2be3414a12e303ab9d2ef1da3a` |
| `r10b38c5-exact-long_constant_chain_has_bounded_check_allocations.log` | 397 | `9a80519101c9e10e778fa9865aed72a86053bd1abedbe73fdb2f05568dcc8c1f` |
| `r10b38c5-exact-ordinary_calls_and_returns_allocate_only_for_capacity_growth.log` | 400 | `1d1c8f37cca5dcf6336b59a9e31173b81d1d52fbc268f9b09d0a2d312d5f6a3a` |
| `r10b38c5-exact-repeated_constant_diagnostics_share_bounded_origin_work.log` | 420 | `4c8e8dbf05ffae5e57abb07eb86fba7a7ca0cbea327a29d8855a723b22bdcc4e` |
| `r10b38c5-fmt-final.log` | 78 | `d2993bc68ad9a63f711c8f5473155e2ba00fdcd461220cc3849185f2f9ad93e6` |
| `r10b38c5-fmt.log` | 78 | `d2993bc68ad9a63f711c8f5473155e2ba00fdcd461220cc3849185f2f9ad93e6` |
| `r10b38c5-integrations-last.log` | 7075 | `95b3d0330e369416e3e42d8a26fa7360a0f14b8a8e27b6b57e927c258aa38402` |
| `r10b38c5-integrations-rest.log` | 3895 | `f53a771f73caad3c3be44ec96049298a68fca9640ec6d8f8a95f5a73ba048c7e` |
| `r10b38c5-integrations.log` | 25146 | `d418ddffab0009cbb2f5ac6e73f6485accd230985297b53b257c2a83ee029356` |
| `r10b38c5-layers-final.log` | 422 | `d77b328cbdbbce1b36c791558dac8be64d672325d6bd7d1c30560c61d6cce096` |
| `r10b38c5-lib.log` | 180204 | `7f073d314cd56cbf43a073a2b80445f4247f4dc821a7e1acd57ca10d8a1726f7` |
| `r10b38c5-metadata.json` | 17995 | `7e359499fcaa14f0f4be5f1de5b0d0217603b4fa6e0a54d5d12fdb5dfcf4ed67` |
| `r10b38c5-newly-accepted-runs.json` | 3314 | `43a931d5a8a81e491987fc2bcf648bd564a4453b040208a19da30fa0bbe21e2d` |
| `r10b38c5-random-isolated.log` | 1536 | `69e4504edd6681fce5178326a3957e3cb9d2f4ecaf10dc0f9ce87229ef70396c` |
| `r10b38c5-release-final.log` | 227 | `20c0981e6e010a27a1d8b7c70dbb237f467788bb4cdfb91714867a6e32925eb0` |
| `r10b38c5-release.log` | 4839 | `b0c77ba0b6e370e1b82dd1761ea370033e8786f0c22ba018f985402c075b6e6c` |
| `r10b38c5-stack-0.log` | 931 | `4bbfeb90a8499c00bd7d39bf253db5e5bf1e3aa7fb5573d13e37de2a7bd9c645` |
| `r10b38c5-stack-1.log` | 425 | `3a436186bbeb6a39d521f624454b6aca0d4ea5f33b387650fe9d7c3400503f56` |
| `r10b38c5-stack-2.log` | 428 | `f03ec5eac0e435571d6b357cf755803fcdaf2a196376b90c83bf8f4800a6e3fa` |
| `r10b38c5-stack-3.log` | 343 | `f1c488461d392059b303d96963e496fef9a9e0de339733d16fea9f7f1ff36588` |
| `r10b38c5-stack-4.log` | 342 | `030447723c2733556333607ac93ea0ca03ea9b383e709efb172c70f7ae96a93b` |
| `r10b38c5-stack-5.log` | 340 | `201d10bde8c0b4fcc1a5f27726b8898a032018a93614fb4610a637abd0e3ba2b` |
| `r10b38c5-stack-6.log` | 339 | `a651744bb2276cc2e58dfefee5344bbd87fb3820f65e930e54492b02fd810eba` |
| `r10b38c5-stack-7.log` | 343 | `686e4b65c1cc6badb42b07b15b919831e09233f5b3da31e702104942492ad326` |
| `r10b38c5-stack-8.log` | 344 | `2ba174c87bb0ab50d0267d4d2842dc6f5476471d77ab9c48b535c5a84cdad611` |
| `r10b38c5-stack-9.log` | 341 | `b36bd33fa84bd86e62380795f8d8000ac6ba4c8b196bde7d0c361428653c5776` |
| `r10b38c5-stack-names.json` | 722 | `e2a8454cad4b9d3f29345d582177ee6beae735b84d9678f45fb1ae6bb78f3c7d` |
| `r10b38c5-stack-results.json` | 4114 | `76fe4ae046a272d34031a9275f2f74e1a703d13184af87605f57f4de043302fc` |
| `r10b38c5-sweep.log` | 8085 | `c78f588be514f3117878f30da4e9e40682715aa9993835f39f0d00877f3fc903` |
| `r10b38c5-timing.json` | 4147 | `52482ca8cc21dcad34697a6f18f26b38583e5f49abf270c8d53c45cbdce7a9a5` |
| `r10b38c5-typeck.log` | 48419 | `37c9a503eae3ab58478a1bef4685d20840621262cac14d613dec5bdfc50ccb64` |
| `r10b38c5-typeck3.log` | 46969 | `db0172b688324a5a9f158c9bf2b8017f5d187735947aa7d1569eefdfb8d6dad8` |

## P3 のレビューの処置

2026-11-16〜17。基準は引き続き `f3efc0c83d32e3134eb053ab5c2dc6c1f7fa1720` である。[レビュー報告](../../reviews/RV-R10b.38c5-P3-report.md)と[処置の判断](../../reviews/RV-R10b.38c5-P3-handling.md)を正とし、F1〜F4を同じ単位で直した。gitの書き込み操作・ネットワークの利用・workの実行は行っていない。

### 所見ごとの処置

| 所見 | 実装と理由 |
|---|---|
| F1 | `mark_invariant_cells` にあった極性の走査を `polarities` へ取り出し、流れの両側の原子の極性にも同じ走査を使う。data/builtinの変性には `Polarity::compose`、関数型の引数には `flip`、不変の引数と潜在するFailの型には `Both` を使う。正の位置だけを候補にし、負・不変の位置へ出る類を対象から外す。型引数を行き先の下限へ強めず、基準の出どころからの選択を保つ |
| F2 | 距離が減る行き先は決める順序に使い、層なしやそれ以外の行き先も別に全て照合する。層が揃わなければその類の行き先の規則を外し、元の出どころの辺・規則で依存関係を作り直して芯から再計算する。外した類を復活させないので有限回で終わる。仮の型は第三相へ出さず、衝突の無い選択でだけ書き戻す。含意の問い合わせで強い層を選ばない。読まれていなかった `Class::conflict` と、そのためだけの計算を消した |
| F3 | 同じ極性の走査から、入る流れが `Both` の位置を通る類を対象から外す。Referenceの入力が決めた型引数を行き先で置き換えず、元の型で使う側の義務を判定する |
| F4 | booleanの行の名前と説明を「引数の義務による拒否」へ訂正した。パターンの行は推論した `idT([1])` の照合へ変えた。F1の関数型・反変のdata、F2の順序違いと層なしの行き先、F3のReference.getの行を同じ表へ追加した |

第二相の仮の計算では既存のJ-R10b-7の選択と同じく芯の束縛を保管し、最終の選択が決まってから書き戻す。行き先の衝突を除く前に型クラスの型を消去する選択はせず、衝突の無い候補で従来の選択を行う。Solver・Bodyの欄、公開の署名、Lean、組み込みの表、スタックと証明の上限は変えていない。追加の状態は既存の箱の中のClassとヒープの列に置く。

変更した本番のファイルは `crates/benitoite/src/typeck/solve/layers.rs` だけである。試験は `crates/benitoite/src/typeck/tests/refine_check.rs`、記録は本ファイルである。context.rsの前回の変更は維持し、今回の処置では変えていない。

### F4の説明の訂正

旧「unchecked boolean」は、実際にはcheckedの流れであり、行き先のfalseの層を選んだ後、引数trueの義務で断っていた。条件(a)の試験とはしない。`signature_is_refinement_free` は署名の引数・戻り値に未確定の型変数があれば偽になり（calls.rs）、`refinement_free` の呼び出しも型変数の残る引数を除く。`flow_without_obligation` の定数の呼び出し元も値と宣言の型が確定した場合に限る（consts.rs）。利用者の文字列の入力から、義務の無い辺をこの選択の未確定の型引数へ入れる形は得られなかった。条件(a)の関門自体はコードに残し、文字列の表で確認したと誤って報告しない。

旧「pattern binding」は、注釈のある引数 `Option[List[Integer]]` の固定が先に働くため、protectedの条件を確かめていなかった。新しい行は `match idT(x: [1])` の推論した要素型をパターンのhと共有させる。1自身は正であっても、合成したhのIntegerを後のneedからPosへ強めないことを確かめる。旧「unannotated binding」の行も残す。

### 作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 基準が受理する負の位置の行き先を受理したままにすること、行き先の順序で受理が変わらないこと、不変の入力が決めた型に対して使う側のE0474を出すこと、推論したパターンの型を後の使い方で強めないことを、型検査の公開の入口で守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 処置前の実行ファイルでc01・c01fがE0474になり、d01だけが受理され、r04がE0401になることを実行して確かめた。これらが戻る退行と、層なしの行き先を照合から除く退行で失敗する。booleanの行と固定されたパターンの行の旧説明は上のF4のとおり訂正した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の逆変の行は宣言した関数値の引数の比較を守るが、総称の型引数Tが戻り値の関数の引数に現れるmkの選び方を守っていなかった。同じTが結果型の二箇所に出る衝突と、不変の入力から決まるReference.getの診断の契約も無かった。指定の表へ行を追加し、別の層の試験は増やさない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。全てcheck_filesへ文字列を渡し、既存の本物の前段と型検査を通す。公開の範囲・フラグ・注入用の引数を足していない。

### 処置前の再現と完了条件

処置前にビルドした段5の実行ファイルで、レビューの5本 `c01`・`c01b`・`c01c`・`c01d`・`c01f` は全てE0474、d01は受理、d02はE0474、r04はE0401だった。処置後は5本が全て受理、d01・d02は両方E0474、r04はE0474である。基準との全入力の比較でも同じ結果を確認した。

```sh
cargo test --offline -p benitoite --lib -- --exact typeck::tests::refine_check::destination_rule_follows_lean
```

```text
test typeck::tests::refine_check::destination_rule_follows_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 2.11s
```

表は23行である。前回の表のq12〜q14、c-h01・c-h03・c-h04、c5-k04の受理、c-h02の拒否、注釈の無い束縛、スロットと局所を読む関数型の弱い・強い引数の比較、不変のReferenceの比較を維持した。変更・追加の行は次のとおりである。

| 行 | 出どころ・Leanの規則 | 期待 |
|---|---|---|
| boolean argument obligation | F4の1。E_CallDirect / valTelInfo。idT(true)の引数の義務でfalseの層を断る。条件(a)の試験とは呼ばない | E0474 |
| inferred pattern binding | F4の2。PatTy.P_List / E_List / E_CallDirect。推論したidT([1])の要素とhを共有する | E0474 |
| p3/c01 | F1・c01.bnt。E_CallDirect / Ty.LeQ.dependentFn / TelLe.param / forget。mk(x:0)のTはIntegerで、Posを受ける関数の位置へ流せる | 受理 |
| p3/c01f | F1・c01f.bnt。E_CallDirect / Ty.LeQ.data / TypeArgsLe.contravariant_cons。mkSink(x:0)もT=Integerで受理する | 受理 |
| p3/d01 | F2・d01.bnt。E_CallDirect / Ty.LeQ.data。PosとNatが揃わず、TをIntegerから決める | E0474 |
| p3/d02 | F2・d02.bnt。同じ規則。NatとPosの順でも同じ拒否 | E0474 |
| p3/d04-one | F2・d04.bntの引数を1へ変更。同じ規則。Posと層なしが揃わない | E0474 |
| p3/d05-one | F2・d05.bntの引数を1へ変更。同じ規則。層なしとPosの順でも同じ拒否 | E0474 |
| p3/r04 | F3・r04.bnt。E_CallDirect / TypeArgsLe.invariant_cons。Reference.getのTをIntegerから決め、needで拒否。E0401が無いことも確認する | E0474 |

F2のd01・d02は、LeanがT=Posを明示すれば両方受理する。今回の処置は層の一致だけで選び、含意で強い方を選ばないため、基準と同じく両方を拒否する。この狭さは今回の判断どおりである。


#### 最終の試験表の全23行

| 行 | 期待 |
|---|---|
| `rv-e-probes/p/q12.bnt` | 受理 |
| `rv-e-probes/p/q13.bnt` | 受理 |
| `rv-e-probes/p/q14.bnt` | 受理 |
| `r10b.28c/probes/c-h01.bnt` | 受理 |
| `r10b.28c/probes/c-h03.bnt` | 受理 |
| `r10b.28c/probes/c-h04.bnt` | 受理 |
| `r10b.28c/probes/c-h02.bnt` | E0474 |
| `r10b.30/probes/c5-k04.bnt` | 受理 |
| `boolean argument obligation` | E0474 |
| `unannotated binding` | E0474 |
| `inferred pattern binding` | E0474 |
| `slot contravariant weaker` | 受理 |
| `slot contravariant stronger` | E0474 |
| `local contravariant weaker` | 受理 |
| `local contravariant stronger` | E0474 |
| `invariant reference` | E0401 |
| `p3/c01` | 受理 |
| `p3/c01f` | 受理 |
| `p3/d01` | E0474 |
| `p3/d02` | E0474 |
| `p3/r04` | E0474 |
| `p3/d04-one` | E0474 |
| `p3/d05-one` | E0474 |

### 全入力の比較を作り直した結果

`r10b.38c2/capture.py` はprobesを再帰的に集めるため、追加の `r10b.38c5/probes/` の182本もそのまま対象になる。基準の実行ファイルと処置後のdebugの実行ファイルで走らせ直した。

```sh
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <基準のdebug実行ファイル> <基準の採取先>
python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.38c2/capture.py <repo>/target/debug/benitoite <処置後の採取先>
```

基準・処置後とも **2,863本・timeout 0本** である。処置後は最後のビルドでも採り直し、途中の採取と全文一致した。内訳は前回の2,681本と追加の182本である。終了状態・標準出力・標準エラーの全文の差は **175本**、拒否から受理が25本、拒否の診断の変化が150本、**受理から拒否は0本**である。標準出力の差、testdataの差、性能の入力の差は全て0本である。

同じ表示の型を並べるE0401は、primary/secondaryのlabelとnotesのexpected/foundを比較し、両側0件だった。基準の受理を保つ5本の確認も追加182本を含むこの集合で行った。

#### 受理へ移る25本とLeanの根拠（最終の表）

旧19本のうち17本と、追加182本のうち8本が受理へ移る。いずれも正の位置で層が揃い、全ての入力の義務を保持する第3.4節の選択である。Leanが読む明示の型引数・要素型と、その型で行う全引数・全要素の検査を行ごとに示す。

| 入力 | 基準 → 処置後 | Leanの実入口での根拠 |
|---|---|---|
| [r10b.25/probes/c-t10.bnt](../r10b.25/probes/c-t10.bnt) | E0474@5:33–5:57 → 受理 | 第3.4節・第4.2節7。E_CallDirect / E_TryResult: wrapのTをPosとし、引数5を検査する。tryの成功型はそのTである |
| [r10b.25/probes/c-t11p.bnt](../r10b.25/probes/c-t11p.bnt) | E0474@2:33–2:59 → 受理 | 第3.4節・第4.2節7。E_ConCall / E_TryResult: Okの成功型をPosとし、引数5を検査する |
| [r10b.25/probes/c2-run1.bnt](../r10b.25/probes/c2-run1.bnt) | E0474@7:11–7:23<br>E0474@11:11–11:28 → 受理 | 第3.4節・第4.2節7。E_ConCall: 呼び出しの引数Result.Ok(3)の成功型をPosとし、3を検査する。Errorの成功型は引数に現れない |
| [r10b.27/probes/c-q08.bnt](../r10b.27/probes/c-q08.bnt) | E0474@5:10–5:22 → 受理 | 第3.4節・第4.2節7。E_ConCall: WrapのTをPosとし、引数1を検査する |
| [r10b.28c/probes/c-h01.bnt](../r10b.28c/probes/c-h01.bnt) | E0474@5:33–5:39 → 受理 | 第3.4節・第4.2節7。E_CallDirect / coerceExpr: 束縛の注釈からT=Posを選び、5をTへ検査する |
| [r10b.28c/probes/c-h03.bnt](../r10b.28c/probes/c-h03.bnt) | E0474@5:10–5:16 → 受理 | 第3.4節・第4.2節7。E_CallDirect / coerceExpr: returnの型からT=Posを選び、5をTへ検査する |
| [r10b.28c/probes/c-h04.bnt](../r10b.28c/probes/c-h04.bnt) | E0474@8:11–8:17 → 受理 | 第3.4節・第4.2節7。E_CallDirect / valTelInfo: 外側の引数の型からT=Posを選び、5をTへ検査する |
| [r10b.28c/probes/c-h07.bnt](../r10b.28c/probes/c-h07.bnt) | E0474@5:10–5:33 → 受理 | 第3.4節・第4.2節7。E_CallDirect / E_List: T=Posを選び、[1,2]の全要素とd=3を検査する |
| [r10b.28c/probes/c-h11.bnt](../r10b.28c/probes/c-h11.bnt) | E0474@5:10–5:23 → 受理 | 第3.4節・第4.2節7。E_CallDirect / valTelInfo: T=Posを選び、x=1とy=2の両方を検査する |
| [r10b.38c5/probes/d06.bnt](../r10b.38c5/probes/d06.bnt) | E0474@17:18–17:43 → 受理 | 第3.4節・E_CallDirect / coerceExpr。三つのidTのTを外側からPosへ決め、最内の5をその型で検査する |
| [r10b.38c5/probes/g08.bnt](../r10b.38c5/probes/g08.bnt) | E0474@9:11–9:19 → 受理 | 第3.4節・E_CallDirect / valTelInfo。パイプで渡す5も位置0の引数としてT=Posへ検査する |
| [r10b.38c5/probes/l14.bnt](../r10b.38c5/probes/l14.bnt) | E0474@20:13–20:33 → 受理 | 第3.4節・E_CallDirect / E_List。pairFのT=List[Pos]を選び、[1]の全要素とps:List[Pos]の両方を検査する |
| [r10b.38c5/probes/n04.bnt](../r10b.38c5/probes/n04.bnt) | E0474@25:16–25:38 → 受理 | 第3.4節・E_CallDirect / E_ConCall。idTのT=Option[Month]、SomeのT=Monthを選び、5について1<=5<=12を検査する |
| [r10b.38c5/probes/p04.bnt](../r10b.38c5/probes/p04.bnt) | E0474@19:11–19:33 → 受理 | 第3.4節・E_CallDirect / E_Record / valTysInfo。Box.valueからmkBoxのT=Posを選び、引数5を検査する。mkBoxの本体も同じ抽象TでBoxの欄を検査済みである |
| [r10b.38c5/probes/p07.bnt](../r10b.38c5/probes/p07.bnt) | E0474@16:23–16:36 → 受理 | 第3.4節・E_Record / valTysInfo。BoxのT=Posを選び、欄の値5を検査する。取得関数のTもBox[Pos]のTで一致する |
| [r10b.38c5/probes/p10.bnt](../r10b.38c5/probes/p10.bnt) | E0474@19:29–19:38 → 受理 | 第3.4節・E_CallDirect / E_List。ListBuilder[Pos]のappendへ渡すidTのT=Posを選び、3を検査する。appendAllの[1,2]の全要素もPosで検査する |
| [r10b.38c5/probes/p18.bnt](../r10b.38c5/probes/p18.bnt) | E0474@10:26–10:35 → 受理 | 第3.4節・E_List / E_CallDirect。注釈のあるysの要素型とidTのTをPosへ選び、2と1の両方を検査する。注釈の無いxsの型を強めない |
| [rv-c-probes/l21.bnt](../rv-c-probes/l21.bnt) | E0474@36:47–36:50 → 受理 | 第3.4節・第4.2節7。E_List / valTysInfo: 外側からList[Pos]、Posの順に要素型を選び、1とm:Posを検査する |
| [rv-c2-probes/i03.bnt](../rv-c2-probes/i03.bnt) | E0474@11:10–11:21 → 受理 | 第3.4節・第4.2節7。E_ConCall: mkのreturnのNoneのTをInteger{n<v}とする。Noneは引数が無いので検査は空である |
| [rv-c2-probes/j03.bnt](../rv-c2-probes/j03.bnt) | E0474@14:25–14:36 → 受理 | 第3.4節・第4.2節7。E_ConCall / E_CallDirect: dのNoneのTをInteger{v=n}とする。引数の無いNoneの検査とmkのdの検査が通る |
| [rv-c2-probes/k05.bnt](../rv-c2-probes/k05.bnt) | E0474@11:10–11:24 → 受理 | 第3.4節・第4.2節7。E_ConCall: mkのreturnのSomeのTをInteger{v=n}とし、引数nをその関係で検査する |
| [rv-c3-probes/e16.bnt](../rv-c3-probes/e16.bnt) | E0474@11:10–11:24 → 受理 | 第3.4節・第4.2節7。E_ConCall / Ty.LeQ.forget: mkのSomeのTをInteger{v=n}とする。戻るOptionの共変の位置でIntegerへ流せる |
| [rv-e-probes/p/q12.bnt](../rv-e-probes/p/q12.bnt) | E0474@16:14–16:28 → 受理 | 第3.4節・第4.2節7。E_ConCall / E_List / E_CallDirect: Okの型引数List[Pos]、リストの要素型Posを選び、1を検査する |
| [rv-e-probes/p/q13.bnt](../rv-e-probes/p/q13.bnt) | E0474@16:40–16:63 → 受理 | 第3.4節・第4.2節7。E_CallDirect / E_ConCall / E_List: wrapのA=Result[List[Pos],String]を先に選び、内側のOkと[1]も同じ位置の型で検査する |
| [rv-e-probes/p/q14.bnt](../rv-e-probes/p/q14.bnt) | E0474@16:48–16:62<br>E0474@16:64–16:78 → 受理 | 第3.4節・第4.2節7。E_List / E_ConCall: 外側の要素型Result[List[Pos],String]から内側のList[Pos]とPosを選び、1と2の両方を検査する |

#### 前回の19本のうち基準の拒否へ戻る2本

| 入力 | 基準 → 処置前 → 処置後 | 処置とLeanの規則 |
|---|---|---|
| [rv-e-probes/p/e19.bnt](../rv-e-probes/p/e19.bnt) | E0401@23:31–23:47 → 受理 → E0401@23:31–23:47 | F1。不変のReferenceの型引数へ行き先からMonthを採らず、出どころIntegerで決める。TypeArgsLe.invariant_consはReference[Integer]とReference[Month]を同じとしないので拒否する。LeanはT=Monthを明示し、3をMonthで検査すれば受理するが、今回の処置では不変の行き先からそのTを選ばない。基準の拒否に戻るだけである |
| [rv-e-probes/p/g10.bnt](../rv-e-probes/p/g10.bnt) | E0401@7:31–7:47 → 受理 → E0401@7:31–7:47 | F1。不変のReferenceの型引数へ行き先からMonthを採らず、出どころIntegerで決める。TypeArgsLe.invariant_consはReference[Integer]とReference[Month]を同じとしないので拒否する。LeanはT=Monthを明示し、3をMonthで検査すれば受理するが、今回の処置では不変の行き先からそのTを選ばない。基準の拒否に戻るだけである |

#### 前回の診断の変化105本を作り直した表

105本のうち94本には引き続き診断の差があり、11本はF1により基準と全文一致した。以下は105本を全て残した表である。処置前の表の位置・符号ではなく、この表を最終の結果とする。

| 入力 | 基準の符号と位置 → 処置後 | 規則と診断の対象 |
|---|---|---|
| [r10b.25/probes/c-t10r.bnt](../r10b.25/probes/c-t10r.bnt) | E0474@5:33–5:58 → E0474@5:45–5:47 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind n: Integer{v &#124; 0 < v} <- try wrap(x: -5) or return` |
| [r10b.25/probes/c-t11.bnt](../r10b.25/probes/c-t11.bnt) | E0474@2:33–2:60 → E0474@2:47–2:49 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind n: Integer{v &#124; 0 < v} <- try Result.Ok(-5) or return` |
| [r10b.25/probes/c-t12.bnt](../r10b.25/probes/c-t12.bnt) | E0474@2:33–2:133 → E0474@2:37–2:38 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind n: Integer{v &#124; 0 < v} <- try r &#124;> Result.mapError(r: _, f: lambda(error) return Integer.toString(error) end lambda) or return` |
| [r10b.25/probes/c-t16r.bnt](../r10b.25/probes/c-t16r.bnt) | E0474@3:10–3:22 → E0474@3:20–3:21 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(n)` |
| [r10b.25/probes/c2-d05r.bnt](../r10b.25/probes/c2-d05r.bnt) | E0474@2:10–2:22 → E0474@2:20–2:21 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(n)` |
| [r10b.25/probes/c2-run2.bnt](../r10b.25/probes/c2-run2.bnt) | E0474@7:11–7:24<br>E0474@11:11–11:28 → E0474@7:21–7:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`match f(Result.Ok(-3)) with` |
| [r10b.27/probes/c-q07.bnt](../r10b.27/probes/c-q07.bnt) | E0474@5:10–5:22 → E0474@5:20–5:21 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Wrap.Wrap(0)` |
| [r10b.28c/probes/c-h02.bnt](../r10b.28c/probes/c-h02.bnt) | E0474@5:33–5:39 → E0474@5:37–5:38 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- idT(0)` |
| [r10b.28c/probes/c-h05.bnt](../r10b.28c/probes/c-h05.bnt) | E0474@8:11–8:18 → E0474@8:15–8:17 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: idT(-5))` |
| [r10b.28c/probes/c-h08.bnt](../r10b.28c/probes/c-h08.bnt) | E0474@5:10–5:33 → E0474@5:24–5:25 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return first(xs: [1, 0], d: 3)` |
| [r10b.30/probes/c5-f03.bnt](../r10b.30/probes/c5-f03.bnt) | E0401@6:45–6:61 → 同じ | F1：負・不変の行き先を除き、基準と全文一致へ戻る |
| [r10b.30/probes/c5-f08.bnt](../r10b.30/probes/c5-f08.bnt) | E0474@5:11–5:30 → E0474@5:27–5:28 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(o: Option.Some([1, x]))` |
| [r10b.30/probes/c5-f09.bnt](../r10b.30/probes/c5-f09.bnt) | E0474@2:41–2:55 → E0474@2:53–2:54 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind r: Option[Integer{v &#124; 0 < v}] <- Option.Some(x)` |
| [r10b.30/probes/c5-f13.bnt](../r10b.30/probes/c5-f13.bnt) | E0474@2:10–2:19 → E0474@2:16–2:18 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return [n, ..ys]` |
| [r10b.31/probes/c-g01-rvd-r31run.bnt](../r10b.31/probes/c-g01-rvd-r31run.bnt) | E0480@4:6–4:35<br>E0401@15:44–15:67 → 同じ | F1：負・不変の行き先を除き、基準と全文一致へ戻る |
| [r10b.32/probes/c-h11-reference-run.bnt](../r10b.32/probes/c-h11-reference-run.bnt) | E0401@7:63–7:88 → 同じ | F1：負・不変の行き先を除き、基準と全文一致へ戻る |
| [r10b.32/probes/c-h12-generic-id.bnt](../r10b.32/probes/c-h12-generic-id.bnt) | E0474@11:53–11:63 → E0474@11:60–11:62 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind ys: List[Integer]{v &#124; 0 < List.length(v)} <- idT(x: xs)` |
| [rv-c-probes/e02.bnt](../rv-c-probes/e02.bnt) | E0474@29:33–29:42 → E0474@29:40–29:41 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- idT(x: 0)` |
| [rv-c-probes/e03.bnt](../rv-c-probes/e03.bnt) | E0474@29:33–29:39 → E0474@29:37–29:38 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- idT(0)` |
| [rv-c-probes/e04.bnt](../rv-c-probes/e04.bnt) | E0474@29:33–29:48 → E0474@29:46–29:47 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- two(a: 1, b: 0)` |
| [rv-c-probes/e05.bnt](../rv-c-probes/e05.bnt) | E0474@29:33–29:48 → E0474@29:40–29:41 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- two(b: 0, a: 1)` |
| [rv-c-probes/e06.bnt](../rv-c-probes/e06.bnt) | E0474@29:10–29:27 → E0474@29:23–29:26 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return two(a: 1, b: g())` |
| [rv-c-probes/e07.bnt](../rv-c-probes/e07.bnt) | E0474@29:41–29:55 → E0474@29:53–29:54 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Option[Integer{v &#124; 0 < v}] <- Option.Some(0)` |
| [rv-c-probes/e09.bnt](../rv-c-probes/e09.bnt) | E0474@29:33–29:50 → E0474@29:47–29:48 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- idT(x: idT(x: 0))` |
| [rv-c-probes/e10.bnt](../rv-c-probes/e10.bnt) | E0474@30:33–30:42 → E0474@30:40–30:41 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- idT(x: z)` |
| [rv-c-probes/e11.bnt](../rv-c-probes/e11.bnt) | E0474@29:33–29:41 → E0474@29:33–29:34 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- 0 &#124;> idT` |
| [rv-c-probes/e13.bnt](../rv-c-probes/e13.bnt) | E0474@29:33–29:50 → E0474@29:46–29:49 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- snd(a: 1, b: g())` |
| [rv-c-probes/e14.bnt](../rv-c-probes/e14.bnt) | E0474@29:10–29:27 → E0474@29:17–29:20 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return snd(b: g(), a: p)` |
| [rv-c-probes/e15.bnt](../rv-c-probes/e15.bnt) | E0474@29:39–29:87 → E0474@29:60–29:86 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: List[Integer{v &#124; 0 < v}] <- List.map(xs: [0], f: lambda(value) return value)` |
| [rv-c-probes/l04.bnt](../rv-c-probes/l04.bnt) | E0474@36:40–36:49 → E0474@36:46–36:48 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind ys: List[Integer{v &#124; 0 < v}] <- [1, ..xs]` |
| [rv-c-probes/l19.bnt](../rv-c-probes/l19.bnt) | E0474@36:47–36:50<br>E0474@36:52–36:55 → E0474@36:53–36:54 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind ys: List[List[Integer{v &#124; 0 < v}]] <- [[1], [0]]` |
| [rv-c-probes/l20.bnt](../rv-c-probes/l20.bnt) | E0474@36:47–36:50<br>E0474@36:52–36:55 → E0474@36:53–36:54 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind ys: List[List[Integer{v &#124; 0 < v}]] <- [[1], [x]]` |
| [rv-c-probes/l28.bnt](../rv-c-probes/l28.bnt) | E0474@36:41–36:55 → E0474@36:53–36:54 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind o: Option[Integer{v &#124; 0 < v}] <- Option.Some(x)` |
| [rv-c-probes/l29.bnt](../rv-c-probes/l29.bnt) | E0474@36:49–36:63<br>E0474@36:65–36:79 → E0474@36:77–36:78 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind ys: List[Option[Integer{v &#124; 0 < v}]] <- [Option.Some(1), Option.Some(0)]` |
| [rv-c-probes/w06.bnt](../rv-c-probes/w06.bnt) | E0474@29:33–29:48 → E0474@29:40–29:41 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- two(a: x, b: m)` |
| [rv-c-probes/w07.bnt](../rv-c-probes/w07.bnt) | E0474@29:33–29:48 → E0474@29:46–29:47 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- two(a: m, b: x)` |
| [rv-c-probes/w09.bnt](../rv-c-probes/w09.bnt) | E0474@29:33–29:66 → E0474@29:50–29:51 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- idT(x: if c then x else m end if)` |
| [rv-c-probes/w10.bnt](../rv-c-probes/w10.bnt) | E0474@29:39–29:53 → E0474@29:50–29:51 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: List[Integer{v &#124; 0 < v}] <- idT(x: [m, x])` |
| [rv-c-probes/w11.bnt](../rv-c-probes/w11.bnt) | E0474@29:33–29:62 → E0474@29:59–29:60 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- two(a: m, b: two(a: m, b: x))` |
| [rv-c-probes/w12.bnt](../rv-c-probes/w12.bnt) | E0474@29:41–29:63 → E0474@29:60–29:61 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Option[Integer{v &#124; 0 < v}] <- idT(x: Option.Some(x))` |
| [rv-c-probes/w15.bnt](../rv-c-probes/w15.bnt) | E0474@29:33–29:57 → E0474@29:40–29:56 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- idT(x: pick(a: m, b: x))` |
| [rv-c-probes/w19.bnt](../rv-c-probes/w19.bnt) | E0474@29:33–29:47 → E0474@29:33–29:34 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- 0 &#124;> two(b: 1)` |
| [rv-c-probes/w20.bnt](../rv-c-probes/w20.bnt) | E0474@29:33–29:54 → E0474@29:45–29:46 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- 1 &#124;> two(b: 0) &#124;> idT` |
| [rv-c-probes/z03.bnt](../rv-c-probes/z03.bnt) | E0401@5:45–5:61 → 同じ | F1：負・不変の行き先を除き、基準と全文一致へ戻る |
| [rv-c2-probes/n01.bnt](../rv-c2-probes/n01.bnt) | E0401@2:45–2:61 → 同じ | F1：負・不変の行き先を除き、基準と全文一致へ戻る |
| [rv-c2-probes/q06.bnt](../rv-c2-probes/q06.bnt) | E0474@11:41–11:69 → E0474@11:53–11:68 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind o: Option[Integer{v &#124; 0 < v}] <- Option.Some(1 &#124;> pick(b: 0))` |
| [rv-d-probes/c11b.bnt](../rv-d-probes/c11b.bnt) | E0474@5:15–5:29 → E0474@5:27–5:28 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return H.Mk(Option.Some(0))` |
| [rv-d-probes/p09.bnt](../rv-d-probes/p09.bnt) | E0474@11:11–11:24 → E0474@11:16–11:17 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: g(o: o, d: 1))` |
| [rv-d-probes/q03.bnt](../rv-d-probes/q03.bnt) | E0474@4:10–4:24 → E0474@4:22–4:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(n)` |
| [rv-d-probes/q04.bnt](../rv-d-probes/q04.bnt) | E0474@3:10–3:24 → E0474@3:22–3:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(n)` |
| [rv-d-probes/q05.bnt](../rv-d-probes/q05.bnt) | E0474@3:10–3:24 → E0474@3:22–3:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(n)` |
| [rv-d-probes/q06.bnt](../rv-d-probes/q06.bnt) | E0416@2:52–2:61<br>E0474@3:10–3:24 → E0416@2:52–2:61<br>E0474@3:22–3:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(n)` |
| [rv-d-probes/q07.bnt](../rv-d-probes/q07.bnt) | E0474@5:10–5:24 → E0474@5:22–5:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(m)` |
| [rv-d-probes/q08.bnt](../rv-d-probes/q08.bnt) | E0474@4:10–4:24 → E0474@4:22–4:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(n)` |
| [rv-d-probes/q09.bnt](../rv-d-probes/q09.bnt) | E0474@3:10–3:24 → E0474@3:22–3:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(n)` |
| [rv-d-probes/q10.bnt](../rv-d-probes/q10.bnt) | E0474@6:10–6:24 → E0474@6:22–6:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(n)` |
| [rv-d-probes/q11.bnt](../rv-d-probes/q11.bnt) | E0474@4:10–4:24 → E0474@4:22–4:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(n)` |
| [rv-d-probes/r06.bnt](../rv-d-probes/r06.bnt) | E0474@5:10–5:23 → E0474@5:21–5:22 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Box(value: 0)` |
| [rv-d-probes/r22.bnt](../rv-d-probes/r22.bnt) | E0474@7:36–7:55 → E0474@7:41–7:42 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind p: P[Integer{v &#124; 0 < v}] <- P(x: 0, n: 0, m: 1)` |
| [rv-d-probes/r25.bnt](../rv-d-probes/r25.bnt) | E0474@11:11–11:17 → E0474@11:15–11:16 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: P.x(q))` |
| [rv-d-probes/r31run.bnt](../rv-d-probes/r31run.bnt) | E0480@4:6–4:35<br>E0401@15:44–15:67 → 同じ | F1：負・不変の行き先を除き、基準と全文一致へ戻る |
| [rv-d-probes/y01.bnt](../rv-d-probes/y01.bnt) | E0442@2:13–2:28<br>E0474@3:10–3:22 → E0442@2:13–2:28 | F1〜F3の条件を満たす第3.4節の選択。構成子の成功型を選べた後も、tryの誤り型のE0442を残す。`bind n <- try r or return` |
| [rv-d-probes/y01b.bnt](../rv-d-probes/y01b.bnt) | E0442@2:13–2:18<br>E0474@3:10–3:22 → E0442@2:13–2:18 | F1〜F3の条件を満たす第3.4節の選択。構成子の成功型を選べた後も、tryの誤り型のE0442を残す。`bind n <- try r` |
| [rv-d-probes/y07.bnt](../rv-d-probes/y07.bnt) | E0474@3:10–3:22 → E0474@3:20–3:21 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(n)` |
| [rv-d-probes/y08.bnt](../rv-d-probes/y08.bnt) | E0474@4:10–4:22 → E0474@4:20–4:21 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(n)` |
| [rv-d-probes/y09.bnt](../rv-d-probes/y09.bnt) | E0474@6:10–6:22 → E0474@6:20–6:21 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(n)` |
| [rv-d-probes/y10.bnt](../rv-d-probes/y10.bnt) | E0474@3:10–3:22 → E0474@3:20–3:21 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(n)` |
| [rv-d-probes/y11.bnt](../rv-d-probes/y11.bnt) | E0474@5:17–5:25<br>E0474@6:10–6:22 → E0474@5:17–5:25<br>E0474@6:20–6:21 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(n)` |
| [rv-d-probes/y12.bnt](../rv-d-probes/y12.bnt) | E0474@3:10–3:24 → E0474@3:22–3:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(n)` |
| [rv-d-probes/y13.bnt](../rv-d-probes/y13.bnt) | E0474@2:10–2:26 → E0474@2:20–2:25 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(try r)` |
| [rv-d-probes/y14.bnt](../rv-d-probes/y14.bnt) | E0474@3:10–3:36 → E0474@3:20–3:35 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(List.length(xs))` |
| [rv-d-probes/y15.bnt](../rv-d-probes/y15.bnt) | E0474@4:10–4:23 → E0474@4:20–4:22 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(xs)` |
| [rv-d-probes/y16.bnt](../rv-d-probes/y16.bnt) | E0474@5:10–5:22 → E0474@5:20–5:21 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(k)` |
| [rv-d-probes/y19.bnt](../rv-d-probes/y19.bnt) | E0474@3:10–3:35 → E0474@3:32–3:33 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(Option.Some(n))` |
| [rv-d-probes/y20.bnt](../rv-d-probes/y20.bnt) | E0474@3:10–3:26 → E0474@3:20–3:25 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(n + 1)` |
| [rv-d-probes/y21.bnt](../rv-d-probes/y21.bnt) | E0474@3:10–3:26 → E0474@3:20–3:25 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(n - 1)` |
| [rv-d2-probes/d01.bnt](../rv-d2-probes/d01.bnt) | E0474@4:10–4:24 → E0474@4:22–4:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(b)` |
| [rv-d2-probes/d05.bnt](../rv-d2-probes/d05.bnt) | E0474@2:10–2:35 → E0474@2:32–2:33 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(Option.Some(n))` |
| [rv-d2-probes/d06.bnt](../rv-d2-probes/d06.bnt) | E0474@2:10–2:20 → E0474@2:18–2:19 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Pair(m, n)` |
| [rv-d2-probes/d08.bnt](../rv-d2-probes/d08.bnt) | E0474@3:10–3:24 → E0474@3:22–3:23 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(n)` |
| [rv-d2-probes/d09.bnt](../rv-d2-probes/d09.bnt) | E0474@2:10–2:61 → E0474@2:22–2:60 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(lambda(x: Integer) return n end lambda)` |
| [rv-d2-probes/d11.bnt](../rv-d2-probes/d11.bnt) | E0474@2:41–2:55 → E0474@2:53–2:54 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind r: Option[Integer{v &#124; 0 < v}] <- Option.Some(n)` |
| [rv-d2-probes/d13.bnt](../rv-d2-probes/d13.bnt) | E0474@3:12–3:26 → E0474@3:24–3:25 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Option.Some(x)` |
| [rv-d2-probes/d14.bnt](../rv-d2-probes/d14.bnt) | E0474@5:10–5:17 → E0474@5:15–5:16 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return g(x: n)` |
| [rv-d2-probes/d15.bnt](../rv-d2-probes/d15.bnt) | E0474@5:10–5:20 → E0474@5:18–5:19 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Box.Box(n)` |
| [rv-d2-probes/h09.bnt](../rv-d2-probes/h09.bnt) | E0401@5:78–5:95 → 同じ | F1：負・不変の行き先を除き、基準と全文一致へ戻る |
| [rv-e-probes/p/a01.bnt](../rv-e-probes/p/a01.bnt) | E0474@12:33–12:51 → E0474@12:41–12:43<br>E0474@12:48–12:50 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- pick(a: -5, b: -6)` |
| [rv-e-probes/p/a02.bnt](../rv-e-probes/p/a02.bnt) | E0474@12:11–12:29 → E0474@12:19–12:21<br>E0474@12:26–12:28 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: pick(a: -5, b: -6))` |
| [rv-e-probes/p/a03.bnt](../rv-e-probes/p/a03.bnt) | E0474@12:10–12:28 → E0474@12:18–12:20<br>E0474@12:25–12:27 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return pick(a: -5, b: -6)` |
| [rv-e-probes/p/a07.bnt](../rv-e-probes/p/a07.bnt) | E0474@12:41–12:59<br>E0454@13:44–13:67 → E0474@12:49–12:51<br>E0474@12:56–12:58<br>E0454@13:44–13:67 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: List.fold(xs: xs, initial: 1, f: lambda(acc, v) return v))` |
| [rv-e-probes/p/a08.bnt](../rv-e-probes/p/a08.bnt) | E0474@12:41–12:72 → E0474@12:61–12:63<br>E0474@12:68–12:70 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind o: Option[Integer{v &#124; 0 < v}] <- Option.Some(pick(a: -5, b: -6))` |
| [rv-e-probes/p/a09.bnt](../rv-e-probes/p/a09.bnt) | E0474@15:40–15:49 → E0474@15:46–15:48 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind xs: List[Integer{v &#124; 0 < v}] <- mk(a: -5)` |
| [rv-e-probes/p/a10.bnt](../rv-e-probes/p/a10.bnt) | E0401@12:44–12:77 → 同じ | F1：負・不変の行き先を除き、基準と全文一致へ戻る |
| [rv-e-probes/p/a11.bnt](../rv-e-probes/p/a11.bnt) | E0474@12:33–12:55 → E0474@12:45–12:47 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; 0 < v} <- idT(pick(a: -5, b: 1))` |
| [rv-e-probes/p/e17.bnt](../rv-e-probes/p/e17.bnt) | E0474@30:12–30:32 → E0474@30:29–30:31 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`month(n: first(xs: ms, d: 13))` |
| [rv-e-probes/p/j01.bnt](../rv-e-probes/p/j01.bnt) | E0401@16:30–16:46 → 同じ | F1：負・不変の行き先を除き、基準と全文一致へ戻る |
| [rv-e-probes/p/j02.bnt](../rv-e-probes/p/j02.bnt) | E0401@16:30–16:46 → 同じ | F1：負・不変の行き先を除き、基準と全文一致へ戻る |
| [rv-e-probes/p/j06.bnt](../rv-e-probes/p/j06.bnt) | E0401@16:30–16:46 → 同じ | F1：負・不変の行き先を除き、基準と全文一致へ戻る |
| [rv-e-probes/p/l03.bnt](../rv-e-probes/p/l03.bnt) | E0474@18:49–18:64 → E0474@18:61–18:63 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind xs: List[Option[Integer{v &#124; 0 < v}]] <- [Option.Some(-3)]` |
| [rv-e-probes/p/l06.bnt](../rv-e-probes/p/l06.bnt) | E0474@21:43–21:45<br>E0474@22:43–22:61<br>E0474@24:33–24:41 → E0474@21:43–21:45<br>E0474@22:44–22:54<br>E0474@24:33–24:41 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`case [b, ..rest] -> need(n: Box.x(b))` |
| [rv-e-probes/p/q02.bnt](../rv-e-probes/p/q02.bnt) | E0474@16:40–16:64 → E0474@16:59–16:61 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind r: Result[List[Pos], String] <- wrap(x: Result.Ok([-1]))` |
| [rv-e-probes/p/q04.bnt](../rv-e-probes/p/q04.bnt) | E0474@16:14–16:29 → E0474@16:25–16:27 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`firstOk(r: Result.Ok([-1]))` |
| [rv-e-probes/p/q05.bnt](../rv-e-probes/p/q05.bnt) | E0474@17:14–17:32 → E0474@17:28–17:30 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`firstOk(r: Result.Ok([n, -1]))` |
| [rv-e-probes/p/q06.bnt](../rv-e-probes/p/q06.bnt) | E0474@17:14–17:27 → E0474@17:24–17:26 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`firstOk(r: Result.Ok(xs))` |
| [rv-e-probes/p/q09.bnt](../rv-e-probes/p/q09.bnt) | E0474@16:48–16:62<br>E0474@16:64–16:79 → E0474@16:75–16:77 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind rs: List[Result[List[Pos], String]] <- [Result.Ok([1]), Result.Ok([-1])]` |

#### 追加182本のうち診断だけが変わる56本

追加182本では受理へ移る8本のほかに、次の56本に診断の差がある。残り118本は基準と全文一致する。c01〜c01fの5本の受理、d01・d02の拒否、r04のE0474も全文一致する側に含まれる。

| 入力 | 基準の符号と位置 → 処置後 | 規則と診断の対象 |
|---|---|---|
| [r10b.38c5/probes/a10.bnt](../r10b.38c5/probes/a10.bnt) | E0474@16:10–16:22 → E0474@16:20–16:21 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(y)` |
| [r10b.38c5/probes/a11.bnt](../r10b.38c5/probes/a11.bnt) | E0474@13:10–13:22 → E0474@13:20–13:21 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return Result.Ok(y)` |
| [r10b.38c5/probes/a12.bnt](../r10b.38c5/probes/a12.bnt) | E0474@13:11–13:12<br>E0474@14:10–14:22 → E0474@13:11–13:12 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: y)` |
| [r10b.38c5/probes/a15.bnt](../r10b.38c5/probes/a15.bnt) | E0474@13:18–13:27 → E0474@13:25–13:26 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind z: Pos <- idT(x: y)` |
| [r10b.38c5/probes/a20.bnt](../r10b.38c5/probes/a20.bnt) | E0474@12:25–12:77 → E0474@12:46–12:76 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind ys: List[Pos] <- List.map(xs: [1], f: lambda(value) return value - 5)` |
| [r10b.38c5/probes/a21.bnt](../r10b.38c5/probes/a21.bnt) | E0474@12:25–12:69 → E0474@12:46–12:68 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind ys: List[Pos] <- List.map(xs: [1], f: lambda(value) return 0)` |
| [r10b.38c5/probes/a22.bnt](../r10b.38c5/probes/a22.bnt) | E0474@12:25–12:73 → E0474@12:46–12:72 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind ys: List[Pos] <- List.map(xs: [1], f: lambda(value) return value)` |
| [r10b.38c5/probes/a23.bnt](../r10b.38c5/probes/a23.bnt) | E0474@12:25–12:69 → E0474@12:46–12:68 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind ys: List[Pos] <- List.map(xs: [x], f: lambda(value) return 1)` |
| [r10b.38c5/probes/b07.bnt](../r10b.38c5/probes/b07.bnt) | E0474@12:19–15:13 → E0474@14:6–14:7 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`[k]` |
| [r10b.38c5/probes/b09.bnt](../r10b.38c5/probes/b09.bnt) | E0474@12:19–12:74 → E0474@12:43–12:73 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`takeL(n: m, xs: List.map(xs: [1, 2], f: lambda(value) return m - value))` |
| [r10b.38c5/probes/b10.bnt](../r10b.38c5/probes/b10.bnt) | E0474@12:19–12:74 → E0474@12:43–12:73 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`takeL(n: m, xs: List.map(xs: [0, 2], f: lambda(value) return m - value))` |
| [r10b.38c5/probes/d07.bnt](../r10b.38c5/probes/d07.bnt) | E0474@17:18–17:43 → E0474@17:39–17:40 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind x: Pos <- idT(x: idT(x: idT(x: 0)))` |
| [r10b.38c5/probes/e01.bnt](../r10b.38c5/probes/e01.bnt) | E0474@12:57–12:87 → E0474@12:64–12:86 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind h: function(a: Integer) -> Integer{v &#124; v < a} <- idT(x: lambda(a) return a - 1)` |
| [r10b.38c5/probes/e03.bnt](../r10b.38c5/probes/e03.bnt) | E0474@12:57–12:66 → E0474@12:64–12:65 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind h: function(a: Integer) -> Integer{v &#124; v < a} <- idT(x: g)` |
| [r10b.38c5/probes/e06.bnt](../r10b.38c5/probes/e06.bnt) | E0474@15:15–15:59 → E0474@15:28–15:58 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`lt(a: m, b: app(x: m, f: lambda(value) return value + 1))` |
| [r10b.38c5/probes/e07.bnt](../r10b.38c5/probes/e07.bnt) | E0474@15:15–15:55 → E0474@15:28–15:54 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`lt(a: m, b: app(x: m, f: lambda(value) return value))` |
| [r10b.38c5/probes/e08.bnt](../r10b.38c5/probes/e08.bnt) | E0474@18:15–18:32 → E0474@18:28–18:31 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`lt(a: m, b: app(x: m, f: inc))` |
| [r10b.38c5/probes/e09.bnt](../r10b.38c5/probes/e09.bnt) | E0474@18:15–18:33 → E0474@18:28–18:32 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`lt(a: m, b: app(x: m, f: same))` |
| [r10b.38c5/probes/e10.bnt](../r10b.38c5/probes/e10.bnt) | E0474@12:40–12:92 → E0474@12:61–12:91 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind ys: List[Integer{v &#124; m < v}] <- List.map(xs: [m], f: lambda(value) return value + 1)` |
| [r10b.38c5/probes/e11.bnt](../r10b.38c5/probes/e11.bnt) | E0474@12:40–12:65<br>E0454@12:61–12:64 → E0454@12:61–12:64 | 第3.4節の型引数の選択により二次のE0474が消え、関数の引数名のE0454は残る。List.mapのvalueとlambdaのxが不一致である |
| [r10b.38c5/probes/e12.bnt](../r10b.38c5/probes/e12.bnt) | E0474@12:40–12:65<br>E0454@12:61–12:64 → E0454@12:61–12:64 | 第3.4節の型引数の選択により二次のE0474が消え、関数の引数名のE0454は残る。List.mapのvalueとlambdaのxが不一致である |
| [r10b.38c5/probes/e18.bnt](../r10b.38c5/probes/e18.bnt) | E0474@15:18–15:83 → E0474@15:45–15:82 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind s: Pos <- fold2(xs: [0], init: 1, f: lambda(acc, value) return acc + value)` |
| [r10b.38c5/probes/e19.bnt](../r10b.38c5/probes/e19.bnt) | E0474@15:18–15:75 → E0474@15:45–15:74 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind s: Pos <- fold2(xs: [0], init: 1, f: lambda(acc, value) return acc)` |
| [r10b.38c5/probes/g07.bnt](../r10b.38c5/probes/g07.bnt) | E0474@9:11–9:19 → E0474@9:11–9:12 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: 0 &#124;> idT)` |
| [r10b.38c5/probes/g10.bnt](../r10b.38c5/probes/g10.bnt) | E0474@12:11–12:28 → E0474@12:24–12:27 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: app(x: 5, f: idT))` |
| [r10b.38c5/probes/g11.bnt](../r10b.38c5/probes/g11.bnt) | E0474@12:11–12:48 → E0474@12:24–12:47 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: app(x: 5, f: lambda(x) return x - 10))` |
| [r10b.38c5/probes/g12.bnt](../r10b.38c5/probes/g12.bnt) | E0474@15:11–15:28 → E0474@15:24–15:27 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: app(x: 5, f: dec))` |
| [r10b.38c5/probes/l01.bnt](../r10b.38c5/probes/l01.bnt) | E0474@17:13–17:22 → E0474@17:19–17:21 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`needL(xs: [1, ..ys])` |
| [r10b.38c5/probes/l03.bnt](../r10b.38c5/probes/l03.bnt) | E0474@17:13–17:22 → E0474@17:14–17:15 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`needL(xs: [0, ..ys])` |
| [r10b.38c5/probes/l09.bnt](../r10b.38c5/probes/l09.bnt) | E0474@17:19–17:32 → E0474@17:29–17:31 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`takeL(n: m, xs: [m - 1, ..ys])` |
| [r10b.38c5/probes/l11.bnt](../r10b.38c5/probes/l11.bnt) | E0474@17:19–17:30 → E0474@17:27–17:28 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`takeL(n: m, xs: idT(x: [m]))` |
| [r10b.38c5/probes/l15.bnt](../r10b.38c5/probes/l15.bnt) | E0474@20:13–20:33 → E0474@20:23–20:24 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`needL(xs: pairF(a: [0], b: ps))` |
| [r10b.38c5/probes/l17.bnt](../r10b.38c5/probes/l17.bnt) | E0474@17:27–17:36 → E0474@17:34–17:35 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`takeL(n: m, xs: [m - 1, idT(x: m)])` |
| [r10b.38c5/probes/l19.bnt](../r10b.38c5/probes/l19.bnt) | E0474@17:19–17:67 → E0474@17:40–17:66 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`takeL(n: m, xs: List.map(xs: [1], f: lambda(value) return m - 1))` |
| [r10b.38c5/probes/n02.bnt](../r10b.38c5/probes/n02.bnt) | E0474@25:20–25:30 → E0474@25:27–25:29 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind m: Month <- idT(x: 13)` |
| [r10b.38c5/probes/n03.bnt](../r10b.38c5/probes/n03.bnt) | E0601@25:9–25:10<br>E0474@42:15–42:38 → E0601@25:9–25:10<br>E0474@42:34–42:36 | 第3.4節の選択でE0474はidTへ渡す13の位置へ移る。別の関数の網羅性のE0601は変わらない |
| [r10b.38c5/probes/p03.bnt](../r10b.38c5/probes/p03.bnt) | E0474@19:11–19:33 → E0474@19:30–19:31 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: Box.value(mkBox(x: 0)))` |
| [r10b.38c5/probes/p05.bnt](../r10b.38c5/probes/p05.bnt) | E0474@16:11–16:35 → E0474@16:32–16:33 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: Box.value(Box(value: 0)))` |
| [r10b.38c5/probes/p06.bnt](../r10b.38c5/probes/p06.bnt) | E0474@16:23–16:36 → E0474@16:34–16:35 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind b: Box[Pos] <- Box(value: 0)` |
| [r10b.38c5/probes/p07b.bnt](../r10b.38c5/probes/p07b.bnt) | E0474@16:23–16:36<br>E0474@17:23–17:41 → E0474@17:39–17:40 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind c: Box[Pos] <- Box(..b, value: 0)` |
| [r10b.38c5/probes/p07c.bnt](../r10b.38c5/probes/p07c.bnt) | E0474@16:23–16:41 → E0474@16:29–16:30 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind c: Box[Pos] <- Box(..b, value: 3)` |
| [r10b.38c5/probes/p07d.bnt](../r10b.38c5/probes/p07d.bnt) | E0474@16:23–16:49 → E0474@16:47–16:48 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind c: Box[Pos] <- Box(..idT(x: b), value: 0)` |
| [r10b.38c5/probes/p08.bnt](../r10b.38c5/probes/p08.bnt) | E0474@18:29–18:38 → E0474@18:36–18:37 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`ListBuilder.append(value: idT(x: 0), builder: xs)` |
| [r10b.38c5/probes/p11.bnt](../r10b.38c5/probes/p11.bnt) | E0474@10:11–10:20 → E0474@10:18–10:19 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`need(n: idT(x: 0))` |
| [r10b.38c5/probes/r13.bnt](../r10b.38c5/probes/r13.bnt) | E0401@9:37–9:53 → E0401@9:36–9:72 | F1〜F3の条件を満たす第3.4節の選択。正の位置だけを選んだ後も残る、不変の型の比較で拒否する。`bind rs: List[Reference[Pos]] <- [Reference.new(3), Reference.new(4)]` |
| [r10b.38c5/probes/r14.bnt](../r10b.38c5/probes/r14.bnt) | E0401@9:37–9:53 → E0401@9:36–9:72 | F1〜F3の条件を満たす第3.4節の選択。正の位置だけを選んだ後も残る、不変の型の比較で拒否する。`bind rs: List[Reference[Pos]] <- [Reference.new(3), Reference.new(0)]` |
| [r10b.38c5/probes/r15.bnt](../r10b.38c5/probes/r15.bnt) | E0401@9:37–9:53 → E0401@9:36–9:58 | F1〜F3の条件を満たす第3.4節の選択。正の位置だけを選んだ後も残る、不変の型の比較で拒否する。`bind rs: List[Reference[Pos]] <- [Reference.new(3), r0]` |
| [r10b.38c5/probes/s01.bnt](../r10b.38c5/probes/s01.bnt) | E0474@17:15–17:42 → E0474@17:36–17:41 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`lt(a: m, b: inner2(a: m - 10, x: m - 5))` |
| [r10b.38c5/probes/s03.bnt](../r10b.38c5/probes/s03.bnt) | E0474@17:15–17:31 → E0474@17:25–17:30 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`lt(a: m, b: inner1(a: m - 5))` |
| [r10b.38c5/probes/s05.bnt](../r10b.38c5/probes/s05.bnt) | E0474@17:19–17:46 → E0474@17:39–17:44 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`takeL(n: m, xs: inL(n: m + 10, xs: [m + 5]))` |
| [r10b.38c5/probes/s07.bnt](../r10b.38c5/probes/s07.bnt) | E0474@17:19–17:55 → E0474@17:47–17:52 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`takeL(n: m, xs: inL(n: m + 10, xs: idT2(x: [m + 5])))` |
| [r10b.38c5/probes/s08.bnt](../r10b.38c5/probes/s08.bnt) | E0474@17:15–17:64 → E0474@17:57–17:62 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`lt(a: m, b: inner2(a: m - 10, x: inner2(a: m - 20, x: m - 5)))` |
| [r10b.38c5/probes/s09.bnt](../r10b.38c5/probes/s09.bnt) | E0474@17:33–17:60 → E0474@17:54–17:59 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`bind y: Integer{v &#124; m < v} <- inner2(a: m - 10, x: m - 5)` |
| [r10b.38c5/probes/s10.bnt](../r10b.38c5/probes/s10.bnt) | E0474@17:10–17:37 → E0474@17:31–17:36 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return inner2(a: a - 10, x: a - 5)` |
| [r10b.38c5/probes/s11.bnt](../r10b.38c5/probes/s11.bnt) | E0474@17:10–17:26 → E0474@17:20–17:25 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`return inner1(a: a - 5)` |
| [r10b.38c5/probes/s12.bnt](../r10b.38c5/probes/s12.bnt) | E0474@17:15–17:41 → E0474@17:25–17:30 | F1〜F3の条件を満たす第3.4節の選択。正の位置で層が揃う型引数・要素型を選び、入力の義務で拒否する。`lt(a: m, b: inner1(a: m - 5) &#124;> inner1)` |

### 処置後の局所の検査

全て `<repo>` の根で実行した。依存は取得済みのものを使い、cargoに `--offline` を付けた。

| コマンド | 終了状態と出力の行 |
|---|---|
| `cargo build --offline -p benitoite --all-targets` | 終了0、`Finished `dev` profile [unoptimized + debuginfo] target(s) in 10.25s` |
| `cargo clippy --offline -p benitoite --all-targets -- -D warnings` | 終了0、`Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.51s` |
| `cargo fmt --all -- --check` | 終了0、`出力なし` |
| `cargo build --offline --release -p benitoite --bin benitoite` | 終了0、`Finished `release` profile [optimized] target(s) in 58.17s` |

途中の `cargo test --offline -p benitoite --lib typeck::` も520件成功・失敗0件である。最初のclippyは新しい極性の条件の二つのifの書き方（collapsible_if）で失敗し、同じ条件をlet-chainに直した。上の最終のclippyとfmtは終了0である。

lib全件は、前回と同じ既知のソケット6件だけを除外して実行した。

```sh
cargo test --offline -p benitoite --lib -- \
  --skip runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once \
  --skip runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit \
  --skip runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write \
  --skip runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry \
  --skip runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes \
  --skip runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

```text
test result: ok. 1935 passed; 0 failed; 33 ignored; 0 measured; 6 filtered out; finished in 107.98s
```

13の統合ターゲットは次の一つのコマンドで実行した。既知のgoldenの失敗で後続を止めないため、`--no-fail-fast` を付けた。

```sh
cargo test --offline -p benitoite --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs --test call_allocations --test refinement_domains --test skill_docs --no-fail-fast -- --nocapture
```

| ターゲット | 出力の行 |
|---|---|
| `call_allocations` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 29.71s` |
| `checked_args` | `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.50s` |
| `coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 3.24s` |
| `declarations` | `test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 23.69s` |
| `desugar_export` | `test result: ok. 57 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 22.07s` |
| `golden` | `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 82.77s` |
| `named_arguments` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.85s` |
| `random_programs` | `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 53.66s` |
| `refinement_domains` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.92s` |
| `scope_annotations` | `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.68s` |
| `scoped_calls` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.94s` |
| `skill_docs` | `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s` |
| `vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.92s` |

goldenは842入力を全て実行し、失敗は前回と同じnetworkの10入力だけだった。全てソケット操作の `Operation not permitted (os error 1)` による。残り832入力と `testdata_components_match_their_text` は成功した。13ターゲット全体の終了101はgoldenのこの失敗によるもので、ほかの12ターゲットは成功した。

ランダム差分試験は今回、300入力・不一致0件・53.658560167秒で時間上限も満たした。処置前の前回のような再実行は不要だった。受理へ移った25本はrunでも全て終了0で、出力は前回と同じc2-run1の3/eとq12・q13のneed got 1だけであり、ほかは空だった。前回受理へ移ったe19のm3は、今回は基準の拒否へ戻ったためこのrunの集合に含めない。

### 処置後の完全名による追加の確認

段2の重点表も完全名で実行した。

```sh
cargo test --offline -p benitoite --lib -- --exact typeck::tests::refine_check::layers_follow_sources_after_cores
```

```text
test typeck::tests::refine_check::layers_follow_sources_after_cores ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 3.49s
```

スタックの10件は、次のコマンドを完全名ごとに実行した。

```sh
cargo test --offline --release -p benitoite --lib -- --exact <完全名> --include-ignored
```

| 完全名 | 出力の行 |
|---|---|
| `pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 0.02s` |
| `pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 0.93s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_branches` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 0.25s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 0.05s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_operators` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 0.25s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_records` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 3.01s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 3.97s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_recursive_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 0.22s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 14.25s` |
| `pipeline::tests::stages_fit_the_measured_stack_through_nested_lists` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1973 filtered out; finished in 14.36s` |

確保の3件も、次を完全名ごとに実行した。

```sh
cargo test --offline -p benitoite --test call_allocations -- --exact <完全名> --nocapture
```

| 完全名 | 出力の行 |
|---|---|
| `ordinary_calls_and_returns_allocate_only_for_capacity_growth` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.55s`<br>`fib(18): 59 allocations; fib(22): 59 allocations` |
| `long_constant_chain_has_bounded_check_allocations` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 10.08s`<br>`20000 constants: 10.080390041s, 479637567 allocated bytes` |
| `repeated_constant_diagnostics_share_bounded_origin_work` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 1.43s`<br>`5000 constants, 1000 diagnostics: 1.426344625s, 253711548 allocated bytes` |

| 入力 | 基準f3efc0c83 | 処置前 | 処置後 |
|---|---:|---:|---:|
| 20,000定数 | 479,637,567バイト | 479,637,567バイト | 479,637,567バイト |
| 5,000定数・1,000診断 | 253,711,548バイト | 253,711,548バイト | 253,711,548バイト |

### 処置後の反例の台本

```sh
bash docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/sweep/run.sh <repo>/target/debug/benitoite
```

```text
column=now
misses=0
```

expected.tsvに載る入力の受理・拒否・先頭の符号は引き続き変わらない。nowとnow_diagnosticの変更は0行である。

### 処置後の性能6入力

前回と同じ入力・releaseの構成で、基準→処置後を交互に各7回測った。全版・全入力を一度起動して出力を照合した後に測定を始め、ほかのビルド・検査と重ねていない。測定の方法と入力の生成元は前節と同じである。

| 入力 | 基準の中央値ms | 処置後の中央値ms | 比 |
|---|---:|---:|---:|
| `functions-args-1000-0` | 30.105 | 29.592 | 0.9829 |
| `interval-flow-256` | 18.940 | 19.040 | 1.0053 |
| `higher-0-300` | 33.103 | 33.238 | 1.0041 |
| `classes-300` | 45.516 | 45.080 | 0.9904 |
| `interval-http-256` | 42.205 | 42.292 | 1.0021 |
| `interval-range-256` | 47.041 | 47.247 | 1.0044 |

6入力とも10%を超える遅れは無い。小さな差を改善とは判断しない。追加の性能の対策は不要だった。対象になる類が無い本体では流れの極性の走査へ入らないが、関門の条件を変えたわけではない。第二相そのもののL6の関門と、段4の自明な義務の省略も維持した。

| 入力 | 基準の7標本ms | 処置後の7標本ms |
|---|---|---|
| `functions-args-1000-0` | 30.531, 30.437, 30.552, 30.105, 29.558, 29.299, 30.034 | 30.007, 31.315, 29.508, 29.346, 29.485, 29.592, 30.272 |
| `interval-flow-256` | 18.932, 18.940, 19.209, 18.944, 18.851, 18.785, 19.101 | 19.180, 19.040, 19.220, 19.145, 19.022, 18.728, 18.899 |
| `higher-0-300` | 33.206, 32.657, 33.166, 32.909, 33.563, 33.103, 32.989 | 33.268, 32.896, 33.240, 33.001, 33.227, 33.487, 33.238 |
| `classes-300` | 45.429, 45.634, 45.783, 45.516, 46.792, 45.131, 45.435 | 45.990, 45.340, 44.595, 44.383, 45.080, 45.215, 44.352 |
| `interval-http-256` | 42.341, 41.610, 42.205, 41.599, 42.453, 43.405, 41.976 | 41.877, 42.388, 42.775, 42.354, 42.096, 42.093, 42.292 |
| `interval-range-256` | 46.972, 47.200, 47.150, 46.929, 47.041, 47.083, 47.001 | 46.970, 47.438, 46.903, 47.300, 47.279, 47.170, 47.247 |

実行ファイルのSHA-256は基準 `9c7f33eee454021e1b26e0b9d4e36b4e1fa1e2f1d359b523f0fbfc90fda34f64`、処置後 `f42f54012f0b08fab8e2bc8cccb2f6f6da121af74480008ffe026ed522ea4afe` である。入力6本のパスとSHA-256は前節と同じである。

### 処置後のgrepと申し送り

```sh
git diff f3efc0c83d32e3134eb053ab5c2dc6c1f7fa1720 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

該当0行、grepの終了1（出力なし）である。`Class::conflict` の欄と代入も0件である。固定署名・組み込みの表・Lean・SolverとBodyの欄・上限は変更していない。義務の除去、判定結果の格上げ、含意による層の選択は加えていない。

F1〜F4と追加の完了条件はこの担当で済んだ。作成時の関門の誤った見立てをF4で訂正し、試験を実際の条件へ合わせた。計画からの補足は、F2の衝突で元の出どころの依存関係を作り直すため、第二相の仮の計算を繰り返す点である。除く類は増えるだけで、固定の型と全ての流れの義務は保ち、最終の選択だけを後段へ渡す。

処置前からの追加の変更はlayers.rsとrefine_check.rsと本ファイルだけである。基準からの合計の差分は、本番が+333/−226行、試験が+178/−3行である。レビューの入力182本とレビュー文書は取りまとめが用意したものを読み、編集していない。全ての個別のコマンドは20分以内で終わった。gitの書き込み操作は行っていない。

Opusのレビュー一回は取りまとめが実施済みであり、再レビューは依頼していない。依頼と処置の判断に従い、取り込み前の探りと検査による処置の確認、sandboxの外のwork、受け入れは取りまとめが行う。

### 処置後の生の記録の大きさとSHA-256

大きい生の全文は次の大きさとハッシュを残す。入力は既存の探りと追加182本、試験内の文字列、既存の性能の入力であり、コマンド・出力の要点・全入力の差の表は本文へ写した。

| ファイル名 | バイト数 | SHA-256 |
|---|---:|---|
| `r10b38c5-p3-base-capture.json` | 3166635 | `ea215c299df77eec1436b746572dc20ec901ab1e8bfc05939e2e5861acd6eaa4` |
| `r10b38c5-p3-base-capture.log` | 55 | `140bcc4e9b483dd46400c024e24ee874f9f823ce4bd497695b6bcfae864f9a6e` |
| `r10b38c5-p3-before-focused.json` | 3458 | `4dd383980b16ed770b080614533f704e8980838f1445a6c60c4a3071f9bf3ffe` |
| `r10b38c5-p3-before-no-layer.json` | 1282 | `6dd6b79e7f5296f0f6381b94d0244be43a8887d4fd1701d49570a30574631aad` |
| `r10b38c5-p3-build-final.log` | 237 | `5fae3dc02f7a4cdc9002e859c12ad1b855c0cdd7e58197cad4d49fca5c807125` |
| `r10b38c5-p3-build-verified.log` | 237 | `472df1b51da966750efe5c7311ff51bc120d256175952bc794c3259c4de8192c` |
| `r10b38c5-p3-build.log` | 237 | `1526af5084911a8e9e60262cf990f54e51000df6cbfbcf54e7885ebbf332ebd8` |
| `r10b38c5-p3-clippy-final.log` | 236 | `2efe12440c66d29fe9c0590067d3fa5cea2f5bf99acfef943feb65fe3451d025` |
| `r10b38c5-p3-clippy.log` | 2220 | `1eb2d230d5b29ef2ef971bcbff20f7a0324e241ef1cf1f41e7ed394c2c3255f6` |
| `r10b38c5-p3-current-capture.json` | 3152942 | `675b7cd63f43b32e8daa141bdac8c79a46602b39973fea99b46dcbedbcf6d77e` |
| `r10b38c5-p3-current-capture.log` | 55 | `46bfb05b10b574639918a89bc88c5c1e6e53a3fc44606c5ef55bdad3722fdf13` |
| `r10b38c5-p3-destination-final.log` | 505 | `2c6188f315bcc9685ba68dd4a5851fde997de7dbdd88098fa67895a22226aba9` |
| `r10b38c5-p3-destination-initial.log` | 505 | `3567872ed1ea766d348acbf07c9d331c856d098f5c079fdb6a4efbaf3b01b5dc` |
| `r10b38c5-p3-destination.log` | 504 | `03b8e3814597db2bae76cd12349cb0e7d12ef94caad5745f3e8989fadb1da87f` |
| `r10b38c5-p3-differences.json` | 200877 | `4851ea88c906b262bb378782cf8a4f807c54c39c65fc578e5faeceab457271fe` |
| `r10b38c5-p3-exact-layers.log` | 398 | `cab16fda2241678a441f885632ab66bc0992accadece0a41ef0cc9fd24ac8d55` |
| `r10b38c5-p3-exact-long_constant_chain_has_bounded_check_allocations.log` | 399 | `f127b75186fb3ba2a277a7886d66c6d41b75d075ac655127e3d1084e36c151c9` |
| `r10b38c5-p3-exact-ordinary_calls_and_returns_allocate_only_for_capacity_growth.log` | 400 | `a85eafea0068cde23703b2eb6c908c78d537f73fd7f3c02dbd46156869ff43fd` |
| `r10b38c5-p3-exact-repeated_constant_diagnostics_share_bounded_origin_work.log` | 420 | `359a967d59a68b020bbfece0fb651f8a55d112c62faacc9aa66175de844644b3` |
| `r10b38c5-p3-exact-results.json` | 1322 | `9d3f198f832013a915b448fd059b13ad8238d06a3aaceb7fcee4fb7d79fb1305` |
| `r10b38c5-p3-final-capture.json` | 3152942 | `675b7cd63f43b32e8daa141bdac8c79a46602b39973fea99b46dcbedbcf6d77e` |
| `r10b38c5-p3-final-capture.log` | 61 | `567d5e4560cb637923a56a65f1cf85e671237087d71ae57a05676d649ae41b2c` |
| `r10b38c5-p3-fmt.log` | 78 | `d2993bc68ad9a63f711c8f5473155e2ba00fdcd461220cc3849185f2f9ad93e6` |
| `r10b38c5-p3-integrations.log` | 35444 | `8d2478e9fa3370494ee540cd9397d870d5bf421d54dc9b0e321541ab3f687493` |
| `r10b38c5-p3-lib.log` | 180149 | `c575f0f8708c10621abfadd706e6dcc288d54865e353c2c79896db211c10fbb0` |
| `r10b38c5-p3-newly-accepted-runs.json` | 4360 | `01c337b4a2654614f42a4010c9c06804ba197b939b51eae9b86fe66831abd74c` |
| `r10b38c5-p3-release.log` | 227 | `5cf4699687cb402b9383b742910b9d33a8bc771c88c0c317857cdd1a28453754` |
| `r10b38c5-p3-stack-0.log` | 430 | `c7b6095520aec1797c33b530a931a4da34af705ed3aabaca3b515c9e4b73e837` |
| `r10b38c5-p3-stack-1.log` | 338 | `dcad373f96342f8ac63029b29ae222e78abf0e5f2a535899585d8874e1fbf199` |
| `r10b38c5-p3-stack-2.log` | 341 | `16a9f2e160ece68f22e52f1eef1be4ef62e7aef57bd197451678ee9b357a8c34` |
| `r10b38c5-p3-stack-3.log` | 343 | `1a0eba05490b4850fcbdc984f7be9b39a212ba9415d1d7493931372ae1c8fa08` |
| `r10b38c5-p3-stack-4.log` | 342 | `e7f08f179bcabc7f7bf6800e5ab30352d9b40440c0aef06eaf691e911f6344d0` |
| `r10b38c5-p3-stack-5.log` | 340 | `c69c7fb4a53215f6c1e559db92e0b150b0e83bb4e87dc94f658778d9af37c860` |
| `r10b38c5-p3-stack-6.log` | 339 | `1c05ec610e8f91bd59fd21821fc9587679696b34938a7dfd95131d95de5d03ec` |
| `r10b38c5-p3-stack-7.log` | 343 | `b7495040b35b9a1ad1105891fb32b2e28ea47b7e3569c2aa1e625f343f2fc28c` |
| `r10b38c5-p3-stack-8.log` | 344 | `d86024e52e6cbaaceecc6379e2f2c64af8caad06f21d66ed55bf2c2a62d0dec4` |
| `r10b38c5-p3-stack-9.log` | 341 | `0db6fe1f6b0da54f62d9029ba0e60694fa31a16e7257e740589b0e9c35338f95` |
| `r10b38c5-p3-stack-results.json` | 4125 | `f791d512f3e52906baceb93bdfb17b21e61c5f833427b427156886cd42ee4579` |
| `r10b38c5-p3-sweep.log` | 8085 | `c78f588be514f3117878f30da4e9e40682715aa9993835f39f0d00877f3fc903` |
| `r10b38c5-p3-timing.json` | 4172 | `32d4236700ebfc4ccb883b521a4067e9a1f1be0b28ce5e4dc0fc8f779d62c5ca` |
| `r10b38c5-p3-typeck.log` | 47023 | `44e0f19a5f6cccc677e387b95f56fe78a8510c56282ec6ff54a96a53c98c70c3` |

## 取りまとめの確かめ（2026-11-16〜17）

取りまとめ（Claude）が、取り込みの前に次を行った。基準はどれも `f3efc0c83d32e3134eb053ab5c2dc6c1f7fa1720` である。

- 全入力の比較: 基準と処置後の debug の実行ファイルを、取りまとめの探りの一覧（`r10b.38c3` の 1,649 本に、この段の `probes/` の 182 本を足した 1,831 本）で `check --diagnostics=json` にかけ、終了状態と診断の全文を比べた。差は 175 本で、拒否から受理が 25 本、拒否のまま診断が変わるものが 150 本、受理から拒否が 0 本である。受理へ移る 25 本の集合は上の「受理へ移る25本とLeanの根拠（最終の表）」と一致した。処置の前の版でも同じ比較を行い、差 124 本（受理へ 19 本）が一回目の表と一致した。
- Lean の根拠: 受理へ移る 25 本の根拠の行を読み、どれも第3.4節の正の位置の行き先で、書き出す型引数・要素型の下で全ての入力の義務を検査する形であることを確かめた。
- P3 の Opus のレビュー（設計者の決定の一回）: [依頼](../../reviews/RV-R10b.38c5-P3-request.md)、[報告](../../reviews/RV-R10b.38c5-P3-report.md)、[処置](../../reviews/RV-R10b.38c5-P3-handling.md)。所見は 4 件で、P1・P3 を破るものは無かった。F1（逆変の位置で受理が狭まる。報告の探りの 5 本が基準の受理から拒否へ移っていた）・F2・F3・F4 を担当が直した。処置の確認は、上の比較（5 本の受理への復帰を含む）と試験の表で取りまとめが行った。
- 処置で基準の拒否へ戻った `rv-e-probes/p/e19.bnt`・`g10.bnt`（`Reference[Month]` の注釈へ `Reference.new(3)`）は、不変の位置の行き先から型引数を決める規則の検討として docs/todo の TODO-338 に回した。
- work（sandbox の外）: `scripts/check.sh --level work --base f3efc0c83d32e3134eb053ab5c2dc6c1f7fa1720 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` に 13 の `--test`（golden・declarations・named_arguments・checked_args・scoped_calls・scope_annotations・vm_handlers・desugar_export・coverage_export・random_programs・call_allocations・refinement_domains・skill_docs）を付けた。処置の前は終了 0（外側 5 分 27 秒）、処置の後は終了 0（外側 5 分 11 秒、lib 1,941 件成功・33 件 ignore）。
- 確保量・性能: 担当の記録（`call_allocations` の 479,637,567 バイト・253,711,548 バイトが基準と一致、6 入力の中央値の比 0.983〜1.005 倍）を引く。取り込みの後に short で群 C の前の版と比べる。
