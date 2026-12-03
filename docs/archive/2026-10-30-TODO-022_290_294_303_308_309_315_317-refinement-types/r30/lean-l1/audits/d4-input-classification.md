# 段 D4 の受理入力の代表と拒否入力の分類

開始版 `7a0f60de6dee55218464b2064ee2e5945199aad0` の `crates/benitoite/src/typeck/scoped_calls_tests.rs` の三表を読み直した。Rust のソースと試験は変更・実行していない。以下の85と55は入力数であり、Lean の guard の数や VM のモード数ではない。

## 85受理入力の対応

| 台帳・行 | 入力数 | 実装した Lean の対応と実入口の代表 |
|---|---:|---|
| A: constructor argument、match inside constructor、function argument、match arm | 4×5=20 | `lowerExpr` の conCall/call/matchE、`armAction`、`source?`、`acceptCall_sound`。保存 Result と同じ一変数の Ok の直接射影を実入口の代表とする |
| A: pipe projection、pipe widening | 2×5=10 | `Site.pipe`・`call?` が左辺の唯一の局所を位置0へ補い、元の先行順を保つ。認定と被覆は `source?`・`acceptCall` へ合流する |
| A: try projection、try widening | 2×5=10 | `lowerExpr` の tryResult/tryOption と die の入力・説明を読む。try の返す値から新しい事実を作らない |
| A: lambda projection、lambda widening | 2×5=10 | `Plan.enter` で外側を忘れ、`.atBind` でラムダ自身の新しい At の bind を追う |
| A: interpolation、record field、binary operand、else-if | 4×5=20 | `lowerExpr` の interpolation/record/binary/elseIf と各子の走査。使用地点の全記録を `acceptRecords` が検査する |
| A: top widening | 1×5=5 | 同じ成功値から Top への `AtCovers`、`acceptCall_widen`、`widen_models` |
| B: literal projection、dynamic projection | 2 | `bindAction.check` → `transfer.okArm` → `source?`。型確定後には同じ based の添字を持つ。動的 pattern と選択添字を使う実入口の直接射影が代表 |
| B: same base widening、top widening | 2 | `transfer.widen`・`acceptCall_widen`・`widen_run_models`。based exact → 同じ起点の tree の bind とその値の射影を実入口の代表とする |
| C: projection、same variable widening、top widening × parameter/rigid clause | 3×2=6 | 添字を `.rvar` のまま保存し、同じ変数又は Top のみを被覆とする。節は `Plan.enter` と新しい範囲の front を使う。範囲パラメータの直接射影を実入口の代表とし、節の局所の記録と番号の移動は D3 の guard と一般の到達・受理の補題で照合する |
| 合計 | 85 | A=75、B=4、C=6 |

A の五入力種は絶対リテラル、絶対の期待、based リテラル、based の期待、secrets リテラルである。型の情報を付けた Lean の入力は、リテラルか期待かを成功の由来の根拠にせず、確定した同じ添字を使う。実入口の代表は絶対形・based・secrets・R を保ち、pattern と対象は動的な String の引数である。Rust のリテラル解析と添字の選択アルゴリズムを Lean が証明したという意味ではない。

A の `unknown top projection` と `partial application stays ordinary` は各5入力、計10受理入力の既存動作の対照である。At の事実を要求する85入力に足さない。旧 `checkPathIn` の26入力も別の対照である。

## 55拒否入力の分類

| 理由 | 台帳・行 | 入力数 | Lean の照合箇所 |
|---|---|---:|---|
| unknownSource | A: unknown pipe projection、unknown try projection、lambda unknown projection、unknown narrow projection、unknown narrow widening | 5×5=25 | 全記録の `source?` に失敗した出現を振り分けず、旧の未知の由来の要求に残す |
| notCovered | A: different pipe widening、different try widening、lambda different widening、different index widening | 4×5=20 | `acceptCall` が位置0と拡大先の双方を検査する。標準の範囲引数の許容も被覆を要求する |
| unknownSource | B: unknown projection、unknown widening | 2 | 元の関数引数の型から At の Checked を作らない |
| notCovered | B: different base、absolute destination | 2 | 固定の式の `RangeExpr.Covers`。based の起点不一致と based/absolute を同一視しない |
| unknownSource | C: unknown projection ×2文脈 | 2 | witness の型だけではこの使用地点の局所の成功の由来を作らない |
| notCovered | C: different variable widening、fixed narrow widening ×2文脈 | 2×2=4 | 同じ変数以外を推測せず、R を固定した狭い式へ変えない |
| 合計 | unknownSource=29、notCovered=26 | 55 | 型付け段での拒否と必須の判定での拒否は区別する |

実入口の未知の狭い引数の負例は、同じ通常の型検査が成功した上で `.cover … .unknownSource` を返すことを観測する。単に型が付かない負例で代用しない。既知の異なる添字への拡大は、標準の範囲引数の許容と At の受理の双方に被覆の条件を持つ。実入口で型付け側が先に拒否する場合を、At 側で拒否した証拠として数えない。

## 比較の範囲

この分類は三つの Rust の表と Lean の規則・一般の補題・代表の実入口の対応である。85入力を Rust の交換器から全て読み出して比較した実績ではない。Rust の専用の核の At と標準の純粋 δ の対応、交換器・比較器の接続、混在した予算の限界値付近、節と部分式の全関係状態の比較は、設計の D5 の取りまとめの照合対象である。新しい規則を越える型検査済みの反例は、この分類の読み直しでは得ていない。
