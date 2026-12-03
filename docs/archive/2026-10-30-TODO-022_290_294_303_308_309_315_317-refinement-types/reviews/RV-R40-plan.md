# RV-R40-plan: R40 の詳細の下書きのレビュー（ChatGPT Pro、一回目）

2026-11-18。対象は `review/r40-plan` のコミット `9257d8cd8`（依頼文は [RV-R40-plan-request.md](RV-R40-plan-request.md)）。設計者が ChatGPT Pro に頼み、回答を貼った。下は回答の全文の写しである。処置は [RV-R40-plan-handling.md](RV-R40-plan-handling.md) に書く。

---

## レビュー結果

**P1 を実入口まで確認する方針と、方式を最初の群で確定する方針は妥当です。ただし、現行案には「契約の定義・証明が存在すること」と「実入口がその契約を使うこと」を取り違えた対応、および完了条件へ到達するための前提作業の不足があります。**

対象は、`review/r40-plan` のコミット [`9257d8cd88af294b14b211b0fa288a583bda8c3e`](https://github.com/tecogonaz0439/Benitoite/commit/9257d8cd88af294b14b211b0fa288a583bda8c3e) です。指定の7文書を、背景資料と該当する Lean・Rust・標準本体・derive の定義に照らして確認しました。今回はソースと計画の静的レビューであり、Rust・Lean のビルドや実入口の実行はしていません。t1〜t12 は、文書に記録された試行結果として扱っています。

義務22行には番号上の欠落がなく、申し送り17項目にも割当てがあります。問題は主に、**その割当ての完了条件が、元の義務を十分に確かめるものになっているか**です。[obligations.md][obligations]

以下の「重」は、実装着手前に P1 の根拠または作業の前提を修正すべき事項、「中」は、範囲・依存・完了証拠の補充が必要な事項、「軽」は、局所的に修正できる計画上の誤りを表します。受け入れ済みの前段の証明や実装そのものを再審査する指摘ではありません。

## 1. 【重】`NonEmptyList.tail` の抽象契約と、実際の標準宣言の対応が閉じていない

**対象：** [detail.md 第4節][detail]、[units.md R40.14][units]、[signatures.md 第2.4節][signatures]

**問題点：** detail 第4節は、`safeTail` と `NonEmptyList.tail` の `composed = none` を認めながら、「署名だけを精密にし、本体は通常の本体の型付けで通す」「`unified_same_tel` と同じ依存列」としています。しかし、`unified_same_tel` が示すのは **`InternalContracts` 内の二つの契約の依存列の等号**です。実際の標準宣言表の `NonEmptyList.tail` がその依存列を持つことではありません。[PublicNames.lean][publicnames]

実際の `b032` は通常側の定義を参照し、その本体・型は、旧来の `first`・`rest` を持つ名目 record に対する getter です。結果も無篩の List です。したがって、既存表を対応先にしたまま、処理系を「非空 List を受け、長さが一つ減る List を返す」関数へ変えることを、現在記載されている根拠だけで P1 適合と判定できません。[StandardModelDeclarations.lean][modeldecl]、[StandardOrdinaryCoreBodies.lean][ordinarybodies]

**修正案：** `NonEmptyList.tail` の精密な本体・依存列・公開名を、実際の宣言表へ接続する Lean 単位を追加し、R40.14 の前提にしてください。

通常の言語の定義として新しい tail を `Surface.Program` に含め、実入口で検査する方式も候補です。その方式を採るなら、旧 `b032` との対応、実際に使う宣言表 `D` の構成、および `checkProgramAccepted` による受理例まで固定する必要があります。「通常の本体の型付け」で説明を止めないことが必要です。

## 2. 【重】現状の対応表では R40-L.01 が必要であり、待ち合わせを R40.12 だけに置けない

**対象：** [units.md R40.01・R40-L.01][units]、[detail.md 第4節・第6.2節・A1][detail]

**問題点：** L.01 の要否として挙げた「既存の検査関数の結果が無篩か」という問いは、現状の定義から判断できます。`StandardOrdinaryCoreProgram` の `ci`・`cl`・`cx` は通常の `Record.type` であり、三つの検査関数の結果はそれらを包む Result です。一方、精密な射影の引数である `checkedIntegerType` 等には、明示的な篩があります。**現在の標準表を対応先にする計画では、L.01 は必要です。**[StandardOrdinaryCoreProgram.lean][ordinaryprogram]、[StandardSafeContracts.lean][safecontracts]

また、R40.01 自身が Checked* の record 宣言を変更します。戻り値の型名の字面を保っても、その型名が指す型の意味が変わります。Lean 待ちを R40.12 だけに置く工程では、R40.01 の変更時点を覆えず、「どの単位の後も P1」という原則に合いません。

本体の前提も未解決です。R40.01 は三つの record 宣言だけを変更対象にしながら、全標準本体の検査成功を求めます。しかし `checkLength` に必要な `List.length` の結果と measure の等号は、t9 で未提供と確認されています。停止条件はありますが、その後の本体変更または契約追加の依存が固定されていません。[units.md R40.01][units]、[results.md t9][results]

**修正案：**

- R40.01 を「読み取りと宣言形の確定」と「実際の宣言変更」に分ける。
- L.01 を必要な作業として積み、宣言変更側がその完了を待つ。
- `List.length` の精密契約を先に使うのか、既存規則で受理される別の本体を使うのかを、群 A で確定する。
- L.01 の完了条件に、三つの検査関数の成功結果を対応する精密な射影へ渡す、**実入口での受理例**を加える。

`Row.BodyTyped` と公開名の補題だけでは、利用者の呼び出しまで通ることの確認には足りません。

## 3. 【重】`precisionProvider` への追加だけでは、21関数の実際の `B.sig` は変わらない

**対象：** [units.md R40-L.02〜.05][units]、[detail.md 第4節・J-R40-2][detail]

**問題点：** 現在の完了条件は、`precisionProvider.sig`・`.delta` への行の追加、各行の response 定理、`lake build`、公理確認です。しかし、実際の合成表は `Primitive.provider` と `Primitive.signature` で、各名前の参照先を選んでいます。

例えば、対象の List 関数は通常側の `source9`、対象の Map・Set 関数は `source22`、String の二つの長さ関数は `source7` を参照しています。実際の δ も、その行の `provider.delta` を使います。[StandardModelSignatures.lean][modelsigs]、[StandardModelResponse.lean][modelresponse]

そのため、**使われない精密な行と証明を追加して、現在の完了条件を満たすことができます。** その状態で群 F の処理系だけを精密化すると、P1 の根拠がありません。

**修正案：** 各 Lean 単位の完了条件に、次を明記してください。

1. 対象の `Primitive.provider`・`Primitive.signature` の参照先を切り替える。
2. 合成表の実際の `builtins.sig name` が新しい依存列を返すことを確認する。
3. 合成表の応答証明へ接続する。
4. 新しい契約を利用する小さなプログラムを `checkProgramAccepted` が受理し、契約を超える主張は拒否することを確認する。

これは R50 の全比較台本を前倒しする要求ではありません。R40 が変更した行を実入口が使用することを確かめる、局所的な完了証拠です。

## 4. 【中】t11・t12 は「非空の事実の生成」と「元の `xs` への利用」を分けて読む必要がある

**対象：** [results.md t11・t12][results]、[detail.md 第3.3節・A8][detail]、[units.md R40.06a・R40.14][units]、[obligations.md O142][obligations]

**問題点：** Lean の `.matchE` は、照合結果を新しい変数として文脈へ追加します。腕の `pathFacts` が観測するのは、その新しい変数です。元の局所変数 `xs` と新しい変数の等号を、その箇所で追加しているわけではありません。[CheckInfer.lean][checkinfermatch]、[CheckPatternFacts.lean][patternfacts]

Rust 側にも、腕の事実の対象は `ArgSlot` であり、外側の局所束縛とは同一視しないと明記されています。この点は R10b の決定にもあります。[refine_ctx.rs][refinectx]、[r10b/detail.md][r10bmatch]

したがって、t11・t12 の

```text
match xs with
  case [] -> ...
  case [h, ..rest] -> need(xs)
```

が拒否されたことから、直ちに「処理系が Lean の非空の事実を落とした」とは判断できません。非空の事実が照合用の変数に存在することと、その事実を元の `xs` の引数義務へ移せることは、別の問題です。

R40.06a の「Lean が受理しないなら何も直さない」という分岐は正しいです。しかし、その場合でも R40.14 と O142 は、この形の受理を無条件の完了条件にしています。

**修正案：** 群 A の結論を次の二段階に分けてください。

- 照合用の変数について非空の事実が作られるか。
- その事実を、元の式・局所変数を再度使う呼び出しへ移す根拠があるか。

後者を今回提供するなら、対応する表層の写しまたは型規則と実入口の処理を Lean 側から計画する必要があります。提供しないなら、R40.14・O142 の完了条件を、実際に受理される非空値の取得経路へ変更し、この形の拒否を残す判断を明記してください。既知の制限自体を問題としているのではなく、**R40 がその解消を前提に組まれていること**への指摘です。

## 5. 【中】R11 の9射影の対応先として挙げた `Row.projected` は、別の機構である

**対象：** [detail.md 第4節][detail]、[units.md R40.13][units]、[signatures.md 第3.2節][signatures]

**問題点：** `PredicateProjection` の `Row.projected` は、record の欄を取り出して、その欄に Float 分類等の判定を適用する機構です。`Projection.result` は `Entry.result` を返し、その型は篩付き **Boolean** です。`Range.minimum` 等の整数・List を返す9射影そのものの表ではありません。[PredicateProjectionSpec.lean][projectionspec]、[PredicateRows.lean][predicaterows]

また、対応する accessor の解析は、通常の関数定義がなく、`p.accessors` に登録された呼び出しを対象にします。通常の定義を持つ Range 関数が、自動的にその経路へ入るわけでもありません。[PredicateAccessorTargets.lean][accessortargets]

**修正案：** 篩注釈中の `Range.minimum(c)` 等を、どの読み取り規則によって `Term.field` と解決済みの `FieldRef` に写すのかを、通常式中の関数呼び出しと区別して記述してください。

9行それぞれについて、実際の篩注釈を含む入力と、実入口までの受理経路を完了条件にします。既存の欄への写しを使える可能性はあるため、直ちに新しい規則が必須とは断定しません。ただし、現在記載されている対応先は訂正が必要です。

## 6. 【中】`List.at` の `None` を到達不能にする本体案に、型付け上の根拠がない

**対象：** [signatures.md 第2.1節][signatures]、[units.md R40.15][units]

**問題点：** 計画は `List.get` を呼び、`Some(x)` を返し、`None` を型検査上到達不能にする形です。しかし、`List.get` は通常の `Option[T]` を返す契約のままです。入力について

```text
0 <= i and i < List.length(xs)
```

が分かっても、入力と戻り値を結ぶ契約がなければ、戻り値が `None` であることの矛盾は導けません。

Lean の既存の `safeGetBody`・`sameLengthBody` も、この場合分けではなく `%List.getFront` の直接呼び出しです。[StandardSafeBodies.lean][safebodies]、[StandardModelResponse.lean][modelresponse]

**修正案：** `List.at` と `Range.getFrom` の本体方式を、群 A で固定する項目に加えてください。既存の内部組込み `%List.getFront` へ接続する方法が候補になりますが、その場合も、標準内部の宣言、完全署名、名前の対応、入力義務の導出を確定する必要があります。

`List.get` を使い続けるなら、入力と結果を結ぶ契約が別途必要です。K09 を維持する計画のまま、実装者に「`None` を到達不能にする」とだけ指示しても完了できません。

## 7. 【重】Property の篩付き生成器を構築する根拠と、依存順が未計画である

**対象：** [detail.md A6][detail]、[units.md R40.05・R40.22・R40.23][units]、[signatures.md 第1.3節][signatures]

**問題点：** A6 は `Random.nextInteger` の結果契約が必要だと認識していますが、R40.05 の読み取りは主に端点と `Gen` の変性の確認に留まっています。現行の `nextInteger` の結果は、篩のない `Pair[Integer, Generator]` です。[IO/Random.bnt][random]

`Gen` が共変であることは、篩付きの生成器を通常の生成器として使える根拠にはなります。しかし、**通常の乱数結果から篩付きの値を生成できる根拠にはなりません。** 精密な乱数契約を使うのか、既存規則で篩を証明できる構成法を使うのかを確定する必要があります。

長さの生成器も、R40.05 で実装・全件型検査まで行う予定なのに、必要となる `List.append` の精密化は R40.07、リテラルの長さの扱いは別の条件付き判断に置かれています。

さらに、`Shrinker[T]` の欄は `function(value: T) -> ShrinkStep[T]` であり、T は引数側と結果側の両方に現れます。`Gen` の共変性を確認しただけでは、通常の縮小器から篩付きの縮小器への移行は決まりません。[Test/Property.bnt][propertytypes]

**修正案：** R40.05 の方式確認では、少なくとも次の最小本体と完全署名を固定してください。

- 区間を満たす整数の生成。
- 長さを満たす List の生成。
- R40.22 が提供する文字数を満たす String の生成。
- 候補を検査し、通った値だけを返す篩付き縮小器のアダプタ。

必要な標準契約が判明したら、その実表への接続を先行単位として追加し、本実装を後に移します。J-R40-7 案Bの「生成器の構築時に Result を返す」という方針と、生成器が返すすべての値の篩を型付けで示す問題は、別々に閉じるべきです。

## 8. 【重】derive の篩情報の読み出し元と、共有予定の述語出力が現状と一致していない

**対象：** [detail.md A7][detail]、[units.md R40.06・R40.20・R40.24][units]、[signatures.md 第3.4節][signatures]

**問題点は二つあります。**

第一に、現行の inventory は record の欄を `adt.ctors[0].fields` から読みます。一方、型宣言の処理では、欄の頂上の篩を除いた型を構成子の fields に保存し、元の型を `record_field_types`、全体へ移した述語を `record_refinements` に保存しています。したがって、`schema.rs` に `Ty::Refined` の腕を追加するだけでは、代表例の欄の篩を取得できません。[derive_inventory/mod.rs][inventoryrecord]、[typeck/decls.rs][recorddecls]

第二に、共有予定の `desugar_export` は、現在、一般の篩型や `RefineCheck` を出力せず拒否します。篩付き record の欄の射影も未対応であり、その拒否を確認する試験があります。「既存の述語出力を共有できなければ停止」では、実際に必要になる出力器の作業が未割当てのままです。[desugar_export/exchange.rs][exchange]、[desugar_export.rs][exchangetests]

加えて、R40.24 が篩付き欄を追加する `People.bnt` は、既存の `export_generated_record_property` が交換出力へ通す入力です。これは期待値だけの更新では解決しません。[desugar_export/named.rs][namedexport]

**修正案：** 少なくとも次の二単位へ分けてください。

1. `record_field_types`・`record_refinements`・別名から、必要な篩情報を失わずに取得する。
2. 自己・前の欄・record 全体への参照を表す在庫スキーマと、その出力・読込み・意味ハッシュを固定する。

そのうえで、R40 に必要な出力部分を交換出力と共有するのか、在庫用の形式を先に設けて R50 で接続するのかを決めます。R50 に全比較を残すことは可能ですが、R40 の生成例を読む既存試験が通る経路は、R40 内で具体化する必要があります。

## 9. 【中】Codec の record 全体の篩について、生成の入口と独立した失敗試験がない

**対象：** [units.md R40.04・R40.06・R40.21・R40.25][units]、[signatures.md 第4節][signatures]、[obligations.md O135・申し送り4][obligations]

**問題点：** R40.04 の `Span` は、`low >= 0` と `high >= low` という欄の篩・欄依存を確認します。しかし、列挙された試験に「欄はすべて通るが、record 全体の独立した条件だけが失敗する」例がありません。R40.21 がその手書き形を写すだけでは、最後の全体検査を生成し忘れても、名指しされた試験を満たし得ます。

また、現行 inventory は生成 target を `Item::Record` から収集し、record の表から検索します。篩付きの別名を**欄に使うこと**と、その別名自体を**生成対象にすること**は異なり、後者の入口が計画されていません。[derive_inventory/mod.rs][inventorytargets]

**修正案：** 群 A に、例えば次の三条件を持つ代表を追加してください。

- 欄の条件：`low >= 0`
- 欄の依存：`high >= low`
- 全体の条件：`high - low <= 10`

`low = 0, high = 11` は欄を通って全体だけで失敗する対照例になります。基になる record、篩付き別名 target、構築子、検査後の結果型、在庫上の全体述語の置き場所も固定してください。

試験は、通常 decode の失敗、宣言順の欄の失敗、全体の失敗という順と、全体の失敗の位置が root なら `[]` になることを確認します。生成物にも独立した期待値を適用し、手書き出力との字面の一致だけに依存しない形が適切です。

## 10. 【中】非空・長さ下限を、再帰する型の有限基底の判定へ接続していない

**対象：** [units.md R40.20・R40.22][units]、[detail.md 第2.4節・J-R40-7][detail]

**問題点：** 単純な非空の篩でも、再帰と組み合わせると有限の構築値が存在しない場合があります。例えば、次の型です。

```text
record Node
  children: List[Node]{xs | 0 < List.length(xs)}
end record
```

どの Node にも次の Node が必要です。他欄や record 全体への関係ではないため、現在の「関係のある target を断る」という条件では除外されません。

現行の `type_graph.py` は List・Option・Map の最小費用を0とし、空の容器を有限基底として使えることに依存しています。`refined` の追加後には、型の参照を辿る処理と、この最小費用の前提の両方を見直す必要があります。[type_graph.py][typegraph]

**修正案：** 群 A で、次のどちらかを選んでください。

- 長さ下限を有限基底・必要な生成量の計算へ反映する。
- 今回は、篩を持つ再帰的な容器の自動生成を明示的に対象外とする。

上の Node の生成開始前の拒否、有限基底を持つ対照例、`size = 0` と正の長さ下限が衝突する例を完了条件に加えます。これは一般の停止性証明の要求ではなく、既存の生成可能性の判定を、非空への拡張後も成立させるための確認です。

## 11. 【中】義務表には、元の主張より弱い完了証拠で閉じる行がある

**対象：** [obligations.md 第1節][obligations]、[plan.md 義務の対応表][planobligations]

### O119：自動生成の拒否だけでは、残す手書き経路の保証が閉じない

O119 は関係のある record 全体の再検査を含み、detail も自動化できない関係には手書き生成器を求めています。しかし完了条件は、そのような target を derive が拒否する試験で止まっています。

**修正案：** R40.05 または R40.23 に、手書きの生成・縮小について、全体条件を通った候補だけが結果となり、落ちた縮小候補が `Skip` として作業量に数えられる一例を割り当ててください。任意の関係の生成器を自動合成する必要はありません。手書き経路を範囲外にするなら、O119 の担当範囲と未完部分を変更する判断が必要です。

### O124・O125・O129・O137：全標準本体の検査は回帰証拠であり、契約維持の単独の証拠にはならない

全標準本体が通ることは重要ですが、契約を削除・弱化しても成功し得ます。元の義務が要求する独立した受理・拒否の期待とは、証拠の性質が違います。

幸い、固定 work 集合に含まれる `refinement_domains` には、既に次の試験があります。[refinement_domains.rs][domains]

| 義務 | 既存の領域別試験 |
|---|---|
| O124 | `o124_integer_widths_and_signs` |
| O125 | `o125_byte_value_range` |
| O129 | `o129_decimal_range_and_comparison` |
| O137 | `o137_arithmetic_contracts` |

**修正案：** 各行を「今回変更しない契約」「前段から継承する証拠と再実行する領域別試験」「全標準本体の回帰検査」に分けて記録してください。新たな大量試験を要求するものではなく、既に実行する証拠を正しく対応させる修正です。

### O130〜O134：J-R40-2 案Bは、契約の提供義務の完了とは別である

通常の署名を維持する案Bは P1 に適合します。しかし、D34 が予定した `reverse` 等の契約まで提供したことにはなりません。「R40 の分なし」として R50・V10 だけを残しても、それらは契約実装の受け口になりません。[decisions.md D34][decisions]

**修正案：** 案Bを選ぶ場合は、延期する契約、未完の義務、後で実装する作業または計画変更を明記してください。保守的な受理範囲を選ぶ判断と、予定した機能範囲を完了したという判断を分ける必要があります。

## 12. 【中】置換保証の対応表に Checked 系と一部のコレクション本体が不足している

**対象：** [detail.md 第3.7節][detail]、[obligations.md O080][obligations]、[units.md R40.12・R40.10][units]

**問題点：** 第3.7節は、NonEmptyList、List.map・filter、Map.map を扱いますが、Checked*／Range.check* と、Map.filter・Set.map・filter の対応がありません。

特に、`signatures.md` が正しく限定しているとおり、`CheckedIndex.element = values[index]` は Lean の型に含まれません。したがって、型・射影の構造一致だけから、元の List の要素・順序、正しい element、Reference の共有等の保持は導けません。現行 Range の文書はこれらを契約として記載しています。[Range.bnt][range]

**修正案：** 旧保証ごとに、新しい保持方法と試験を対応させてください。

| 対象 | 対応を追加する保証 |
|---|---|
| CheckedLength・CheckedIndex | 元の List の要素・順序・共有、保持した element と指定添字の一致 |
| Checked* | 等値・鍵順等、表現変更の影響を受ける既存の意味 |
| Map.filter | 残す鍵と値、結果の順、callback の順・回数・失敗後の挙動 |
| Set.map・filter | 要素の選択、重複の縮約、callback の順・回数・失敗後の挙動 |

既存試験が既に確かめている保証は、その完全名を結び付けるだけで十分です。型で保証する部分と、実行結果で確認する部分を区別することが要点です。

## 13. 【中】逆変位置の探りは良いが、P3 を直接確認する対照例まで固定した方がよい

**対象：** [units.md 共通指示4、R40.03・.07・.08・.10・.15][units]、[checks.md][checks]

**問題点：** 共通指示で逆変位置の探りを必須にした点と、R40.15 の関数値の拒否例は適切です。一方、一部の単位は「引数に篩を持つ callback」のような記述に留まり、値の出どころの型と期待される受理・拒否が十分に固定されていません。また、P1 の説明に比べ、P3 の確認対象が明示されていません。

これは実装の P3 違反を発見したという指摘ではありません。**この計画だけを渡された担当が、期待型から出どころへ篩を入れずに実装したことを、何で確認するか**の不足です。

**修正案：** 少なくとも次の対照を共通の検査表に置いてください。

- 元が `List[Integer]` の値に、非負の整数だけを受ける callback を渡す形は拒否する。
- 元の要素型に非負の篩がある対照例は、対応する Lean の規則の範囲で受理する。
- `Refinement.check` の結果に期待型を付けても、検査前または結果の分岐前の元の値へ、その篩を推論で与えない。
- 前の引数を参照する `Map.replaceValues` の篩、および Map の鍵・Set の要素の不変位置について、受理と拒否を対にする。

各例について、単位、Rust の試験名、対応する実入口の判断を一行で結べば、既存の逆変の指示が機械的な完了条件になります。

## 14. 【軽】変更対象ファイルと完了条件に食い違いがある

**対象：** [units.md 共通指示2、R40.03・.08・.10・.23・.27][units]

**問題点：** 共通指示は対象外のファイルを変更する必要があれば停止するよう求めていますが、次の不足があります。

| 単位 | 完了条件に必要だが、変更対象から不足するもの |
|---|---|
| R40.03 | 宣言型・非公開性の試験を追加する `src/typeck/tests/refinement.rs` |
| R40.08・R40.10 | 受理・拒否行を追加する `tests/refinement_domains.rs` |
| R40.23 | 非再帰 record の縮小アダプタを生成する `derive.py`。R40.22 側が担当するなら、その分担の明記 |

非再帰 record の縮小の組立ては `derive.py` の `generate_property` にあります。[derive.py][derivepy]

また、R40.27 の「試験の完全名がソースにあることを `git grep`」は、Rust の module 経路と関数名から組み立てられる完全名には適しません。

**修正案：** 必須試験と生成処理の変更先を各単位へ追加し、完全名の存在確認は、lib と各統合ターゲットの `cargo test ... -- --list` に対して行ってください。存在確認と成功確認は分けます。

## 15. 【中】見積もりの積み上げは合うが、実績値と下限の前提を修正する必要がある

**対象：** [detail.md 第11節][detail]、[effort-ledger.md の R30 の行][ledger]

**問題点：** Rust 29単位の積み上げは再計算と一致します。

| 群 | 計画値の合計 |
|---|---:|
| A | 330〜525分 |
| B | 450〜660分 |
| C | 135〜195分 |
| D | 285〜405分 |
| E | 120〜195分 |
| 合計 | **1,320〜1,980分＝22〜33時間** |

条件付き作業等を加えた **28.5〜65.5時間という足し算自体にも誤りはありません**。

一方、R30 の Codex 66行の実績は、文書の41,713秒ではなく、**60,054秒、約16.68時間、平均約910秒**です。この66行にはレビュー384秒が含まれます。実装担当だけなら65行・59,670秒です。R10b の4行の7,675秒は一致しますが、集計区分を揃える必要があります。

さらに、28.5時間の下限は L.01 不要を前提とします。現状の対応表ではその前提が成立せず、上記の実表接続・生成器・在庫出力の追加作業も未反映です。J-R40-2 本文の群 F「4〜6時間」と、第11節の「150〜210分」も一致していません。[detail.md J-R40-2・第11節][detail]

**修正案：**

- 実績の集計を訂正し、実装・レビューを同じ区分で比較する。
- 必須になった Lean 作業と、群 A で追加すべき作業を入れて再積算する。
- 30〜60分の単位化について、L.01 の120〜240分等を、署名・本体の証明・実表への接続・実入口の局所確認に分ける。
- 分割した途中の成果を、P1 を満たさない状態で取り込む工程にはしない。

未確定事項がこれだけ残る現段階では、訂正後の総時間を新しい一つの数値として断定するより、判断別の積み上げを作り直す方が適切です。

## 情報：妥当な点と、小さな対応表の訂正

**対象：** [detail.md 第4節][detail]、[units.md 共通指示][units]、[checks.md 第1〜3節][checks]

次の点は維持してよいと評価します。

- `unwrap_or`・`=> true`・`continue`・`filter_map`、失敗の成功化、契約の除去、試験の弱化を、共通指示と単位別の具体例で禁止している点。
- 全標準本体を確認する試験を名指しし、CLI の reachable な本体の検査だけで閉じない点。
- lib 全件と関連統合試験を組み合わせ、失敗後に走っていない検査を区別する点。
- Map・Set の重複縮約を考慮し、`fromList` 等へ不適切な大きさの等号を付けない点。
- Codec の通常 decode を完了してから篩の後処理へ進む責任分担。

既存の精密契約について、List.head・tail・append、Map/Set の toList・fromList、`%Map.replaceValues` は実際の合成表へ接続されています。ただし、第4節の記述には次の訂正が必要です。[StandardModelSignatures.lean][modelsigs]、[StandardModelDeclarations.lean][modeldecl]

| 記載 | 訂正 |
|---|---|
| head・tail・append は `precisionProvider` 経由 | 当該行の経路は `source0 = StandardHeadTail.builtins` |
| b101〜b111・b129・b130 を精密側として列挙 | b129・b130 は通常側。精密側との役割を分けて記載 |
| リストリテラルの確認先が主に脱糖と `Val.toTerm?` | 実推論入口の `E_ListRefined` も確認対象に加える |

最後の点は、R40-L.06 を単に省けるという意味ではありません。既に専用の検査経路があるので、その経路と論理の義務を含めて実入口の受理を確かめるべき、という訂正です。[CheckInfer.lean の `.list`][checkinferlist]

## J-R40-1〜11 の判断

**対象：** [detail.md 第10節][detail]

| 判断 | 評価 |
|---|---|
| **J1：レビュー担当** | 案Aで差し支えありません。学術的な品質の条件は、実装担当の説明だけに依存せず、実入口と表の定義を独立に照合することです。モデルの系統だけで優劣を決める根拠は、この計画からは得られません。 |
| **J2：21関数の精密化** | **案Aを推します。** D34 と実用上の契約に合います。ただし所見3の実表接続が必要です。案Bなら、所見11の義務の延期を明記します。 |
| **J3：Checked* の宣言形** | 案Bを先に試す方針は妥当です。公開の型・data の名前を保てます。前提は、実際に生成される述語と Lean の入力型の対応が確認できることです。 |
| **J4：NonEmptyList の互換扱い** | **案Aが適切です。** 名目の境界を撤廃する変更なので、表示変更だけとして扱う案Bでは不足します。 |
| **J5：リテラルの長さ** | 案Aを推す理由は妥当です。確認先に `E_ListRefined` を加え、実入口で受理できる形に限定してください。t7 だけでは、形式化側の受理までは確定しません。 |
| **J6：Codec の順序** | 順序について案Aが妥当です。通常 decode の失敗を先に返し、欄、全体の順に検査します。文言の細部は今回の評価対象にしていません。 |
| **J7：生成不能** | **案Bは、構築時に不能を決められる範囲では妥当です。** 所見7・10・11の生成契約、有限基底、手書き経路を補う必要があります。案Aによる網羅性への影響を独立の判断にした点は良いです。 |
| **J8：在庫等の版** | 篩を在庫・意味ハッシュへ含めて版を上げる方向は妥当です。番号の確定より先に、所見8のスキーマと出力元を確定する必要があります。 |
| **J9：内部名と比較範囲** | #16 の名前を交換時に写す案Bは妥当です。#17 は、R50 がどの観測の一致を主張するかを明記する条件で整理できます。欄を除いた比較を値全体の一致と呼ばないことが必要です。 |
| **J10：derive の拒否** | 道具側の拒否として区別する方針は妥当です。処理系の型付けの拒否と、自動生成の対応範囲の拒否を分けられます。 |
| **J11：書ける形の制限** | 「J7案Aだけ」と今の段階で確定するのは早いです。群 A の結論で新たな target 制限等を選ぶ場合は独立に記録してください。また、既存プログラムの受理を狭める変更と、J2案Bのように予定した提供範囲を延期する変更は別に扱うべきです。 |

## 総合判定

計画の方向、弱める変更の禁止、検査対象の広さは適切です。しかし、`NonEmptyList.tail`、Checked*、21関数の合成表への接続は、P1 の受理判定そのものに関わります。Property と derive にも、現在の単位の指示だけでは完了へ到達する経路が確定していない箇所があります。

これらは、実装後の段末レビューで確認すれば済む事項ではありません。**実表への接続を含む Lean 単位、群 A の結論ごとの後続作業、義務を閉じる試験、訂正した見積もりを、実装着手前に計画へ反映する必要があります。**

**総合判定：不可――現行下書きをそのまま実装依頼として使うことについての判定です。R40 の方針自体を否定するものではありません。**

[detail]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md
[units]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md
[signatures]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/signatures.md
[checks]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/checks.md
[obligations]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/obligations.md
[results]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/results.md#L17-L30
[publicnames]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/PublicNames.lean#L38-L83
[modeldecl]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/StandardModelDeclarations.lean
[ordinarybodies]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/StandardOrdinaryCoreBodies.lean#L19-L86
[ordinaryprogram]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/StandardOrdinaryCoreProgram.lean#L13-L76
[safecontracts]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/StandardSafeContracts.lean#L27-L40
[modelsigs]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/StandardModelSignatures.lean
[modelresponse]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/StandardModelResponse.lean#L9-L46
[checkinfermatch]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L547-L554
[patternfacts]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/Surface/CheckPatternFacts.lean#L100-L106
[refinectx]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/crates/benitoite/src/typeck/refine_ctx.rs#L1133-L1137
[r10bmatch]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/detail.md#L597-L601
[projectionspec]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/Surface/PredicateProjectionSpec.lean#L9-L58
[predicaterows]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/Surface/PredicateRows.lean#L46-L57
[accessortargets]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/Surface/PredicateAccessorTargets.lean#L24-L73
[safebodies]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/StandardSafeBodies.lean#L116-L119
[random]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/crates/benitoite/src/prelude/stdlib/IO/Random.bnt#L21-L23
[propertytypes]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/crates/benitoite/src/prelude/stdlib/Test/Property.bnt#L22-L34
[inventoryrecord]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/crates/benitoite/examples/derive_inventory/mod.rs#L149-L182
[recorddecls]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/crates/benitoite/src/typeck/decls.rs#L2491-L2549
[exchange]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/crates/benitoite/tests/desugar_export/exchange.rs
[exchangetests]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/crates/benitoite/tests/desugar_export.rs
[namedexport]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/crates/benitoite/tests/desugar_export/named.rs#L463-L485
[inventorytargets]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/crates/benitoite/examples/derive_inventory/mod.rs#L343-L381
[typegraph]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/tools/derive/type_graph.py
[planobligations]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/plan.md#L336-L354
[decisions]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/decisions.md#L43-L45
[domains]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/crates/benitoite/tests/refinement_domains.rs
[range]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/crates/benitoite/src/prelude/stdlib/Range.bnt#L47-L49
[derivepy]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/tools/derive/derive.py#L1043-L1053
[ledger]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/effort-ledger.md#L1023-L1168
[checkinferlist]: https://github.com/tecogonaz0439/Benitoite/blob/9257d8cd88af294b14b211b0fa288a583bda8c3e/formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean#L499-L510
