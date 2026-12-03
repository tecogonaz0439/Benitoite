# RV-R20-plan: R20 の詳細の計画のレビュー（ChatGPT Pro）

- 対象: `review/r20-plan`（コミット `7e928ac2760f3fc206ac5bc45d0309321d66cf61`）。R20 の詳細の下書き（Claude Opus 5.5 のサブエージェント）。依頼文は取りまとめの案を設計者が了承したもの。
- 回答: 設計者が受け取った回答を、次の「回答」の節にそのまま写した（見出しの段を二段下げた）。回答の中のリンクは公開のリポジトリの指定コミットを指す。
- 処置: 末尾の「取りまとめの判断と処置」の節に書く。

## 回答

### R20 実装前計画のレビュー

**結論は「条件付き可」です。ただし、現稿のまま群 A を起動することは勧めません。** 探索と検査器を分離し、検査器だけで受理を決める方針、R10b 以降との大枠の分担、失敗を受理へ変えない共通指示は適切です。一方、固定する署名では実現できない steps の契約、Lean の異なる入口の混同、後続単位の機能を要求する完了条件があり、実装開始前の修正が必要です。

対象は指定コミット `7e928ac2760f3fc206ac5bc45d0309321d66cf61` です。確認方法は、対象5文書と前提資料、Lean の定義・有限規則、現在の Rust の照合、および実績集計の再計算です。Lean の証明本体の再監査や、未実装の R20 の動作検証を行ったという意味ではありません。

**重の確定所見はありません。** 計画から必然的に偽の含意を受理すると確定できる箇所は見つかりませんでした。ただし、以下には健全性を守るために先に固定すべき契約と、検査の省略を捕まえられない反例があります。内訳は **中11件・軽2件・情報1件** です。

以下の `r20/`、`l30/` などは、ご指定の「改造」ディレクトリからの相対パスです。

---

#### 1. 中 — `checkIn` に対応するとするには、検査器の入力と検査項目が足りない

**場所：** [signatures.md 第12.2・12.3節、第21節の #10](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/signatures.md#L435-L465)、[units.md R20.16](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/units.md#L184-L195)。

**内容：** 計画は、前提・結論・証明書内の述語の sort と、証明書内の `FieldRef` が問い合わせにも現れることを確かめ、これを Lean の上層の `checkIn` の sort・宣言検査に対応させています。しかし、Lean の要求はそれより強いものです。

- 等号の証拠では、端点だけでなく `Trans` の中間項と各子の sort・mode・宣言を検査します。`Integer` mode なら端点の sort は Integer でなければなりません。
- 置換では、穴を持つ述語 `p` をそのまま調べるのではなく、`p.open t` と `p.open u` の sort・宣言を調べます。
- `FieldRef.Declared` は、参照の出現だけでなく、**その受け手の名目上の型、型引数、構成子、欄位置、欄の結果の sort** を照合します。`VarSorts` の `Sort::Data` だけからは復元できません。根拠は [EqCertificateTyping.lean](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/formal/Benitoite/Release/Refinement/EqCertificateTyping.lean#L13-L81) と [Declared.lean の `FieldRef.Declared`](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/formal/Benitoite/Release/Refinement/Declared.lean#L38-L41) です。

例えば、置換述語を `True`、両端点を `Boolean(true)`、mode を `Integer`、等号の証拠を `Refl` とする証明書は、述語の sort 検査と raw の構造一致だけでは通りますが、Lean の等号の上層検査は拒否します。

これは **raw の論理的健全性を破る例ではありません**。結論は `True` です。しかし、「上層の `checkIn` と同じ条件を検査する」という対応は成立していません。

**修正案：** 群 A より前に、対応対象を明確にしてください。R20 が上層検査まで受け持つなら、必要な型・宣言情報を渡す抽象的な文脈と、途中の等号・置換後の述語の検査を署名へ追加する必要があります。上層検査を R10b 側に分けるなら、R20 は raw の対応までと明記し、証明書内の途中項まで含む検査を R10b の義務として残してください。未確定 #10 を `.16` まで延期するのは遅いです。

**確度：** 定義と署名を読めば確定します。偽の含意の受理を実証した所見ではなく、受理条件の対応と責任分担の不足です。

---

#### 2. 中 — `StepMeter` の固定された欄では、Lean の予約と `finish` の操作列を再現できない

**場所：** [signatures.md 第2節](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/signatures.md#L54-L101)、`units.md` R20.01、`detail.md` 第2.5節「L30 情報2」。

**内容：** `StepMeter` が持つのは `limit・used・reserved・next・sink` だけであり、**未消費の予約の ID と `Cleanup` の一覧を保持しません**。一方、Lean の `destroy` は指定した ticket が `pending` にあることを検査し、`rollback_all` は残った ticket を一つずつ破棄します。[StepAccounting.lean](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/formal/Benitoite/Release/Refinement/StepAccounting.lean#L28-L69)

`reserved` という個数だけでは、`finish` がどの ID・種類の `Destroy` を `ActionSink` に記録すべきか分かりません。`ActionSink` は書き込み専用で、既定の `NoRecord` は履歴を保持しないため、そこから復元することもできません。

また、`Ticket` を `Clone`・`Copy` にしないことだけでは、別の計上器への混入を防げません。例えば、計上器 A の `Body` の ticket を計上器 B の `destroy` に渡すことは、固定された型では可能です。B に同じ番号の `Handle` の予約しかなければ Lean は malformed としますが、Rust の `destroy` は失敗を返す署名にもなっていません。

**修正案：** 未消費予約を識別できる状態を持たせ、`finish` が残りを一度ずつ操作列へ記録できるようにしてください。異なる計上器の ticket の混入は、型で不可能にするか、所属を検査して失敗を返す契約が必要です。テストでは使用数だけでなく、記録を再生した後の予約集合と状態の妥当性も比較してください。

**確度：** 固定された欄・署名と Lean の状態遷移の比較で確定します。群 A の最初に直すべき点です。

---

#### 3. 中 — 「処理直前の計上」と両立しない署名・手順がある

**場所：** [signatures.md 第14.2節](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/signatures.md#L493-L501)、第3.1節、第10.1節、`detail.md` 第4.0節3。

**内容：** `field_relation` は `meter` を受け取らず、述語を作った後で節数を数え、呼び出し側が `work_many` で計上すると明記されています。これは共通指示の「steps を数えずに処理し、後で使用数だけを足す」ことの禁止と、L30 の「実際の各基本操作の直前に予算と予約を確認する」契約に直接反します。[l30/l/r20-contract.md「全実作業との照合を受け持つ読者」](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/l30/l/r20-contract.md)

構成子列が長い場合、上限が尽きていても述語の構築を先に終えてしまいます。後から正しい総数を加えても、停止した接頭辞の契約は満たせません。

同じ観点で、可変長の `Vec` を持つ `WideInt` の `neg(&self) -> Self`、`key_coefficients(n, key) -> Vec<i128>` などにも、走査・複製・生成をどう計上するかの契約が必要です。「呼ぶ側で計上」とだけ書くと、今回の禁止事項と衝突します。

**修正案：** 可変長の仕事を行う関数には計上器を渡し、各処理の直前で停止できる形にしてください。既存の `bind`・比較などを使う場合も、計上を伴わない走査を隠さない実装方法を先に定める必要があります。これは `.42` の一覧作成で初めて発見する事項ではなく、署名固定時に解決する事項です。

**確度：** `field_relation` の不一致は文面から確定します。他の関数については、計上方法を固定しないままでは実装者の判断が必要になるという指摘です。

---

#### 4. 中 — 既存の再帰処理の再利用と、深さに依存しないスタックの完了条件が両立していない

**場所：** `detail.md` 第1.2節・第7.1節、[units.md R20.10・R20.15](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/units.md#L113-L182)、R20.35・R20.42。

**内容：** 現在の Rust には次の再帰が残っています。

- `Pred::bind` の `Not` の腕は再帰呼び出しです。
- `Pred::check_sorts` の `Not` の腕も再帰呼び出しです。
- `Term` は `Box<Term>` を含む木で、`Clone`・比較・Hash などを導出しています。深い項の解放も再帰します。

これらは [refine.rs の型定義](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/crates/benitoite/src/types/refine.rs#L185-L244) と [bind・sort の実装](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/crates/benitoite/src/types/refine.rs#L1420-L1527) で確認できます。

特に `.10` は、鍵の数に比例する深さの `Add(Scale(c,k), 残り)` を**内部で生成**します。そのため、ソースの入れ子の制限だけでは回避できません。既存 `refine.rs` の変更を `arg_slot` だけに限定しながら、これらを安全に走査・置換・破棄する単位がありません。

また、`.42` の深さ 100,000 の測定は、steps が十分でなく入口で停止すると、調べたい再帰経路に届かないまま成功し得ます。

**修正案：** sort 検査、`open`、項の複製・構造比較、内部生成項の解放を、どこで明示スタック化するかを群 A で決めてください。既存実装を広げるか、proof 側で専用処理を持つかに応じて単位と変更範囲を追加する必要があります。深い入力の検査には、十分な steps と、対象処理・後始末まで到達したことの確認を含めてください。

**確度：** 再帰の存在と再利用方針は読めば確定します。実際に失敗する深さや最大スタック量は未測定です。

---

#### 5. 中 — 平らな配列は木ではなく共有 DAG を表せるため、O018 の計算量と再検査の契約を先に決める必要がある

**場所：** [signatures.md 第4節 `CertificateTree`](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/signatures.md#L146-L208)、`detail.md` 第2.1節 #3、第2.5節 O018。

**内容：** 「子の番号が親より小さい」は循環を防ぎますが、同じ子を複数回参照することは防ぎません。したがって、「Lean の木と一対一に写せる」という説明は、そのままでは正確ではありません。

例えば、同じ子を左右に参照する `EqNode::Trans` を重ねると、配列の節数は O(n) でも、木としての展開・再検査回数は指数的になります。[plan.md の O018](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/plan.md#L234-L235) にある「証明書サイズ×係数数に線形」の「証明書サイズ」を何で数えるのかが未確定です。

一方、これを節番号だけのメモ化で直すと危険です。次の負例を追加すべきです。

```text
前提: [(x ≤ 0) ∨ (1 ≤ x)]
結論: x ≤ 0
証明書の節: [Use(0), Cases(0, 0)]
根: 1
```

左枝の `Use(0)` は成功しますが、右枝の前提は `1 ≤ x` なので失敗しなければなりません。同じ節番号の成功を別文脈へ流用すると、偽の含意を受理します。現計画はそのようなメモ化を指示していないため、現時点の重の所見とはしていません。

**修正案：** 共有を禁止して木に限定するか、共有を許す場合のサイズ指標・展開計上・文脈を含む再検査規則を固定してください。等号では端点・mode も文脈の一部です。この判断は `.04` より前に必要です。

**確度：** 配列表現が共有を許すこと、展開量と配列長が異なることは確定します。メモ化による誤受理は、将来その弱め方を入れないための具体的な負例です。

---

#### 6. 中 — `legacySix` の受理期待が公開入口と矛盾し、B01/B02 にも未記録の受理差がある

**場所：** [checker-cases.md 第9節・行43](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/checker-cases.md#L87-L97)、`units.md` R20.16・R20.19、`signatures.md` 第12.3節。

**内容：** 公開入口は `CertificateKernel.check (ofConjuncts premises) goal` に対応するとされています。この入口は最初に前提を `conjuncts` へ分解します。

しかし、Lean の `legacySix` は、**分解前の前提を受け取る `Certificate.check`** の例です。前提 `[truth ∧ (truth ∨ truth)]` に対し、証明書の最初は `Consume` です。計画の公開入口を通すと前提は `[truth ∨ truth]` になり、その `Consume` は必ず拒否されます。したがって行43の「同じ証明書を受理」は実現できません。[CertificateKernelExamples.lean](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/formal/Benitoite/Release/Refinement/CertificateKernelExamples.lean#L90-L98)、[Conjunction.lean](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/formal/Benitoite/Release/Refinement/Conjunction.lean#L6-L14)

また `.19` の「参照が空でない葉は sameObservation 以外を断る」は、Lean の B01/B02 と異なります。`closed` と `lengthNonnegative` は、旧成功を保つため、未使用の引数・参照を許します。一般の候補照合にも例外があります。[BuiltinLogic.lean `PreparedLeaf.checkRaw`](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/formal/Benitoite/Release/Refinement/BuiltinLogic.lean#L234-L250)

**修正案：** テストごとに比較する Lean の入口を明記してください。R10b 向けの入口を現在の `LogicCertificate.result` に合わせるなら、正規化後の前提で受理される証明書を公開入口の対照に使い、raw の成功例と混同しない形にします。B01/B02 は Lean と同じ特別扱いを明記するか、意図的に狭める決定として記録してください。

**確度：** Lean の入口と規則を読めば確定します。いずれも安全側の拒否または対応表の不整合であり、偽の含意の受理ではありません。

---

#### 7. 中 — 反例表の一部が狙った検査へ届かず、検査を弱めても通る

**場所：** [checker-cases.md 第3・5・7節](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/checker-cases.md)、`units.md` R20.23・R20.36。

**内容：**

| 行 | 問題 |
|---|---|
| 10 | 左枝の `x ≤ −1` は係数が非零なので、左の `CloseLinear` だけで `NotContradiction` になります。右枝を検査しない実装でも、このテストは通ります。 |
| 11 | 右枝で `y ≤ 0` を consume するかどうかで、番号 k が範囲外なのか、別の事実として再利用されるのかが変わります。略記のままでは期待理由を固定できません。 |
| 29・30 | 冒頭の記法どおり x・y を Integer とすると、`Member` の sort 検査で先に失敗します。`AtomMismatch`・`WrongFactKind` に到達しません。 |
| 35 | `f(x)` に対応する関数呼び出しの `Term` はなく、単に Integer の穴を `len(□)` の引数にすると sort 不一致も起きます。`RewritePosition` だけを検査する入力になっていません。 |

`Member` の値に許される sort は現在の [refine.rs の `Pred::check_sorts`](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/crates/benitoite/src/types/refine.rs#L1485-L1526) で確認できます。

**修正案：** 行10は左枝を `0 ≤ −1` など正常に閉じる枝にし、右枝の失敗へ必ず到達させてください。行11は consume の有無と実際の番号を固定します。行29・30は対象の sort を明記します。行35は、例えば `ListLength(ListValue([Some(□)]))` の要素位置を書き換える形なら、Integer の x・y のまま sort を通し、禁止された置換位置を検査できます。

さらに、循環・将来参照の現在の例は反証配列に偏っています。証明書配列・等号配列・配列をまたぐ参照の各検証経路、および所見5の共有節の別文脈での再検査を追加してください。

`.36` の五分類についても、`is_proved` だけでなく、結果の構成子と理由を直接比較する必要があります。`Refuted` と `Unproved`、二種類の `Unknown` の取り違えは、どれも `is_proved == false` で通ってしまいます。

**確度：** 行10・29・30の先行失敗は規則から確定します。行11・35は、実装担当が補完しなければ入力を一意に作れないという確定した不足です。

---

#### 8. 中 — 単位の依存順に、前方依存と達成不能な完了条件がある

**場所：** [units.md 群A・C・E・F・G](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/units.md)、`detail.md` 第4.2節、`signatures.md` 第21節。

**内容：** 「その単位の依頼だけで実装し、指定したファイルだけを変更し、署名を変えず、完了条件を満たす」という運用では、次の箇所で止まります。

| 単位 | 必要なもの・要求 | 後続単位または固定署名との不一致 |
|---|---|---|
| .04 | `Malformation`、構成子列挙テストの `NnfNode` | 担当単位はそれぞれ .05・.09 |
| .05 | `VarSorts` による `SortCtx::arg_slot` の実装 | トレイトへの追加は .38 |
| .12 | `Malformation::UnsupportedNode` で仮拒否 | 固定 enum に存在しない |
| .14 | `check_raw` の仮拒否を `Malformation::LeafRejected` で返す | 署名は `Result<bool, ProofStop>` |
| .16 | Lean の measure・boolean の成功例を受理 | 必要な葉は .14 で仮拒否、完成は .19 |
| .24 | `x ≤ 0 ∧ 1 ≤ x` を consume だけで閉じる | 係数非零の二式が残るため combine が必要。算術接続は .27 以降 |
| .29 | `ArgSlot` を使う証明書を検査器に通す | sort の接続は .38 |

特に `.16` の完了後に群 D を始めるため、葉の実装と群 C の完了条件は循環しています。

加えて、`.38` が直すとしている `Term::sort` の腕とは別に、現在の Rust には `check_references` の `ArgSlot` 拒否もあります。こちらを残すと、List・Map・Set・Data の snapshot 内の `ArgSlot` は引き続き `UnboundVar` になります。[refine.rs](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/crates/benitoite/src/types/refine.rs#L1226-L1335)

**修正案：** 共通データ型・エラー型・`SortCtx` 拡張を先に置き、葉の実装をその受理テストより前へ移してください。仮拒否は固定署名で表せる値に限定します。`.24` では既存 fact だけで閉じられる定数矛盾を使い、現在の算術矛盾は算術接続後の必須条件へ移します。

J-R20-4 と未確定 #6 は群 A より前に決め、`arg_slot` を読む二つの経路の変更を含めてください。実装担当にテストの緩和や署名変更で解消させる問題ではありません。

**確度：** 文書の依存順・署名と現在の Rust を読めば確定します。

---

#### 9. 中 — 要素が未観測の列を「元の値で検証済みの反例」とする条件が不足している

**場所：** [units.md R20.34](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/units.md#L412-L434)、`detail.md` J-R20-2、`signatures.md` 第5・6節。

**内容：** `.34` は長さ n の列を「要素は未観測」のまま実現可能とします。しかし、L30 の申し送りは、未観測の snapshot を実反例とせず、元の値に実現できたものだけを反例としています。[l30/l/r20-contract.md「反例候補の実現確認」](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/l30/l/r20-contract.md)

`LogicQuery` は sort しか持たないため、元の列の要素型を知りません。例えば元の型が `List[Integer{v | false}]` なら、長さ1の snapshot は論理の観測モデル上では作れても、その型に属する具体的な列の値は作れません。

これは `Proved` の健全性の問題ではありません。**「反例」が論理問い合わせのモデルなのか、元の Benitoite の型に属する具体値なのか**という診断契約の問題です。

**修正案：** J-R20-2 の案 A をそのまま承認せず、この区別を設計者の判断に含めてください。具体値の反例を約束するなら、必要な型情報・要素を構築できる証拠を渡すか、確認できない非空列を `Unproved` にします。論理問い合わせ上の反モデルに限定するなら、D36・R60 の表示と `Counterexample` の意味をその範囲へ揃えてください。Bytes は実際の byte を埋めた値として扱えます。

**確度：** 申し送りと計画の文面の不一致は確定します。空の要素型の例は、元型に属する具体値の反例を名乗る場合の問題を示しています。

---

#### 10. 中 — 深い入力のテストを通常 lib に置く方針が、07-03 と異なる

**場所：** [detail.md 第7.3・7.4節](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/detail.md#L302-L335)、第4.0節3・7、`units.md` R20.04・.06・.09・.14。

**内容：** 07-03 は、深い入れ子で非再帰性や空間の性質を確かめる「大きさそのもの」のテストに、`#[ignore = "long: ..."]` を要求しています。これは「10秒を超えるか」とは別の条件です。[07-03「長い対象と方針の自己検査」](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/design/07-quality/07-03-compiler-testing.md#L430-L440)

R20 は100,000段の解放・走査・否定・証明書のテストを通常 lib に置くと明記しており、直接食い違います。共通指示の `#[ignore]` 禁止も、規定に従って最初から長いテストとして配置することまで禁止しています。

**修正案：** 該当するテストを規定の長いテストとして配置し、作成単位で完全名を指定した `--ignored` の実行と、縮小した gc-stress 構成の実行を割り当ててください。共通指示は「失敗を隠すための事後的な ignore 化」を禁止する形に直します。既存 `release_stack` の10件を変える必要はありません。

**確度：** 文書比較で確定します。

---

#### 11. 中 — 32ビットの実行照合という引継ぎ条件が、`cargo check` と未確認の記録に置き換わっている

**場所：** [units.md R20.40](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/units.md#L488-L495)、`detail.md` 第2.5節「L30 J30-1」。

**内容：** L30 の契約は、32ビット構成での `i128` と `usize` への変換の**実行照合を R20 の受け入れ条件**としています。[r20-contract.md「保存幅」](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/l30/l/r20-contract.md#L7-L15)

ところが `.40` は、32ビット target があっても `cargo check --target` のみです。`cargo test` はホスト構成であり、target がなければ未確認と書くだけで完了条件を満たします。未確認を正直に残す方針は適切ですが、L30 から渡された受け入れ条件を閉じたことにはなりません。

**修正案：** 32ビット環境または runner で係数境界・除算・添字変換の代表を実行する工程を指定するか、設計者の判断で実行照合の受け持ちを V10 等へ移し、R20 では未閉鎖として記録してください。新しい target の無断導入を求める必要はありません。

**確度：** 引継ぎ条件と完了条件の比較で確定します。

---

#### 12. 軽 — 実績集計が、除外した待ち時間を再加算し、行数を起動数と数えている

**場所：** [results.md 第4節](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/results.md#L54-L66)、`detail.md` 第9.2節。

**内容：** 記載された集計規則を再計算すると、34行が58,668秒、27行が35,012秒となり、約16.3時間・約9.7時間という記載を再現できました。

ただし、[effort-ledger.md の R10a.17](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/effort-ledger.md#L612-L614) は「1,771秒。ピークの待ち19,692秒は除く」です。この **19,692秒まで加算**されています。

それを除いた記録値の和は、新規扱い10.83時間、処置扱い9.73時間、合計20.55時間です。同じ計算による見込み比は約0.62〜0.87で、記載の約26時間・0.8〜1.1とは異なります。また、34・27は台帳行数であり、一行に複数起動を含むため起動回数ではありません。不明な処置時間もあり、20.55時間を厳密な総時間とは呼べません。

**修正案：** 除外待ち、不明時間、台帳行数、実起動数を分け、再現可能な集計台本か抽出表を保存してください。42単位の積上げと処置込みの合計の足し算自体は一致しました。実績比を一律に掛けない方針なので、この誤りだけで R20 の枠を変更する必要まではありません。

**確度：** 集計を再現した確定所見です。

---

#### 13. 軽 — 探索順が「受理を広げも狭めもしない」という説明は、有限 steps の下では成り立たない

**場所：** [detail.md 第8節「外したもの」](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/detail.md#L423-L426)、J-R20-3。

**内容：** 探索順や補題適用順が変わると、同じ上限で証明書の発見・検査まで到達するかが変わるため、R10b 接続後の `Proved` と `Unknown`／`Unproved` の境界は変わり得ます。変わらないのは、検査器が正しい限り、成功した証明書の論理的健全性です。

J-R20-3 の案 A も、問い合わせ間の予算の取り合いはなくしますが、R10b が問い合わせをどう作るかによる受理差をすべてなくすものではありません。

**修正案：** 探索順を実装の細則とすることは維持できますが、理由を「健全性を変えない」に直し、有限上限での受理・使用数は変わり得ると記載してください。R70 の測定では問い合わせの単位と探索方式を識別できるようにします。

**確度：** 有限予算の下での手続きの性質から確定します。

---

#### 14. 情報 — 義務30行の列挙と、後段との大枠の分担に漏れは見つからなかった

**場所：** [detail.md 第2.2・2.5節](https://github.com/tecogonaz0439/Benitoite/blob/7e928ac2760f3fc206ac5bc45d0309321d66cf61/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/detail.md#L96-L159)、`plan.md` の段の表・義務の対応表、L30・L70 の申し送り。

**内容：** plan の受け持ち欄に R20 を含む18行、横断的な記録3行、L70 の #9〜#11、L30 の申し送り6行という30行の列挙は一致しています。次の境界も概ね整合しています。

| 残す仕事 | 段 |
|---|---|
| E0473 の置き換え、型の構造分解、実際の型検査への接続 | R10b |
| 実行時の `Refinement.check` の δ | R30 |
| 標準本体の篩契約 | R40 |
| 交換の書き出し、Rust と Lean の有限比較 | R50 |
| 診断の符号・文言・JSON | R60 |
| CLI・設定、既定 steps の測り直し | R70 |

ただし、**行が存在することと、書かれた完了条件が義務を満たすことは別です**。O017・O018・O026・L30 J30-1 などは、上の所見に従って完了条件を直す必要があります。

**修正案：** 行の追加・削除による整理より、現在の ID を保って受け入れ条件と未閉鎖の受け持ちを修正してください。

**確度：** 文書照合で確認しました。

---

#### J-R20-1〜7 の推す案について

| 判断 | レビュー結果 |
|---|---|
| **J-R20-1：data の観測原子** | **案 A でよい**と考えます。Lean の部分集合にする方針は健全性を保ちます。ただし、所見6の B01/B02 の差も別途処分し、意図した差の一覧を完全にしてください。 |
| **J-R20-2：反例の範囲** | **案 A は修正が必要**です。所見9の「観測モデルの反例」と「元型に属する具体値」の区別を判断に含めてください。 |
| **J-R20-3：steps の単位** | **案 A を支持**します。Lean の問い合わせごとの上限と合わせやすい形です。ただし「一つの条件」の意味を利用者向けの設定・診断にも一貫して写し、分解への非依存性は限定して説明してください。 |
| **J-R20-4：`SortCtx::arg_slot`** | **案 A を支持しますが、決定と実装を群 A より前へ移す必要があります。** `check_references` 側も含めてください。 |
| **J-R20-5：`pub mod proof`** | このリポジトリの既存方針に合わせる案として妥当です。ただし、公開前に所見1・2・5の入力・所有・証明書契約を固定する必要があります。 |
| **J-R20-6：short のまとめ実行** | 型検査へ未接続の群をまとめる案には合理性があります。承認後、plan の「全取り込み」と実際の割り当てを同時に一致させてください。 |
| **J-R20-7：レビュー担当** | 検査器を重点配分する方針は妥当です。今回見つかった契約上の問題は群 A に集中するため、群 A の独立レビューと処置確認も省けません。担当モデルの名前だけを品質の根拠にはしない形が適切です。 |

#### 全体の結論

この計画の良い点は、探索の失敗と検査器の拒否を区別し、受理の責任を小さな検査器へ集め、担当が検査を弱める典型例まで明記していることです。その方針は維持できます。

実装開始の前提として、特に次を直してください。

1. **群 A で固定する契約**：raw／上層検査の境界、予約の所有と操作列、計上可能な署名、深い項の扱い、共有証明書の規則。
2. **単位と検査の依存順**：各単位が、その時点のソースと固定署名だけでコンパイルでき、完了条件へ到達できる順への修正。
3. **受け入れ条件**：Lean の正しい入口に対応する成功例、狙った拒否理由へ到達する反例、長いテストの配置、32ビット実行照合の受け持ち。
4. **設計者に返す判断**：J-R20-2 の反例の意味と、前倒しする J-R20-4。修正で増える作業を見込みへ戻すこと。

これらは、実装担当が各単位の途中で署名変更や例外を相談して解消するには影響が広い事項です。**修正した計画を確認してから群 A を始めることを条件として、全体の結論は「条件付き可」です。**

## 処置の確認の回答（ChatGPT Pro）

- 対象: `review/r20-plan`（コミット `944ab3e02a7a38fc87f07166b06d6ebea0f3125d`）。再開1（所見の処置）と再開2（設計者の決定の反映）の後の計画。
- 回答: 設計者が受け取った回答を、次にそのまま写した（見出しの段を二段下げた）。

**結論は「条件付き可」です。** J-R20-8 の根拠は Lean の定義と一致し、J-R20-1 の案 B も、構成子名を表す設計としては妥当です。一方、前回の所見 **3・7・8・12 は残件があり、現稿のまま群 A を開始することは勧めません。**

今回、計画どおり実装すると偽の含意を Lean より多く受理する、という**重の確定例は見つかっていません**。残る主な問題は、固定署名と計上規則の衝突、Lean と一致しない試験の期待、単位の変更範囲では達成できない完了条件です。

対象はコミット [`944ab3e02a7a38fc87f07166b06d6ebea0f3125d`](https://github.com/tecogonaz0439/Benitoite/commit/944ab3e02a7a38fc87f07166b06d6ebea0f3125d) に固定しました。以下の場所は、特記しない限りこのコミットのものです。

#### 1. 前回の所見 1〜13 の確認

処置記録の記載に加え、固定署名、単位の完了条件、対応する Lean・Rust の定義まで照合しました。参照の中心は [results.md 第9・10節](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/results.md#L92)、[signatures.md](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/signatures.md)、[units.md](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/units.md) です。

| 前回番号 | 判定 | 確認した内容・残る理由 |
|---:|---|---|
| 1 | **閉じた** | 検査器を raw に限定する決定は、実際の Lean の受理経路と一致します。上層の `checkIn` を R10b などへ残すことは必須ではありません。後述します。 |
| 2 | **閉じた** | `StepMeter` が未消費の予約を保持し、`destroy` がその集合を検査し、終了時に Lean の順で残りを破棄・記録する契約になりました。計上器ごとの不変の寿命による印も、予約の混用を防ぐ設計として整合しています。 |
| 3 | **閉じていない** | 前回挙げた `field_relation`・`WideInt::neg`・`key_coefficients` などは直っています。ただし、所有する反例を返す `ProofOutcome::report(&self)` が、計上器なしで可変長の複製を必要とします。**所見15**。 |
| 4 | **閉じた** | `.04` で既存の再帰を除き、`.07` で計上する操作を用意する分担になりました。内部生成する深い項も対象です。ただし `.04` の試験に計上器の使用数を要求する矛盾は、完了条件の問題として **所見17** に残ります。 |
| 5 | **閉じた** | 共有禁止、先行する子だけの参照、全節への到達、配列をまたぐ参照の検査を `.05` で固定しています。節番号だけで成功を使い回す実装も明示的に禁止されています。 |
| 6 | **閉じた** | `list` と `kernel` の入口を分け、`legacySix` の期待を入口ごとに分けています。B01・B02 の未使用引数・参照を許す特別扱いも、J-R20-11、署名、`.16` の試験に反映されています。 |
| 7 | **閉じていない** | 前回挙げた片枝・兄弟・原子・書換え位置の個別例は直っています。しかし鍵の重複を保持する規則と、表の係数列の幅が一致しない行が残ります。**所見16**。 |
| 8 | **閉じていない** | 葉の検査を検査器より前へ置くなど、前回の具体例は修正されています。ただし別の前方依存、達成不能な条件、期待変更の時期、変更を許すファイルの不足が残ります。**所見17・19・20**。 |
| 9 | **閉じた** | J-R20-2 を具体値に限定し、非空の List・Map・Set を `Unproved(NonEmptyCollection)` とすることで、要素型のない問い合わせから元の型の値を作ったとみなす問題を避けています。 |
| 10 | **閉じた** | 深い入力の試験を作成時から長いテストへ置き、通常構成と縮小した gc-stress 構成を明示的に実行する計画になりました。後付けの ignore による失敗隠しとも区別されています。 |
| 11 | **閉じた――責任移管の計画として** | J-R20-9 の決定に従い、V10 の責任とし、R20 では実行照合を未閉鎖と記録します。`cargo check` を実行照合と呼ばない点も明確です。**32ビット実行照合そのものが済んだという判定ではありません。** |
| 12 | **閉じていない――軽の残件** | 待ち時間の二重計上は修正されています。ただし R10a.27b の「新規＋処置2回」を1起動と数え、既知の2回を落としています。第4節に記します。 |
| 13 | **閉じた** | 探索順が変えないものを「成功した証明書の論理的健全性」に限定し、有限の steps では成功到達と使用数が変わることを明記しています。 |

閉じた9件について、追加の修正要求はありません。残る4件のうち、12は集計の問題、3・7・8は実装開始前に処置すべき契約・試験の問題です。

#### 2. J-R20-8 と J-R20-1 の重点確認

##### J-R20-8：raw だけという根拠は正しい

Lean の経路は、次のとおりです。

1. `LeCertificate.check` の `introduce`・`refine` は、対象述語の `Sorted` 条件と `LogicCertificate.check` を検査します。
2. `LogicCertificate.check` は `LogicCertificate.result` の `isProved` を見ます。
3. `LogicCertificate.result` は `checkAccounted` を呼びます。
4. `checkAccounted` は操作列の検査に成功すると `replayProof` を呼びます。
5. `replayProof` は `CertificateKernel.check` を呼び、その定義は `Certificate.check` に前提の連言分解を渡すものです。

この経路に `Certificate.checkIn` はありません。根拠は [Surface/CheckSubtyping.lean の `LogicCertificate.result`](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean#L49)、[同 `LeCertificate.check`](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean#L206)、[ProofContract.lean](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/formal/Benitoite/Release/Refinement/ProofContract.lean#L49)、[CertificateKernel.lean](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/formal/Benitoite/Release/Refinement/CertificateKernel.lean#L108) です。

したがって、前回の「上層相当とするには検査項目が足りない」という不一致は、**上層相当という主張を取り下げ、実際の raw の経路に対応を固定する処置で閉じられます**。前回の修正案にあった「上層を R10b へ残す」は必須条件ではありませんでした。

`checker-cases.md` 行51の、Boolean の端点に Integer mode の `Refl` を用いて結論 `truth` を得る証明書を受理する期待も、この raw の対応では正しいです。これは偽の含意の受理例ではありません。

##### J-R20-1：四つの欄の変更は妥当。ただし順序の影響は既に具体化できる

`Pred::ConstructorIs` と `Term::DataValue` を同じ `ConName` にし、`BuiltinLemma::FieldAtom` の構成子列も `ConName`、`PreparedLeaf.arguments` を `Vec<Term>` にする変更は、Lean の空名・任意の字面・文字列項で渡す名前を表すために整合しています。名目型の検査や `TesterInfo` に束縛番号を残す分担も妥当です。[detail.md 第8.1節](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/detail.md#L408)

ただし、字面の順序が既存の出力へ伝わる経路は、単なる可能性ではなく現行ソースにあります。既存試験が外れたら報告するだけでは、案 B と「表示を変えない」を同時に満たす方針が固定できません。これは **所見18** です。また `.04a` の grep 完了条件は **所見17**、空名についての説明は **所見21** で扱います。

#### 3. 新しい所見・残件を具体化した所見

前回の情報所見14に続けて、15から番号を付けます。

##### 15. 中 — `ProofOutcome::report` が、計上器なしでは可変長の仕事をしない規則と衝突する

**場所：** `signatures.md` 第1.3節「計上の規則」、第6節「結果」。`units.md` R20.06・R20.40・R20.43。  
参照：[計上の規則](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/signatures.md#L76)、[結果の型](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/signatures.md#L274)。

**内容：** 次の三つを同時には満たせません。

- `Counterexample` は `Vec<(TermVar, Term)>` を所有する。
- `ProofReport.counterexample` も `Option<Counterexample>` という所有型である。
- `ProofOutcome::report(&self) -> ProofReport` は計上器を受け取らず、元の結果を借用して報告を作る。

反例の情報を保持するには、少なくとも割当の列を複製する必要があります。一方、第1.3節は、計上器を受け取らない公開関数を O(1) の読み出しに限っています。診断用のこの複製を判定の仕事から除く例外は、今回の五文書に明記されていません。

**修正案：** 群 A で、次のどちらかに固定してください。

- `ProofReport<'a>` が `Option<&'a Counterexample>` を持つ借用の形にする。
- 所有する報告を保ち、`report` による診断用の複製を判定手続きの外と定義する。その場合は、第1.3節と `.43` の計上器なし関数の確認にも例外を記載する。

これは R10b・R60 が読む結果 API の契約なので、`.40` まで保留するより `.06` より前に決めるべきです。

**確度：読めば確定。** 前回所見3の、計上できる署名になっているかという問題の残りです。

##### 16. 中 — 反例表の係数幅が、Lean の重複を保持する鍵列と一致しない

**場所：** `checker-cases.md` 第4節の行26〜28、第5節の行36、第6節の行42〜44。関連する単位は R20.08・R20.09・R20.24。  
参照：[checker-cases.md 第4節以降](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/checker-cases.md#L56)。

**内容：** Lean の鍵は集合ではありません。`Certificate.keys` は前提、結論、証明書の追加鍵を**重複を残して連結**し、`Refutation.keys` は builtin 葉の述語からも鍵を追加します。修正版の `.08` も重複保持を要求しています。[CertificateData.lean](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/formal/Benitoite/Release/Refinement/CertificateData.lean#L17)

ところが、表には重複を除いた幅を使う行が残っています。

| 行 | 計画の記載 | Lean の定義に従った結果 |
|---:|---|---|
| 26〜28の共通説明 | `[x ≤ 0, 1 ≤ x]` は鍵1 | 鍵列は `[x, x]`、幅2。facts は `L(1,0;0)` と `L(-1,0;-1)`。 |
| 27 | `expected = L(0;0)` で bound だけの誤りを狙う | 幅も誤っており、bound だけを改変した対照になっていない。 |
| 28 | `expected = L(0,0;-1)` を長さ不一致として拒否 | **これが正しい結合結果。続く閉鎖も成功し、Lean は受理する。** |
| 36 | 鍵1、左枝で `L(0;-1)` を導いて閉じる | 鍵は幅2。左枝の正しい結果は `L(0,0;-1)`。現記載では左で失敗し、検査対象の右枝へ届かない。 |
| 42〜44 | 鍵1 | 前提と builtin 葉から `len(s)` が一つずつ入り、幅2。 |
| 44 | `L(0;-1)` を導く証明書を受理する対照 | 正しくは `L(0,0;-1)`。現記載の証明書は受理されない。 |

`LinearStep.check` は再計算した結果と `expected` を照合するため、これは表現上の省略では済みません。[LinearCombination.lean](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/formal/Benitoite/Release/Refinement/LinearCombination.lean#L54)

**修正案：** 各該当行について、鍵列を重複込みで書き、その幅から facts と `expected` を書き直してください。例えば、行27は `L(0,0;0)`、行28は幅1または幅3の誤った結果にします。行36・44の正しい導出は `L(0,0;-1)` です。

表を満たすために鍵を重複除去する実装へ変えることは避け、**表側を修正する**必要があります。

**確度：読めば確定。** 特に行28の拒否期待と行44の受理期待は Lean の規則と逆になります。前回所見7は、この処置まで閉じられません。

##### 17. 中 — 群 A の完了条件と、群 A で先に置く型に不整合が残る

**場所：** `units.md` R20.02・R20.04・R20.04a・R20.05・R20.06・R20.09・R20.20、`detail.md` 第4.0節、`signatures.md` 第1.4節・第7節。  
参照：[群 A の各単位](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/units.md#L22)、[共通の完了条件](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/detail.md#L189)。

**内容と修正案：** 次の四点です。

**① `.02` の「停止時の使用数は上限と一致」は強すぎます。**

`create` は生成と後始末の予約のため、残り2を要求します。残り1で失敗した場合、その1は未使用のままです。例えば上限2で `Work(Element)` を一回成功させ、その後の `Create(Body)` が失敗すると、後始末後も使用数は1です。Lean の規則もこの遷移です。[StepAccounting.lean の `stepAction`](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/formal/Benitoite/Release/Refinement/StepAccounting.lean#L60)

使用数の単純な等号を、**成功した操作の接頭辞と後始末の状態が Lean と一致すること**へ置き換えてください。使用数は上限以下、終了時の予約数は0、失敗した操作は実行されず成功結果も返らないことを確かめます。

**② `.04` の数えない操作に、steps の使用数を要求しています。**

`.04` が直す既存の trait、`bind`、`shift`、sort 検査には計上器の引数がありません。署名を変えず、`types/refine.rs` だけを触る単位です。数える版は `.07` で初めて作ります。

それにもかかわらず、共通条件と `signatures.md` 第1.4節は、深い入力のテスト全てに `u64::MAX` と「使用数が入力節数以上」を要求します。

この条件は **計上器を受け取る `proof` 側の試験に限定**してください。`.04` は、正しい結果と各操作・破棄の完遂で到達を確認する条件にします。無関係な計上器を試験側で回して使用数だけ満たしても、対象の処理へ到達した証拠にはなりません。

**③ `.04a` の grep が、変更しない `FieldRef` に一致します。**

完了条件の

```text
grep -rn 'constructor: BindingId' src/types/refine.rs
```

を0件にはできません。現行の [`FieldRef.constructor`](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/crates/benitoite/src/types/refine.rs#L83) は `BindingId` であり、変更する四つの欄には含まれません。

検査対象を `Pred::ConstructorIs` と `Term::DataValue` の二欄に限定してください。対象の欄が `ConName`、`FieldRef` が従来どおり `BindingId` であることを、型を使う試験で確認する方法が確実です。

**④ `CheckFailure` が、最初に使う単位より後に作られます。**

固定した所属は `proof/kernel/mod.rs` ですが、`.05` が第7節から作るのは `Malformation` だけ、`.06` の変更範囲にも `kernel/mod.rs` はありません。このファイルの新設は `.20` です。

一方、`.09` の `certificate_keys`・`refutation_keys` と `.13` の `check_linear_step` は既に `CheckFailure` を返します。[signatures.md 第7節](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/signatures.md#L336)、[第9.2節](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/signatures.md#L413)

群 A の共有型として所属を移すか、`.05` または `.06` で `kernel/mod.rs` にこの型だけ先行して置くことを明示してください。

**確度：四点とも、文書と定義を読めば確定。** ①〜③は群 A 自身の完了条件、④は群 A から群 B へ進むための依存の問題です。

##### 18. 中 — `ConName` の字面順は、既存の Fail 型列の表示順を実際に変える

**場所：** `detail.md` 第8.1節「受理と表示を変えないこと」、`units.md` R20.04a。既存読者は `types/mod.rs` の `EffectSet::insert_failure`、`Ty`・`RefinedTy` の `Ord`、エフェクト表示です。

**内容：** 現行ソースには、次の経路があります。

- [`EffectSet::insert_failure`](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/crates/benitoite/src/types/mod.rs#L279) が `Ty::Ord` で `binary_search` して保存順を決める。
- `Ty`・`RefinedTy` の順序は述語の順序へ進み、[`Pred::ConstructorIs` の比較](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/crates/benitoite/src/types/refine.rs#L562) は構成子の比較を使う。
- [`Failure.Fail[...]` の表示](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/crates/benitoite/src/types/mod.rs#L1599) は、その保存順を使う。

同じ基型・同じ値の項を持ち、構成子だけが `BindingId(9)` と `BindingId(10)` で異なる二つの篩型を考えると、現行は9、10の順です。案 B の記載どおり字面で比較すると、`"#10" < "#9"` なので逆転します。

したがって、「述語の順序が出力に効く箇所があれば」という懸念は、既に具体的な読者へ絞れます。既存試験と87件にこの境界が含まれなければ、それらの成功だけでは表示の不変性を確かめられません。

**修正案：** 案 B は維持したうえで、内部の名前の順序と、保持すべき表示の順序の関係を `.04a` より前に固定してください。少なくとも、9／10または99／100の構成子を使う Fail 型列の正規化・表示について、変更前後の対照を `.04a` に加える必要があります。

表示順を保つ設計を採るか、表示順の変更を許すかで処置が分かれます。後者なら「表示を変えない」という現在の決定の変更として扱う必要があります。

**確度：順序の反転と表示への経路は、読めば確定。** 既存の87件のどれで顕在化するかは実行確認していません。

##### 19. 中 — 後段にも、期待変更の時期と変更許可ファイルの不一致が残る

**場所：** `units.md` R20.17・R20.25・R20.28・R20.30・R20.31・R20.32。  
参照：[R20.17](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/units.md#L202)、[群 E・F](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/units.md#L296)。

**内容・修正案：**

| 箇所 | 問題 | 修正案 |
|---|---|---|
| `.25` → `.28` → `.30` | `x ≤ 0 ∧ 1 ≤ x` を `.25` では `Open`、`.30` で `Proved` へ変える計画ですが、この一変数の上下端の衝突は `.28` の区間の経路で既に閉じます。`.28` は探索への接続を行う一方、試験変更を許していません。 | この期待変更を `.28` へ移す。FMを試す `.30` には、区間・差分では閉じない別の入力を置く。 |
| `.17` | 完全名は `proof::builtin::tests::…` ですが、変更できるのは `builtin/schema.rs` だけです。共通規則どおり親の `builtin/mod.rs` の tests に追加できません。 | 親の tests の変更を許すか、完全名を実際に置く子モジュールへ合わせる。 |
| `.31`・`.32` | 完全名は `proof::arith::tests::…` ですが、`arith/mod.rs` を変更できません。`.32` では新しい `integer.rs` の接続も必要です。 | 親の tests と必要なモジュール宣言の変更を明示的に許す。 |

これらは、担当が共通指示を守ると停止する箇所です。別ファイルを黙って変更したり、期待変更の時期を独断で早めたりすることを前提にしない計画へ直す必要があります。

**確度：読めば確定。** 前回所見8の残りです。

##### 20. 軽 — 複数のテストフィルタを Cargo 側へ渡しているコマンドがある

**場所：** `units.md` R20.04a・R20.05・R20.06・R20.15・R20.30・R20.40 の「途中の検査」。

**内容：** 例えば `.04a` は次の形です。

```sh
cargo test -p benitoite --lib types::refine typeck::tests::refinement
```

Cargo 側の `TESTNAME` は一つなので、この形では二つ目を受け付けません。公式の構文は `cargo test [options] [testname] [-- test-options]` です。[The Cargo Book](https://doc.rust-lang.org/cargo/commands/cargo-test.html?utm_source=chatgpt.com)

**修正案：** 例えば次のように、単一フィルタの二回へ分けてください。

```sh
cargo test -p benitoite --lib types::refine
cargo test -p benitoite --lib typeck::tests::refinement
```

同じ形の残る五箇所も直します。共通指示が途中の検査を指定コマンドに限定しているため、依頼文として実行可能にしておく必要があります。

**確度：公式 CLI 仕様と記載コマンドの照合で確定。** この環境での Cargo 実行による確認ではありません。

##### 21. 軽 — 空の構成子名の説明を、raw の字面一致と混同しない形にする必要がある

**場所：** `detail.md` 第8.1節、`signatures.md` 第1.2節、`units.md` R20.04a の Lean 定義の参照。

**内容：** 「空の字面 `""` はどの構成子にも一致しない名前」という説明は、raw の規則についての説明としては範囲が広すぎます。

Lean の `constructorIs` は `dataValue` の名前と字面で比較するので、

```text
constructorIs(dataValue("", []), "")
```

は真です。空名は、`declared` が作る `"#<n>"` という宣言名とは一致しませんが、空名を持つ `dataValue` には一致します。[ClosedEvaluation.lean](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/formal/Benitoite/Release/Refinement/ClosedEvaluation.lean#L83)

また、`ConName := String` の定義場所は、計画中の略記 `R/Types.lean` が指す `Refinement/Types.lean` ではなく、[`formal/Benitoite/Release/Types.lean`](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/formal/Benitoite/Release/Types.lean#L20) です。

**修正案：** 空名の説明を「`declared` で符号化した宣言名とは一致しない」に限定し、raw の比較は空名も含めて通常の字面一致と明記してください。閉じた評価の表に空名どうしの成功例を加え、定義の参照先も直すと、特別扱いの誤実装を防げます。

**確度：読めば確定。** 四欄を変更する設計そのものの問題ではありません。

#### 4. 前回所見12の残りと、見込みの再確認

**番号：12の残件。重さ：軽。**  
**場所：** `results.md` 第9.5節、`detail.md` 第9.2節、`effort-ledger.md` の R10a.27b。

時間の訂正は正しく、38,976秒＋35,012秒＝73,988秒、約20.55時間は再現できます。しかし、台帳の [R10a.27b](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/effort-ledger.md#L648) は「新規＋処置2回」と明記しています。[集計台本](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/results.md#L166) は秒の表記がない行を一律1起動とするため、この行の既知の2回を落としています。

**修正案：** 起動数は時間欄だけでなく「新規＋処置2回」の欄も使って数えるか、起動数の集計を外してください。他の行を現在の集計のままとしてこの行だけ直すなら、合計は71から73になります。処置時間が不明なことと、処置の回数が分かっていることを分けて扱う必要があります。

**確度：読めば確定。**

一方、44単位の積上げ **32時間15分〜46時間45分**、処置を加えた **37時間45分〜63時間15分**、中心 **50時間30分** の算術は一致しました。今回の残件を理由に、この算術自体を直す必要はありません。[detail.md 第9節](https://github.com/tecogonaz0439/Benitoite/blob/944ab3e02a7a38fc87f07166b06d6ebea0f3125d/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/detail.md#L531)

#### 全体の結論

**条件付き可です。**

raw 検査に対応を固定したこと、予約の所有を明確にしたこと、証明書を木に限定したこと、葉の検査を先に完成させる順序に直したことは、前回の主要な懸念を解消しています。J-R20-8 を取り消したり、上層の `checkIn` を新たな段へ追加したりする必要はありません。

群 A の開始前には、特に次を固定してください。

1. `ProofReport` の所有と計上範囲、`CheckFailure` の先行定義。
2. `.02`・`.04`・`.04a` の達成不能な完了条件と、途中の検査コマンド。
3. `ConName` の字面順が既存の表示順へ与える影響の扱い。

あわせて、反例表の係数幅と後段の単位の変更範囲を直せば、今回確認した残件は処置できます。**現時点では「所見1〜13を全て閉じた」とはせず、3・7・8・12を継続として記録するのが適切です。**

## 取りまとめの判断と処置

- 本レビュー（条件付き可。中11・軽2・情報1）: 取りまとめが所見 3・6・8 を読んで確定を確かめ、下書きの担当（Claude Opus 5.5 のサブエージェント）が再開1で全所見を処置した。設計者の判断が要る点は J-R20-8〜11 として切り出した。処置の表は [r20/results.md](../r20/results.md) の第9節。
- 設計者の決定: J-R20-1〜11 を決めた（J-R20-1 は推す案と違う案 B）。再開2で計画へ反映し、J-R20-1 の案 B を設計した（第10節）。
- 処置の確認（条件付き可。前回の所見 3・7・8・12 に残り、新しい所見 15〜21）: 取りまとめが所見 16・18 を読んで確定を確かめ、再開3で全て処置した（第11節）。所見 18 は、表示の順を保つ `ConName` の順序の定め方で処置し、表示を変える決定は要らなかった。所見 15 から出た J-R20-12 は、設計者が案 A に決めた。
- 設計者の決定で、三回目の確認は頼まず、計画を取り込んで群 A へ進む。群 A の本レビューは ChatGPT Pro（J-R20-7）。
- 決定の記録は [plan.md](../plan.md) の「計画の変更と取りまとめへの確認点」の 2026-11-11 の項。
