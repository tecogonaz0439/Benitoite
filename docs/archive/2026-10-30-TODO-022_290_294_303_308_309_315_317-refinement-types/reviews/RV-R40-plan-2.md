# RV-R40-plan-2: R40 の詳細のレビュー（ChatGPT Pro、二回目）

2026-11-18。対象は `review/r40-plan` のコミット `89f7d5921`（依頼文は [RV-R40-plan-request-2.md](RV-R40-plan-request-2.md)）。設計者が ChatGPT Pro に頼み、回答を貼った。下は回答の全文の写しである。処置は [RV-R40-plan-handling-2.md](RV-R40-plan-handling-2.md) に書く。

---

## 再レビュー結果

**前回の P1 に関する重い所見1・2・3は、計画上は閉じています。** 実際の参照先の切り替え、合成表の確認、応答証明への接続、実入口での受理・拒否という四条件を置き、その完了後に Rust 側を変更する構成は適切です。

一方、**前回所見8の交換出力との境界には、現在のソースから確定できる不整合が残っています。** 篩付きの例を `People.bnt` から分離しても、その例が参照する標準関数の宣言を精密化すると、既存の交換試験は通らなくなります。また、ご質問の R11 の読みは、通常式の関数呼び出しと篩注釈の検査経路を区別して修正する必要があります。

対象は、更新後のコミット [`89f7d592170933b07891145fe3d7590d520a6537`][revision] です。処置文書、更新された7文書、先行した単位の記録を、関係する Lean・Rust・標準本体・derive の定義と照合しました。今回は静的レビューであり、Rust・Lean のビルドや `checkProgramAccepted` の実行はしていません。

以下の「閉じた」は、**前回指摘した計画上の欠落に、適切な担当・依存・完了条件が置かれた**という意味です。未実装の契約や試験が、既に検証済みという意味ではありません。

## 1. 前回の所見ごとの処置判定

| 前回所見 | 判定 | 今回の評価 |
|---|---|---|
| **1：NonEmptyList.tail の抽象契約と実際の宣言表の不一致** | **閉じた** | R40-L.02a で本体・宣言表・公開名を接続し、.02b で型名の扱いと実入口の正負例を確認する構成になりました。R40.14 が .02b を待つ点も適切です。[units：L.02a・.02b][u-ne] |
| **2：Checked 系の結果の精密化と、Rust の宣言変更の順序** | **閉じた** | 読み取り・試験用の .01a と標準宣言を変える .01b が分離され、.01b は L.01c を待ちます。`checkLength` の方式確認と、推す方式で必要になる `List.length` の先行作業も入りました。[units：.01b][u-01b]、[L.00〜.01c][u-lean] |
| **3：precisionProvider への追加だけでは実表が変わらない** | **閉じた** | 四条件が、使われない契約と証明を追加するだけでは満たせない内容になっています。処理系の起動条件にも接続されています。[units：Lean 共通条件][u-four] |
| **4：t11・t12 の非空の事実の読みと、後続の無条件な受理要求** | **閉じた** | 照合用の新しい変数と外側の `xs` を区別し、J12案Bではその拒否を残す構成になりました。O142 も、実際に非空を得られる経路を完了条件にしています。[J12][j12]、[obligations：O142][obligations] |
| **5：R11 の対応先として Row.projected を挙げた誤り** | **一部** | `Row.projected` の誤対応は撤回されています。ただし、代わりに置いた「定義を持つ関数は Lean の篩注釈では欄へ写せない」という断定は、引用した検査経路からは導けません。今回所見2です。 |
| **6：List.get の None を到達不能にする本体案** | **閉じた** | `getFront` 系の直接取得へ変更され、群Aで本体方式を確定する単位が置かれました。元の「結果との関係がない `List.get` から矛盾を導く」問題は解消しています。[units：.15a][u-getter] |
| **7：Property の生成・縮小の型付けの根拠と依存順** | **一部** | 整数の比較による範囲内への写像、List の精密な append への依存、Shrinker の narrow/widen アダプタは具体化されました。String の生成に必要な変換関係が残っています。今回所見3です。[units：.05a][u-property] |
| **8：derive の篩情報の読み出し元・出力形式・交換との境界** | **一部** | `record_field_types`・`record_refinements`・別名 target の利用と、在庫用 serializer の分離は適切です。しかし J15案aでは既存交換試験を維持できません。今回所見1です。 |
| **9：Codec の全体条件の生成入口と独立した失敗試験** | **閉じた** | Span／Window、欄は通るが全体だけで失敗する例、root の失敗位置 `[]`、生成物に対する独立した期待が入りました。[units：.04・.21][units] |
| **10：非空の再帰容器の有限基底** | **一部** | 有限基底のない Node を拒否する設計と J16案aは適切です。ただし .06d の完了条件が、後続 .22 の実生成を要求しています。今回所見5です。 |
| **11：義務を弱い証拠で閉じる行、O119、J2案Bの扱い** | **閉じた** | O119 の手書き経路が .23 に割り当てられました。O124・O125・O129・O137 は、不変更の契約・既存領域試験・全件回帰に分かれています。J2案Bの延期も未完として扱っています。[obligations][obligations] |
| **12：旧保証との対応表の不足** | **閉じた** | Checked 系の元値・要素と添字・共有等と、Map.filter・Set.map・Set.filter の対応が追加されました。型で表さない保証を実行試験へ割り当てる区別も適切です。[detail：第3.7節][replacement] |
| **13：P3 を直接確認する対照例** | **閉じた** | 出どころの型と期待型を分けた対照表ができ、callback、検査前の元値と成功値、Map・Set の変性、関数の引数位置、Shrinker が担当へ対応しました。[checks：第10節][p3] |
| **14：触るファイルと試験名の確認方法** | **閉じた** | 前回名指ししたファイル不足は補われ、試験名の存在確認と `--exact` による成功確認も分離されました。ただし、今回追加・分割した単位には別の同期漏れがあります。今回所見6です。[units：共通指示・.27][units] |
| **15：見込みと前段実績の集計** | **一部** | R30 の総時間の訂正と、判断別の加算への変更は改善です。残作業と済みの作業の混在、Lean の件数、実績の分類に小さな誤りが残ります。今回所見7です。 |

情報として挙げた **head・tail・append の実際の参照先が `source0` であること、b129・b130 は通常側であること、リテラルの確認先に `E_ListRefined` を含めること**の訂正は妥当です。ただし、R40.07 には旧方式の指示が一部残っています。[処置文書：情報の訂正][handling-info]

## 2. P1 の四条件と起動順の評価

四条件は、今回の目的に合っています。

特に、参照先を切り替える条件に加えて、**合成後の `builtins.sig name` または `defs name` が返すものを直接確認する条件**が入ったため、下層の契約の存在と実入口の使用を区別できます。そのうえで応答証明と `checkProgramAccepted` の正負例まで要求し、Rust と Lean で同じ形の入力を記録する方針になっています。[units：四条件][u-four]

依存の本文も、主な問題については修正されています。

- Checked 系は、推す方式では **L.00 → L.03a → L.01a → L.01b → L.01c → Rust .01b**。
- NonEmptyList は、**L.02a → L.02b → Rust .14**。
- 条件付きの長さ・大きさの精密化は、**対応する Lean 単位の四条件完了後に群F**。
- 標準宣言の篩が在庫へ現れる変更は、**.06b の取り込み後**。別枝の .03 も、この制約に従います。[units][units]

これは P1 全体の新しい証明という意味ではありませんが、**R40 で変更した行が実入口で使用されることの局所的な確認基準**として妥当です。R50 の全比較を今回へ移す必要はありません。

ただし、次に挙げる R11 の分析と、所見6の古い番号・並行表は直してください。本文の依存と一覧表が異なるままでは、起動順を機械的に決められません。

## 3. 今回なお修正が必要な所見

### 今回1【重】J15案aでは、標準関数の精密化による既存交換試験の失敗を防げない

**対象：** `r40/detail.md` 第10節 J-R40-15、`units.md` R40.05b・R40.24、`signatures.md` 第2.6節。[J15][j15]、[units][units]、[Property の署名][sig-property]

**問題点：**

`People.bnt` に篩付きの欄を追加しないことだけでは、`export_generated_record_property` は維持できません。この試験は、People が参照する**標準関数の宣言そのもの**も書き出します。

現在の経路は次のとおりです。

1. `People.bnt` の生成済み本体は、`Property.integer` を呼びます。[People.bnt][people]
2. `export_generated_record_property` は People を `Export.push` へ渡し、出力された標準宣言に `Benitoite.Test.Property.integer` が含まれることを明示的に要求します。[named.rs][named-export]
3. `named_stdlib_declarations` は、型検査結果の `decl_types` にある実際の `Scheme` を `s.header(scheme)` で出力します。[exchange.rs：標準宣言の出力][exchange-stdlib]
4. 現行の型の出力器は `Ty::Refined` を版の外として記録し、標準宣言の出力後に、そのような署名がないことを要求します。[exchange.rs：篩型の拒否][exchange-refined]、[標準宣言の検査][exchange-stdlib]

予定されている新しい戻り値は、次の形です。

```text
Result[Gen[Integer{x | low <= x and x <= high}], String]
```

呼び出し結果を共変性で通常の生成器へ広げられても、ここで出力するのは**未具体化の宣言 Scheme**です。署名中の篩は残ります。演算子由来の篩を扱う既存の例外も、この区間の `And` には適用されません。[exchange.rs：演算子の篩の判定][exchange-operator]

したがって、J15案aの理由「既存の試験を壊さない」と、R40.24 の「期待が版の移行だけで変わらない」は、予定された `Property.integer` の変更と両立しません。

**修正案：**

J15 を、record 入力の分離に加えて、**精密化する標準関数の署名が既存交換へ現れる場合の扱い**まで含めて決め直してください。

選択肢は、例えば次の二つです。

- R40 に必要な交換対応を限定して前倒しし、その担当・変更ファイル・読み手との対応・完了試験を置く。
- 既存 API の署名を維持して篩付き API を別に提供し、既存交換試験から新しい署名へ到達しない構成を確かめる。

後者でも、`Property.integer` 一つを分ければ十分とは限りません。他の変更予定の標準署名についても、既存交換試験から参照されるかを確認する必要があります。

篩を出力時に黙って消す、必須の宣言を出力から外す、試験を無効にする方法では、この所見は閉じません。

### 今回2【中】R11 の「形式化は定義を持つ関数を篩の中で欄へ写さない」という断定は、引用した経路からは導けない

**対象：** `reviews/RV-R40-plan-handling.md` 所見5、`r40/detail.md` 第1.3節・第4節・J-R40-13、`units.md` R40.13・R40-L.08、`signatures.md` 第2.3節末尾。[処置文書][handling]、[J13][j13]、[Range の署名][sig-range]

**問題点：**

ここは、ユーザーが特に確認を求めた読みです。**現状の説明のままでは正しいとは評価できません。**

`Program.lookupFun` が通常の定義を自動アクセサより先に選ぶことは、ソースのとおりです。しかし、それだけでは、篩注釈中の `Range.minimum(c)` に対応する項を実入口が拒否することは示せません。[Basic.lean：lookupFun][lookup]

形式化の表層構文は、名前解決・型検査後の情報を持ち、篩注釈は既に `Ty.refined` で表現されます。関数の引数・戻り値にも `Ty` が入ります。[Surface/Syntax.lean][surface-syntax]

注釈の欄の項は、おおむね次の経路で検査されます。

```text
Ty.refined
  → declaredTy
  → declaredPred
  → declaredTerm の .field
  → fieldCheck
```

ここで確認するのは、解決済み `FieldRef` が指す欄の宣言と型です。この経路は、`Range.minimum` という通常の関数定義があるかを `Program.lookupFun` で調べません。[CheckFormation.lean][formation]

また、`PredicateAccessorTargets` の「通常の定義がない」という条件は、自動アクセサの**式**を判定の対象として解析する条件です。注釈に既に含まれる `Term.field` の検査と同一ではありません。[PredicateAccessorTargets.lean][accessor-targets]

したがって、現在の調査から言えるのは、

> 公開名から正しい欄の観測項への写しと、その実入口での確認がまだ確定していない。

ということです。「既存の注釈規則では拒否されるため、新しい型規則が必須」とまでは結論できません。

**修正案：**

R40-L.08 の入口を、次の順にしてください。

1. 9個の公開名について、対応する正確な `FieldRef` と観測項を固定する。
2. その写しによる `Ty.refined` を含む入力を、**現在の** `checkProgramAccepted` へ渡す局所例を作る。
3. 必要な作業を「名前から項への対応の形式化」「注釈規則・判定器の変更」「追加変更なし」に分類する。
4. 規則の不足が確認された場合に、その変更を Rust より先に行う。

R40.13 を形式側の確認後に置く順序は維持してよいです。修正すべきなのは、先行作業を既に確定した「型規則の不足」として説明している点です。

なお、List を返す `lengthValues`・`indexValues` は、現行契約が持つ**長さの観測等号**と、本体が欄を取り出すことを分けて示してください。9行すべてを一律に「結果の篩 `r = 欄`」で説明するのは正確ではありません。[Range の署名][sig-range]

### 今回3【中】String の生成に必要なのは、characterCount の結果契約だけではなく変換前後の関係である

**対象：** `units.md` R40.05a・R40.05b・R40.22、`signatures.md` 第2.6節、`detail.md` J-R40-2、`obligations.md` O130。[units][units]、[Property の署名][sig-property]、[obligations][obligations]

**問題点：**

計画は、長さを保証した文字の List を作り、`String.fromCharacters` で String に変換する方式です。この型付けに必要なのは、次の関係です。

\[
\operatorname{characterCount}(\operatorname{fromCharacters}(cs))
=
\operatorname{List.length}(cs)
\]

`String.characterCount(s)` の戻り値が文字数の測度と等しいという契約だけでは、**元の文字 List の長さと、変換後の String の文字数は結び付きません。**

現行の `fromCharacters` は通常の `List[Character] -> String` です。Lean の合成表も、この関数について通常側の `source5` を参照します。J2の21関数には、この変換関係を追加する行がありません。[String.bnt][string-source]、[StandardModelSignatures.lean：p309][string-formal]

さらに、R40.05b は String の文字数生成を「.05a で成り立ったなら」としていますが、R40.22 は String の生成を目的に含めたままです。方式確認で失敗する分岐が、後続の提供範囲へ伝わっていません。[units：.05b・.22][units]

**修正案：**

`fromCharacters` の変換関係を契約として追加し、Lean の実表・応答証明・実入口への接続と、Rust 側の変更を先行単位へ割り当ててください。その後に .05b と .22 を置きます。

延期を選ぶ場合は、J2とは別に String 生成の提供範囲を判断し、.22 の String 部分を条件付きにしてください。未対応時の `derive.unsupported_refinement`、関連する義務の未完、後続作業もそろえて記載する必要があります。

### 今回4【中】builtin_precise_scheme の完全署名には、解決済みの標準宣言の情報が足りない

**対象：** `signatures.md` 第3.2節、`units.md` R40.02、`detail.md` J-R40-14。[新しい Rust API][sig-api]、[units：.02][u-table]、[J14][j14]

**問題点：**

提案された署名は次の形です。

```rust
pub fn builtin_precise_scheme(id: BuiltinId) -> Option<Scheme>;
```

しかし、head・tail の精密な型には、標準 `Option[T]` と `Some`・`None` を指す解決済みの情報が必要です。

- ソースで宣言された型は `TyCon::Adt(BindingId)` で表されます。[types/mod.rs][types]
- `FieldRef.owner` と `FieldRef.constructor` は `BindingId` です。
- 宣言された構成子の `ConName` も、その束縛を識別する表現です。[types/refine.rs][fieldref]

既存の `builtin_scheme(id)` が文脈なしで働くのは、ソースに宣言を持つ `Declared`・`EffectOp` を対象外とし、文脈に依存しない組込み型を組み立てるからです。今回の `Option` とその欄には、その前提を使えません。[builtins/table.rs][builtin-scheme]

**修正案：**

完全署名を、次のいずれかへ変更してください。

- `Option`・`Some`・`None` の解決済み束縛、またはそれを取得できる名前解決結果を受け取る。
- 組込みの表は未解決の契約テンプレートを返し、型検査側で実際の束縛へ具体化する。

J14案aの方式自体は妥当です。`.bnt` の基の型と内部の精密な型の基を照合する条件も適切です。問題は、その具体的な型を作るための入力が、新 API に含まれていないことです。

### 今回5【中】有限基底の先行単位が、後続の生成処理の完了を要求している

**対象：** `units.md` R40.06d、R40.20、R40.22。[units：.06d][u-finite]、[群D][u-derive]

**問題点：**

R40.06d の変更範囲は `type_graph.py` と試験ですが、完了条件(c)は、`size = 0` でも下限の個数を**作る**ことを要求します。

一方、計画では、

- .06b の段階では、篩付き target の生成をまだ拒否する。
- .20 で新しい欄・別名の行を読み、型の辺へ反映する。
- .22 で長さの篩を保つ実生成を実装する。
- .20 と .22 は .06d の完了を待つ。

という順です。記述どおりの実生成まで .06d の完了条件にすると、後続作業への逆依存になります。

試験用の型の木を直接渡して最小費用を確認するのであれば、.06d を先行させられます。ただし、その検査で確認できるのは有限基底と費用であり、実生成ではありません。

**修正案：**

.06d は、有限基底の有無、最小費用、`derive.no_finite_base` の判定までで閉じてください。必要なら、篩の基の型を辿る処理を .20 から前倒しすると明記します。

**`size = 0` でも最低要素数を生成して篩を満たす試験は .22 へ移す**のが自然です。J16案aを変える必要はありません。

### 今回6【中】単位の分割後に、変更範囲・検査・依存表の指示が同期していない

**対象：** `units.md` 共通指示・R40.06b・R40.07、`checks.md` 第2節・第8節、`detail.md` 入口表・第6.2節、処置文書の J8 行。[units][units]、[checks][checks]、[detail：並行表][parallel]、[処置文書][handling]

**問題点と修正案：**

| 箇所 | 問題点 | 修正案 |
|---|---|---|
| **R40.06b の触るファイル** | 在庫の版を変更するのに `examples/derive_inventory/mod.rs` がありません。現行出力の `"version":4` は、このファイルに直接書かれています。共通指示どおり列挙外を変更しないなら、単位は完了前に止まります。[mod.rs][inventory-version] | `mod.rs` を追加し、出力側と読み手側の版を同時に変更する担当にする。 |
| **checks 第8節末尾** | 「R40-L.06 は読むだけで、ビルドを要さない」という旧番号の例外が残っています。現在の L.06 は Set の契約・参照先・証明・実入口の変更です。 | 読むだけの例外を **L.00** に直し、L.06 には通常のビルド・公理確認・四条件を適用する。 |
| **checks 第2節の Property** | 標準 Property 本体を変える **.05b** が固定 work 集合から漏れ、追加試験の条件にも旧 `.05` が残っています。 | .05b を対象へ追加し、Property 統合試験の担当を .05a／.05b に明示する。 |
| **J8 の決定時期** | J8本文は「署名の形を確定し、.06b 起動前に回答」と直っていますが、入口表と処置表は「.06c の後」です。.06c は .06b を待ち、.06b は J8 を待つため、後者の指示を採ると循環します。 | 入口表と処置表を、既に修正された J8本文の順序へ統一する。計画全体に不可避の循環があるわけではありません。 |
| **R40.07 の目的・方式** | head・tail・append の三つを `.bnt` で精密化し、「A2 の綴り」を使う旧指示が残っています。J14案aと完全署名では、head・tail は内部表です。 | append の宣言変更と、head・tail の内部表の統合確認へ書き換える。実参照先も `source0` に合わせる。 |
| **detail 第6.2節の Lean 順序** | L.00 → L.01a〜.01c と書かれ、L.03以降を後段へ置いています。推す方式では **L.03a が L.01a の前提**です。 | `L.00 → L.03a → L.01a〜.01c` を反映し、必須の .03a と条件付きの .03b を分ける。 |

これらは文章の好みではなく、**依頼文に従った担当がどこまで変更でき、何を確認して次へ進めるか**に関わる不整合です。

### 今回7【軽】見込みは改善したが、残作業と済みの作業の集計基準が混在している

**対象：** `detail.md` 第6.1節・第11節、`results.md` 第6.2節、`units.md` の見込み欄。[detail：見込み][estimate]、[results][results]

**問題点：**

現在、見込み欄を持つ必須 Rust 単位を合計すると、次の値になります。条件付き .13 と群Fは除いています。

| 群 | 残りの単位数 | 見込みの合計 |
|---|---:|---:|
| A | 8 | 390〜570分 |
| B | 10 | 450〜660分 |
| C | 3 | 135〜195分 |
| D | 7 | 345〜495分 |
| E | 3 | 120〜195分 |
| **計** | **31** | **24時間〜35時間15分** |

detail の群Aは435〜630分で、上の値より45〜60分多く、旧 .03 の見込みに相当します。しかし同じ行は「.06a・.03 は済みで見込みを含む」としており、旧 .06a の分は含まれていません。

**残作業だけ**を基準にし、他の加算をそのまま使うなら、計算結果は次のようになります。

| 組合せ | 残作業だけで再計算した値 |
|---|---:|
| 必須分 | 36時間30分〜61時間15分 |
| 推す案 | 48時間15分〜81時間15分 |
| 全て案A | 52時間45分〜90時間15分 |

これは、今回所見1・3などの不足作業を追加する前の算術上の値です。最終的な新見込みではありません。

また、次の二点も訂正が必要です。

- 推す方式で必須の Lean は、L.03a を含めて **7単位**です。第6.1節の6単位と一致しません。ただし時間表には .03a が既に入り、時間を重ねて追加する必要はありません。
- R30 の「Lean 2行・2,135秒」は、タスク名に `Lean` を含む Rust 作業を分類したものです。該当するのは R30.33 の交換器作業888秒と、R30.35 の型引数対応1,247秒です。総計66行・60,054秒は変わりません。[effort-ledger：R30.33][ledger-33]、[R30.35][ledger-35]

**修正案：**

済みの実績、残りの見込み、判断による追加分を別欄にしてください。R30 は実装担当65行・59,670秒とレビュー384秒を示し、Lean L1の10行・21,259秒を別集計にするのが正確です。

見込みを判断別に積む方針は妥当です。ただし、交換対応と String の変換契約の範囲を決めるまでは、49〜82時間15分を最終見込みにはできません。

また、依頼の「30〜60分の作業単位」を維持するなら、L.01a の90〜150分や L.08 の120〜240分には、さらに区切りが必要です。四条件を一つの短い作業で全て満たす必要はなく、**分割した成果の全条件がそろうまで Rust を起動しない**構成を保てばよいです。

## 4. 判断 J-R40-1〜17 の評価

### J-R40-1〜11

前回の評価は基本的に維持できます。処置のうち、特に次の点は適切です。[処置文書：J1〜11][handling]

- **J1・J3・J4・J6・J9・J10：** 推す案を変える必要はありません。実際の述語の照合、名目性の変更の明示、Codec の検査順、比較対象の限定、道具の拒否と型付けの拒否の区別が計画へ入りました。
- **J2：** 案Aを推す理由は維持できます。四条件と案B時の未完・延期の扱いも適切です。ただし、String の生成に必要な `fromCharacters` の関係は、この判断とは別に補う必要があります。
- **J5：** 実入口の局所確認を先に置く修正は適切です。
- **J7：** 構築時に不能を返す案Bは妥当です。生成値の篩、縮小、有限基底とは別の責務として扱う整理も改善しています。
- **J8：** 版を上げる方向と本文の決定順は妥当です。所見6の同期を行ってください。
- **J11：** 既存の受理の縮小、予定した提供の延期、道具の対象制限を分けた修正は適切です。String を延期する場合にも、この区分へ追加してください。

### J-R40-12〜17

| 判断 | 評価 |
|---|---|
| **J12：照合対象と外側の変数の関係** | **推す案Bは妥当です。** 現行規則の扱いを維持し、変更する場合を独立の型規則の判断にした点を支持します。 |
| **J13：R11 の公開射影** | **先行確認の順序は妥当ですが、現状分析を要修正。** 新規則を必須と決める前に、注釈の実際の検査経路を確認してください。 |
| **J14：内部表による head・tail の精密化** | **案aは妥当です。** 解決済み束縛を渡せる完全署名と、R40.07 の指示の訂正が必要です。 |
| **J15：在庫と交換の分担** | **現行の案aの根拠では承認できません。** People の record を変えないことでは、精密化した標準宣言の出力を避けられません。 |
| **J16：有限基底** | **案aは妥当です。** 必要な最小費用の判定と実生成の担当を分けてください。 |
| **J17：在庫に非公開の関数を含めるか** | **案aは妥当です。** 公開の精密な署名のためにも serializer は必要であり、非公開関数の除外だけでは今回の対応は不要になりません。 |

出典：[detail：J12〜17][j12]

## 5. 範囲・義務・検査についての総括

義務表を数え直した結果、plan の R40 担当22 ID と `obligations.md` の22 IDは一致し、欠落・余分な行はありません。申し送りも1〜17の17行が対応しています。[obligations][obligations]

O124・O125・O129・O137 の新しい扱いも、R40の担当範囲に限れば妥当です。不変更の契約を明記し、既存の領域試験を再実行し、その上に全標準本体の回帰検査を置くため、「全件型検査に通った」だけを契約維持の証拠にしていません。

P3 の対照表と、弱める変更を禁じる具体例も、今回の修正で後退していません。標準本体を変える際の四つの名指し試験、試験の存在確認と成功確認の分離も適切です。残る問題は、所見6のような**担当と検査条件の同期**です。[checks：P3][p3]、[units：共通指示][units]

## 総合判定

前回の中心的な P1 の問題は、計画に取り込まれています。特に、実表への接続を含む四条件と、Checked 系・NonEmptyList の先行 Lean 作業は、前回の状態から明確に改善しています。

しかし、現行の推す案では、**Property の標準署名を予定どおり精密化することと、R40.24 の既存交換試験を維持することが両立しません。** 加えて、String の生成に必要な契約が未割当てであり、R11 の必要変更の判定根拠、新 API の入力、先行単位の完了条件にも修正が必要です。これらを実装担当の途中の判断へ残すと、再び担当範囲の外で停止する計画になります。

少なくとも、今回所見1の交換との分担と所見3の String の提供方針を決め、その結果を署名・依存・完了条件・見込みへ反映する必要があります。そのうえで、所見2・4・5・6の局所的な不整合を直せば、再判定の対象はかなり限定できます。

**総合判定：不可。現行の推奨案を、そのまま実装依頼として用いることについての判定です。**

[revision]: https://github.com/tecogonaz0439/Benitoite/commit/89f7d592170933b07891145fe3d7590d520a6537
[units]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md
[u-ne]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L498
[u-01b]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L152
[u-lean]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L460
[u-four]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L451
[u-getter]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L136
[u-property]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L81
[u-table]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L46
[u-finite]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L120
[u-derive]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L335
[obligations]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/obligations.md
[replacement]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md#L235
[p3]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/checks.md#L115
[checks]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/checks.md
[handling]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/reviews/RV-R40-plan-handling.md
[handling-info]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/reviews/RV-R40-plan-handling.md#L106
[j12]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md#L479
[j13]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md#L487
[j14]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md#L495
[j15]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md#L503
[parallel]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md#L338
[estimate]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md#L529
[results]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/results.md#L68
[sig-property]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/signatures.md#L129
[sig-range]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/signatures.md#L86
[sig-api]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/signatures.md#L184
[people]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/tools/derive/examples/People.bnt#L169
[named-export]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/crates/benitoite/tests/desugar_export/named.rs#L463
[exchange-stdlib]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/crates/benitoite/tests/desugar_export/exchange.rs#L3475
[exchange-refined]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/crates/benitoite/tests/desugar_export/exchange.rs#L960
[exchange-operator]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/crates/benitoite/tests/desugar_export/exchange.rs#L623
[lookup]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/formal/Benitoite/Release/Refinement/Surface/Basic.lean#L509
[surface-syntax]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/formal/Benitoite/Release/Refinement/Surface/Syntax.lean#L4
[formation]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/formal/Benitoite/Release/Refinement/Surface/CheckFormation.lean#L33
[accessor-targets]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/formal/Benitoite/Release/Refinement/Surface/PredicateAccessorTargets.lean#L24
[string-source]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/crates/benitoite/src/prelude/stdlib/String.bnt#L77
[string-formal]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/formal/Benitoite/Release/Refinement/StandardModelSignatures.lean#L1843
[types]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/crates/benitoite/src/types/mod.rs#L128
[fieldref]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/crates/benitoite/src/types/refine.rs#L83
[builtin-scheme]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/crates/benitoite/src/builtins/table.rs#L1061
[inventory-version]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/crates/benitoite/examples/derive_inventory/mod.rs#L503
[ledger-33]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/effort-ledger.md#L1143
[ledger-35]: https://github.com/tecogonaz0439/Benitoite/blob/89f7d592170933b07891145fe3d7590d520a6537/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/effort-ledger.md#L1162
