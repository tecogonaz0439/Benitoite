# RV-R50-L.08a の報告（予算付き区間解析の返却値の保持）

レビューアは Claude Opus（サブエージェント）である。対象はコミット `66e2a821d`（ブランチ `m014/r50-l.08a`、親 `13e4be4ae`）の差分で、`git show`・`git diff 13e4be4ae 66e2a821d`・`git archive 66e2a821d` の写しで読んだ。作業木には触れていない。

## 判定

**条件付きで可。** 既存の健全性の定理と主な言明は変わっていない。追加した定義は依頼の行（順次・合流・return の子・停止）に沿っており、停止時の `Report.returned` は各型の全値域を返す。一方で、未対応の照合（整数でも Range の Result でもない照合値）の到達可能な腕にある return は、親の返却値にも独立入力の保存列にも残らない。この欠落は、Lean の上で再現した（中-1）。また、追加した `#guard` は、正常値を持つ先行式の返却値を後続へ引き継ぐ経路（`if c { return 7 }; ...`）を一度も通らない。対照の実行も `returnE` を旧に戻した一種だけである（中-2）。

条件:

1. 中-1 の扱いを、L.08b の起動前に決めて記録する。未対応の照合の腕を独立入力として解析するか、保守的な返却値を返すか、`.unsupported` の報告では `Report.returned` を本体の返却値の全体として使わないと定めるかを選ぶ。どの案でも、01-12 と 07-04 に `Report.returned` の範囲（`.unsupported` で何を含まないか、独立入力の保存列との合併）を書く。Rust（`flow/matching.rs`）も同じ形で腕を読まないので、交換の比較ではこの欠落を検出できない。
2. 中-2 の正例を `#guard` に加え、`baseThen` の返却値の合流を外した対照で失敗することを results.md に記録する。

## 確かめた範囲と方法

- `Interval/Sound.lean`・`Interval/BudgetAnalyze.lean` の差分の全体、`BudgetChildren.lean`（`unknownChildren`）、`BudgetIndependentRun.lean`（`captureIndependent`）、`BudgetSelect.lean`、`Interval/Eval.lean` の `EvalPartial` の未知・照合の規則、`ReportFlow.lean`、Rust の `typeck/interval/flow.rs` と `flow/matching.rs` を読んだ。
- 01-12 と 07-04 の変更箇所、`units.md` の R50-L.08a・L.08b・L.08 の行、`decisions.md` の D64・D65、`r50-l.08a/results.md` を読んだ。
- Lean の確認は、`git archive 66e2a821d formal` の写しを別機の包みで増分ビルドし（`Build completed successfully (90 jobs)`）、探りのファイルを `env lean -M 12288` で評価した。出力は各所見に写した。

## 所見

### 中-1 未対応の照合の到達可能な腕の return が、どこにも残らない（再現済み）

- 場所: `formal/Benitoite/Interval/BudgetAnalyze.lean` の `Benitoite.Interval.BudgetAnalysis.expr` の `.matchE` の分岐（207〜211 行、`tested.matchKind = none` で `skipArms fuel arms` の後に `unsupported`）。同じ形は `BudgetChildren.lean` 73 行の `unknownChildren` の `.matchE _ e arms => do visit e; skipArms fuel arms` にもある。読出しは `BudgetAnalyze.lean` 376〜379 行の `Report.returned`（`.unsupported` では `r.approx.returned` をそのまま返す）。
- 問題: 照合値が Boolean・列挙・Option などの場合、腕は番号だけを辿られ、腕の中の return は解析されない。`unsupported` の結果は `baseUnknown` であり、正常値は Top だが返却値は `.empty` である。独立入力にもならないので、`independentRev` にも残らない。この本体の `Report.returned` は、実際に返しうる値を含まない。D65 の「欠落を Bottom にしない」と、D64 の「match を含む全制御構造と、末尾の正常結果と明示の return を合わせた宣言結果の検査」に照らすと、返却値を黙って落とす形に当たる。
- 根拠（別機で再現）: 次の二つの探りを評価した。

  ```lean
  -- { match b { _ => return 5 }; return 3 }（b は Boolean の局所）
  let arms : Arms := .cons [⟨.wild, []⟩] none (.last (probeRet 5)) .nil
  let src := Expr.block (.seq (.matchE probeType (.local 0) arms) (.last (probeRet 3)))
  analyzeExpr {} {} 64 probeEnv probeKey src
  -- 本体の入口で、照合値を true の定数にした同じ形
  analyzeBody {} {} 64 "Probe.body" ⟨.function, body, AbstractEnv.ofLocals []⟩
  ```

  出力は `(Coverage.unsupported, ((some (3, 3)), (false, 0)))` と `(Coverage.unsupported, ((some (3, 3)), (false, [])))` である。実行では腕が必ず選ばれて 5 を返すが、返却値は `{3}` だけであり、独立入力の保存列は空である。対照として、未対応の二項演算の子の return（`binary .add Boolean (return 5) true`）は、保存列に `some (5, 5)` として残ることも確かめた（出力 `(Coverage.unsupported, (none, [none, (some (5, 5))]))`）。欠落は照合の腕に限られる。
- 補足: `EvalPartial` は、未対応の照合を `matchOtherNormal`・`matchOtherFailed` で表し、`.returned` を作らない。01-12「明示した return の値は…」の段落も、境界による早い return を未知の失敗へ近似すると定めている。したがって、L.08b が `EvalPartial` に対して返却値の所属を証明しても、この欠落は証明に現れない。証明の相手の評価関係が、腕からの return を失敗として扱うためである。実際の実行や VM との差は、宣言結果の検査が返却値を使い始めた時点で問題になる。
- 修正案（いずれかを設計者が選ぶ）:
  - (a) 未対応の照合の各腕（guard と本体）を、`unknownChildren` の他の子と同じく独立入力として解析する。パターンの位置は型だけを持つ Top として加える。Rust の `matching.rs` も同じ変更が要る。
  - (b) 腕を読まない経路では、腕の中に同じ本体の `returnE` があれば、返却値を `BaseValueApprox.unknown` にする。腕に return がない本体の精度は落ちない。
  - (c) 定義を変えず、`.unsupported` の報告の `Report.returned` を本体の返却値の全体として使わないと定める。宣言結果の検査と交換の比較は、`.complete` のときだけ返却値を信頼する。
  - どの案でも、01-12「区間解析の予算付きの式とフロー」の `Report.returned` の段落と 07-04 の該当の段落に、`.unsupported` で含まないものと、独立入力の保存列との合併を書く。

### 中-2 正常値を持つ先行式の返却値の引き継ぎを、試験が通らない

- 場所: `BudgetAnalyze.lean` 482〜560 行の五つの `#guard`。対象の定義は `Sound.lean` 161 行の `Benitoite.Interval.baseThen` の `returned := left.returned.join right.returned`。
- 問題: 五つの例の経路を辿ると、`baseThen` に、正常値を持ち（`live`）かつ返却値が空でない左辺を渡す場面がない。例 2 の先行式は正常値を持たないので `abrupt` に進む。例 3 の照合の照合値は定数である。例 4 の先行式は未対応で、返却値が空である。このため、`baseThen` が左辺の返却値を捨てる退行は、どの `#guard` でも失敗しない。最も多い早期 return の形（`if c { return x }; ...`）が保護されていない。results.md の対照も `returnE` の処理を旧に戻した一種だけであり、この退行を捕まえる証拠にならない。この点は机上の判断であり、変異を入れたビルドは行っていない。
- 根拠: 現在の定義が正しい値を返すことは、別機で確かめた。

  ```lean
  -- { if b { return 7 }; return 3 }
  Expr.block (.seq (.ifOnly (.local 0) (.last (probeRet 7))) (.last (probeRet 3)))
  -- { if b { return 7 }; 5 }
  Expr.block (.seq (.ifOnly (.local 0) (.last (probeRet 7))) (.last (.literal (.integer32 5))))
  ```

  出力は `(Coverage.complete, ((some (3, 7)), false))` と `(Coverage.complete, ((some (7, 7)), (some (5, 5))))` である。
- 修正案: この二例（返却値と正常値の両方の端点）を `#guard` に加える。`baseThen` の返却値を `right.returned` だけにした一時の写しで、加えた例が失敗することを results.md に記録する。`baseJoin`・`baseMerge`・`abrupt`・`not` の返却値を外す対照も、同じ表にまとめるとよい。

### 軽-1 停止した報告の `approx.returned` は空のまま残る

- 場所: `BudgetAnalyze.lean` 368〜373 行の `report`。停止時の `approx` は `baseUnknown` であり、その `returned` は `.empty` である。
- 問題: 停止時に全値域を返すのは `Report.returned` だけである。後続の読者（L.08 の `Exchange.lean`、R50.13 以降の交換）が `r.approx.returned` を直接読むと、停止した本体の返却値が Bottom になる。results.md は、既存の `analyzeBody_property` との型の不一致を避けるためにこの形を選んだと説明しており、選択そのものは依頼の範囲にある。
- 修正案: 01-12 の `Report` の段落に、停止時の `approx.returned` は意味を持たず、返却値は `Report.returned` から読むと一文書く。L.08b・L.08 の依頼の弱め方の例に「`approx.returned` の直接の読出し」を加え、レビューで `git grep 'approx.returned'` を確かめる。

### 軽-2 土台の解析 `analyzeBaseExpr` の返却値は、上からの近似にならない

- 場所: `Sound.lean` 495〜571 行の `Benitoite.Interval.analyzeBaseExpr`。fuel 0（496・574・613 行）、未対応の形（571 行）、未認定の call、`baseNeg`・`baseBinary` の未知の分岐は、子の結果を捨てて `baseUnknown`（返却値は空）を返す。
- 問題: 01-12 の土台の表は、returnE の行を「子を解析し、その結果を returnFrom に渡す」と改めた。これを読むと、土台の解析も返却値を保持するように見える。しかし、深さの打ち切りと未対応の形では、子の return が空として消える。今は土台の返却値に保証を主張する定理も読者もないので、誤りではない。
- 修正案: 01-12「区間解析の土台の解析と健全性」に、土台の返却値は保証の対象外であり、返却値は予算付きの解析の `Report.returned` から読むと一文書く。

### 軽-3 返却値の Boolean・その他の成分と Integer64 の端点を試験していない

- 場所: `BudgetAnalyze.lean` 483 行の例 1、549 行の例 5。
- 問題: 例 1 は六幅の端点を確かめるが、Integer64 は 19 だけである。`return true` や `return ()` による `returned.boolean`・`returned.other` は、どの例にもない。停止の例も Integer32 の全値域だけを読む。
- 修正案: Integer64 の最小値と最大値の return、Boolean と Unit の return を例 1 の表に加える。例 5 で全種類の `rangeKind` と `boolean`・`other`・`nonIntegerOther` が全値域であることを確かめる。

### 情報-1 親と独立入力の返却値の分離は、利用側の合併を前提にする

- 例 4（530 行）は、親の返却値を `(3, 3)`、try の独立入力の返却値を `(7, 7)` と固定する。実際の実行では、try のオペランドの `return 7` が関数から抜けるので、関数の返却値は 7 である。07-04 の既存の決定「正常値・return・絞り込みは親へ返さない」に従えばこの分離は正しい。ただし、関数の返却値の全体を得るには、親の `Report.returned` と、保存列の各入力の `BaseApprox.returned` を合わせる必要がある。保存列の入力自身が未対応（`IndependentResult.unsupported`）の場合は、中-1 と同じ欠落を含みうる。L.08b・L.08・R50.14 の依頼に、この合併と、入力ごとの未対応の印の扱いを明記するとよい。
- 停止した独立入力の結果は、親へ停止として伝わる（`captureIndependent` の `result.map`）。したがって、停止していない親の保存列に、停止した入力は現れない。

### 情報-2 既存の言明・公理・ビルド

- 差分のうち、既存の定理の変更は `Sound.lean` の非公開の `base_warning_sound` の証明（`simpa only` の補題の列に `BaseApprox.returnFrom` を加えた）だけである。言明を変えた定理はない。`baseJoin`・`baseThen`・`baseMerge`・`abrupt` は、正常値・失敗可能性・警告の成分を従来と同じに保ち、返却値の欄だけを足している。`baseJoin` の `Interval.join` は従来の `join`（`Shared/Interval.lean` 94 行）と同じ関数である。
- `returnFrom_projection` は、正常値が空になることと、失敗可能性と警告を保つことを `rfl` で示す。返却値への所属の補題は含まず、L.08b に委ねられている。仮定を持たないので、言明が空になることはない。`report_ok_returned`・`report_stopped_returned` も仮定がなく、定義の展開を述べる。
- 六幅の返却値の判定 `returnFrom` は `live` で分岐する。六幅の正常値は `baseIntegerKind` が `other` を真にするので、幅だけの正常値も `live` になり、返却値から落ちない。
- 新しい三定理の `#print axioms` は `[propext]` だけであることを別機で確かめた。変更した二ファイルに `sorry`・`admit`・`axiom`・`native_decide` はない。既定のビルドは、results.md の記録と、取りまとめの work の検査（`formal_build` を含み終了 0）の二つで確かめられている。54 宣言の一覧は、新しい定義（`BaseValueApprox` とその四つの関数、`normalValue`、`returnFrom`、`returnFrom_projection`、`Report.returned`、二つの報告の定理）を含む。
- 01-12 と 07-04 の変更は、中-1 と軽-1・軽-2 で挙げた欠けを除き、Lean の定義と一致する。表の `baseEmpty`・`baseUnknown`・`abrupt`・`returnFrom`・`baseJoin`・`baseThen`、ite の行、`Report` の段落を照合した。

### 情報-3 弱め方の点検

失敗を真として返す形、検査を外す形、試験を消す・弱める変更、件数 0 や打ち切りを成功と数える形は見つからなかった。`#guard` の期待は入力から手で定めた値であり、出力から作っていない。範囲を空に落とす形は、中-1（未対応の照合の腕）と軽-1（停止時の `approx.returned`）の二か所である。既定値の補完については、`BaseApprox.returned` が既定値 `.empty` を持つ。差分の範囲では、子を持つ近似は `{ child with ... }` か明示の欄で返却値を引き継いでおり、既定値で子の返却値を落とす箇所はない。

## L.08b への引き渡しの範囲

- `Report.returned` は、`.complete` では本体の同じ走査の返却値の全体である（中-1 の扱いが決まるまでは、この場合に限って所属の証明の対象とするのが安全である）。`.unsupported` では、未対応の照合の腕の return を含まず、独立入力の return も含まない。`.stopped` では各型の全値域である。
- 保存列の `IndependentResult.result` が `.ok value` のとき、`value.returned` はその入力自身の return の近似である。入力の `unsupported` が真なら、同じ制約がかかる。
- `EvalPartial` は、境界と未対応の照合からの return を作らない。L.08b の所属の証明は、この評価関係に対するものと明記する。
