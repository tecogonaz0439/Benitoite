# RV-R10b-plan: R10b の詳細の計画のレビュー（ChatGPT Pro）

- 依頼: 2026-11-14、設計者の決定（R10b の詳細のレビューは ChatGPT Pro）。依頼文は取りまとめの案を設計者が了承したもの。篩型と型推論の中立な言葉で書いた。
- 対象: 枝 `review/r10b-plan`（コミット `c47ba4c620500b30bbae24873807314bfee48913`）。R10b の詳細の下書き（Claude Opus 5.5 のサブエージェント）。
- 回答: 設計者が受け取った回答を、次の「回答」の節にそのまま写した（見出しの段を二段下げた）。回答の中のリンクは公開のリポジトリの指定コミットを指す。
- 処置: 末尾の「取りまとめの判断と処置」の節に書く。

## 回答

#### レビュー結果

**現案のまま実装を開始することは推奨できません。** 判定器を接続する大枠は妥当ですが、義務の選別、値による篩の導入、束縛番号の対応、変性の検証に、計画どおり実装すると必要な検査を落とす箇所があります。また、J-R10b-1 の案 A を「推論だけの変更」で実現できるという見立ては、比較・負号について成立しません。

対象は指定コミット [`c47ba4c620500b30bbae24873807314bfee48913`](https://github.com/tecogonaz0439/Benitoite/tree/c47ba4c620500b30bbae24873807314bfee48913) に固定しました。三つの計画書、指定された申し送り・上位計画、関係する Lean の定義と現行 Rust を静的に照合しています。R10b は未実装なので、以下の例は**計画が作る型関係・問い合わせの説明**であり、実装後の再現試験の結果ではありません。Lean の証明本体と R20 の判定器内部の再監査、ビルド・テストの実行はしていません。

以下、文書のパスはご指定の「改造」を基準とします。説明では `Pos = Integer{v | 0 < v}`、`len` はリスト長の観測を表す模式表記として使います。

---

#### 健全性と受理範囲に関わる所見

##### 1. 【重】`value_query` が証明するのは頂上の述語だけであり、成功しても基の型の検査を省けない

**場所：** [signatures.md「6. 位置ごとの問い合わせ」「7. 判定の接続」](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/signatures.md#L165)、units.md「R10b.04」「R10b.12」。

**内容：** 計画は `value_query` が `Proved` なら、その義務を直ちに受理します。しかし、`to = refined base q` に対して `q.open(value)` が証明できても、その値が **`base` に属すること**は証明できていません。

例えば、次の流れです。

```text
出どころ：List[Integer]{s | len(s) == 1}
行き先　：List[Pos]{s | len(s) == 1}
```

出どころが局所 `xs` なら、頂上の問い合わせ `len(xs) == 1` は文脈から証明できます。それでも、要素について必要な `Integer ≤ Pos` は成立しません。

既存の形の検査がこの不足を補うわけでもありません。現行の [`flow_pair`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/crates/benitoite/src/typeck/solve.rs#L1359) は、行き先に篩がある場合、型引数の中も含めて両辺の篩を消して比較します。

Lean の `E_Refine` は先に基の型での型付けを要求し、[`coerceExpr`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L73) も、必要なら `s.type ≤ base` の `E_Sub` を作ってから `E_Refine` を作ります。この前提が計画の即時受理から抜けています。

**修正案：** 値による導入の経路を、次の両方の成功が必要な形にしてください。

1. `from ≤ target.base` の構造分解と必要な葉の証明。
2. `q.open(value)` の証明。

`.04` の時点では、基の型への適合を構造の等号で確定できる場合に限ってこの経路を使い、分解が必要な場合は暫定拒否を保つ方法でも構いません。完了条件には、**頂上の述語は証明できるが、内側の篩は満たさない拒否行**が必要です。

**確度：** 読めば確定します。Lean の前提と計画の即時受理の食い違いであり、`.04` から生じる問題です。

---

##### 2. 【重】「行き先に篩がなければ義務を除く」という現行の選別は、関数引数の逆変を検査できない

**場所：** [units.md「R10b.19 ラムダの自己契約と Fn/Var の共有」](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L204)、同「R10b.04」「R10b.12」、detail.md 第1.2節・第7.5節。

**内容：** 現行の [`finish_refine_obligations`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/crates/benitoite/src/typeck/context.rs#L863) は、行き先 `to` に篩がなければ義務を除きます。一方、`.19` は関数型どうしの比較を「篩を消した形だけの `equal`」へ替え、篩の検査を分解した義務へ委ねます。

次の流れでは、行き先に篩がありません。

```text
from = (x: Pos)     -> Integer
to   = (x: Integer) -> Integer
```

しかし、引数の逆変によって **`Integer ≤ Pos`** の検査が必要です。`.19` の形の比較は成功し、現行の選別は義務を捨てるため、両方を計画どおり組み合わせると必要な拒否が失われます。計画には、この選別を改める手順がありません。

同じ分担の不備は、正しい流れの拒否にも現れます。現行 `flow_pair` は行き先に篩がなければ篩を消さないため、`List[Pos] → List[Integer]` は既存の構造の `equal` に先に拒否されます。`decompose` に共変と忘却を実装するだけでは、この流れは通りません。

**修正案：** `flow_pair`・`flow_inner`・`finish_refine_obligations` の役割の変更を、一体の手順として固定してください。

- 少なくとも、**両辺のどちらかに篩がある流れ**を構造の部分型検査へ届ける。
- 行き先に篩がないことだけを、義務の省略条件にしない。
- 形の検査が省く不変・逆変の条件を、必ず `decompose` が検査する。
- 出どころだけの関数引数に篩がある拒否、`List` の正しい忘却、不変な `Reference` の拒否を対照行にする。

**確度：** 現行の選別と `.19` の変更の組合せから確定します。担当が目的を察して選別まで直すことに依存させるべき箇所ではありません。

---

##### 3. 【重】`SubtypeSite.binders` を問い合わせへ移す番号の順が、Lean と逆になっている

**場所：** [units.md「R10b.03」手順(2)](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L34)、signatures.md「5. 構造の分解」の `SubtypeSite`。

**内容：** `binders` は「外側が先」と定義され、`.03` は外側から `Bound(1)`、`Bound(2)`……として足すと指示しています。

Lean の [`Ctx.extend`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/Context.lean#L228) は新しい束縛を先頭へ追加します。[`telescopeFuel`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean#L170) が外側からこれを繰り返すので、二引数を越えた結果の葉では次の対応になります。

| 対象 | 正しい番号 |
|---|---:|
| 葉の自己 | `Bound(0)` |
| 内側の引数 | `Bound(1)` |
| 外側の引数 | `Bound(2)` |

これは診断の精度だけの問題ではありません。例えば、

```text
from = (a: Pos, b: Integer) -> Integer{v | v == b}
to   = (a: Pos, b: Integer) -> Pos
```

で、`a` の正数という事実を誤って `Bound(1)` に置くと、`b` が正であるという前提を作り、成立しない結果の部分型を証明できてしまいます。

**修正案：** 外側先で `n` 個保存するなら、最終の葉で `binders[i]` の値を `Bound(n-i)` に対応させる規約にしてください。各引数の型内の依存参照、葉の型、外側の事実も、同じ最終文脈へ移す必要があります。

完了条件には一引数だけでなく、**二引数以上で、外側と内側の事実を取り違えると誤受理になる行**を入れてください。

**確度：** 定義から確定します。

---

##### 4. 【重】未確認の `publicBoundary` を空にする処置は、不変へ寄せる処置ではなく検証条件の削除になる

**場所：** [units.md「R10b.10」手順(1)](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L110)、signatures.md 第8節・第15節の9。

**内容：** 「集め方を確かめられなければ空にする」「空は不変に寄せる側なので受理を広げない」という説明は逆です。

Lean の [`CheckVariance.metadata`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/Surface/CheckVariance.lean#L164) は、`requirements` と `publicBoundary` の各要素を全件検査します。`publicBoundary = []` にすれば、その検査は無条件に成功します。推論済みの共変・反変を不変へ変える効果はありません。

例えば、構成子の欄だけなら共変にできても、公開境界に型パラメータの負の出現があれば、その共変の候補は拒否すべきです。境界を空にすれば、その拒否条件が消えます。

**修正案：**

- 公開境界に集める型と極性の規則を、実装前に確定する。
- 完全に収集したメタデータを、推論と検証へ渡す。
- 収集が未確認なら停止する。保守的な代替を採るなら、空の制約を検証済みとせず、当該 data の**変性の列そのものを全不変**にする。
- 同じ欄でも公開境界によって共変を許せなくなる対照行を追加する。

**確度：** 空化によって検証が弱くなる点は確定します。具体的なソース宣言からの収集規則は、計画自身が未確定としている部分です。

---

##### 5. 【重：実入口との包含関係】引数の元の値と呼び出しスロットの関係が欠けており、J-R10b-1 の案 B でも解決しない

**場所：** [units.md「R10b.01」](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L13)、「R10b.04」「R10b.13」、detail.md 第2.1節の P1。

**内容：** この項は、**宣言的規則に反する受理と、現行 `CheckInfer` より広い受理を区別して読む必要があります。**

Rust の計画は、引数がリテラルなら元の項を義務へ保存し、`needPositive(1)` について `0 < 1` を証明して受理します。しかし現行 Lean は、次の手順です。

1. リテラルを基の型 `Integer` として推論する。
2. [`inferExprsFuel`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L555) が、その型をそのまま実引数の型の列へ入れる。
3. [`.call`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L357) が引数を新しい変数へ束縛し、その変数について篩を検査する。

この文脈には「新しい変数が `1` に等しい」という前提がありません。したがって、空の外側文脈での裸の正数リテラル引数について、Rust が証明する問いと、Lean の推論が作る問いが異なります。

宣言的な `E_CallDirect` では、実引数に適切な singleton 型を与える導出を選べます。問題は現行の推論がそれを選ばないことであり、計画 P1 の「実入口の受理に含まれる」という約束に反します。

さらに `.13` の完了条件も、そのままでは実現できません。

```text
f(n: Integer, x: Integer{v | v < n})
f(x: 1, n: 2)
```

自己を `1` に開いても、結論の `n` は `ArgSlot` のままです。[`ValueCtxEntry::Arg`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/crates/benitoite/src/typeck/infer.rs#L299) は型しか持たないため、全引数を先に積むだけでは `ArgSlot(n) = 2` は得られません。

**修正案：** 「値の引数を束縛するとき、元の値との関係を型・文脈に保存する」ことを、**結果型の篩を外へ残す J-R10b-1 とは別の判断・Lean 単位**にしてください。案 B を選んでも必要です。

Lean の引数型・案内と、Rust のスロットの記録を対応させ、裸のリテラル、名前付き引数の並べ替え、別の呼び出しのスロットの非同一性を対照試験にするべきです。単純な値の引数の受理を `.04` で開始するなら、この対応もその前提になります。

**確度：** 型と文脈の構築を読めば確定します。重とした理由は P1 の実入口包含であり、宣言的規則そのものの不健全性とは区別しています。

---

#### Lean の変更・完全署名・範囲の判断に関わる所見

##### 6. 【中】L-R10b.1 は、比較・負号まで宣言的規則を据え置いて実現できる計画になっていない

**場所：** [detail.md「6. Lean の変更／L-R10b.1」](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L367)、同「J-R10b-1」。

**内容：** 第5.2節の現状認識、すなわち比較の結果の篩が `dropBound` で失われ、`if x > 0` から分岐の事実を作れないという見立ては正しいです。問題は、その後の「宣言的規則は既にこの型付けを許す」という見立てです。

[`E_Binary`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/Surface/Rules.lean#L754) は、左右をともに型 `t` で型付けし、結果の部分型検査も `bindParams Γ [t,t]` の下で行います。[`Operator.allowed`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/Surface/Basic.lean#L22) は大小比較の `t` を基の型に限ります。

元の引数へ `E_Refine` で singleton 型を付けても、`E_Binary` の前提に合わせて基の型へ戻すと、結果の検査の文脈にはその関係が入りません。結果のスロットを外側の `x` や `0` に置き換える根拠が残りません。

負号は、[`E_Neg`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/Surface/Rules.lean#L765) の結果型が `t` に固定されています。現行の推論も `outerType` を使わず `t` を返すので、「負号の `outerType` を直す」という記述自体が現行コードに合っていません。

また、値の式なら一律に `{a | v == t}` を導入する説明にも条件が必要です。`E_Refine` は観測用の sort を要求し、Float の比較等号は NaN について反射的ではありません。

**修正案：** 案 A を、少なくとも次に分けて再提示してください。

- 一般の呼び出しで、引数との関係を保存する推論変更。
- 比較・負号で、その関係を保存できるようにする規則・案内・検査器・脱糖との対応の変更。

主定理の最終的な言明を維持できる可能性まで否定するものではありません。しかし、**宣言的規則を変えないことを停止条件にした現単位では完了できません。** 見込みの4〜12時間も、変更範囲を分けた後に見直す必要があります。

**確度：** `E_Binary` の文脈、演算子の許容型、`E_Neg` の結果型から確定します。

---

##### 7. 【中】変性推論の更新規則では反変に到達できず、固定署名にも検証に必要な入力が足りない

**場所：** [units.md「R10b.09」「R10b.10」](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L100)、[signatures.md「8. 変性」](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/signatures.md#L224)。

**内容：** 三点をまとめて設計し直す必要があります。

第一に、全て共変から開始し、更新を「共変→不変、反変→不変」に限ると、反変の候補が一度も現れません。完了条件の「関数の引数の欄は反変」と両立しません。

第二に、構成子の欄だけから推論し、後で `requirements`・`publicBoundary` の検証失敗を内部不具合にすると、欄だけなら共変でも辞書制約から不変が必要になる正常な宣言で止まります。これらは検証だけでなく、推論の制約でもあります。

第三に、固定署名の入力 `AdtTable` と `Resolved` だけでは、その制約を集められません。実在する名前は [`ResolveOutput`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/crates/benitoite/src/resolve/mod.rs#L137) ですが、名前の違い以上に、型付きの宣言や公開境界の型が入力にないことが問題です。[`AdtDef`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/crates/benitoite/src/types/mod.rs#L569) にも、そのメタデータはありません。

**修正案：** 正負の出現を蓄積する格子、または許される変性候補の集合を削る方式など、反変を生成できる有限の推論規則を固定してください。構成子・辞書制約・公開境界をその入力へ含め、検証は収集済みの全条件で行います。

そのための専用メタデータか型付き宣言表を署名へ加え、反復回数の説明も選んだ方式に合わせて直すべきです。**群 A の前に完全署名を凍結するという条件を維持するなら、この決定を `.09・.10` の担当へ先送りできません。**

**確度：** 遷移の不足、既存の型名と保持欄は読めば確定します。新署名の具体形は収集方式の決定に依存します。

---

##### 8. 【中】値の式でない match 対象から事実を作らない制限は、Lean と同じではない

**場所：** [units.md「R10b.28」](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L296)、signatures.md「9. 事実」の `arm_facts`。

**内容：** 計画は「照合する値が値の式でなければ事実を作らない（Lean と同じ）」としています。しかし Lean は、元の式が `Expr.valueOf?` を持つことを条件にしていません。

[`CheckInfer` の `.matchE`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L458) は、任意の対象式を推論した後、その結果を新しい束縛へ入れます。[`scrutObs`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/Surface/Rules.lean#L307) の条件は、その束縛が観測用の sort を持つかです。関数呼び出しの結果を直接 match する場合にも、構成子・欄の事実を利用できます。

これは安全側の縮小ですが、J-R10b-1〜11 に出ていない追加の言語上の制限です。

**修正案：** 全ての match 対象に新しい値の文脈の節を設け、その節から事実を作ってください。元の外側の局所との同一性を利用するかは別の問題です。

制限を残すなら、独立した判断として提示し、`.35` の狭い受理の一覧へ追加する必要があります。

**確度：** 文脈の構築から確定します。

---

##### 9. 【中】match の欄の事実を「等号」とだけ指定すると、sort ごとの契約を落とす

**場所：** units.md「R10b.28」手順(2)、signatures.md「9. 事実」。

**内容：** 「欄の束縛と照合する値の欄の観測の等号」は、全ての欄についての実装仕様にはなっていません。Lean の [`fieldRelation`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/FieldRelationSyntax.lean#L10) は、次のように異なる関係を作ります。

| 欄の種類 | 関係の要点 |
|---|---|
| Integer | 等号 |
| Float / Float32 | 比較等号または両辺 NaN、さらに有限・NaN・±∞・±0の分類の一致 |
| String | 文字列の等号と、バイト長・文字数の一致 |
| List / Bytes / Map / Set | 長さ・大きさの一致 |
| data | 構成子判定の同値 |

さらに [`FieldLink.Valid`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/formal/Benitoite/Release/Refinement/FieldFacts.lean#L26) は、欄の経路、束縛番号、パターンの選択肢などを検査します。

「等号」がこれらの略記なら明確化で済むため、中としました。**Float に無条件の比較等号を前提として加える実装なら、NaN の場合に偽の前提を作るため重になります。**

**修正案：** `fieldRelation`・`FieldLink.Valid` を写すことを手順に明記し、NaN・±0、文字列の二つの長さ、コンテナの測度、data の構成子判定、複数の選択肢を持つパターンを完了条件へ含めてください。

**確度：** Lean の関係が汎用の等号でないことは確定します。「等号」が略記か実装指示かだけが不明です。

---

##### 10. 【中】Top の既知の差を後段へ残す方針と、P1 の無例外の約束が両立していない

**場所：** [detail.md 第2.1節・第2.3節](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L70)、[r10a/method-range-params.md 第8節](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/method-range-params.md#L308)。

**内容：** 申し送りは、節本体内の比較で、Lean の開いた表層は節の範囲変数を Top で覆わない一方、Rust は全ての被覆比較で覆う差を記録しています。核とは一致するという説明ですが、P1 が要求するのは核だけでなく実入口との包含関係です。

この差を R50・D10 へ残し、R10b では被覆規則を変えないことと、「どの単位の後も実入口より広く受理しない」という約束は、記録を残すだけでは両立しません。

**修正案：** 起動時にこの差を表す小さい入力で両入口を照合し、P1 を満たすために必要な処置を依存へ入れてください。既存の分担決定と衝突するため、設計者へ独立して提示すべき点です。

**確度：** 申し送りと計画の不整合は確定します。既知差の具体的な実入口入力を今回再実行した、という指摘ではありません。

---

#### 実装単位・検査・見込みに関わる所見

##### 11. 【中】`.04` の正常な変更だけで、要求されている旧 sweep の「外れ0」が成立しなくなる

**場所：** [detail.md 第7.4節](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L426)、units.md「R10b.04」「R10b.06」。

**内容：** `.01〜.05` の各取り込み後に旧 R10a の台本で外れ0を求める一方、`.04` は E0473 を受理・E0474・E0475へ変えます。新しい期待表を準備する `.06` はその後です。

旧 [`run.sh`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a-stage-fix/sweep/run.sh#L21) は、`either` の行でも第三列の診断符号を必須照合します。例えば [`t00_ident.bnt`](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a-stage-fix/sweep/cases/t00_ident.bnt) は同じ正数契約の引数をそのまま返す形ですが、期待は `either / E0473` です。`.04` が正しく受理すると台本は失敗します。

**修正案：** 台本の複製と期待の独立決定を `.04` より前に移すか、`.04` と期待の移行を同じ単位にしてください。「最終の期待」「受理に移る単位」に加え、**拒否を保ちながら符号だけ変わる段階**も表現する必要があります。

**確度：** 計画、台本、期待表、対象入力から確定します。

---

##### 12. 【中】後の単位の機能を前の完了条件に置いており、単位ごとに閉じられない

**場所：** [units.md「R10b.21〜R10b.25」](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L224)、同「R10b.02」「R10b.03」、冒頭の並べ方の規則。

**内容：**

| 単位 | 完了条件・作業 | 後に残っている前提 |
|---|---|---|
| `.21` | 篩型定数の `0` が E0474 | 定数の型変換に値の文脈を渡すのは `.25` |
| `.24` | `refined type reached type checking` が全位置で0件 | 定数の入口を直す `.25` が未了 |
| `.02` | 新しい `refine_ctx.rs` を使う | `typeck/mod.rs` の宣言変更が許可ファイルにない |
| `.03` | `SubtypeSite` 等を `refine_check.rs` に置いて使う | 当該ファイルとモジュール宣言が許可ファイル一覧から漏れ、宣言追加の明示は `.04` |

現行の定数の型変換は、値の文脈なしで篩へ到達すると内部エラーになります。`.21` の入力は、指定した E0474 を検査する経路まで届きません。これは「届かない経路の試験」を避けるという今回の実装担当への対策にも反します。

**修正案：** 定数の型形成を前倒しするか、`.21` はその時点で到達可能な入力で Equal→Flow を検証し、定数の E0474 と全位置の0件条件を `.25` へ移してください。各新規モジュールの宣言を、それを初めて使う単位の許可ファイルへ追加します。

**確度：** 計画の依存順と現行入口から確定します。

---

##### 13. 【軽】機械的な検査指定に、割当漏れとそのまま実行できないコマンドがある

**場所：** [detail.md 第7.2節](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L401)、units.md `.10・.11・.17・.23・.24・.34`。

**内容・修正案：**

- `.34` は Rust の `diag/codes.rs` を変えますが、work の割当範囲から抜けています。Rust work の対象へ加えてください。
- `.10` の `cargo test ... typeck::tests::variance typeck::tests::refine_check` は、二つのテストフィルタを渡す形です。二コマンドに分ける必要があります。
- `grep -n '...' src/typeck` はディレクトリを再帰検索しません。`rg` または `grep -rn` へ統一してください。
- 明示 `--only` を付けた dry-run では、自動選択による漏れの確認ができません。[07-03](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/design/07-quality/07-03-compiler-testing.md#L328) の規定どおり、分類との比較を目的にするなら `--only` なしの dry-run と固定集合を比較してください。

**確度：** 指定されたコマンドと検査方針から確定します。

---

##### 14. 【軽】見込みの算術は合うが、R20 実績の引用範囲と J-R10b-11 の理由を直した方がよい

**場所：** [detail.md 第9節](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L545)、同 J-R10b-11、[effort-ledger.md の R20 の行](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/effort-ledger.md#L778)。

**内容：** 37単位と処置を加えた **38時間45分〜68時間45分**の算術、上位枠40〜88時間との比較は合っています。一方、引用の細部に差があります。

- R20 の時間を全単位について「7〜46分」とするなら、`.31` の254秒、`.38` の333秒などが範囲外です。
- 台帳には `.01〜.43` に加えて `.04a・.29a` があり、異なる単位 ID は45件です。「44単位」は集計範囲を明示するか修正が必要です。
- J11 の「他の群は篩を書いたプログラムの経路だけを変える」は正確ではありません。群 B の全 data/record の変性処理、群 D の関数型比較・定数・record 更新は共通経路にも作用します。

**修正案：** 実績の母集団と除外行を明示し、能動時間と外側の時間を区別したまま引用してください。性能測定を群 A・C・段末へ減らす案は、共通経路の変更もあることと、退行の切り分けが遅れる代償を示して判断するのが適切です。

所見1〜12の修正、とくに Lean の追加作業と変性の再設計を織り込んだ後に再見積りしてください。R20 の初回実装が短かったことを理由に、現在の枠を縮める根拠はありません。

**確度：** 件数・時間・合計は照合済みです。修正後の所要時間は未見積りです。

---

#### 範囲・判断・検査について確認できた点

##### 義務と後段への分担

上位 plan の受け持ちに R10b を含む **37行の ID 集合は、detail.md 第2.7節と一致**しました。ID 単位の欠落・取り違えは見つけていません。ただし、所見4・7のように、行が存在していても完了条件が義務を満たさないものがあります。[義務の対応表](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L199)

次の分担は、上位計画・申し送りと概ね整合しています。

| 後段 | 残す内容 |
|---|---|
| R30 | 外部結果の篩の実行時検査、`Refinement.check` の δ、範囲列の実行時表現 |
| R40 | 標準署名・標準本体の篩 |
| R50 | 篩付き交換書き出し、差分照合、取得関数の書き出し側 |
| R60 | 診断文言、反例・理由・JSON の表示 |
| R70 | steps の既定値と CLI・設定への接続 |
| D10 | 狭い受理範囲などの総括 |
| V10 | 32ビットの実行照合、最終回帰・公開候補の確認 |

ただし、所見10の「既知の広い受理と P1」の扱いは、この分担の例外として解決が必要です。[範囲の境界と申し送り](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L118)

##### J-R10b-1〜11 の評価

| 判断 | 評価 |
|---|---|
| J1 | **再設計が必要。** 現状認識は正しいが、案 A の変更範囲が不足。引数の関係保持は別の判断として必要 |
| J2 | 五分類を受理・拒否へ写す方針は妥当。文言の細部は今回の対象外 |
| J3 | 構造一致以外は篩を忘れる近似自体は保守的。期待型による枝ごとの検査と、注釈なしの束縛後の推論を混同しない契約が必要 |
| J4 | 推論後の潜在エフェクトで確認する方向は妥当。未解決を受理しない条件を維持する |
| J5 | Lean を読み直して決める案 A が妥当。通常の範囲変数と節の境界の例外を分ける |
| J6 | 案 A の E0821 維持・R30 で解除という境界は妥当 |
| J7 | 案 A は安全側の縮小で、独立した問いになっている。ただし「基の型の実装をそのまま使える」という実用上の説明は辞書選択まで確認する必要がある |
| J8 | 型検査側を R10b、交換を R50 とする案 A は既存の分担と整合 |
| J9 | 両側の区間解析を現状のまま保つ案 A は整合 |
| J10 | 実装した内容を `.36` で設計書へ反映する案 A は妥当 |
| J11 | 測定頻度を選ぶ問いとして独立している。推奨理由は所見14の修正が必要 |

J1案BとJ7が、利用者の書ける形を狭める独立の問いになっている点は適切です。新たに表面化した所見5・8も、同じ扱いが必要です。[分岐する判断](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L462)

##### 実装担当への適合と検査方針

新しいセッションで一単位ずつ実装し、実行結果だけを「済み」とし、取りまとめが完全名と台本を再実行する方針は、提示された担当の癖への対策になっています。Rust work の lib 全件、関連統合、S-T、release_stack の割当も、所見11〜13を除けば大枠は整合しています。[共通指示](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L247)、[検査の割当](https://github.com/tecogonaz0439/Benitoite/blob/c47ba4c620500b30bbae24873807314bfee48913/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L380)

ただし、今回の問題は主に「担当が勝手に弱める」以前に、**指定された手順そのものが必要な前提を省く**点にあります。「Lean と同じ」「全ての葉が `Proved`」という共通原則だけでは防げません。所見1〜4を、それぞれの単位の手順・拒否行・第2.6節の保証対応表へ具体的に反映する必要があります。

---

#### 起動前に必要な修正と全体の結論

群 A の開始前に、少なくとも次を確定してください。

1. **受理経路の契約：** 値による篩の導入の基型前提、出どころだけに篩がある流れ、束縛番号の対応。
2. **Lean の先行作業：** 引数の値とスロットの関係保持を J1 と分け、比較・負号の変更範囲を再決定する。
3. **変性：** 公開境界の収集規則、推論の更新規則、必要な入力を持つ完全署名。
4. **単位の順序：** `.04` 前の台本準備、到達可能な完了条件、モジュール宣言と許可ファイル。
5. **P1 の成立条件：** 既知の Top 被覆差を含め、実入口との包含をどの状態で満たすかを確定する。

`Proved` 以外を受理しない方針は保つべきです。ただし、**必要な義務を作り、正しい値・型・文脈について問い合わせた後でなければ、`Proved` は型検査器全体の健全性の根拠になりません。** 今回はその接続部分に修正が必要です。

**全体の結論：不可。現案のままの実装開始に対する判断です。上記の契約と依存順を計画へ反映し、特に所見1〜7を再レビューすることを、実装開始の条件とします。**

## 取りまとめの判断と処置

2026-11-14。取りまとめの方針（所見 1〜4・7・9・11〜14 は修正案に沿って直す、所見 5・6 は J-R10b-1 を二つの独立した判断に分ける、所見 8 は Lean と同じく全ての対象に値の文脈の節を設ける、所見 10 は独立した判断にする、所見 14 は積み直す）に従い、R10b の下書きを書いた担当（Claude Opus 5.5 のサブエージェント）が再開1で処置した。各所見について Lean と処理系のソースを読んで指摘を確かめ、全て正しいと判断した。「処置しない」とした所見は無い。単位は 37 から 41 に増え（.15・.30・.35 を足し、旧 .09 を二つに分けた）、群の数は 6 のままである。旧と新の番号の対応は [r10b/detail.md](../r10b/detail.md) 第10節にある。

| 所見 | 確かめたこと | 処置 | 変えた箇所 |
|---|---|---|---|
| 1【重】値の項の経路が基の型の検査を省く | `S/CheckInfer.lean` の `coerceExpr` は `s.type ≤ b` の `E_Sub` を子に持つ `E_Refine` を作る | 値の項の経路は、基の型への適合（`decompose(from, b)`）の全ての葉と、頂上の述語の葉の両方の `Proved` を要する。.05 では基の型が構造で等しい場合だけ使う。頂上は証明できるが内側の篩を満たさない拒否の行を置いた | signatures.md 第0・6・7節、units.md .05・.13（`value_route_needs_base_fit`）、detail.md 第2.1節 P2・第2.6節 |
| 2【重】行き先に篩が無い義務を除く選別が逆変を落とす | `flow_pair`・`flow_inner` の `(Fn, Fn)`・`finish_refine_obligations` を読んだ | 三つの役割を一体の規則に固定した（出どころか行き先に篩があれば形だけを比べ、選別は両側を見る）。原則 P4 を足した。出どころだけの引数の篩の拒否、List の忘却の受理、Reference の拒否を対照行にした | signatures.md 第8節、units.md .13、detail.md 第2.1節・第2.6節 |
| 3【重】束縛の番号が Lean と逆 | `Ctx.extend` と `telescopeFuel` を読んだ | `binders[i]` は `Bound(n − i)`、深さ d の型の `Bound(o)` は `Bound(o + n − d)` とした。二引数で取り違えると誤って `Proved` になる行を .03・.08 の完了条件に置いた | signatures.md 第5節、units.md .03・.08 |
| 4【重】公開境界を空にすると検証を削る | `CheckVariance.metadata` と末尾の例（`[(.negative, .tvar 0)]` で共変を拒否） | 未確認のまま空にしない。`@opaque` でない data は欄が公開の境界であり集めるものが無いので空、`@opaque` の data は変性の列を全不変にする案を推す案として J-R10b-12（書ける形を狭める独立した問い）にした。辞書制約は requirements として推論の入力に入れる | signatures.md 第9節、units.md .09・.10、detail.md J-R10b-12 |
| 5【重】引数の元の値とスロットの関係 | `.call` の腕・`inferExprsFuel`・`inferArg`・`E_List` を読んだ | J-R10b-1a として分けた（推す案 A: Lean の推論を先に変える L-R10b.a と Rust の .15）。値の項は Lean の `coerceExpr` の位置だけに持たせ、引数・要素・欄には持たせない。案 B のときに処理系が狭める範囲を明記した。.14 の完了条件を篩の型を持つ局所で書き直した | signatures.md 第2・3・4節、units.md .01・.13〜.16、detail.md 第6節・J-R10b-1a |
| 6【中】比較・負号は推論だけの変更では実現できない | `E_Binary`・`E_Neg`・`Operator.allowed`、推論の `.binary`・`.neg` の腕を読んだ | J-R10b-1b として分け、宣言的な規則の変更が要る Lean の作業 L-R10b.b（12〜30時間、確かめていない）と Rust の .30 を置いた。Float の等号の条件を要件に入れた。.17 は演算子の今の形を固定する | detail.md 第6節・J-R10b-1b、units.md .17・.30 |
| 7【中】変性の推論が反変に届かず、署名の入力が足りない | `S/CheckVariance.lean`・`L/StandardVariance.lean`、処理系の `AdtDef`・`TypeParamDecl`・`ResolveOutput` | 出現の極性の格子による二度の反復（閉路だけの出現は不変に固定して再反復）に直し、`DataVarianceDecl`（欄・辞書制約・公開境界・`@opaque`）と `collect_variance_decls(d: &Decls)` を完全署名に加えた。群 A の前に凍結する契約に入れた | signatures.md 第9節、units.md .09・.10、detail.md 第3節 |
| 8【中】値の式でない match の対象から事実を作らない制限 | `.matchE` の腕と `scrutObs` を読んだ | 全ての対象に新しい値の文脈の節（照合の対象のスロット）を設ける。外側の局所との同一性は Lean と同じく使わない | signatures.md 第2節・第10節、units.md .31、detail.md 第8節「外したもの」 |
| 9【中】欄の事実を等号とだけ書いた | `fieldRelation`・`FieldLink.Valid` を読んだ | sort ごとの関係の表を署名に置き、NaN・±0・文字列の二つの長さ・容器の測度・data・複数の選択肢を完了条件に入れた | signatures.md 第10節、units.md .31 |
| 10【中】Top の既知の差と P1 | LMR 段18 の `ClauseCoverage`、RV-LMR-s18 の F-1、Lean の `Atom.Covers`、処理系の `RangeIndex::covers` を読み、節の本体の中の境界以外の比較で処理系が Lean より広い差が残ることを確かめた | J-R10b-13 として独立した判断にした（推す案 A: 処理系を節の境界の比較だけに合わせる。.35）。P1 に「Lean より広い既知の受理は R10b の中で全て処分する」を足した | detail.md 第2.1節・第2.5節・J-R10b-13、units.md .35、signatures.md 第14節 |
| 11【中】.04 の後に旧の台本の外れ 0 が成り立たない | 旧 `run.sh` は `either` の行も符号を照合する。`t00_ident` の期待は `either / E0473` | 台本の写しと期待の独立の決定を .04（判定の接続 .05 の前）へ移し、`now`・`final`・`moves_at` の列で段階の期待を表す。受理・符号を変える単位が同じ単位で `now` を直す | units.md 冒頭・.04・.05、detail.md 第7.4節 |
| 12【中】後の単位の機能を前の完了条件に置いた | 定数の入口は値の文脈なしで処理系の不具合になる | 定数を .23 へ前倒しし、値の位置の Equal（.24）と grep 0 の条件（.27）を後に置いた。新しいモジュールの宣言を初めて使う単位の触るファイルに入れた | units.md .02・.03・.23・.24・.27、signatures.md 第1.1節 |
| 13【軽】検査の指定 | — | .38 を Rust の work に入れた。二つのフィルタのコマンドを分けた。grep を `grep -rn` に揃えた。`--only` なしの dry-run で自動の選択を見て固定集合と比べる手順にした | detail.md 第7.2節、units.md 冒頭・各節 |
| 14【軽】見込みと J-R10b-11 の理由 | effort-ledger.md の R20 の実装の行 45 件（外側の時間 254〜2,734 秒、中央値 762 秒、和 39,437 秒） | 処置の後の 41 単位で積み直し（Rust 42時間45分〜76時間、中心 約59時間）、Lean を別の行にした。R20 の実績は母集団と除外を明示し、外側の時間と能動時間を分けた。J-R10b-11 の理由を共通の経路の変更に直し、推す案を群 A〜E の各取り込みの後と段の終わりにした | detail.md 第7.5節・第9節・J-R10b-11 |

「範囲・判断・検査について確認できた点」の J7 の評価（基の型の実装が篩型の値の辞書として選ばれるか）は、.27 で確かめて試験に固定し、J-R10b-7 の実用への影響の説明を条件付きに直した。J-R10b-5 は、Lean の `Atom.Covers` で Lean も同じく断ると確かめたので、判断から外して閉じた（detail.md 第8節）。

## 処置の確認（ChatGPT Pro、2026-11-14）

- 対象: 枝 `review/r10b-plan`（コミット `67d77510c2185166567588baeb4ad2f35d797438`）。依頼文は前回と同じ会話に続けて貼った。
- 回答: 設計者が受け取った回答を、次にそのまま写した（見出しの段を二段下げた）。処置は末尾の「処置の確認への処置」の節に書く。

### 回答

**前回の所見1〜4に対する主要な修正は、計画本文・署名・完了条件まで反映されていることを確認しました。** 一方、変性の反復計算、引数スロットと義務の自己値の接続、群 A の途中状態を表す署名には残件があります。

**全体は「条件付き可」と判断します。ただし、現コミットの記載のまま群 A を起動することは勧めません。** 後述の開始条件を先に満たす必要があります。L-R10b.a・b の完了を群 A の開始まで待つ必要はありません。

前回14件の判定は、**解消9件・一部5件・未解消0件**です。今回の残存・追加所見は **中6件・軽2件**です。

対象は指定された `67d77510c2185166567588baeb4ad2f35d797438` に固定しました。[前回からの差分](https://github.com/tecogonaz0439/Benitoite/compare/c47ba4c620500b30bbae24873807314bfee48913...67d77510c2185166567588baeb4ad2f35d797438)は計画・レビュー記録の5ファイルであり、関連する既存の Rust と Lean の定義を照合しています。以下は計画の静的レビューで、R10b の実装を動かした結果ではありません。L-R10b.a・b の詳細計画本体は対象に含めていません。

#### 再確認の所見

前回の番号との混同を避け、今回の所見を **R1〜R8** とします。

##### R1【中】`@opaque` を最後に不変へ変更しており、それを使う data への伝播が欠ける

**場所：** [signatures.md 第9節「変性」規則2〜7](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/signatures.md#L280-L288)、[units.md R10b.10](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L110-L117)

**内容：** 反変まで到達する極性の格子と、閉路だけに現れる引数を不変へ固定して再反復する規則は、前回より明確になりました。しかし、`opaque` の全不変化は規則6の最終出力時に置かれており、規則3の「相手の data の現在の変性」を読む段階には反映されていません。

例えば、次の構成を考えます。これは型の構成を示す記法です。

| data | 設定と欄 |
|---|---|
| `O[T]` | `opaque = true`、欄は `T` |
| `W[T]` | `opaque = false`、欄は `O[T]` |

記載された手順では、最初の反復で両方の `T` が「正」に収束します。その後、規則6で `O` だけが不変になり、`W` は共変のままです。しかし最終的な変性表で `W` の欄を検証すると、`O` の不変な位置を通るため `W.T` には「両方」が要求され、共変では通りません。これは Lean の [`CheckVariance.ty`・`args`](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/formal/Benitoite/Release/Refinement/Surface/CheckVariance.lean#L25-L50) と [`Polarity.compose`・`Variance.accepts`](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/formal/Benitoite/Release/Refinement/VarianceSyntax.lean#L19-L27) から直接確認できます。

検証を計画どおり残す限り、この例は誤受理にはならず、正しい宣言に対して「推論の実装の不具合」が出ます。それでも「推論した結果の検証は必ず成功する」という規則6の説明とは食い違います。

**修正案：** `opaque` の全型引数を、構文上の非出現の引数と同様に、**最初の反復より前に不変へ固定**してください。相手の data の変性を読む全ての箇所で、この固定を優先します。`.10` の完了条件には、opaque な型そのものに加え、それを包む非 opaque の data と、さらに一段包む data を入れてください。

**確度：** 高。記載された反復順と Lean の検証規則を追えば確定します。前回所見7は、この点で一部解消です。第3節で変性の規則を群 A 前に凍結するとしているため、**計画の修正は群 A の開始前**に必要です。

---

##### R2【中】`.15` の `Fact(slot = value)` だけでは、義務の自己値と引数スロットがつながらない

**場所：** [signatures.md 第2・3節](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/signatures.md#L36-L103)、[units.md R10b.15](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L160-L167)、[detail.md 第6節 L-R10b.a](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L355-L364)

**内容：** 前回の重所見にあった「今の Lean が使わない元のリテラルの項で、処理系だけが先に受理する」経路は閉じています。引数位置の `value` を `None` にし、Lean の変更を `.15` の前提にした点は適切です。

ただし、`.15` が指示する操作は、引数の `Arg` の直後へ `Fact(slot_i = value)` を積むことだけです。現在の [`argument_flow`](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/crates/benitoite/src/typeck/calls.rs#L1062-L1096) の義務は `from = a.ty` であり、それを強める指示がありません。

一方、[`leaf_query`](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/crates/benitoite/src/typeck/refine_query.rs#L150-L220) は、義務の自己値 `Bound(0)` と文脈中の `ArgSlot` を別の変数として扱います。したがって `needPositive(1)` について、追加される前提が `slot = 1` だけなら、問い合わせは概ね次の形です。

\[
\mathrm{carrier}(v),\ \mathrm{carrier}(slot),\ slot=1
\;\vdash\; 0<v
\]

`v = slot` も `v = 1` もないので、この問い合わせは証明できません。`.15` の受理の完了条件に届きません。

Lean 側の要件は「束縛の**型**に元の値との関係を持たせる」としているため、Rust 側の具体的な操作がそこまで届いていない状態です。

**修正案：** L-R10b.a が決める反射的な観測の関係を使い、少なくとも次を明記してください。

- 引数スロットに入れる型と、引数の義務の `from` に、同じ関係を持つ型を使う。
- または、スロットそのものを検査対象とする値の義務を明示的に設け、基の型への適合も併せて検査する。
- リストの要素・record の欄についても、スロットの事実と、実際に検査する要素・欄の値が結び付く生成規則を示す。

前者なら、群 A の「引数位置の `value = None`」という契約を維持できます。元の値から得た関係を使い、期待型の述語を出どころへ移すことは避けてください。

**確度：** 高。現在の義務の生成と問い合わせの変数の扱いから確定します。前回所見5は一部解消です。**この点だけなら群 A の開始を止める必要はなく、`.15` の着手前に閉じられます。**

---

##### R3【中】群 A・B の署名に、後の単位で初めて提供する型・関数への依存が残る

**場所：** [signatures.md 第1.1節](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/signatures.md#L21-L31)、第5・7・9節、[units.md R10b.05〜.11](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L58-L126)

**内容：** モジュール宣言の許可漏れは直っていますが、次の提供順が成立していません。

| 利用する単位 | 必要なもの | 計画上の提供時期 |
|---|---|---|
| `.05` の `check_outcome` | 引数型中の `types::variance::Variance` | `.09` |
| `.07` の `decompose` | 同じ `Variance` | `.09` |
| `.10` の変性の推論 | 完成した `builtin_variances` | `.11` |

特に `.05` は、固定署名を守るだけで未作成の型を参照します。`.05` の許可ファイルには `types/variance.rs` と `types/mod.rs` がなく、担当がその場で前倒しすることも認められていません。

また、変性推論の規則3は組み込みの変性表を使いますが、その表の完成は `.10` に依存する `.11` です。部分的な表を使って `.10` を通すと、後で表を広げた際に推論結果と検証結果が変わり得ます。[変性推論の規則](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/signatures.md#L280-L288)

**修正案：** 提供順を次のように分けるのが小さな修正です。

1. `Variance`・`Polarity` の宣言とモジュール宣言を `.03` など、`.05` より前へ置く。
2. `builtin_variances` の完全な表を `.10` より前に完成させる。
3. `.09` は宣言の材料の収集、`.10` は推論・検証、`.11` は data の型引数の分解への接続を担当する。
4. それぞれの許可ファイル・読む署名・完了条件・依存表を一緒に直す。

**確度：** 高。署名と単位順だけで確定します。前回所見12は一部解消です。**群 A の開始前に修正が必要です。**

---

##### R4【中】`.05` で E0473 のまま残す義務を、固定された結果型で表現できない

**場所：** [signatures.md 第7節「判定の接続」](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/signatures.md#L186-L224)、[units.md R10b.05](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L58-L66)

**内容：** `.05` は次の二つを同時に要求しています。

- まだ分解できない義務は E0473 のまま残す。
- `refine_results` には、全ての義務に対応する結果を一つずつ置く。

しかし、`RefineVerdict` は `Accepted`・`Mismatch`・`NotProved`・`QueryFailed` の四通りで、未接続の状態がありません。診断表でも、E0473 に対応する構成子がありません。

`Mismatch` は実際の型の不一致、`NotProved` は R20 の判定結果、`QueryFailed` は問い合わせの失敗です。未実装の構造分解をこれらで代用すると、結果の意味か診断の契約が変わります。特に R20 の `Unknown` は上限超過と係数の表現外に限られており、「R10b の後続単位が未実装」を入れる場所ではありません。[ProofOutcome・UnknownReason](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/crates/benitoite/src/proof/outcome.rs#L162-L171)

**修正案：** `.05`〜`.12` の間だけ使う未接続状態を、結果の契約に明示してください。例えば暫定の `PendingDecomposition` を設け、必ず E0473 に対応させ、`.13` で撤去するか到達0件を完了条件にします。段階用の別の結果型を置く方法でも構いませんが、全義務との番号の対応を保つ形を先に決める必要があります。

**確度：** 高。固定された構成子・診断表・`.05` の完了条件を照合すれば確定します。今回追加で見つかった中間状態の契約不足です。**群 A の開始前に修正が必要です。**

---

##### R5【中】J-R10b-13 の境界比較に、「現在閉じる節が束縛した変数だけ」という条件が不足する

**場所：** [signatures.md 第14節 `covers_at_clause_boundary`](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/signatures.md#L347-L358)、[units.md R10b.35](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L346-L353)

**内容：** J-R10b-13 の決定自体は、P1 を満たす方向です。しかし Lean の境界比較には、比較する場所の限定に加えて、**覆ってよい変数の所属の限定**があります。

[`ClauseCoverage.AtomCovers`](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/formal/Benitoite/Release/Refinement/Surface/ClauseCoverage.lean#L6-L13) は、Top で覆える範囲変数を `i < n`、すなわちその節で新しく束縛した範囲に限っています。一方、計画の署名は次の形です。

```rust
pub fn covers_at_clause_boundary(&self, inner: &Self) -> bool;
```

ここには現在閉じる節の識別子や、その節が束縛した変数の集合がありません。Rust の [`Index::Clause`](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/crates/benitoite/src/types/builtin.rs#L620-L629) は節の `NodeId` を持ちますが、この関数だけでは、その `NodeId` が現在の境界のものか、外側の節のものかを判別できません。

また、`.35` が参照する Lean の [`outer_rejected`](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean#L237-L244) は、外側の**関数**の範囲変数の例です。Rust では `Index::Var` に当たるため、外側の**節**の `Index::Clause` まで誤って覆う実装を検出する対照例にはなりません。

`.35` には外側の範囲変数を覆わないという禁止があるので、完全に従った実装が必ず過剰受理するとは断定しません。問題は、その禁止を実現する責任が完全署名と接続手順に落ちていないことです。

**修正案：** 次のどちらかを固定してください。

- 境界比較に、現在閉じる節の `NodeId` またはその集合を渡す。
- 呼出側でその集合への所属を確認してから、境界用の例外を使う。その前提条件を署名にも書く。

現行の `handle` は比較を直接実行せず [`EffSub` を積み](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/crates/benitoite/src/typeck/effects/handle.rs#L692-L704)、解く段へ渡します。したがって、所属情報をどこで保持し、どの比較で消費するかまで指定してください。既存の `widen_clause_effects` の節集合を使うなら、その対応を明記できます。

完了条件には、内側のハンドラ節の境界で、外側のハンドラ節の範囲変数を Top が覆わない行を追加してください。

**確度：** 高。Lean の `i < n`、Rust の変数表現、計画の署名から確認できます。前回所見10の残件です。健全性に関わる契約なので、**群 A 前の署名の固定時に修正**してください。

---

##### R6【中】既知の P1 違反を `.35` まで残す順序は、「どの単位の後も P1」と両立しない

**場所：** [detail.md 第2.1節 P1](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L63-L71)、[J-R10b-13](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L571-L579)、units.md 冒頭・R10b.07・.08・.35

**内容：** 今回、既知の広い受理を R50 へ残さず、R10b 内で処分する決定になったことは確認しました。しかし、P1 の「どの単位の後もこれを保つ」は残り、実際の修正は群 E の `.35`、依存は `.34` です。

しかも、[`.07` は現在の `RangeIndex::covers` を使い、`.08` は現在の効果の比較を写す](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L80-L98)指定です。そのため、既知の差を残すだけでなく、`.13` で接続する新しい分解にも同じ差を持ち込みます。

「R10b の中で全て処分する」という追記は段末の条件を改善していますが、各単位の後の条件を満たしてはいません。

**修正案：** P1 を維持するなら、`.35` 相当を先行作業へ移してください。R5 の所属条件も併せて閉じ、既存の通常の被覆と境界の被覆を分けてから群 A を開始します。別案として、それまで該当形を拒否する暫定条件を置く方法はありますが、既に J-R10b-13 の案 A が決まっているため、本処置の前倒しの方が明確です。

前倒し後は、開始版・依存表・台本の開始時の期待を合わせて更新してください。

**確度：** 高。各単位後の保証と、既知の違反の処置時期の不一致は文書から確定します。**群 A の開始前に処分が必要です。**

---

##### R7【軽】欄の関係の表で、Character のコード値の一致が抜けている

**場所：** [signatures.md 第10節「欄の関係」](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/signatures.md#L304-L315)、units.md R10b.31

**内容：** Float の NaN・符号付きゼロ、文字列の二つの長さ、容器の測度、data の構成子の判定、`FieldLink.Valid` は明記されました。前回所見9の主要な健全性上の懸念は解消しています。

ただし、表は Character を「等号」だけの行へまとめています。Lean の [`fieldRelation`](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/formal/Benitoite/Release/Refinement/FieldRelationSyntax.lean#L21-L39) の Character の行は、比較の等号と `characterCode` の測度の等号の連言です。

前提を余分に強める誤りではありませんが、「Lean と同じ述語を写す」という表の説明に対して一項不足しています。

**修正案：** Character の行を分け、「比較の等号＋コード値の一致」と書き、`.31` の表に Character の測度の行を追加してください。

**確度：** 高。Lean の定義との直接比較で確定します。前回所見9は、この軽い残件により一部解消です。**群 A の開始条件にはしなくてよく、`.31` の前に直せば足ります。**

---

##### R8【軽】依頼文と機械的な照合に使う表に、小さな不整合が残る

**場所：** units.md R10b.29、signatures.md 第14節、detail.md 第1.1節

**内容と修正案：**

| 箇所 | 残る不整合 | 修正 |
|---|---|---|
| [`.29` の触るファイルと手順](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/units.md#L294-L301) | 手順は `finish_refine_obligations` で確定した型から事実を作るが、許可ファイルに `context.rs` がない | `context.rs` を許可へ加えるか、その変更を担当する先行単位を明示する |
| [署名の件数](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/signatures.md#L336-L355) | `covers_at_clause_boundary` を `pub(super)` の12関数に含めているが、宣言は `pub fn` | 現在の宣言なら公開9・`pub(super)` 11へ直す。R4などの署名修正後に再集計する |
| [入口の状態](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L11-L20) | 分岐する判断が「未回答」のまま | [plan の2026-11-14の決定](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/plan.md#L556)に合わせ、回答済みと記す。Lean の完了待ちと判断待ちを分ける |

これらは設計者へ同じ判断を問い直す必要のある項目ではありません。新しいセッションで単位を実行する担当が、許可不足や未回答の表示で止まらないよう、記載を同期すれば閉じられます。

**確度：** 高。各表と署名・手順の直接照合で確定します。

#### 群 A の開始条件と、Lean の先行作業の扱い

**L-R10b.a を `.15` の前、L-R10b.b を `.30` の前へ置く依存関係は整合しています。** `detail.md` 第6節、単位一覧、各単位の依存、plan の設計者の決定が一致しています。`.14` までの Rust と L-R10b.a、`.29` と L-R10b.b を分けたことにも、今回の対象範囲で問題は見つけませんでした。[Lean の要件と依存](https://github.com/tecogonaz0439/Benitoite/blob/67d77510c2185166567588baeb4ad2f35d797438/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L351-L375)

開始条件は次のように整理できます。

| 時期 | 必要な処置 |
|---|---|
| **群 A の開始前に計画へ反映** | R1 の opaque の初期固定、R3 の型・関数の提供順、R4 の未接続状態、R5 の現在節への所属条件 |
| **群 A の開始前に実装上も閉じる** | R6 の既知の Top の過剰被覆。`.35` 相当を前倒しするか、それまでの受理を防ぐ条件を置く |
| **`.15` の前** | L-R10b.a の取り込みと、R2 のスロット・自己値の接続の具体化 |
| **`.30` の前** | L-R10b.b の取り込み。新しい Lean の規則・推論・検査器との対応を記録する |
| **該当単位の前** | R7 の Character の関係、R8 の許可・件数・状態の同期 |

J-R10b-12 の全不変という制限は、変性の結果が正しく伝播し検証される限り、P1 に反する方向ではありません。J-R10b-13 の制限も、Lean の実入口へ受理を合わせる決定として妥当です。**両決定を問い直す必要はなく、決定を実装できる契約と順序へ仕上げることが残っています。**

#### 前回の所見1〜14の判定

| 前回 | 前回の重さ | 判定 | 確認結果 |
|---:|---|---|---|
| 1 | 重 | **解消** | 値の項の経路が、基の型への適合の全葉と頂上の述語の両方を要求する。`.05` も構造一致の場合に限定され、内側の篩を満たさない対照例がある |
| 2 | 重 | **解消** | `.13` で `flow_pair`・関数型の比較・義務の選別を同時に切り替える。出どころだけの篩、List の忘却、Reference の不変性の対照例もある |
| 3 | 重 | **解消** | `Bound(n−i)` と深さに応じた持ち上げが Lean の拡張順と一致する。二束縛の取り違えを検出する拒否例がある |
| 4 | 重 | **解消** | 未確認の材料を空にする指示がなくなり、J-R10b-12 として公開境界の扱いが決定された。opaque の不変化の伝播は所見7に関係する残件 |
| 5 | 重 | **一部** | Lean より先に元の値の項で受ける経路と、J1の混同は解消。`.15` のスロットと義務の自己値の接続が不足する〔R2〕 |
| 6 | 中 | **解消** | 二項演算・負号には宣言的な規則、案内、検査器、脱糖との対応、証明の変更が必要だと認め、L-R10b.b と `.30` に分離した |
| 7 | 中 | **一部** | 反変に到達する格子、宣言の材料、収集関数の署名は修正済み。opaque の最終変更が他の data へ伝播しない〔R1〕 |
| 8 | 中 | **解消** | 全ての match の対象に新しいスロットを設ける。呼び出しの結果を直接照合する行も追加された |
| 9 | 中 | **一部** | sort ごとの主要な関係と `FieldLink.Valid` は明確になった。Character のコード値の関係が表から抜ける〔R7〕 |
| 10 | 中 | **一部** | 独立した判断 J13 として処分が決まった。現在節への所属条件と、各単位後の P1 を守る処置順が残る〔R5・R6〕 |
| 11 | 中 | **解消** | 台本の準備を判定接続の前へ移し、`now`・`final`・`moves_at` と、受理・符号を変える単位での更新を定めた |
| 12 | 中 | **一部** | 定数の前倒しと既存のモジュール宣言の許可漏れは修正済み。変性の型・表の提供順、`.29` の許可に残件がある〔R3・R8〕 |
| 13 | 軽 | **解消** | `.38` の Rust work、二つのフィルタの分離、再帰的な検索、`--only` なしの dry-run による選択の照合が明記された |
| 14 | 軽 | **解消** | 41単位の和は34時間45分〜56時間30分、処置込み42時間45分〜76時間で一致。R20の指定45行の範囲・中央値・合計も再現でき、共通経路を踏まえた性能測定の理由へ直っている |

#### 全体の結論

**条件付き可。**

前回の中心だった、基の型への適合を省く経路、出どころだけの篩の義務の脱落、束縛番号の逆転は、計画上解消されています。J-R10b-1a・1b の分離と、宣言的な規則の変更が必要な範囲の認識も適切です。

開始条件として残るのは、**変性の固定が周囲へ伝わること、群 A の署名がその時点で成立すること、未接続の義務を正しく表せること、既知の P1 違反を先に閉じること**です。これらを反映すれば、L-R10b.a・b の作業と並行して群 A を開始してよいと判断します。**現コミットの記載をそのまま依頼文として使う段階には、まだ達していません。**

## 処置の確認への処置

2026-11-14。取りまとめの方針に従い、R10b の下書きの担当（Claude Opus 5.5 のサブエージェント）が再開2で処置した。設計者の決定（J-R10b-1a・1b・12・13 の案 A）は変えていない。R5 は処理系のソース（`typeck/effects/handle.rs` の節の型付け、`typeck/solve.rs` の `widen`・`widen_clause_atom`・`effect_accepts`、`types/builtin.rs` の `Index::Clause`）を、R7 は Lean の `fieldRelation` を読んで、指摘が正しいことを確かめた。他の所見も文書の照合で正しいと確かめた。「処置しない」とした所見は無い。単位の数は 41 のままで、旧 .35 を先行の単位 .00 へ移して .35 を欠番にした。

| 所見 | 処置 | 変えた箇所 |
|---|---|---|
| R1【中】`@opaque` の不変化が包む data へ伝わらない | `opaque` の全ての型引数を、構文上の非出現の引数と同じく最初の反復の前に不変へ固定し、相手の data の変性を読む全ての箇所でこの固定を優先する規則にした。.10 の完了条件に、`opaque` の `O[T]`・それを包む `W[T]`・さらに一段包む `V[T]` が全て不変で検証が成功する行（`opaque_invariance_propagates`）を置き、.11 の分解の表にも `opaque` を包む data の行を足した | signatures.md 第9節の規則 2・6、units.md .10・.11 |
| R2【中】`Fact(slot = value)` だけでは義務の自己値とスロットがつながらない | 推す形を「スロットの `Arg` の型と、そのスロットの値の義務の `from` に、同じ関係の型 `R(a, t) = a{v \| rel(v, t)}` を使う」に改めた。義務の `value` は `None` のまま。リストの要素は要素ごとのスロット（`Arg { call: <リストのノード>, index: <位置> }`）、record の欄は欄のスロットに同じ規則を当てる生成規則を書いた。`rel` は仮の名前とし、.15 の着手の前に L-R10b.a の計画に合わせて直すと書いた。非公開の `SlotValue` と `Body.slot_values` を署名に置いた | signatures.md 第2節、units.md .15 |
| R3【中】後の単位で提供する型・関数への依存 | `Variance`・`Polarity` とその三つの関数、`types/variance.rs` と `types/mod.rs` の宣言を .03 へ移した。`builtin_variances` の完全な表を .07 で作り、.10 の依存に .07 を足した。.11 は data の型引数の分解だけにした。.05〜.12 の `check_outcome` には空の `BindingMap` を渡すと書いた | signatures.md 第1.1節・第5節・第7節・第9節、units.md .03・.05・.07・.09〜.11、detail.md 第4.1節 |
| R4【中】E0473 のまま残す義務を結果型で表せない | `RefineVerdict::PendingDecomposition`（.05〜.12 だけ。必ず E0473 に対応）を署名と診断の表に置いた。.13 で構成子と E0473 の発行を撤去し、`grep -rn 'E0473\|PendingDecomposition' src/typeck` が 0、到達が残ればコンパイルが失敗することを完了条件にした。.05 の完了条件に、全ての義務の結果の番号の対応と `PendingDecomposition` の数の照合を足した | signatures.md 第7節・第15節、units.md .05・.13、detail.md 第3節 |
| R5【中】境界の比較に今閉じる節の条件が無い | `RangeIndex::covers_at_clause_boundary(&self, inner, closing: &[NodeId])`・`EffectName::covers_at_clause_boundary`・`effect_accepts` の `closing` の引数を署名に固定した。所属の情報は、`handle` が既存の `widen_clause_effects` で `Solver.widen`（節の本体の効果の変数 → 今閉じる節の列）に保ち、解く段の `effect_accepts` の二つの呼び出し元が `sub.var` の `widen` を `closing` として渡す。他の被覆の比較は通常の `covers`（Top は節の範囲変数を覆わない）とし、全ての呼び出し元の分類表を .00 の記録に置く。完了条件に、内側のハンドラの節の境界で外側のハンドラの節の範囲変数を Top が覆わない行と、外側の関数の範囲変数の行（Lean の `outer_rejected`）を分けて置いた | signatures.md 第14節、units.md .00、detail.md 第1.2節・第3節・第5.1節・J-R10b-13 |
| R6【中】既知の P1 違反を .35 まで残す順序 | 旧 .35 の処置（R5 の所属の条件を含む）を群 A の最初の単位 R10b.00 へ前倒しし、旧 .35 の節は「.00 へ移した」と欠番で残した。.00 の開始版は B_WORK `35f7b097b`。旧 .34 の内容（Top と宣言の範囲変数の組・O074・O165）は被覆の規則の変更に要らないことを確かめ、.00 の依存を無しにした。R10a の台本は .00 の後にも走らせ、変わる件は .04 の開始の期待に使う。.07・.08 は .00 の後の通常の被覆を使い、節の境界の被覆を使わないと書いた。群の一覧・見込み・検査の割り当て（release_stack は群 E の最後の .34）を直した | units.md .00・.07・.08・.35、detail.md 第2.1節・第2.5節・第4.1節・第4.2節・第7節・第9節・第10節 |
| R7【軽】Character のコード値の一致が抜けている | 欄の関係の表の Character の行を、比較の等号と `characterCode` の測度の等号の連言に分けた。.31 の完了条件に Character の行を足した | signatures.md 第10節、units.md .31 |
| R8【軽】許可・件数・状態の不整合 | .29 の触るファイルに `context.rs` を足した。件数を公開の関数 10（`covers_at_clause_boundary` の二つを含む）・`pub(super)` 11・非公開の型 5・暫定の構成子 1 に数え直した。detail.md 第1.1節の判断を回答済みとし、Lean の完了待ちを別の行にした | units.md .29、signatures.md 第15節、detail.md 第1.1節・第3節 |

見込み: 単位の積上げは 35時間〜57時間15分、Rust の計は 43時間〜76時間45分（中心 約60時間）になった（再開1より 15〜45 分増。.00 は旧 .35 より上下とも 15 分増、.07 と .15 の上端の増、.11 の上端の減）。Lean の L-R10b.a・b の見込みは変えていない。新しく設計者に問う判断は無い。
