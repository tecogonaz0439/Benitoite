# Benitoite R50-L.06：有限の交換表から完成表への接続についての助言

- 対象：公開リポジトリ [tecogonaz0439/Benitoite][repo]、ブランチ `review/r50-l06`。
- 読解したコミット：`0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53`。
- 作成日：2026年11月21日。
- 調査方法：指定コミットの Lean・Rust・標準ライブラリ宣言・設計書・R50-L.06 の記録を読んだ設計レビューである。今回、リポジトリの変更、Lean/Rust のビルド、新しい反例の実行は行っていない。既存の反例の成功・失敗は、記録と掲載された証明コードに基づいて述べる。
- 本文中で「新設案」「設計スケッチ」とした名前・コードは提案であり、リポジトリに実在する宣言やコンパイル済みのパッチではない。

## 1. 結論

**「有限の交換表で受理したプログラムを、名前と参照先を揃えて完成表の下へ移す」という最終目標は適切である。** ただし、今後の主作業は、大きな移送定理の前提を追加し続けることではなく、**実際の準備・検査の成功から、その前提を供給する証明を完成させること**に置くのがよい。

特に、現行の `checkCanonical_linked_transfer` は、有用な条件付きの合成定理として残せる。`BuiltinTypingTransport.lean` には、型付けが読む組込み表の七射影と、それらの等式による型付け移送が既にある。これらを出発点にすれば、型規則の依存先を白紙から洗い直す必要はない。[移送定理][r-transfer]・[七射影と移送][r-fields]

三つの質問への推奨を先にまとめる。

| 質問 | 推す方法 | 理由 |
|---|---|---|
| 定理の立て方 | `Program.Additions` を使う現行の合成を維持し、有限の参照範囲の十分性と表の一致を、準備・照合の成功から証明する。標準の静的宣言は、当初は全件持つ方式も有力である | 既に証明した標準本体を再利用でき、各入力に難しい仮定を手渡しする状態を解消できる |
| 分類の食い違い | 承認した言語契約を正とする静的な標準宣言表を設け、Rust と Lean の双方をそれに接続する。今回の `closeReader` は、完成側の分類条件を修正する方向を推す | 仕様書が `State` を持つ通常関数と定めており、IO 操作へ変えるとハンドラに関する言語契約が変わる |
| 網羅性の確認 | 型規則・補助判断に対する移送証明と、構文から計算する参照収集器の十分性の証明を組み合わせる | 名前の手作業一覧や比較テストだけでは、負の lookup、全所属、暗黙生成、制約判定の依存を保証できない |

**短期には既存の証明の接続を完成させ、中期には「計算する静的宣言」と「実行に関する意味論の契約」を分ける、という順序を勧める。** 最小の閉包を求めることは、接続の完成条件にしなくてよい。

## 2. 現状をどう評価するか

### 2.1 六つの反例は、同じ種類の欠落ではない

これまでの経緯は、次の三種類に分けると見通しがよくなる。

| 種類 | 該当する問題 | 必要な対処 |
|---|---|---|
| 参照の表現が異なる | 交換名が核に残る、`fn:` の番号が標準本体を指さない、実装・メソッド・super の鍵が揃わない | 本体も含む正規化と、lookup の対応を証明する |
| 参照範囲が不足する | 補間が挿す `%String.add`、ハンドラの全所属、保持した標準本体の構成子、辞書の実本体 | 暗黙生成と宣言間の依存を含む閉包、または十分に大きい静的表を用意する |
| 宣言契約が両立しない | `File.closeReader` の `kind`・`opEff`・潜在効果 | どの静的契約と実行区分を採用するかを決め、定義と証明を揃える |

第三の問題は、第一・第二の修正を続けても解決しない。名前を同じにし、必要な行をすべて持ってきても、行の内容が両立しなければ移送できない。今回の反例は、その境界を明確にしている。[R50-L.06 の記録][r-results]

### 2.2 現行定理は「受理だけから型付けできる」という定理ではない

`checkCanonical_linked_transfer` は受理から名前の全件性を取り出すが、そのほかに次のような条件を受け取る。

- `DefSupport`、`ImplSupport`、`ImplNamesComplete`。
- `CheckTables.Extends`、表層プログラムの `WellFormed`。
- 結合先との等式、`Declarations.Realizes`、`StandardModel.Includes`。
- `Builtins.ValueAssumptions`、`StandardModel.Completion`、外部宣言の条件。
- 移送元・移送先の `Reads.LocalAdditions` と `Reads.Agrees`。

証明は、既存の実入口の健全性、`link_additions`、`CompletionAgreement.additions_complete`、`StandardModel.included_premises` を合成している。この分解はよい。現在の課題は、その引数を具体的に埋めることである。[現行の前提と証明][r-transfer]・[追加宣言への接続][r-link]

したがって、評価は「移送定理が失敗している」よりも、**「条件付きの合成はできており、その条件を実入力から構成する部分が未完成で、一部には契約の不整合がある」**が正確である。

`#print axioms` で `sorryAx` が出ないことは証明の健全性の確認に役立つ。しかし、前提が実際の入力で成立することや、その前提を供給する関数があることまでは示さない。

### 2.3 「完成表」は固定の一個の表ではない

`StandardModel.complete L T A` は、`L`、`T`、`A` に依存する表の族である。とくに仮定側の署名は `A.sig` から来る。`Completion` はその分類や応答契約を制約するが、それだけで全仮定側の静的署名を一意に決めるわけではない。[完成表の構成][r-complete]

このため、固定した計算可能な標準表を作っても、**任意の `A` に対して無条件に一致する**とは言えない。次のいずれかが必要である。

1. 正規の静的宣言表を含む `A` を構成し、応答の解釈だけをパラメータにする。
2. `A` と正規の静的宣言表の対応を明示し、その対応の下で射影の一致を証明する。

この区別は、後述する有限表の設計で重要になる。

## 3. 推す定理の分解

### 3.1 最終対象を「正規化して結合した同じプログラム」に固定する

入口で検査した対象と、最後に型付ける対象を曖昧にしない。現在の `checkCanonical` を使うなら、概念的な対象は次である。

```lean
-- 現在の定義を使った対象の説明。
let P :=
  Surface.linkProgram
    (StandardModel.program externals)
    entry.val.input.opPrim
    entry.val.materials.program

-- 最終的に得たい命題
P.WellTyped (StandardModel.complete L T A)
```

`linkProgram` は、脱糖した利用者定義を優先し、空欄を標準の定義で埋める。他の宣言表は、収集した表を使う。このため、標準の関数本体を結合しただけでは、構成子・クラス・外部宣言なども自動的に結合されるわけではない。[`linkProgram`][r-link]

正規化については、少なくとも次を一つの対応として管理する。

- 本体中の標準名・効果名・型名・構成子名。
- 標準関数の `bodyKey` と、実際にその鍵で得られる定義。
- 実装・クラス・メソッド・super の鍵と、その本体。
- 不透明型の名前と `isResource` 等の分類。
- 注釈、内部述語、証明書、必須判定が読む名前。

意味の異なる二つの名前が同じ鍵へ潰れることを禁止する。同じ標準実体への別名を認める場合は、単純な全域単射ではなく、同じ実体・同じ宣言へ解決することを検証する。名前だけ写した表と、元の名前が残る本体を混在させない。

### 3.2 証明を四つの段階に分ける

| 段階 | 結論 | どこから供給するか |
|---|---|---|
| A. 正規化・形成 | 名前、鍵、宣言、支持、形成、リンク先の対応が成立する | `canonicalDocuments`、材料の形成、有限の一意性・所有者・宣言照合 |
| B. 有限表での検査 | 同じ結合先 `P` について `Program.Additions base P Bfinite` が成立する | 実入口の成功と `checkProgramAccepted_sound`、`link_additions` |
| C. 表の移送 | `Program.Additions base P Bcomplete` が成立する | 十分な参照範囲と、その範囲での静的な一致 |
| D. 全体の合成 | `P.WellTyped Bcomplete` と、必要な健全性の前提 | 標準本体の既存証明、`Includes`、`Completion`、`included_premises` |

現行の `checkCanonical_linked_transfer` はこの骨格を持つ。新しい最上位の定理では、A・C の静的な条件を、呼び出し元が毎回仮定として渡す形から外す。それらを入口の成功に付随する証拠として構成する。[現行の合成][r-transfer]

ただし、**実行に関する外部仮定まで JSON の検査で証明できるとは考えない。** `Completion`、値、外部応答、解放に関する条件は、静的宣言から証明できる部分と、意味論の解釈に要求する部分に分ける。

### 3.3 標準本体を毎回証明し直さず、追加宣言に集中する

`Program.WellTyped` は、到達可能な関数だけでなく、`P.defs` と `P.impls` に存在する全本体を量化する。全130件の標準本体を残すなら、利用者の呼び出しグラフだけを閉じても、その全体の型付けの根拠にはならない。[全プログラムの型付け][r-program-typed]・[標準本体を保持する現行方針][r-results-fourth]

この点では `Program.Additions` を使う現行経路を推す。

- 既存標準本体の型付けは、標準側の定理を再利用する。
- 利用者定義、生成した取得関数・tester、追加した標準実装などは、追加宣言として検査する。
- 旧本体の依存先が保たれることを、`Includes` と `Program.Extends` で証明する。

「追加部分だけ見ればよい」は、旧宣言の保存を証明した後に初めて言える。特に `Program.Extends.consClosed`、`dataInfoOld`、`FreshEffects` は省略できない。[拡張と追加宣言][r-extension]

## 4. 局所性の補題をどう立てるか

### 4.1 既存の七射影を局所化する

`Builtins.TypingFieldsEq` は、次の全域等式をまとめている。

```lean
sig        : B.sig        = B'.sig
sat        : B.sat        = B'.sat
ranges     : B.admitsR    = B'.admitsR
resources  : B.isResource = B'.isResource
kinds      : B.valKind    = B'.valKind
content    : B.valContent = B'.valContent
effects    : B.effects    = B'.effects
```

同じ `P` の下で、この関係から `HasTypeVQ.of_fields`、`HasTypeCQ.of_fields` などが得られる。応答・解放の関係はここに含まれない。`effKind` もこの七射影には含まれず、対象や応答の契約との関係で別途扱う。[`TypingFieldsEq`][r-fields]

推すのは、この全域等式を、**型付けで実際に必要な問い合わせの範囲での一致へ精密化すること**である。ただし `Program` 側の宣言の変更は、この補題の外に残し、拡張・実現の既存証明へ分担させる。

### 4.2 `Reads.Local` の全称量化は弱める余地がある

現在の定義は次の形である。

```lean
def Reads.Local (r : Reads) (P : Program) : Prop :=
  ∀ B, P.WellTyped B ↔ P.WellTyped (r.restrict B)
```

これは、実際の表だけでなく**あらゆる `B`**について、一つの固定した `r` が十分であることを要求する。ところが、ハンドラは表から操作の所属を引き、その所属から別の署名を引く。任意の表を許せば、同じ本体から読まれる名前の範囲も変わり得る。[`Reads.Local`][r-local]・[ハンドラの読者][r-handler]

そこで、次のような形を推す。

- 具体的な有限表と正規化済みプログラムについて、参照収集器の結果が閉じていることを証明する。
- 移送先について、静的宣言の整形式性と、収集した問い合わせへの回答の一致を証明する。
- その条件から、型付けまたは `Program.Additions` を一方向に移す。

`ClosedAdditionsReads` などの新しい述語を置く場合、その中身は「この型付けを移送できる」と定義してはならない。根、宣言内の参照、全所属、不在確認などを列挙した、有限の検査から得られる具体的条件にする。

### 4.3 当面は `LocalAdditions` を使い、必要なら一方向へ分割する

現行の `Reads.LocalAdditions r base P B` は `B` を固定しているので、`Reads.Local` より今回の用途に適している。ただし、`additions_complete` に本当に必要なのは次の三方向である。[局所性と移送][r-local]

1. 移送元の `Additions` を、移送元の制限表へ移す。
2. 制限表同士を `Reads.Agrees.fields` で移す。
3. 移送先の制限表の `Additions` を、移送先の全表へ戻す。

両側で完全な `↔` を示す必要はない。既存の同値を満たす方が実装しやすければそのまま使い、負担が大きければ source 側の切り詰めと target 側の持ち上げを別の補題にする。

設計スケッチは次の形になる。これは十分な前提を確定済みのコードではなく、証明義務の置き場所を示す。

```lean
-- 新設案。各述語の具体的な定義と補助判断の移送が必要。
theorem additions_transport_on
    (closed : ClosedAdditionsReads r base P Bsrc)
    (agree : r.Agrees Bsrc Bdst)
    (targetWF : StaticWellFormed P Bdst)
    (typed : Program.Additions base P Bsrc) :
    Program.Additions base P Bdst := ...
```

`StaticWellFormed` に何を含めるかは、各規則を移す証明で決める。例えば、操作の所属と署名の `opEff` の整合がなければ、閉包外の効果ラベルに同じ操作名が現れないことを説明できない。

### 4.4 正の lookup の保存だけでは足りない

具体的に、次の三点がある。

**第一に、不在という回答も保存する。** `Program.Additions.builtinEffects` は、新規の利用者効果について `B.effects l = none` を要求する。`Reads.restrict` がそのラベルを落とすと、元には行があっても制限表では `none` になる。したがって、切り詰めた表からの持ち上げには、この衝突検査も参照範囲に入れる必要がある。[`builtinEffects`][r-extension]

`ConstOK` も、裸の不透明値について `valKind = none` と `valContent = none` を要求する。「成功した lookup の一覧」では拾えない。[`ConstOK`][r-const]

**第二に、一つの行が表す全体を保存する。** ハンドラは、扱う操作だけでなく、そのラベルの全操作と `issuesIn` が調べる署名の分類を読む。data の網羅性も全構成子集合に依存する。単なる表の包含は、これらの判断を保存しない。[ハンドラ][r-handler]・[`consClosed`][r-extension]

**第三に、署名に含まれる判定の意味を保存する。** 現在の `Reads.Agrees.sat` は依然として `B.sat = C.sat` の全域等式である。`signature_eq` にも、署名の構造だけでなく、すべての文脈と型引数に対する `admits` の同値が要る。[`Reads.Agrees` と `signature_eq`][r-agrees]

有限の名前の一覧を作るだけで、この第三の条件まで自動的に得られるわけではない。

## 5. 計算可能な有限の標準表を作る案

### 5.1 この案も推す。まず「全静的宣言」を有限に持つ方が簡明である

今回の「局所性を示す」案と「有限表を定義する」案は両立する。

1. 正規の静的宣言表を、計算可能なデータとして定義する。
2. 型検査器はその表、または証明付きの部分表を使う。
3. その静的な解釈が、`complete L T A` の型付け用射影と一致することを証明する。
4. 後から、十分な閉包だけを渡す最適化を導入する。

最初は、対応済み標準宣言を全件使う方を有力な選択肢と考える。標準の宣言が有限であることと、完成表全体が実行可能であることは別問題である。応答関係や解放の意味論まで、検査器が計算できる必要はない。

全件の静的宣言を Lean 側の共有カタログとして用意し、交換ファイルには参照先の鍵とプログラム固有の情報を持たせる構成も取れる。各プログラムの JSON に標準宣言全体を複製する必要はない。Rust 側の宣言との照合は、版を固定した標準宣言の別ファイルや、必要な行の照合として保つ。

この方式は、標準本体・構成子・実装を省略したときの証明義務を減らす。ただし「全件」の対象を、組込み署名だけでなく、data・標準関数本体・型クラス実装・super・必要な生成宣言まで明確にする。現在の13件の標準実装台帳を、全標準実装の台帳として扱ってはならない。[現行の標準実装台帳][r-impls]・[未完了範囲の記録][r-results-fifth]

### 5.2 静的宣言と意味論の解釈を分ける

新設する表は、概念的には次の情報を持つ。

| 静的な記述 | そこから作るもの |
|---|---|
| 正規名と実体の鍵 | lookup、名前空間の衝突検査、body key の対応 |
| 型パラメータ、依存列、潜在効果、範囲パラメータ | `PrimSig`、関数・メソッドの宣言 |
| 実行区分、操作所属、発行の分類 | `kind`、`opEff`、効果の所属表 |
| data・全構成子・順序・変性・制約・公開境界 | 宣言表、形成、型の要約 |
| 型クラス・全メソッド・super・実装本体 | 辞書の宣言と実現 |
| 不透明型・資源・対象の種類・保持する内容型 | `isResource`、`valKind`、`valContent` |
| 型・範囲の許容規則の記述 | `sat`、`admits`、`admitsR` の解釈と、その決定手続き |

一方、`delta`、`ioResponse`、`releaseResponse`、外部応答は、意味論の解釈として保持し、同じ静的署名に対する契約を要求する。

既存の `BuiltinAgreement.ShapeEq`、`CompletionAgreement.signature_eq`、`DataTable.sat` は、この分離の接続点として使える。例えば `admits` を任意の関数として比較するのではなく、有限の規則記述を比較し、その解釈の同値を一般補題で得る。[署名の等式][r-agrees]・[`DataTable`][r-data-table]

### 5.3 `sat` と data の要約は、先に共通の材料へ揃える

現在の `DataTable.sat` は、宣言一覧から計算した data の要約に基づく。交換側の要約と完成側の要約の関係を、個々の実行例で見えた型だけで済ませない。[`DataTable.sat`][r-data-table]

当面の実装では、**同じ正規化済み宣言一覧から、両側の要約を作る**方を推す。その上で、`T.cons_eq`、宣言の一意性、要約の収束、変性の妥当性を供給する。

宣言一覧を部分化するなら、次の追加証明が要る。

- 参照する data の構成子の引数・制約・公開境界を推移的に含む。
- 再帰的な型群を落とさない。
- その閉じた部分で、要約による判定が全表と一致する。
- 型付けが使う型代入後のケースにも、その一致を適用できる。

この証明をまだ持たない間は、`sat` の全域一致を共通定義から得る方が扱いやすい。任意の宣言追加が型の要約を保存する、と仮定しない。

### 5.4 生成した内部述語は、その入力に対応する表を使う

`checkCanonical_predicate_rows` は、入口が使った `PredicateProjection.Table.Rows` と、その行の署名 lookup を取り出せる。しかし、これだけで完成側への登録や応答契約まで得られるわけではない。[内部述語の行][r-predicate]

固定の標準宣言表に加え、プログラムごとに生成した有限の述語表を管理する。その**同じ行と鍵**を完成側へ実現し、必要な条件を既存の述語の正当性証明から供給する。生成名だけを仮定側の一覧へ追加して終わらせない。

### 5.5 避けたい二つの近道

**`complete` の別名を `def` で作るだけでは、計算可能な表にならない。** 必要なのは計算可能な静的記述と、その解釈の一致の証明である。`noncomputable` を外せばよいという問題ではない。

また、`registerAssumed B A` は `A.sig` を交換側の署名で上書きし、`complete_assumed` によって一致を得る。しかし、上書き後の

```lean
StandardModel.Completion L T (registerAssumed B A)
```

が自動的に成立するわけではない。応答が満たすべき型や分類の条件も変わるからである。**コピーによる等式と、独立した仕様に対する適合性は区別する。**[仮定側の登録][r-register]

## 6. `File.closeReader` の分類について

### 6.1 このケースでは、完成側の分類条件を修正する方を推す

一般論としては、Rust と完成表のどちらかを無条件に正とするのではなく、承認した言語契約を正とし、両者をそれに接続するのがよい。

今回については、既に仕様書に判断材料がある。`01-07-effects.md` は、次を定めている。

- `State` は操作を持たず、ハンドラで処理できない。
- `File.closeReader` などの資源を解放する関数は、`State` を型に持つ組込み関数である。
- これらをハンドラの `case` に書くことは誤りである。

標準ライブラリの `File.bnt` でも、`closeReader` と `closeWriter` は通常関数で、`uses State` を持つ。[規範上の `State`][r-state-spec]・[ハンドラでの禁止][r-handler-spec]・[File の宣言][r-file]

したがって、現在の `Completion.ioKind` に合わせるためにこれらを IO 操作へ変えることは、単なる交換形式の修正ではない。利用者から見えるエフェクトとハンドラの契約を変更する。今回の静的接続では、仕様の意図を再確認した上で、完成条件をその意図に合わせて分解する方が妥当である。

### 6.2 反例の原因は `kind`・`opEff`・`eff` の組にある

現行の関係は次のとおりである。

| 項目 | Rust の宣言・書き出し | 完成側の制約 |
|---|---|---|
| `kind` | 通常関数なので `"pure"` | `L.state` にあるため `.io ∨ .exit` |
| `opEff` | `null`／`none` | IO の形の条件が操作ラベルを要求する |
| 潜在効果 `eff` | `State` | 範囲パラメータなしの IO の形では、その操作ラベルの単一効果 |
| `State` への所属 | 操作ではない | `stateFree` が `opEff = State` を禁止する |

`Completion.ioKind`、`rows.io_op`、`Builtins.ShapeOk`、`stateFree` を組み合わせると、この署名のまま完成側に置くことはできない。掲載された反例は、関数を呼び出す前の「関数値を返す」だけでも、その潜在効果の不一致が現れることを示している。[完成条件][r-completion-contract]・[IO の形][r-shape]・[反例の記録][r-results-fifth]

なお、**`stateFree` は「`eff` に `State` を含めてはならない」条件ではない。`opEff` を `State` にしてはならない条件である。** State を持つ通常関数を許すことと、この条件を保つことは両立する。今回の対処として `stateFree` を単に削除することは勧めない。

### 6.3 状態側の16名を、一律に扱わない

指定コミットの `stateNames` と標準ソースを照合すると、内訳は次のとおりである。名前は現在の一覧の綴りに合わせた。

| 静的な宣言の種類 | 名前 | 件数 |
|---|---|---:|
| `File.Read` の操作 | `File.openReader`、`File.readLine`、`File.readChunk` | 3 |
| `File.Write` の操作 | `File.openWriter`、`File.write`、`File.writeLine`、`File.writeChunk` | 4 |
| `Http.Listen` の操作 | `Http.listen`、`Http.listenerPort`、`Http.accept`、`Http.respond` | 4 |
| 通常関数、潜在効果 `State` | `File.closeReader`、`File.closeWriter`、`Network.Http.closeListener`、`Network.Http.closeExchange` | 4 |
| 通常関数、宣言上の効果なし | `Network.Http.requestOf` | 1 |

つまり、**11件の操作、4件の State 通常関数、1件の効果なし通常関数**である。16件すべてが `closeReader` と同じ不一致だと扱うべきではない。[状態側の一覧][r-state-names]・[File の宣言][r-file]・[Http の宣言][r-http]

`stateNames` は資源の作成・参照・解放というまとまりを表しているが、そのまとまりから `PrimKind` を一律に決めることはできない。

### 6.4 `PrimKind.pure` と「効果なし」を混同しない

`PrimSig` は `eff` と `kind` を別々に持つ。現行の `StoreShape` も、`.pure` から `eff = empty` を要求していない。したがって、静的なデータ構造としては、`kind = .pure` と `eff = State` は矛盾しない。[`PrimSig`][r-primsig]・[`StoreShape`][r-shape]

ただし、`.pure` は操作的意味論では `B.delta` を使う分類でもある。`Semantics.E_Prim` と `E_Err` は事象を発生させず、核のストアを変更しない。`delta` の引数にも資源状態はない。[δ の遷移][r-semantics]

一方、Rust の `close_reader` は資源の解放を開始し、`close_writer` は close 処理を進める。`request_of` も資源状態を検査して要求を取り出す。[Reader の解放][r-close-reader]・[Writer の解放][r-close-writer]・[要求の取得][r-request-of]

従って、完成側で対応する5件を通常関数の静的分類に揃えるだけで、Rust の実行との意味の対応まで完成したとは言えない。次を決める必要がある。

- 今回は既存の抽象モデルの範囲で、これらの応答に `delta_typed` 等の条件を要求するのか。
- 資源状態の変化を形式化するなら、状態を含む応答関係や遷移を追加するのか。
- 既存モデルで実資源状態を省略するなら、その抽象化で何を保証するのか。

直ちに新しい `PrimKind` が必要とまでは断定しない。静的な契約の修正と、実行モデルの十分性の判断を別の義務として扱うべきである。

### 6.5 推す分類設計

標準の各行について、少なくとも次を独立に記述する。

1. **静的署名**：引数、戻り値、潜在効果、型・行・範囲パラメータ。
2. **操作であるか**：操作なら所属ラベル、通常関数なら `opEff = none`。
3. **実行区分**：δ、IO 応答、ストアの専用規則など、実際の核の遷移で必要な区分。
4. **資源に関する役割**：作成、参照、解放。
5. **証明の出どころ**：証明済みの本体か、契約を要求する応答か。

この情報から、`Completion.ioKind` と `CompletionAgreement.assumedKind` の整合した条件を作る。手書きの名前の一覧二つに同じ分類判断を重複させる量を減らす。

`statePure` は、書き出しでは実行時の `Capability::State` と `kind == "pure"` の組を表す。潜在効果が `State` であることの証明ではない。`requestOf` のような宣言上の効果なし関数も、この区別を必要とする。[書き出し][r-export]・[`statePure` の検査][r-statepure]

## 7. 参照先の網羅性を機械的に確かめる方法

### 7.1 まず、既存の移送証明を依存先の台帳として使う

`BuiltinTypingTransport.lean` は、型付けの相互判断ごとに場合分けしている。これは単なるコメントの一覧より強い根拠である。型規則が新しい表の欄を必要としたとき、同じ移送定理を再証明できるかが確認点になる。[既存の規則別移送][r-fields]

ただし、この証明が対象とするのは同じ `P` での組込み表の変更である。`Program` 側も含めた依存の整理には、次の対応が必要になる。

| 読者・判断 | 保存する対象 | 特に落としやすい点 |
|---|---|---|
| `V_Fun`、定義の型付け | `P.defs` の依存列、パラメータ、実本体の鍵 | 宣言だけ存在して本体がない |
| `V_Prim`、`ClauseSig`、発行 | `B.sig`、`admitsR`、署名内の `admits` | 分類、潜在効果、範囲の規則 |
| `handled`、`issuesIn` | `P.effects` と `B.effects` の選択、全所属、全メンバーの署名 | 所属の追加で処理済み効果が変わる |
| `Ty.Declared`、`Ty.HasKind`、パターン、網羅性 | data と全構成子、arity、欄型・位置 | 一部の構成子だけを残すこと |
| 部分型、`VarianceValid` | `dataInfo`、既定の変性、制約・公開境界 | `none` から明示 metadata への変更 |
| `SatAll`、Map・Set、辞書の適格性 | `sat` とその元になる宣言の要約 | 名前単位の一致だけでは足りない |
| `C_Use`、不透明値、checked 値 | `isResource`、`valKind`、`valContent` | `none` を使う条件、内容型内の参照 |
| 実装・メソッド・super | class の全メンバー、実装の本体、辞書型 | 署名照合だけでは実現にならない |
| 外部参照・呼び出し | 外部型・関数 ID、所属、型、使用・所有の情報 | 同じ文字列名だけでは不十分 |
| 内部述語・論理証明書 | 生成行、data・構成子・欄への参照 | ソース本文に直接現れない |
| `Program.Additions` | 新規宣言の義務、組込み効果との非衝突 | 新しい効果ラベルへの負の lookup |
| 完成表の意味論契約 | 応答、解放、対象の観測、必要な種類情報 | 型付けの七射影の一致とは別である |

この表は、既存の規則と拡張関係の整理であり、この表を書いたこと自体が新しい網羅性証明になるわけではない。[型付け][r-typing]・[全宣言の型付け][r-program-typed]・[拡張][r-extension]・[既存の調査表][r-results-fourth]

### 7.2 参照収集器は、型付き構文と宣言を走査する

現在の `closureOf` は JSON に現れる文字列を調べ、既存の組込み・data 行を選ぶ。`checkedClosure` が、脱糖による暗黙の名前とハンドラの所属を補っている。[閉包の形成][r-closure]

この実装は足場として使えるが、長期には次の形が証明しやすい。

- 正規化済みの型付き構文を走査する。
- `PrimName`、関数、data、構成子、クラス、実装、効果など、問い合わせの種類を分ける。
- まだ表に存在しない名前も、「必要な問い合わせ」として残す。
- 行を引いたら、その型、効果、所属、メソッド、super などへの依存を追加する。
- 生成済みの核・内部述語・追加した標準実装も根に含める。

既存行を filter することから始めると、必要だが欠けている名前が収集結果から消える。別の検査が欠落を拒否する設計なら、その検査との合成まで証明する。ここで、現行コードがその欠落を必ず受理する、と主張しているわけではない。

`DefSupport` 等の「支持」は、原子の有限集合に対する支持や本体の比較の条件であり、標準宣言の参照網羅性と同じ概念ではない。二つの証明を名前だけで混同しない。[検査用の支持][r-def-support]

### 7.3 閉包アルゴリズムには三つの性質を証明する

参照要求の有限集合を `r` とすると、最低限、次を別々に示す。

1. **根を含む**：検査対象の本文、型、宣言、生成物の直接参照が `r` に入る。
2. **依存について閉じる**：`r` 内の問い合わせの回答を使うために必要な問い合わせも `r` に入る。
3. **計算結果の十分性**：その閉じた範囲で回答が一致すれば、対象の判断を移せる。

最小性は不要である。安全な過大近似でよい。

停止性は、有限の登録キー集合上で未処理キーを減らす worklist、または有限宇宙の大きさに基づく反復で証明できる。現行の `closeData` のように宣言数を上限にするなら、単調増加、増えるときは新しい宣言が増えること、上限内で安定することを対応する補題にする。[`closeData`][r-closure]

循環する型、相互再帰、super の依存は、訪問済み集合で扱う。単に「十分多そうな回数」で止め、残りを空扱いする方式にはしない。

### 7.4 型規則と補助判断の導出に対して証明する

型付けの移送は、`HasTypeVQ` と `HasTypeCQ` だけで終わらない。値列、引数列、telescope 本体、checked witness、match の枝、handler の節、failure の節、環境や代入の条件も相互に扱う。既存の `.of_fields` の分解が参考になる。

さらに `Ty.HasKind`、`Ty.Declared`、`Pred.Declared`、`Ty.LeQ`、`Exhaustive`、`VarianceValid` が読む宣言も追う。`Program.Extends` と `Program.extends_typing` は、この `Program` 側の移送を既に担っている。[組込み表の移送][r-fields]・[プログラム拡張の移送][r-extension-transport]

このように、全規則を通る証明を境界にすれば、規則の変更時には保存すべき条件を機械的に再確認できる。`rg` で `.sig` や `.effects` を列挙することは調査の補助になるが、補助関数を経由する依存を含めた証明の代わりにはならない。

### 7.5 Lean 特有の二つの注意

**型付け導出が `Prop` にある場合、その証明を再帰して計算用の集合を返す設計は避ける。** 一般の `Prop` の導出から `Type` のデータを取り出す消去には制限がある。推すのは、構文から計算する collector と、その十分性を述べる証明の組である。別案は、`Type` に置いた証明書を小さな検査器で検査すること。単に証明内で有限集合の存在を示す方法は、実入口で使う計算手続きとは別になる。[Lean 公式：命題からの消去][lean-prop]

また、**「導出が有限だから、読んだ名前を union すればよい」だけでは、この形式化には足りない。** `TelBodyTyR` や handler の範囲付き節には、すべての範囲具体化についての型付けが含まれる。全具体化に共通する有限の参照範囲が必要である。[範囲付き型付け][r-range-typing]・[規則別の移送][r-fields]

範囲具体化で名が変わらないことや、型・値の代入で導入される参照が代入元の型・値の支持に収まることを、補助補題にする。型代入一般が一切の新しい名を導入しない、と無条件に述べない。

### 7.6 lookup の記録は補助として有用である

検査器の lookup を型で区別した窓口に集め、実際に問い合わせた鍵と回答を記録する方式も考えられる。`none` の回答も記録すれば、閉包漏れの原因を追いやすい。

ただし、記録を一回採取しただけでは、全入力に対する網羅性の証明にはならない。次のどちらかを証明する必要がある。

- 同じ問い合わせ結果なら検査器の計算と結果が保たれること。
- 記録または証明書を検査する関数の成功が、対象の型付け判断を導くこと。

静的な参照収集器を主にし、実行時の問い合わせ記録を診断・回帰検査の補助にする方が、現在の構成から移りやすいと考える。

## 8. 実装に進む場合の順序と完了条件

新しい大きな定理を先に書くより、現在の定理が受け取る条件を一つずつ「どの関数の成功から得るか」へ割り当てる。その作業順として、次を推す。所要時間は実装を試行していないため不明である。

| 順序 | 作業 | 完了を判断する根拠 | 所要時間 |
|---|---|---|---|
| 1 | 資源関連16名の静的署名・操作性・実行区分・応答契約を確定する | 全16名の対照表と、`Completion`／登録検査の整合した設計レビュー | 不明 |
| 2 | 正規の静的宣言表と、その出どころを固定する | Rust の書き出しと Lean の各行が同じ契約に照合される。対応範囲外を明示する | 不明 |
| 3 | 宣言・鍵・本体の対応を準備結果へ持たせる | `Extends`、`Realizes`、`Includes`、支持・全件性のうち静的な条件を準備の成功から導出できる | 不明 |
| 4 | 共通の宣言一覧から `sat` 等を作るか、その一致を証明する | `Reads.Agrees` の各欄を、個別入力に未証明の仮定として残さない | 不明 |
| 5 | 閉包を使うなら collector と局所移送を証明する | 根・閉包性・不在確認・全所属を含む十分性の定理が通る | 不明 |
| 6 | 既存の合成定理を最上位の入口へ接続する | 実受理から完成表の `WellTyped` が得られ、残る仮定が意味論の契約として明示される | 不明 |
| 7 | 局所の対照、既定ビルド、最終比較を実施する | 定理の前提の実供給、対象入力の受理、既存保証の維持を確認する | 不明 |
| 8 | 独立レビューと受け入れ | 言明・仮定・実入口・Rust 書き出し・保証範囲が一致する | 不明 |

特に、`dataInfoOld` は先に確認したい。標準側で `dataInfo d = none` だった既存型へ、交換側の明示的な変性を追加すると、現在の `Program.Extends` の等式を供給できない。標準側の metadata を揃えるか、その変更を許す別の移送関係を証明する必要がある。後者を「追加だから安全」と扱わない。[`dataInfoOld`][r-extension]

### 接続の完了を確認する対照

以下は追加実装を行う際の検証案であり、今回実行したテストではない。

- `closeReader` 等が、決めた静的契約の下で Rust と Lean の両方から受理される。
- ハンドラが読む効果に操作を追加したとき、全所属に関する条件が変わったことを検出する。
- 本文に直接ない補間用組込み、生成述語、標準本体、super の依存が収集される。
- 標準関数・実装の鍵を別の本体へ変えると拒否する。
- 新規ユーザー効果と組込み効果の衝突、`valContent = none` 等の負の読み取りを取り落とさない。
- 既存 data に構成子や変性 metadata を追加したとき、拡張契約の違反を検出する。
- 静的な参照範囲の外だけを変更し、必要な整形式性を保った場合には、対象の判断が保存される。

比較テストは証明の代替ではない。一方、一般定理が通ったことだけで、実際の書き出しがその前提を満たすと結論することもできない。双方を接続する位置を固定する。

## 9. 参考になる既存の形式化

### 9.1 CompCert：環境の関係から lookup の保存を導く

CompCert の `Globalenvs` は、`match_genvs` で環境間の関係をまとめ、`globalenvs_match`、`find_funct_ptr_match`、`find_symbol_match` などを導く。名前の一覧だけを比較するのではなく、参照したときの結果の対応を補題として使う構成が参考になる。[CompCert の一次資料][compcert]

Benitoite の `bodyKey`・実装鍵の対応にも、この分解が合う。ただし、この箇所の CompCert は記号を保存する関係であり、Benitoite の任意の名前・番号の変換をそのまま証明してくれるものではない。

### 9.2 CakeML：標準ライブラリを含む同じ全体へ保証を与える

“The Verified CakeML Compiler Backend” の第10.2節では、basis library を `prelude` とし、`prelude ++ prog` に対する型付け判断と、同じ連結プログラムの実行意味論を結び付けている。[CakeML 論文・本文37頁][cakeml]

参考になるのは、標準本体と利用者本体を含む最終的なプログラムを明確にする点である。Benitoite の `linkProgram` と `Includes` の方針は、この観点と整合する。この論文を、最小の依存閉包の抽出そのものの先例として引用するのは適切でない。

### 9.3 MetaCoq：仕様の環境と計算用 map を証拠付きで分ける

MetaCoq の `PCUICWfEnvImpl` では、仕様側の環境と計算用 map を `wf_env` に持ち、`wf_env_map_repr` が対応を保証する。`lookup_lookup_env` は、計算用 lookup と仕様側 lookup の一致を述べる。[MetaCoq の固定版資料][metacoq]

これは、Benitoite の計算可能な静的表と、完成側の仕様を対応証明付きで分ける設計の参考になる。言語の標準ライブラリ閉包の直接の事例ではなく、表現を分けた検査器の先例として見るのが正確である。

## 10. 今回決めるとよい設計判断

私なら、次の順で判断を固定する。

1. **`State` 通常関数という言語契約を維持する。** 資源に関係するという理由だけで IO 操作へ分類しない。対応する実行・応答の条件を明記する。
2. **`checkCanonical_linked_transfer` を内部の合成定理として残す。** 新しい公開入口では、その静的な前提を準備と照合の成功から導く。
3. **標準宣言の静的な記述を正規の一か所にまとめる。** 完成表全体を実行可能にしようとせず、検査が必要とする情報を計算可能にする。
4. **当初は十分に大きい有限表を使う。** 閉包の最小化が接続を妨げるなら、全標準静的宣言で接続を完成させ、その後に部分化する。
5. **網羅性は、collector の十分性と全規則の移送で担保する。** `some` の一致だけでなく、`none`、全所属、型の要約、代入後の支持を含める。

最後に、達成する保証を次の三つに分けて管理することを勧める。

| 保証 | 必要な根拠 |
|---|---|
| Lean 実入口の受理から、完成表の型付けを得る | 今回の静的接続と、明示した意味論の契約 |
| 対象範囲の Rust 受理を、Lean 実入口も受理する | Rust の検査・書き出しとの適合性。比較による確認と全入力の証明を区別する |
| Rust の実行が Lean の意味論に対応する | 実行機構・応答・資源状態等の対応。型付け移送だけからは出ない |

不一致を入口で拒否することは、Lean 側の受理の健全性を守る処置になる。しかし、それだけでは「Rust が受理する対象を Lean も受理する」という当初の原則を満たさない。**同じ静的契約を採用し、実際の受理結果から完成表の前提へ至る証拠を構成できること**を、今回の接続の完了条件にするのがよい。

---

## 参照箇所

リポジトリへのリンクはすべて、調査したコミットに固定している。既存の事実と、本文の設計上の提案を区別するための参照である。

- `Exchange/CheckInput.lean`：正規化・形成、閉包、標準実装、実入口、条件付き移送。
- `Exchange/CompletionAgreement.lean`：登録、署名の一致、`Reads`、局所性、追加宣言の移送。
- `Release/Refinement/BuiltinTypingTransport.lean`：七射影と規則別の移送。
- `Release/Refinement/ProgramExtension.lean`、`ProgramExtensionTransport.lean`：プログラムの拡張、追加宣言、旧本体の移送。
- `Release/Refinement/StandardModelCompletion.lean`：完成表の族、仮定側の署名と契約、data の要約、包含。
- `Release/Refinement/SurfaceLibrary.lean`：本体の結合、追加宣言からの合成。
- `r50/r50-l.06/results.md`：今回までの反例と確認済み・未完了範囲。

[repo]: https://github.com/tecogonaz0439/Benitoite/tree/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53
[r-transfer]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Exchange/CheckInput.lean#L1582
[r-fields]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/BuiltinTypingTransport.lean#L7
[r-results]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r50/r50-l.06/results.md
[r-results-fourth]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r50/r50-l.06/results.md#L487
[r-results-fifth]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r50/r50-l.06/results.md#L654
[r-link]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/SurfaceLibrary.lean#L11
[r-complete]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/StandardModelCompletion.lean#L196
[r-program-typed]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/ProgramTyping.lean#L38
[r-extension]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/ProgramExtension.lean#L26
[r-local]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Exchange/CompletionAgreement.lean#L204
[r-handler]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/HandlerContracts.lean#L87
[r-const]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/Syntax.lean#L494
[r-agrees]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Exchange/CompletionAgreement.lean#L111
[r-impls]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Exchange/CheckInput.lean#L69
[r-data-table]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/StandardModelCompletion.lean#L156
[r-predicate]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Exchange/CheckInput.lean#L1486
[r-register]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Exchange/CompletionAgreement.lean#L97
[r-state-spec]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/docs/design/01-spec/01-07-effects.md#L114
[r-handler-spec]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/docs/design/01-spec/01-07-effects.md#L367
[r-file]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/crates/benitoite/src/prelude/stdlib/IO/File.bnt#L6
[r-completion-contract]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/StandardModelCompletion.lean#L254
[r-shape]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/ConstraintAssumptions.lean#L76
[r-state-names]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/StandardModelNameLists.lean#L39
[r-http]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/crates/benitoite/src/prelude/stdlib/Network/Http.bnt#L10
[r-primsig]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/Syntax.lean#L398
[r-semantics]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/Semantics.lean#L174
[r-close-reader]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/crates/benitoite/src/builtins/funcs/file.rs#L90
[r-close-writer]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/crates/benitoite/src/builtins/funcs/file.rs#L1116
[r-request-of]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/crates/benitoite/src/builtins/funcs/http_server.rs#L125
[r-export]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/crates/benitoite/tests/desugar_export/builtins.rs#L418
[r-statepure]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/BuiltinCheck/Main.lean#L101
[r-typing]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/Typing.lean
[r-closure]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Exchange/CheckInput.lean#L417
[r-def-support]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean#L11
[r-extension-transport]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/ProgramExtensionTransport.lean#L1312
[r-range-typing]: https://github.com/tecogonaz0439/Benitoite/blob/0153fbca1ee8c0d6d3a08dbd4a5381c993bfbe53/formal/Benitoite/Release/Refinement/RangeTyping.lean
[compcert]: https://compcert.org/doc/html/compcert.common.Globalenvs.html
[cakeml]: https://cakeml.org/jfp19.pdf#page=37
[metacoq]: https://metacoq.github.io/v1.2-8.16/MetaCoq.SafeChecker.PCUICWfEnvImpl.html
[lean-prop]: https://lean-lang.org/doc/reference/latest/Error-Explanations/About___--propRecLargeElim/

