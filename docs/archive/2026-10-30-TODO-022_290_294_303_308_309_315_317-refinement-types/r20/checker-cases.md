# R20 の検査器の反例の表（再開3）

2026-11-11。[detail.md](detail.md) 第6.3節の表。R20.24 の `proof::kernel::tests::rejects_malformed_certificates` が一行ずつ通す。期待はこの表が正であり、担当は実装に合わせて期待を書き換えない。合わない行があれば、直さずに報告する。再開1で [RV-R20-plan](../reviews/RV-R20-plan.md) の所見5・6・7 に従い、狙った検査へ必ず届く入力に直し、共有の節と配列をまたぐ参照の行を足した。再開2で、J-R20-1 の設計者の決定（案 B）により候補の集合を Lean と同じにしたので、構成子の名前の行（第11節）を足した。再開3で、処置の確認の所見16 に従い、鍵の列を Lean の `Certificate.keys` と同じく重複を残して数え直し、行 26〜28・36・42〜44 の facts と期待を直した（実装を重複除去に変えない）。

## 記法

- `x`・`y` は Integer の sort の局所の変数（`Term::Var(TermVar::Local(..))`）。`pa`・`pb` は path の対象の sort（`Sort::Target(Kind::Path)`）の局所の変数、`A` は閉じた絶対形の path の範囲（例 `/a/**`）。`s` は List の sort の局所の変数、`len(s)` は `Term::Measure(Measure::ListLength, s)`。
- 線形式は、鍵の表の順の係数の列 c と bound b で `L(c; b)`（Σ cᵢ·鍵ᵢ ≦ b）と書く。鍵の表は検査器が `Certificate.keys`（前提の鍵 ++ 結論の鍵 ++ 証明書の追加の鍵）で作り、重複を残す（Lean の `Term.linearKeys`・`Pred.linearKeys` は `++` でつなぐ）。線形化は最初の一致の番号を使うので、重複した鍵の後ろの位置の係数は 0 になる。各行に鍵の列とその幅を書く。
- 証明書の反証は `Refute(…)` の中に入れ子で書く（実際は平らな配列で、子が先）。`C0`・`R0`・`E0` は証明書・反証・等号の配列の節の番号。
- 入口は `list`（`check_certificate_list`。Lean の `Certificate.check Φ goal`）、`kernel`（`check_certificate`。Lean の `CertificateKernel.check (ofConjuncts Φ) goal`）、`parts`（`CertificateTree::from_parts`）のどれか。
- 期待の「受理」は `Ok(())`、`M(構成子)` は `Malformation` による拒否、`S(理由)` は `ProofStop` による停止（`Stopped`）。上限を書かない行は 100,000。
- `kernel` の入口では、前提 `Φ` は `ofConjuncts` の後に `conjuncts` で分けられ、`refute` の最初の待ちは `normalize (and premise (not goal)) false` の一つである。`goal` が `false` のとき `not false` は `truth` になるので、最初の待ちは `And(前提の NNF, Truth)` で、最初の `Consume` がこれを二つに分ける。各行の証明書はこの手順を数えて書いた。

Lean の出どころの列は、同じ受理・拒否を示す Lean の例か規則である。Lean の raw の検査器は理由を持たない `false` を返すので、理由の構成子は処理系だけの詳細である。受理と拒否の別は Lean と一致させる（木に限る規則と表現外の止め方は、Rust が Lean より狭い点として .42 の対応表に書く）。

## 1. 配列の形（木の規則）

| # | 入口 | 配列 | 期待 | Lean の出どころ |
|---:|---|---|---|---|
| 1 | parts | 反証 `[R0 = Consume(R0)]`（自分を子にする。循環） | `M(ForwardChild)` | `Refutation` は帰納型で循環を表せない |
| 2 | parts | 反証 `[R0 = Cases(R1, R0)]`（後ろの節。将来の子） | `M(ForwardChild)` | 同上 |
| 3 | parts | 証明書 `[C0 = Consume(C0)]` | `M(ForwardChild)` | `Certificate` は帰納型 |
| 4 | parts | 等号 `[E0 = Symm(E0)]` | `M(ForwardChild)` | `EqProof` は帰納型 |
| 5 | parts | 証明書 `[C0 = Use(0), C1 = Cases(C0, C0)]`、根 C1（同じ節を左右で使い回す。前提 `[(x ≤ 0) ∨ (1 ≤ x)]`・結論 `x ≤ 0` では、左の `Use(0)` は通るが右は通らない。節の番号だけで成功を覚えて使い回すと誤って受理する） | `M(SharedChild)` | 木では同じ部分木を二つの位置に置いても別の節（所見5） |
| 6 | parts | 等号 `[E0 = Refl, E1 = Trans { middle: x, left: E0, right: E0 }]` | `M(SharedChild)` | 同上 |
| 7 | parts | 反証 `[R0 = CloseLinear(0), R1 = Cases(R0, R0)]` | `M(SharedChild)` | 同上 |
| 8 | parts | 証明書 `[C0 = Use(0), C1 = Use(0)]`、根 C1（C0 に届かない） | `M(UnreachableNode)` | 木の節は全て根から届く |
| 9 | parts | 証明書 `[C0 = Refute(R3)]`、反証は空（配列をまたぐ範囲外） | `M(CrossReferenceOutOfRange)` | 帰納型では表せない |
| 10 | parts | 証明書 `[C0 = Use(0), C1 = Substitute { eq: E5, proof: C0, .. }]`、等号は空 | `M(CrossReferenceOutOfRange)` | 同上 |
| 11 | parts | 等号 `[E0 = Refl]`、証明書 `[C0 = Use(0), C1 = Use(0), C2 = Substitute { eq: E0, proof: C0, .. }, C3 = Substitute { eq: E0, proof: C1, .. }, C4 = Cases(C2, C3)]`（配列をまたいで同じ等号の節を二つの置換で使い回す） | `M(SharedChild)` | 同上 |
| 12 | parts | 証明書が 1 個で根が `C5` | `M(MissingRoot)` | 同上 |
| 13 | kernel | 前提 `[x ≤ 0]`・結論 `x ≤ 0`、根を置かない `CertificateTree::new()` | `M(MissingRoot)` | 同上 |

## 2. 仮定の使用

| # | 入口 | 前提・結論 | 証明書 | 期待 | Lean の出どころ |
|---:|---|---|---|---|---|
| 14 | list | `[x ≤ 0]`・`x ≤ 0` | `Use(3)` | `M(ReferenceOutOfRange)` | `Certificate.check` の `.use`（`Φ[i]?` が none） |
| 15 | list | `[x ≤ 0]`・`x ≤ 1` | `Use(0)` | `M(UsePredicateMismatch)` | 同上（`predEq` が偽） |
| 16 | list | `[x ≤ 0]`・`x ≤ 0` | `Use(0)` | 受理（対照） | 同上 |

## 3. 反証の枝（読む規則・兄弟・将来・削除の後の番号）

| # | 入口 | 前提・結論（鍵の数） | 証明書 | 期待 | Lean の出どころ |
|---:|---|---|---|---|---|
| 17 | kernel | `[(x ≤ 0) ∨ (y ≤ 0)]`・`false`（2） | `Refute(Consume(Consume(CloseLinear(0))))`。一回目の Consume が `And` を分け、二回目は先頭の `Or` に当たる | `M(WrongTodoShape)` | `CertificateKernel.consume` の `_ => false` |
| 18 | kernel | `[x ≤ 0]`・`false`（1） | `Refute(Consume(Cases(CloseLinear(0), CloseLinear(0))))`。先頭は `Linear` | `M(WrongTodoShape)` | `CertificateKernel.cases` の `_ => false` |
| 19 | kernel | `[(0 ≤ −1) ∨ (y ≤ 5)]`・`false`（1。`0 ≤ −1` は `L(0; −1)`、`y ≤ 5` は `L(1; 5)`） | `Refute(Consume(Cases(Consume(CloseLinear(0)), Consume(CloseLinear(0)))))`。左は閉じ、右だけが矛盾でない（片枝の欠落） | `M(NotContradiction)`（右の枝でだけ起きる。右を検査しない実装はこの行を通らない） | `cases` の `left && right` |
| 20 | kernel | `[(0 ≤ −1) ∨ (y ≤ 0)]`・`false`（1） | `Refute(Consume(Cases(Consume(CloseLinear(0)), CloseLinear(0))))`。右の枝は consume せずに、左の枝で足した番号 0 を参照する（兄弟の参照） | `M(FactOutOfRange)`（右の枝の facts は空） | 兄弟の枝は元の facts から始まる |
| 21 | kernel | `[x ≤ 0]`・`false`（1） | `Refute(CloseLinear(5))`（まだ足していない番号。将来の参照） | `M(FactOutOfRange)` | `closeLinear` の `facts[i]?` が none |
| 22 | list | `[]`・`truth`（0。最初の待ちは `And(Truth, Falsity)`） | `Refute(Consume(Consume(DiscardTodo(DiscardTodo(CloseLinear(0))))))`。二回目の Consume で truth を捨てると待ちは `[Falsity]`、一回目の DiscardTodo で空になり、二回目は空の待ちに当たる | `M(EmptyTodo)` | `discardTodo` の `[] => false` |
| 23 | kernel | `[x ≤ 0]`・`false`（1） | `Refute(Consume(DiscardFact(4, CloseLinear(0))))`（facts は空） | `M(FactOutOfRange)` | `discardFact` の `i < facts.length` |
| 24 | kernel | `[0 ≤ −1, y ≤ 0]`・`false`（1） | `Refute(Consume(Consume(Consume(Consume(DiscardFact(0, CloseLinear(1)))))))`。四回の Consume で facts は `[L(0; −1), L(1; 0)]`、番号 0 を除くと `[L(1; 0)]` で、削除の前の番号 1 は範囲外 | `M(FactOutOfRange)` | `discardFact` は `facts.eraseIdx i` を子へ渡す |
| 25 | kernel | 行 24 と同じ | `…DiscardFact(1, CloseLinear(0))…`（番号 1 を除き、残った番号 0 の `L(0; −1)` で閉じる） | 受理（対照） | 同上 |

## 4. 線形の導出

行 26〜28 の前提は `[x ≤ 0, 1 ≤ x]`・`false`（鍵の列は `x ≤ 0` の `[x]` と `1 ≤ x` の `[x]` をつないだ `[x, x]`、幅 2。facts は `[L(1, 0; 0), L(−1, 0; −1)]`）で、証明書は `Refute(Consume(Consume(Consume(Consume(Derive(<段>, CloseLinear(2)))))))` の `<段>` だけが違う。正しい結合 `Combine { [(0, 1), (1, 1)], L(0, 0; −1) }` は受理される（行 34 と同じ形の対照）。

| # | 入口 | 前提・結論 | `<段>` 又は証明書 | 期待 | Lean の出どころ |
|---:|---|---|---|---|---|
| 26 | kernel | 上 | `Combine { terms: [(0, −1), (1, 1)], .. }`（負の乗数） | `M(NegativeMultiplier)` | `linearCombination` の `0 ≤ k` |
| 27 | kernel | 上 | `Combine { terms: [(0, 1), (1, 1)], expected: L(0, 0; 0) }`（幅は正しく、bound だけが違う。正しくは −1） | `M(ExpectedMismatch)` | `LinearStep.check`、`ProofReplayExamples` の alteredLinear |
| 28 | kernel | 上 | `Combine { terms: [(0, 1), (1, 1)], expected: L(0, 0, 0; −1) }`（幅 3。鍵の数 2 と違う） | `M(LengthMismatch)` | `linearCombination` の長さの条件 |
| 29 | kernel | `[x ≤ 0, member(pa, A)]`・`false`（鍵の列 `[x]`、幅 1。`member` は鍵を持たない。facts は `[L(1; 0), literal]`） | `Combine { terms: [(1, 1)], .. }`（literal の事実を参照） | `M(WrongFactKind)` | `NNF.linear?` が none |
| 30 | kernel | `[2·x ≤ 1]`・`false`（1） | `Round { source: 0, divisor: 0, .. }` | `M(NonPositiveDivisor)` | `LinearStep.check` の `0 < d` |
| 31 | kernel | 同上 | `Round { source: 0, divisor: −2, .. }` | `M(NonPositiveDivisor)` | 同上 |
| 32 | kernel | `[3·x ≤ 1]`・`false`（1） | `Round { source: 0, divisor: 2, expected: L(1; 0) }`（3 は 2 で割り切れない） | `M(BadRounding)` | 係数の整除の条件 |
| 33 | kernel | `[2·x ≤ −3]`・`false`（1） | `Round { source: 0, divisor: 2, expected: L(1; −1) }`（零方向。正しくは −2） | `M(BadRounding)` | `expected.bound = source.bound / d`（−3/2 → −2） |
| 34 | kernel | `[2·x = 1]`・`false`（1。facts は `[L(2; 1), L(−2; −1)]`） | `…Derive(Round { 0, 2, L(1; 0) }, Derive(Round { 1, 2, L(−1; −1) }, Derive(Combine { [(2, 1), (3, 1)], L(0; −1) }, CloseLinear(4))))` | 受理（対照） | l30/stage-results.md の A3 |

## 5. 分枝と閉鎖

| # | 入口 | 前提・結論（鍵の数） | 証明書 | 期待 | Lean の出どころ |
|---:|---|---|---|---|---|
| 35 | kernel | `[x ≤ 0]`・`false`（1） | `Refute(Consume(Consume(Split { key: 7, .. })))` | `M(KeyOutOfRange)` | `split` の `keys[key]?` が none |
| 36 | kernel | `[1 ≤ 2·x, 2·x ≤ 1]`・`false`（鍵の列 `[x, x]`、幅 2。facts は `[L(−2, 0; −1), L(2, 0; 1)]`。有理数の解 x = 1/2） | 四回の Consume の後 `Split { key: 0, cut: 0, left: Derive(Combine { [(0, 1), (2, 2)], L(0, 0; −1) }, CloseLinear(3)), right: CloseLinear(0) }`。左は `x ≤ 0`（`L(1, 0; 0)`）を足して閉じ、右は `−x ≤ −1` を足しても事実の番号 0 は矛盾でない | `M(NotContradiction)`（右の枝でだけ起きる） | `split` の `left && right` |
| 37 | kernel | `[x ≤ −1]`・`false`（1） | `Refute(Consume(Consume(CloseLinear(0))))`（係数が 0 でない） | `M(NotContradiction)` | `closeLinear` の全係数 0 |
| 38 | kernel | `[0 ≤ 3]`・`false`（0。`0 ≤ 3` は係数の無い `L(; 3)`） | `Refute(Consume(Consume(CloseLinear(0))))`（bound が負でない） | `M(NotContradiction)` | 同上の `bound < 0` |
| 39 | kernel | `[member(pa, A), ¬member(pb, A)]`・`false`（0） | 四回の Consume の後 `CloseAtom { positive: 0, negative: 1 }`（原子が違う） | `M(AtomMismatch)` | `closeAtom` の `predEq p q` |
| 40 | kernel | `[member(pa, A), member(pa, A)]`・`false`（0） | 同上（両方とも正） | `M(WrongFactKind)` | `closeAtom` の符号の条件 |
| 41 | kernel | `[member(pa, A), ¬member(pa, A)]`・`false`（0） | 同上 | 受理（対照） | 同上 |

## 6. 登録済みの論理補題

| # | 入口 | 前提・結論（鍵の数） | 証明書 | 期待 | Lean の出どころ |
|---:|---|---|---|---|---|
| 42 | kernel | `[len(s) ≤ −1]`・`false`（鍵の列は前提の `[len(s)]` と葉の述語の `[len(s)]` をつないだ `[len(s), len(s)]`、幅 2。`Refutation.keys` は builtin の葉の述語の鍵も足す） | 二回の Consume の後 `Builtin(PreparedLeaf { predicate: 1 ≤ len(s), lemma: MeasureNonnegative, arguments: [s], references: [] }, …)`（候補に無い述語） | `M(LeafRejected)` | `BuiltinLogicExamples.alteredLeaves` |
| 43 | kernel | 同上（幅 2） | `MeasureNonnegative` の正しい述語 `0 ≤ len(s)` に `references: [0]` を付けた葉 | `M(LeafRejected)` | `checkRaw` の一般の腕の `l.references.isEmpty` |
| 44 | kernel | 同上（幅 2。facts は前提の `L(1, 0; −1)` と、葉を正規化して Consume した `L(−1, 0; 0)`） | 正しい葉を足し、Consume して `Combine { [(0, 1), (1, 1)], L(0, 0; −1) }` と `CloseLinear(2)` | 受理（対照） | `registry` の measureNonnegative の行 |
| 45 | list | `[]`・`truth` | `Leaf(PreparedLeaf { predicate: truth, lemma: Closed, arguments: [x], references: [7] })`（未使用の引数と参照） | 受理（Lean と同じ特別扱い。J-R20-11 の決定） | `checkRaw` の `.closed` の腕（旧の成功を保つ） |

## 7. 等号の証拠と置換

`□` は `Term::Var(TermVar::Bound(0))`（`Pred.open` の穴）。

| # | 入口 | 前提・結論 | 証明書 | 期待 | Lean の出どころ |
|---:|---|---|---|---|---|
| 46 | list | `[x ≤ y, 0 ≤ x]`・`0 ≤ y` | `Substitute { predicate: 0 ≤ □, left: x, right: y, eq: Hyp(0), proof: Use(1), mode: Integer }`（`hyp` が `le` を参照） | `M(EqProofRejected)` | `EqProof.checkRaw` の `.hyp` は `some (.eq a b)` だけ |
| 47 | list | `[x = y, 0 ≤ len([x])]`・`0 ≤ len([y])`（`[x]` は `ListValue([Some(x)])`） | `Substitute { predicate: 0 ≤ len([□]), left: x, right: y, eq: Hyp(0), proof: Use(1), mode: Integer }`（列の要素の位置。sort は全て通る） | `M(RewritePosition)` | `RewritePosition` の integer は `eq`・`le`・`lt` の両辺と `add`・`neg`・`scale` の下だけ |
| 48 | list | l30/detail.md 第1節「入口で判明した不足」2 の Set の snapshot の例 | integer の mode で snapshot の鍵の位置を書き換える `Substitute` | `M(RewritePosition)` | 同上、`EqCertificateExamples` |
| 49 | list | `[x = y, x ≤ 0]`・`y ≤ 1` | `Substitute { predicate: □ ≤ 0, left: x, right: y, eq: Hyp(0), proof: Use(1), mode: Integer }`（`p.open y` は `y ≤ 0` で結論と違う） | `M(GoalMismatch)` | `.substitute` の `predEq goal (p.open u)` |
| 50 | list | `[x = y, x ≤ 0]`・`y ≤ 0` | 同上 | 受理（対照） | 同上 |
| 51 | list | `[]`・`truth` | `Substitute { predicate: truth, left: Boolean(true), right: Boolean(true), eq: Refl, proof: Leaf(closed truth), mode: Integer }` | 受理（raw の検査は Lean と同じく受理する。上層の `checkIn` なら端点の sort で断るが、R20 は raw だけを行う。J-R20-8 の決定） | `EqProof.checkRaw` の `.refl`、`EqCertificateTyping.lean` の上層の条件 |

## 8. steps と表現外

| # | 入口 | 前提・結論 | 証明書 | 期待 | Lean の出どころ |
|---:|---|---|---|---|---|
| 52 | kernel | 行 34 と同じ | 行 34 と同じ、上限 0 | `S(StepsExhausted)` | `ProofReplayExamples` の steps・accountedStop |
| 53 | kernel | 行 34 と同じ | 行 34 と同じ、上限は行 34 を通したときの使用数より 1 小さい値 | `S(StepsExhausted)` | `checkAccounted_stopped` |
| 54 | kernel | `[-x ≤ i128::MIN + 1, x ≤ −1]`・`false`（鍵の列 `[x, x]`、幅 2。facts は `L(-1, 0; i128::MIN + 1)` と `L(1, 0; -1)`） | 四回の Consume の後 `Split { key: 0, cut: i128::MAX, left: Derive(Combine { [(0, 1), (1, 1)], L(0, 0; i128::MIN) }, CloseLinear(3)), right: CloseLinear(0) }`。左の枝は `x ≤ i128::MAX` を足した後、前提の二つの事実を結合して `L(0, 0; i128::MIN)` を作り、閉じる。右の枝は `cut+1` の保存で止まる | `S(CoefficientRepresentation)` | `CoefficientModel.binary .add` の `cut + 1`（その後の `neg` は保存幅に収まる） |

行 54 は、Lean の `split` が左の枝を閉じてから右の事実（`splitRight` の `−(cut+1)`）を作るので、左が閉じる入力にした（旧の入力は `x ≤ 0` と `x ≤ i128::MAX` だけで左が閉じなかった）。同じ入力で `cut` を `i128::MAX - 1` にした表の外の対照を `rejects_malformed_certificates` に置き、`cut+1` が表現外にならないときは右の枝の `CloseLinear(0)` が `M(NotContradiction)` になることを確かめる。

## 9. 二つの入口（所見6）

| # | 入口 | 前提・結論 | 証明書 | 期待 | Lean の出どころ |
|---:|---|---|---|---|---|
| 55 | list | `[truth ∧ (truth ∨ truth)]`・`truth` | Lean の `legacySix.embed` と同じ六構成子（置換の mode は `R/CertificateLegacy.lean` の `embed` のとおり structural）: `Consume(Discard(Cases(Use(0), Substitute { truth, 1, 1, Refl, Leaf(closed truth), Structural })))` | 受理 | `CertificateKernelExamples.legacySix`（`Certificate.check` の例）、`ProofReplayExamples` の legacySix |
| 56 | kernel | 同上 | 同上 | `M(WrongTodoShape)`（前提は `conjuncts` で `[truth ∨ truth]` になり、最初の `Consume` が `Or` に当たる） | `CertificateKernel.check` は `p.conjuncts` を渡す |
| 57 | kernel | 同上 | `Cases(Use(0), Substitute { truth, 1, 1, Refl, Leaf(closed truth), Structural })`（分解の後の前提に合う） | 受理（対照） | 同上 |

## 10. 表の外の行（問い合わせの検査。`decide` の行）

検査器の表は raw の検査だけを扱う。sort の違いは問い合わせの検査で断るので、次の行は R20.36 の `proof::decide::tests::ill_sorted_query_is_an_error` が通す（検査器のテストから `decide` を呼ばない）。

| # | 入口 | 問い合わせ | 期待 |
|---:|---|---|---|
| 58 | `decide` | 前提 `[Compare { sort: Float64, op: Lt, left: x, right: 0.0 }]`（`x` は Integer）・結論 `false` | `Err(QueryError::IllSorted(..))` |

## 11. 構成子の名前（J-R20-1 の決定。再開2）

候補の集合を Lean と同じにしたので、Lean の data の観測の原子と、構成子の名前を項で渡す `constructorApart` を受理する。`v` は data の sort の局所の変数、`#12`・`#13` は `ConName::declared(BindingId(12))`・`(13)` の字面、`""` は `ConName::empty()`。

| # | 入口 | 前提・結論 | 証明書 | 期待 | Lean の出どころ |
|---:|---|---|---|---|---|
| 59 | list | `[]`・`¬constructorIs(v, "") ∨ constructorIs(v, "")`（Lean の `implies (observationAtom .data v) (observationAtom .data v)`） | `Leaf(PreparedLeaf { predicate: 結論, lemma: SameObservation, arguments: [v, v], references: [] })` | 受理（data の行を候補に含む） | `BuiltinSchema.candidates` の `.sameObservation`、`observationAtom` の `.data => .constructorIs t ""` |
| 60 | list | `[]`・`¬(constructorIs(v, #12) ∧ constructorIs(v, #13))` | `Leaf(PreparedLeaf { predicate: 結論, lemma: ConstructorApart, arguments: [v, Term::String("#12"), Term::String("#13")], references: [] })` | 受理 | `.constructorApart, [a, .string c, .string d]` |
| 61 | list | `[]`・`¬(constructorIs(v, #12) ∧ constructorIs(v, #12))` | 同じ形で引数の二つの名前が同じ `"#12"` | `M(LeafRejected)`（`c ≠ d` でないので候補が空） | 同上の `if c ≠ d` |
| 62 | list | `[]`・`¬(constructorIs(v, "A") ∧ constructorIs(v, "B"))`（宣言に無い任意の字面） | 同じ形で引数 `[v, Term::String("A"), Term::String("B")]` | 受理（Lean と同じく任意の字面を名前として表す。結論は健全） | 同上 |

## 12. 入れ子の節が読む位置（所見1・2）

所見1の (a)〜(d) と所見2の行。`pa` は path の対象の sort の局所の変数、`□` は `Term::Var(TermVar::Bound(0))`。行 66 の反証は、七回の `Consume` の後に `Derive` と `CloseLinear(4)` を読む。

| # | 入口 | 前提・結論 | 証明書 | 期待 | Lean の出どころ |
|---:|---|---|---|---|---|
| 63 | list | `[member(pa, ⊤), 0 ≤ 1]`・`member(pa, ⊤)` | `Discard(Leaf { predicate: member(pa, ⊤), lemma: SameObservation, arguments: [pa, pa], references: [0] })`（`Discard` の後の `Φ[0]` は `0 ≤ 1`） | `M(LeafRejected)` | `Certificate.check` の `.leaf` はその位置の `Φ[i]?` を `checkRaw` に渡す |
| 64 | list | `[x = y, 0 ≤ 1, 0 ≤ x]`・`0 ≤ y` | `Discard(Substitute { 0 ≤ □, x, y, Hyp(0), Use(1), Integer })`（`Discard` の後の `Φ[0]` は `0 ≤ 1`） | `M(EqProofRejected)` | `EqProof.checkRaw` の `.hyp` はその位置の `Φ[i]?` を読む |
| 65 | list | `[0 ≤ −1, x ≤ 0]`・`false` | `Discard(Refute(Consume(Consume(Consume(CloseLinear(0))))))`（`Discard` の後の前提は `[x ≤ 0]`） | `M(NotContradiction)` | `Certificate.check` の `.refute` はその位置の前提を `ofConjuncts (Φ.flatMap conjuncts)` に組み直す |
| 66 | list | `[x = y, 0 ≤ x]`・`0 ≤ y` | `Substitute { 0 ≤ □, x, y, Hyp(0), Refute(Consume(Consume(Consume(Consume(Consume(Consume(Consume(Derive(Combine { [(2, 1), (3, 1)], L(0, 0, 0, 0; −1) }, CloseLinear(4)))))))))), Integer }` | 受理（対照。子の `Refute` は子の結論 `0 ≤ x` の否定で閉じる） | `.refute` は子へ渡した結論 `p.open t` を否定する（入口の結論 `p.open u` ではない） |
| 67 | list | `[0 ≤ □, x = y]`・`0 ≤ y` | `Substitute { 0 ≤ □, x, y, Hyp(1), Use(0), Integer }`（子の結論は `0 ≤ x` で、`Use(0)` は `0 ≤ □` を読む） | `M(UsePredicateMismatch)` | `.substitute` の子の結論は `p.open t`（`p` のまま渡すと Lean より多くを受理する） |

計: 検査器の表は 66 行（受理の対照 14・拒否 49・停止 3。行 1〜12 は `from_parts`、行 59〜62 は再開2で足した。行 63〜67 は R20 の処置で足した）。表の外の `decide` の行が 1 行（行 58）ある。
