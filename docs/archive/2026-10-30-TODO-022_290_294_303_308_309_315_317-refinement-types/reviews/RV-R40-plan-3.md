# RV-R40-plan-3: R40 の詳細のレビュー（ChatGPT Pro、三回目）

2026-11-19。対象は `review/r40-plan` のコミット `527c9a0f4`（依頼文は [RV-R40-plan-request-3.md](RV-R40-plan-request-3.md)）。設計者が ChatGPT Pro に頼み、回答を貼った。下は回答の全文の写しである。処置は [RV-R40-plan-handling-3.md](RV-R40-plan-handling-3.md) に書く。設計者の指示で、この後のレビューは Claude に頼む。

---

## 再レビュー結果

**二回目の所見2〜7は、元の指摘に対する計画上の処置としては閉じています。所見1は一部の解消にとどまります。** 主な残件は、標準の型を精密化すると、その型を使う既存の利用者関数の署名にも篩が現れることです。現在の「標準の宣言と組込みの型に限る」という交換対応では、既存の通常試験を維持できません。

対象は、更新後のコミット [`527c9a0f44df4f71d85147f92f682d14bade4ef6`][revision] です。処置文書、計画の差分、二つの台本を、関係する Rust・Lean の参照先と照合しました。`ids.py` は実行し、記録された結果を再現しました。Rust・Lean のビルド、予定された変更の実装、全比較は行っていません。以下の試験失敗の指摘は、**予定された変更と現在の検査経路から導く不整合**です。

「閉じた」は、前回指摘した欠落に対して、適切な担当・依存・完了条件が計画に置かれたという意味です。未実装の契約や試験を、検証済みと評価するものではありません。

## 1. 二回目の所見ごとの処置判定

| 二回目の所見 | 判定 | 今回の評価 |
|---|---|---|
| **1：標準関数の精密化による既存交換試験の失敗** | **一部** | 標準の宣言と組込みの型を出力する群 X、およびその先行条件は入りました。ただし、標準の別名の変更が**利用者関数の型**に現れる経路を、R40.35 の対象外にしています。到達調査にも入力源の漏れがあります。今回の所見1〜3です。[群 X][u-x] |
| **2：R11 の検査経路の誤読** | **閉じた** | 9名の `FieldRef` と観測項を固定し、現在の `checkProgramAccepted` への局所例を先に置き、その結果から必要な作業を分類する順に直りました。規則の不足を確認した場合だけ .08c を起動する構成は適切です。[L.08a〜.08c][u-r11] |
| **3：String の生成に必要な変換関係の不足** | **閉じた** | `fromCharacters` の関係を J-R40-18 と L.12・R40.37 に割り当て、.05b・.22 の String 部分をその後に置きました。案 B の場合に O119・O130 の該当部分を未完とする扱いも適切です。ただし、新しい L.12 の変更ファイルに別の不足があります。今回の所見4です。[J18][j18]、[R40.37][u37] |
| **4：`builtin_precise_scheme` に解決済み束縛が足りない** | **閉じた** | `StandardNames` と、それを受け取る引数が追加されました。`Option`・`Some`・`None` を解決済みの束縛で組み立てられる完全署名になっています。[signatures 第3.2節][sig-names] |
| **5：有限基底の先行単位が後続の実生成を要求する** | **閉じた** | .06d は型の木に対する有限基底・最小費用・拒否の判定で閉じ、`size = 0` で下限の個数を実際に生成する試験は .22 に移りました。逆依存は解消しています。[R40.06d][u06d]、[R40.22][u22] |
| **6：分割後の変更範囲・検査・依存表の同期漏れ** | **閉じた** | 前回列挙した6か所は修正されています。新しく追加した群 X との関係には、.03 の取り込み時期の同期漏れが残ります。これは今回の所見5として分けます。[units][units]、[checks][checks] |
| **7：済み・残り・実績分類と見込みの混在** | **閉じた** | 済みの作業、残作業、判断による追加が分離され、Rust 34単位・必須 Lean 11単位の合計も一致します。R30 の実績分類も訂正されています。今回の交換範囲の修正による追加分は、改めて見込む必要があります。[detail 第11節][estimate] |

## 2. 今回残る所見・新しく確認した所見

### 所見1【重】標準宣言だけの交換対応では、NonEmptyList の別名化後に既存の通常試験を維持できない

**ファイルと節：**

- `r40/detail.md` 第10節 J-R40-15 案 A
- `r40/units.md` R40.35、R40.14
- `r40/signatures.md` 第3.6節、第1.2節

[J15][j15]、[R40.35][u35]、[交換の完全署名][sig-exchange]

**問題点：**

R40.35 は、標準の宣言の header と組込みの型に限って篩型を出力し、利用者の定義の本体・型に現れる篩は引き続き対象外としています。しかし、**利用者が新しく篩注釈を書かなくても、標準の型の別名化によって利用者関数の型に篩が入ります。**

確定できる経路は次のとおりです。

1. 通常試験 `batch3::export_batch4_checked_lists` は、`batch4/checked-lists.bnt` を交換へ渡します。この入力には、`NonEmptyList.NonEmptyList[Integer]` を引数に持つ `mapped`・`nonemptySummary`、同じ標準型を戻り値の中に持つ `nonempty` があります。[試験の登録][checked-test]、[入力の署名][checked-input]
2. R40.14 は、その型を `List[T]{xs | 0 < List.length(xs)}` の別名にします。[別名の署名][sig-ne]
3. 型検査側の別名処理は、別名の本体の型へ型引数等を代入して返します。したがって、この変更は利用者関数の引数・戻り値の型にも反映されます。[別名の展開][alias-expand]
4. 利用者定義の交換処理は、`decl_types` の実際の `Scheme` を読み、`s.header(scheme)` を呼びます。利用者位置で篩型を対象外にし続ければ、その定義は `outOfScope` になります。一方、`named_program_parts` は全定義が `inScope` または accessor であることを要求します。[利用者定義の出力][user-header]、[対象範囲の検査][scope-assert]

したがって、予定どおり別名を展開し、R40.35 の利用者位置の拒否を維持するなら、**R40.14 後の既存の通常交換試験は失敗します。** .35 を .14 より前へ置くだけでは、この問題は解消しません。

**修正案：**

群 X の範囲を、宣言の出どころだけで区切らず、次のように定め直してください。

> R40 による標準の型・契約の変更によって、既存の交換入力の署名、局所の型、型引数等に現れる篩を扱う。

少なくとも、次を計画に入れる必要があります。

- `checked-lists.bnt` の別名展開後の利用者 header を、篩を保持して出力できることを先行確認する。
- `batch3::export_batch4_checked_lists` を R40.14 の名指しの完了条件にする。
- 呼出結果に由来する局所型・型引数についても、実際に出力器を通る位置を調べる。
- R40 で扱う篩の断片と、R50 に残す一般の利用者定義の篩の交換との境界を、群 X の依頼文で確定する。

これは、今回の標準変更が**既存入力へ及ぼす型の変化**を扱うための修正です。R50 の全 corpus・全比較を前倒しする必要はありません。篩を消す、既存入力を単純化する、既存試験を対象外へ移す方法では、今回の維持条件を満たしません。

---

### 所見2【中】L.11b の完了条件を、交換後の同じ入力に対する実入口の受理まで具体化する必要がある

**ファイルと節：**

- `r40/units.md` R40-L.11b、群 L 冒頭の四条件
- `r40/checks.md` 第8節
- `r40/detail.md` 第4節、J-R40-15

[L.11b][l11b]、[四条件][four]、[Lean の検査][checks-lean]

**問題点：**

L.11a の復号確認は妥当です。Lean 側には篩型の JSON の復号と、その述語を保持する変換が既にあります。[Syntax.lean][exchange-syntax]、[Convert.lean][exchange-convert]

ただし、L.11b 固有の目的・完了条件にある、

- `CheckInput` が入力を受けること
- `BuiltinAgreement` が署名の一致・不一致を判定すること

は、実入口でそのプログラムを受理・拒否することとは別です。

実際には、`CheckInput.prepare` は `Prepared` を作る段階です。その後に実行入口が `outside`、構成子、record、実装名の検査を行い、さらに `checkProgramAccepted` を呼びます。[準備処理][prepare]、[入口での追加検査][main-prepare]、[実入口の呼出し][main-check]

また、`BuiltinAgreement.standardCheck` が合成表と比較する対象は primitive の署名です。通常の標準関数の header は、別の経路で `trustedFuns` に変換されます。そのため、組込み署名の一致試験だけで、通常の標準関数の宣言表との対応まで確認したことにはなりません。[組込みの比較対象][agreement]、[標準関数の変換][trusted-funs]

**共通の四条件は残っているので、その削除や後退とは判定しません。** 残る問題は、その第4条件を L.11b で満たす具体的な入力と経路が明記されず、固有欄の「一致の受理・述語変更の不一致」だけで単位を閉じられるように読めることです。

**修正案：**

L.11b に、次の一続きの局所確認を明記してください。

1. R40.34・.35 が出力するものと同じ JSON を復号する。
2. `CheckInput.prepare` が成功する。
3. `outside` が空で、構成子・record・実装名の検査が成功する。
4. **その `Prepared`** の `input`・`accept`・`materials.program` を `checkProgramAccepted` へ渡す。
5. 新契約を使うプログラムを受理し、契約を越える主張をする対応プログラムを拒否する。

代表には、通常の標準関数を使う例と、精密な組込みを使う例の両方を置くのが適切です。通常の標準関数については、変換後の header と意図した形式化の宣言表の署名との対応も、局所例で別途確認してください。

既存の「述語を一つ変えると署名不一致になる」という負例は残してよいです。ただし、それは**交換表の一致**の負例であり、**過剰な主張をするプログラムの拒否**とは検査対象が異なります。

---

### 所見3【中】`reach.py` は参照候補の調査には使えるが、実際の到達の「上への近似」にはなっていない

**ファイルと節：**

- `r40/plan-scripts/reach.py`
- `r40/results.md` 第8.1節
- `r40/detail.md` 第7.1節

[reach.py][reach]、[到達調査の説明][reach-detail]

**問題点：**

台本は、列挙したファイルに `Module.name` の字面があるかを数えています。この集計自体は明確ですが、**通常の交換試験へ渡る全入力源を包含していません。**

具体的な漏れは生成入力です。

- 通常試験 `export_interval_manifest` は、`interval::export_interval_manifest` を呼びます。[通常試験][interval-test]
- その本体は `generator::generate_formal(0)` と `generator::generate_formal(965)` の生成ソースを型検査し、交換へ渡します。[生成入力の使用][interval-source]
- 生成器は `tests/random_programs/generator.rs` にあります。このファイルは `reach.py` の四つの検索集合に入りません。
- 生成器は `formal_patterns` の定義を常に加え、その生成文字列には `List.length(rest)` が含まれます。[生成器の組立て][generator-call]、[生成される参照][generator-length]

現在の表の `List.length` の通常試験列「1ファイル」は、この入力源を数えていません。対象外の入力も多めに数えることは、**探索集合から入力源が抜けていること**を補いません。また、所見1のような標準の型の別名の波及は、関数名の参照数だけでは分類できません。

**修正案：**

現在の表は「字面による参照候補の棚卸し」と位置付け、上界性の主張を外してください。そのうえで、J15 の範囲決定には次の確認を追加する必要があります。

- 通常交換試験の入力源を、直接の文字列、同梱ファイル、検索集合外の `include_str!`、生成器に分けて列挙する。
- 通常試験で使う固定 seed の生成入力を含める。
- 関数の参照だけでなく、標準の型の使用と、型検査後に出力される型の位置を確認する。

対象を今回維持する通常試験に限れば、R50 の全比較とは分離して実施できます。

---

### 所見4【中】L.12b の参照先切替には、合成応答の証明を持つファイルの変更が必要

**ファイルと節：**

- `r40/units.md` R40-L.12a・R40-L.12b
- 同「共通の指示」2

[L.12a・.12b][l12]、[変更ファイルの制限][units]

**問題点：**

L.12b の「触るファイル」は `StandardModelSignatures.lean` と新しい例のモジュールだけですが、`p309` を精密な契約へ切り替える際には、**`StandardModelCollectionRows.lean` の応答証明も接続し直す必要があります。**

同ファイルの `PureRow.string` は、行の署名と通常側 API の署名の等号、および provider の δ の等号を要求します。現在の `p309` の行は、次の形です。

```lean
case p309 => exact PureRow.string .p309 .fromCharacters rfl rfl rfl
```

これは、通常署名に対する応答を定義的等号で合成表へ接続しています。[応答の接続条件][collection-rows]、[p309 の行][p309-row]

L.12a で新しい下層の署名・応答を準備し、L.12b で通常側から精密側へ参照先を切り替える分割なら、**切替時点でこの行も新しい応答へ変更する必要があります。** L.12a に挙げられた `StandardModelResponse.lean` は、この `p309` の行別証明を持つファイルではありません。

共通指示2では列挙外の変更を禁じているため、現在の依頼文のままでは、担当はビルドが通る形へ直す前に停止することになります。

**修正案：**

L.12b の触るファイルに、少なくとも `StandardModelCollectionRows.lean` を加えてください。単位の境界は、次のようにすると明確です。

- **L.12a：** 新しい下層の署名と応答定理を準備する。
- **L.12b：** provider・signature の切替、`p309` の合成応答の接続、実表と実入口の局所例をそろえる。

これにより、切替と証明接続を同じビルド可能な単位で扱えます。L.12b の見込みにも、この接続作業を含めてください。

---

### 所見5【軽】R40.03 の取り込み時期が、新しい共通条件と並行表で一致していない

**ファイルと節：**

- `r40/units.md` 共通指示14、R40.03、R40.06b
- `r40/detail.md` 第6.2節
- `r40/obligations.md` 申し送り1

[R40.03][u03]、[R40.06b][u06b]、[並行表][parallel]、[申し送り表][obligations]

**問題点：**

共通指示14と detail 第6.2節の本文は、R40.03 の取り込みを **.06b と .35 の両方の後**としています。これは今回の方針と整合しています。

一方、.03・.06b の個別欄には「.06b と同じ一回の取り込みにまとめてよい」が残り、並行表の第1段でもその取り込みを認めています。.35 は表の第2段です。

.03 と .06b を同じ取り込みにすること自体は可能ですが、**その取り込みを .35 の後にする条件**が必要です。共通規則を優先すれば待てるものの、並行表を起動・取り込み表として使うと時点が一致しません。

**修正案：**

次のどちらかへ統一してください。

- .06b を先に取り込み、.35 完了後に .03 を取り込む。
- .03 と .06b をまとめる場合、その取り込み全体を .35 完了後へ置く。

.06b の先行検査に .03 の標準宣言を試験用に使うことと、その変更を計画の枝へ取り込むことも、別の行為として記してください。

---

### 所見6【情報】`ids.py` の結果は再現するが、確認できる範囲は一部の表記による識別子の存在照合まで

**ファイルと節：**

- `r40/plan-scripts/ids.py`
- `r40/results.md` 第8.3節
- `r40/obligations.md` O080

[ids.py][ids]、[照合結果の説明][ids-result]、[義務表][obligations]

**確認結果と限界：**

実行結果は記録どおり、**定義した ID が71、定義にない参照が3種類**でした。この結果の再現性に問題はありません。

ただし、正規表現が展開するのは主に `R40...` で始まる参照と、それに直接続く `・.nn`・`、.nn` です。独立した `.nn`、`〜.nn` の範囲の末尾、証拠の保存先、依存の向きや条件分岐は検査しません。例えば O080 の `Lean .01a〜.02b` や保存先 `r40-l.02b/` は、今回の分割との対応をこの台本では確認できません。

**修正案：**

結果の説明を「対象表記についての ID の存在照合」と限定してください。起動単位と証拠の保存先には、可能な範囲で分割後の完全な ID を使うと、手作業の確認箇所を減らせます。群名・経緯の名前と、実際に起動する単位を別集合として扱うことも有効です。

この情報は、見込みの算術や前回所見6の6か所の修正を否定するものではありません。

## 3. 以前に閉じた項目の後退確認

### 四条件と、Checked 系・NonEmptyList の先行形式化

実際の参照先、合成表、応答証明、実入口の正負例という四条件は維持されています。部分的な証明準備だけで Rust 側の精密化を起動しない規則も残っています。**変更した契約を実入口が使うことの局所的な確認基準として、この構成は妥当です。**[四条件][four]

Checked 系では L.01 の分割後も、Rust の宣言変更が L.01c と交換上の Checked 対応を待ちます。NonEmptyList の別名化も、L.02a・.02b1・.02b2 の完了後です。今回の所見1は、この先行形式化を否定するものではなく、別名化の影響を交換側でも扱う必要があるという問題です。[units][units]

### P3、義務の証拠、弱める形の禁止

この範囲には後退を確認しませんでした。

- **P3：** 元の要素型と callback の引数型、検査前の元値と成功結果、Map・Set の変性、関数の引数位置、Shrinker の対照例が維持されています。[checks 第10節][p3]
- **義務：** R40 担当22 ID と申し送り17項目の対応は維持されています。O124・O125・O129・O137 も、不変更の契約、領域別の既存試験、全標準本体の回帰検査を分けており、全件型検査の成功だけで閉じる形へ戻っていません。[義務表][obligations]
- **弱める形：** 失敗を成功にする、検査を省く、篩を捨てる、出力不能な述語を `true` にする、試験を無効にする等の具体的な禁止は残っています。[共通指示3][units]

## 4. J-R40-18 と見込みの評価

### J-R40-18 の推す案 A は妥当

String の生成に必要なのは、正常終了した結果 `r` についての、

\[
\operatorname{characterCount}(r)=\operatorname{List.length}(cs)
\]

という変換関係です。現在の Lean の応答も、入力の文字列挙から `String.ofList` で文字列を作る形なので、この関係を精密な契約として証明する方向は整合しています。[fromCharacters の応答][string-response]

この関係を J-R40-2 の `String.characterCount` の戻り値契約から分離した判断も適切です。篩の中で文字数を観測することと、`characterCount` 関数の戻り値署名を精密化することは、別の役割です。

案 B では String の生成を提供せず、道具が未対応を返し、O119・O130 の該当部分を未完として残す構成になっています。延期を成功扱いしない点も適切です。[J18][j18]、[義務表][obligations]

修正が必要なのは、所見4の**証明接続を行う単位の変更範囲**です。

### 見込みの積み上げは、現在の単位集合について一致

現在の表を積み上げた結果は次のとおりです。[detail 第11節][estimate]

| 組合せ | 能動時間 |
|---|---:|
| 必須分 | **40時間〜66時間15分** |
| 推す案の組合せ | **51時間45分〜86時間45分** |
| 全て案 A | **56時間15分〜95時間45分** |

L.08c が必要になった場合は、それぞれ該当する組合せの上端に2時間を追加する記載とも一致します。必須分の内訳である Rust **26時間30分〜38時間45分**、Lean **7時間30分〜12時間30分**、レビュー処置 **6〜15時間**の算術にも問題はありません。

ただし、所見1で群 X の対象を定め直した後は、.34〜.36 と L.11b の分割・見込みを更新する必要があります。今回の合計が正しいことは、修正後の作業量も同じという根拠にはなりません。

## 総合判定

今回の修正で、R11 の誤読、String の変換関係の未割当て、解決済み束縛を欠く API、有限基底の逆依存、前回の具体的な同期漏れ、見込みの集計は、計画上の処置として解消しています。四条件、P3 の対照例、義務の証拠の分け方も維持されています。

残る中心的な問題は、**標準の篩型への変更が既存の利用者関数の型へ波及するのに、群 X がその出力位置を対象外としていること**です。既存の通常試験から具体的な経路を示せるため、これは実装時の裁量に残せる範囲の曖昧さではありません。

実装計画として受理するには、少なくとも次をそろえる必要があります。

1. 群 X の範囲を、標準変更によって既存入力へ現れる篩まで含めて定め直す。
2. 交換後の同じ入力を実入口まで通す L.11b の局所条件を明記する。
3. L.12b の証明接続先と .03 の取り込み時期を同期し、到達調査の入力源と見込みを更新する。

**総合判定：不可。現行の推奨案を、そのまま各担当への実装依頼として用いることについての判定です。**

[revision]: https://github.com/tecogonaz0439/Benitoite/commit/527c9a0f44df4f71d85147f92f682d14bade4ef6
[units]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md
[u-x]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L150
[u35]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L166
[u-r11]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L597
[u37]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L359
[u06d]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L120
[u22]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L405
[u03]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L60
[u06b]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L96
[four]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L499
[l11b]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L631
[l12]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/units.md#L639
[sig-names]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/signatures.md#L195
[sig-ne]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/signatures.md#L39
[sig-exchange]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/signatures.md#L272
[j15]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md#L533
[j18]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md#L558
[parallel]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md#L348
[estimate]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md#L568
[reach-detail]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/detail.md#L398
[checks]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/checks.md
[checks-lean]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/checks.md#L100
[p3]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/checks.md#L115
[obligations]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/obligations.md
[reach]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/plan-scripts/reach.py
[ids]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/plan-scripts/ids.py
[ids-result]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/results.md#L194
[checked-test]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/crates/benitoite/tests/desugar_export/batch3.rs#L209
[checked-input]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/crates/benitoite/tests/desugar_export/batch4/checked-lists.bnt#L21
[alias-expand]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/crates/benitoite/src/typeck/decls.rs#L1741
[user-header]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/crates/benitoite/tests/desugar_export/exchange.rs#L2769
[scope-assert]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/crates/benitoite/tests/desugar_export/exchange.rs#L3581
[interval-test]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/crates/benitoite/tests/desugar_export.rs#L49
[interval-source]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/crates/benitoite/tests/desugar_export/interval.rs#L50
[generator-call]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/crates/benitoite/tests/random_programs/generator.rs#L899
[generator-length]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/crates/benitoite/tests/random_programs/generator.rs#L1610
[exchange-syntax]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/formal/Benitoite/Exchange/Syntax.lean#L110
[exchange-convert]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/formal/Benitoite/Exchange/Convert.lean#L129
[prepare]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/formal/Benitoite/Exchange/CheckInput.lean#L527
[main-prepare]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/formal/SurfaceCheck/Main.lean#L85
[main-check]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/formal/SurfaceCheck/Main.lean#L38
[agreement]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/formal/Benitoite/Exchange/BuiltinAgreement.lean#L142
[trusted-funs]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/formal/Benitoite/Exchange/CheckInput.lean#L393
[collection-rows]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/formal/Benitoite/Release/Refinement/StandardModelCollectionRows.lean#L21
[p309-row]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/formal/Benitoite/Release/Refinement/StandardModelCollectionRows.lean#L266
[string-response]: https://github.com/tecogonaz0439/Benitoite/blob/527c9a0f44df4f71d85147f92f682d14bade4ef6/formal/Benitoite/Release/Refinement/StandardStringOrdinaryResponse.lean#L263
