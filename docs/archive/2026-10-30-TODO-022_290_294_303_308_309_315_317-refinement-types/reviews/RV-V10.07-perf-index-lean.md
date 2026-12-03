# V10.07 List.map・filter を添字で読む本体のレビュー（Lean の段）

判定は **条件付き可**。重 0 件、中 2 件、軽 2 件。新しい四本体、具体表での型付けと応答、束 3 から実入口までの経路に、静的に確定する誤りは見つからなかった。ただし、添字を使わない既存の型付け定理にも新しい検索条件が及んでいる。既存の言明の適用範囲を保つように前提を分け、設計書の応答表の記述を実装と揃えることを、Lean の段の受け入れ条件とする。

対象は `m014/v10-perf-index` の `b35e2ee55402bfd426e2d8639ca3558f1e44fd93..adb771e335370d7645797e5cf52291912ea0a29b`。差分、呼出し先、生成済み JSON を読んで照合した。ビルド、`lake`、テスト、ネットワーク、SSH、`ps` は使用していない。実行結果は[担当記録](../v10/v10.07/perf-fix-index.md)からの引用であり、このレビューでの再実行結果ではない。

## 読めば確定する指摘

### 重

なし。

### 中

#### 中-1　変更していない本体の定理にも添字走査の検索条件が加わった

- **箇所**　`formal/Benitoite/Release/Refinement/StandardHeadTailBodies.lean` 141–149、762–781、784–786、804–823、846–859 行。 `formal/Benitoite/Release/Refinement/StandardModelListBodies.lean` 578–588、1381–1394、1438–1445、1494–1501 行。担当記録 95 行。
- **問題と根拠**　添字で読む補助には `List.length`、`List.getFront`、比較と加算の精密な署名への切替えが必要である。一方、`nonempty_typed` と `nonempty_public_typed` の本体は、従来どおり `List.map` の呼出しと返却だけで、呼出し先の本体ではなく公開の依存列を使う。それでも共通の `Inputs` を前提にするため、四署名を持たない表にはこれらの定理を適用できなくなった。単独表の条件は旧 head・tail の条件を外しているので、旧条件と新条件の一方が他方を含む関係ではない。合成表側では旧 head・tail の条件も残るため、特に本体が変わっていない `public_tail_typed` にも四署名が前提として追加された。たとえば、合成表と同じ定義・宣言・`sat` を持ち、署名から `List.getFront` だけを除いた表は、添字化前の `public_tail_typed` の検索条件を満たすが、現在の `Inputs` は満たさない。具体表の型付けが失われたわけではないが、任意の `P/B` に関する言明の適用範囲は変わっている。
- **修正案**　添字を読む本体の署名条件を、非空 map と公開 tail の型付けに必要な条件から分ける。非空 map には公開 `List.map` の検索と必要な宣言・制約充足を、公開 tail には Option の宣言・使用する署名・制約充足を渡す。具体表では従来どおり同じ表からそれぞれを供給できる。担当記録の「主な定理の前提と結論は変えていない」は、公理・検査規則の不変と、個別定理の検索条件の変更とを区別して書く。

#### 中-2　設計書に旧い応答表の件数と対応が残っている

- **箇所**　`docs/design/01-spec/01-12-core-calculus.md` 5302 行と `docs/ja/design/01-spec/01-12-core-calculus.md` 5304 行。 `docs/design/07-quality/07-04-formal-semantics.md` 1832–1834 行と `docs/ja/design/07-quality/07-04-formal-semantics.md` 1834–1836 行。実装は `formal/Benitoite/Release/Refinement/StandardCollectionRefinedBodies.lean` 496–531、607–642 行。
- **問題と根拠**　両章の両言語版が `StandardCollectionRefinedBodies.response_assumptions` を「八つの精密な純粋署名」の応答として記すが、現行表は従来の八行と、新たな length・front・less・add の四行の計十二行を持つ。`response_assumptions` は十二行すべての場合を処理する。07-04 の直前の文も、添字の新本体に対する応答を head・tail・append の旧表と一続きに説明しており、本体が使う五行との区別がつかない。head・tail・append の応答自体は存続している。
- **修正案**　英日とも十二の純粋署名とし、五つの本体用署名を持つ `bodyBuiltins` と、head・tail・append の既存の応答を供給する `StandardHeadTailResponse` を区別する。`List.getFront` は返却型に篩を付けない署名なので、十二すべてを「結果が精密化された署名」とは書かない。英語版を直した後に日本語版の訳元 blob を更新する。

### 軽

#### 軽-1　終了枝で使う等式の役割が設計書で分かれていない

- **箇所**　`docs/design/01-spec/01-12-core-calculus.md` 5298 行と `docs/ja/design/01-spec/01-12-core-calculus.md` 5300 行。 `formal/Benitoite/Release/Refinement/StandardHeadTailBodies.lean` 366–387 行。
- **問題と根拠**　本文は `n = length xs` も `i = n` の導出に使うと読める。実際には比較の結果と偽の枝から `¬(i < n)` を得て、`i ≤ n` と合わせれば `i = n` である。`n = length xs` は、累積の不変条件から入力長に対する結果の篩を導く段で使う。
- **修正案**　添字と長さの一致を得る段と、結果の篩を得る段を二文に分ける。

#### 軽-2　基準版として比較した目録の参照が曖昧である

- **箇所**　担当記録 145–147 行。 `formal/Benitoite/Exchange/standard/catalog.json` 1 行。
- **問題と根拠**　「基準の `List.bnt` で採取し直した目録」と「HEAD の `catalog.json`」の差が四行とある。レビュー対象の HEAD と基準版にコミット済みの目録との差は八行であり、取得関数四行のほかに List の四本体が違う。四行という報告は、基準のソースから再生成した目録を**再生成前にコミットされていた目録**と比べた結果としては、差分と整合する。基準の再採取物はリポジトリ内の比較対象にないため、その生成結果は再検証していない。
- **修正案**　比較した二つの目録を「`b35e2ee55` のソースから再生成した目録」と「`b35e2ee55` にコミットされていた目録」のように、版と由来で特定する。

## 指摘以外の照合結果

### 言明・表・含意

`StandardHeadTailBodies.lean` 863–969 行の `concrete_typed`、`definition_typed`、二つの `concrete_nonempty*_typed` は、対象行・定義に対する `BodyTyped`／`Def.WellTyped` を引き続き示す。 `definition_typed` の対象は、`program.defs` で実際に引ける五本である。 `concrete_response` は `bodyBuiltins` の検索に成功する全署名と全 `BuiltinArgs` に対し、実 δ の応答、`Outcome.Typed`、`AdequateResult`、非 `.exit` を同じ形で示す。応答する名前の集合は旧表と異なるが、新しい四本体が参照する五つの組込みと一致する。旧 head・tail の署名と実 δ は合成表用の `builtins` に残り、`StandardHeadTailResponse.lean` 158、211 行と集合側の十二行の応答で引き続き扱う。 `getFront` の変換失敗・範囲外は `.err` であり、非 `.exit` や型付けの結論は正常返却を保証しない。実装も列長を u32 で保持し、公開側は添字 0 から列長未満だけを読む。 `StandardSafeAccess.lean` 11–19、60–67、136–142 行と `crates/benitoite/src/builtins/funcs/list.rs` 10–15、177–185 行を照合した。

`from_typed` と `public_typed` の結論は、新しい本体の同じ水準の型付けである。 `Inputs` の新しい欄は署名の lookup であり、δ の正しさを追加で仮定する欄ではない。具体表では各 lookup を定義から閉じ、合成表では `RowLookup.sig_eq` から供給する。 `list_bodies_typed` は任意の外部宣言を引数にする形を保ち、通常名と精密名の四本ずつを同じ合成表で型付ける。追加差分に `axiom`、`sorry`、`admit`、`native_decide` は見つからず、`Builtins.Assumptions` や検査規則の定義に差分はない。 `StandardModelListBodies.lean` 451 行は Lean の証明 elaboration の `maxHeartbeats` をこの節で 4,000,000 に設定している。これは束や実入口の証明書を検査する操作上限とは別である。

`StandardHeadTailBodies.lean` 293–428 行の含意を、証明書の前提・目標と `Entails.checkedAt` の観測変数の置換の両方から読んだ。 `less_true`／`less_false` は比較結果の同値式と枝の事実を使い、偽の枝では `booleanApart` で真と偽の同時成立を除く。 `exit_entails` は `L(acc) = i` または `L(acc) ≤ i` を `L(xs)` に対する関係へ移す。 `bound_entails` は整数の `i < n` と `j = i + 1` から `j ≤ n` を得る。 `append_entails` と `skip_entails` は累積を増やす枝と据え置く枝を別々に扱う。 `start_entails` は長さの非負、`empty_entails` は空列の長さ 0 を使う。ソースは証明書定数を無条件で信頼せず、具体の前提と目標に対する `CertificateKernel.check = true` を `decide` で示す形になっている。

### 本体と実入口

`List.bnt` 30–31、69–101 行の呼出しと、`StandardHeadTailBodies.lean` 23–81 行、`StandardModelListBodies.lean` 461–510 行を照合した。二つの Lean の写しは補助の参照名を除いて同じ依存列と本体であり、含意の証明書も一致する。 `StandardCollectionRefinedBodies.lean` 490–494 行は単独表側の本体をそのまま参照する。目録に保存された核の四本から、値を返すだけの `let` を変数に代入して除くと、公開側の length → 補助、補助側の less → getFront → callback → add → append → 再帰の並びが一致する。filter の callback が偽の枝では append がなく、外側の偽の枝では累積を返す。これは管理用の `let` と演算子名の別名化を除いた照合であり、未整理の `Comp` の字面が完全に同一という主張ではない。

採取された演算子表では Integer の `lt` は `%Integer.less.refined` を指す。加算は `StandardBodyBundles/Check.lean` 165–189 行、`StandardModel.lean` 132–154 行、`CheckInput.lean` 2488–2509、2800–2804 行で精密な行に結び付く。二つの別名には元の演算子と同じ δ が使われる（`StandardOperatorPrecision.lean` 32–38、54–74 行）。

束 3 では四本すべてが種であり、延期行は空である。束の外の依存だけを先に信頼する核の宣言へ置き換え、四本の採取本体は選択した入力に載せたまま受理を検査する。その後、別の検査で同じ行を核の鍵に置き換える。したがって、担当記録の束 3 の `68/68` は、型付きの核だけを参照した数ではない（`StandardBodyBundles/Inventory.lean` 288–293、364–383 行と `StandardBodyBundles/Check.lean` 98–129、207–213、371–388 行）。 `checkCanonical` は `checkProgramAccepted` に到達し、この入口は表層の `if` の枝の事実と `returnE` の返却型の検査に加えて、必須の範囲判定も行う。採取側は `scopeAcceptance` を付ける。今回の純粋な組込みには `productionRules` の範囲の個別規則がなく、`acceptOccurrence` は添字の妥当性を別途検査する場所ではない（`CheckInput.lean` 3379–3387 行、`Surface/CheckAccept.lean` 15–21 行、`Surface/CheckInfer.lean` 785–794、828–833 行、`Exchange/Observe.lean` 223–232 行、`Surface/ScopeSound.lean` 247–257 行、`Surface/ScopeAccept.lean` 416–429 行、`tests/desugar_export/exchange.rs` 1353–1362、7601–7609 行）。

### 目録・固定証明書・訳元

- **目録**　生成済み目録の 552 行を基準版と位置で突き合わせると、正規鍵の列は不変。 `CatalogKeys.lean` の採取鍵は同じ位置にある実装 84 件だけが一律 +3 で、`fn:N` は不変。 `Inventory.lean` の実装 84 件も各行で +3 となり、その集合は採取鍵の列と一致する。目録の正規化後の実装宣言・実装署名の鍵も、その 84 位置の正規鍵と一致する。目録の構造差は四本体と取得関数四行の計八行だけ。取得関数ではいずれも旧結果型を担体として保ち、`scope.accessor.core.header.ret` に構成子の判定に関する篩を付けている。書き出し側の `getter_definition` と整合する（`tests/desugar_export/exchange.rs` 6249–6269 行）。目録の SHA-256 は `ae951e95ccc1918a55b98bd614b8dfcc2a217bf2799b8a2714794d9d3310bc2c`。Lean 側の試験資料 21 本は識別子だけが変わり、対象の JSON に旧 digest の残りはなかった。Rust 側の期待台帳は担当記録のとおり次段の対象である。
- **固定証明書**　展開して比較した結果、23 本体は同じで、総数は 94 → 99。束 3 は 15 → 20。 `fn:161` は 3 → 5、`fn:163` は 4 → 7 で、束 3 の他の七本体の**件数**は同じ。新しい五件の増分は、添字の上限に加え、filter の二つの再帰経路の篩を検査する本体の変更と整合する。束 3 以外の 79 件は、位置・添字・証明書・展開した操作列がすべて基準版と同一。変更した鍵と件数は二つの生成・再検査用一覧と一致する。表は 5,477,103 バイト、SHA-256 は `76a2eb619a22476ebd23740be4d536b3ec3f946a528c7b100020e9edf10e8000`。
- **別試行**　`standard_bundle_retry.py` 9–10、67–100 行の変更は束 3 の停止件数を 1 と認めるもので、束 1・4 と同じ分岐を通る。250,000 は Rust での別探索だけに使う。元の停止応答を残し、検査段の操作列だけを `boundedCheck` として添える。 `StandardBundleCertificates.lean` 49–88 行と `ProofAnswerData.lean` 65–102 行は元の照会の上限で証明書を再検査し、`StandardProofs.lean` 8–9、39–47、63–78 行は固定表を同じ 40,960 操作の上限で読む。該当の `fn:161`、本体相対パス `[1,0,0]`、添字 2 は展開後 3,974 操作であり、固定表の全件が上限内だった。比較用の上限も実入口の上限も変更していない。
- **訳元**　`git hash-object` の結果は、01-12 が `69f5293b9f020c99bc6c0fcfb0e874256f25396e`、07-04 が `b594ef4b51daf4aaa87eb1c8ff8a954762221073`。いずれも日本語版冒頭と一致し、見出しの水準と順序も一致する。

## 実行しないと分からない点

担当記録には既定の `lake build` の成功と `sorry` の警告 0 件、列挙された定理の `#print axioms` の結果が `propext`・`Classical.choice`・`Quot.sound` のみ、束 1〜8 の受理と対照例の拒否が記録されている。このレビューでは、その再現、固定表の証明書の論理的な再生、基準のソースからの再採取を行っていない。目録にある核の四本の静的照合と、採取本体を束から実入口へ渡す検査の確認は、Rust と Lean の交換全体の一致を新たに実証したものではない。また、実行時の callback の順序と結果については本体の並びを読んだもので、停止や資源の使用まで同値とする定理を確認したものではない。

## 処置の確認と Rust 側

判定は **条件付き可**。今回の指摘は重 0 件、中 1 件、軽 2 件。前回の定理の前提と応答表に関する指摘は処置済みである。Rust 側ではゴールデンの更新後に証拠台帳の SHA-256 が一件だけ古いまま残った。この一件を直すまで、形式化の全比較の準備に使う証拠台帳を受け入れられない。

対象は `adb771e33..233e6fc0202a661da6f872a6030ea11325ca9b64`。差分、証拠の参照先と指紋、設計書のコードを静的に照合した。ビルド、テスト、`lake`、ネットワーク、SSH、`ps`、git の書き込みは行っていない。

### 前回の処置

- **中-1 は解消。** 二つの `Common` は Option の宣言と空の制約の充足のみを持つ。単独表・合成表の非空 map は `Common` と公開 map の定義の検索だけで、添字を読む組込みの署名を要求しない。合成表の公開 tail は `TailInputs` から `Common` と `List.tail` の署名だけを得る。 `precise_common` と `precise_tail` は添字用の `precise_inputs` を経由しない。 `StandardHeadTailBodies.lean` 141–153、808–810、850–852 行と `StandardModelListBodies.lean` 578–594、1387–1389、1500–1507、1538–1556、1581–1591 行を照合した。
- `from_typed` と `public_typed` は、同じ対象に同じ `BodyTyped` を示す。単独表の `Inputs` は旧来の欄を組み直しただけであり、合成表の `Inputs` は改造後の表に不要になった head・tail の検索を外した。合成表全体の `list_bodies_typed`・`nonempty_map_typed`、集合表の `program_typed`・`response_assumptions`、具体表の型付けと応答の言明はそのままである。定義した本体、具体の表、証明書、公理、`Builtins.Assumptions`、検査規則に差分はない。追加差分に `axiom`、`sorry`、`admit`、`native_decide` は見つからなかった。
- **中-2 と軽-1 は解消。** 01-12・07-04 の英日両版は十二の純粋署名を記し、添字の本体用の五署名の応答と、既存の head・tail・append の応答を区別した。01-12 は `List.getFront` の結果に篩がないことを明記し、出口で `i = n` を得る段と `n = length xs` を使う段を分けている。ここで「添字の helper が読む四つ」のうち `List.length` を直接読むのは公開側である。前段の「helper と公開の本体」に用語を揃えると正確になる。該当は英語版 01-12 の 5298、5302 行と 07-04 の 1832、1834 行、日本語版の対応段落。
- **軽-2 は解消。** [担当記録](../v10/v10.07/perf-fix-index.md)の「目録の既存の食い違い」は比較した二つの由来を明記した。基準ソースの再採取をこのレビューで行ったわけではない。

### 今回の指摘

**重**　なし。

**中-1　診断ゴールデンの変更を証拠台帳に反映していない。** `scripts/check/fixtures/formal-surface-expectations.json` 129 行は、`crates/benitoite/testdata/names/prelude_only_hidden.diag.json` の古い SHA-256 `68eef72cdf5b17b2f42774f9c7dc43bf313df610c1edf2cdc87e3c36cb691b92` を保持する。現ファイルは同じ 444 バイトだが、SHA-256 は `24c7e8a2b98771e92b605031ab3d4d26218c1ed9bb9b8da73e560329c6f6bdbf` である。 `scripts/check/formal_plan.py` 300–305、5174–5191、5225–5233 行から、この台帳を使う全比較の資料生成は証拠の照合で失敗すると静的に分かる。修正はこの証拠一件の SHA-256 の更新で足りる。判定の `excluded`、Rust の E0330 と主位置、Lean の `notRun` は変えない。

**軽-1　03-06 の説明に旧い走査方式と矛盾する計算量が残る。** `docs/design/03-interop/03-06-stdlib.md` 515–516、809、841、870 行、日本語版 517–518、811、843、872 行。コード例の map と mapFrom は `List.bnt` と一致する。一方、本文は追加引数を公開関数自身が取るように読め、内部表現の理由は現在も map/filter が head・tail で走査すると述べ、例の後も head・tail を置き換える話を残している。また、計算量の表は O(n)、同じ実装の抜粋の説明は O(n log n) とする。 `getFront` は列の各添字で独立に `runtime::list::get` を呼び、木を降りる。連続した添字を渡すことは、逐次イテレータで読むこととは異なる（`List.bnt` 74–100 行、`crates/benitoite/src/builtins/funcs/list.rs` 177–185 行、`crates/benitoite/src/runtime/list.rs` 166–183 行）。公開関数が長さを求めて非公開の補助へ渡すと書き分け、頭のずれの理由を現行の `List.tail` と接尾辞の切り出しの費用で説明する。計算量は同章の添字取得・append の費用に揃え、コールバック 1 回を 1 と数える既存の尺度では O(n log n) を上限として記す。

**軽-2　初回添字の負例が単独で保証する範囲を注記が広く述べている。** `crates/benitoite/tests/refinement_domains.rs` 66–83、4256–4262、4297–4301 行。 `i: 1, acc: []` は空の累積の等号を破るだけでなく、入力長が 0 のときに添字の上限 `1 ≤ n` も破る。担当記録にも E0474 が二件とある。テストは最初の診断コードだけを照合するので、添字の上限だけで拒否しても通る。二つの義務を破る開始値の負例として注記を直す。累積の初期化だけを切り分ける必要があるなら、`n ≥ 1` を前提にするか、添字 0 のまま非空の累積を渡す。

### Rust 側と資料の照合結果

- `typeck/tests/refinement.rs` 6397–6428、8266–8288、8306–8321、8639–8645 行。公開の二引数と効果・結果の関係は不変。補助の五引数、各篩からの参照位置、比較 → 取得 → callback → 加算 → 必要な枝で append → 再帰の順は、処理系と Lean の定義に一致する。 `Int(0)` と `Int(1)` を形の照合に含める変更は試験専用である。 `typeck/tests/refine_check.rs` 10685–10705 行は、`rest` を利用者のモジュールに限る理由の注記だけが変わった。本番の Rust の判定器に差分はない。
- `tests/refinement_domains.rs` 4219–4329 行。 `get` は非公開 `getFront` と同じ型・引数名を持つ純粋な関数引数であり、実行結果をまねるテストダブルではない。受理二行は補助二本と map の開始位置を、利用者の本体を検査する実際の入口で確かめる。拒否五行は、開始値 1、添字据え置き、append の脱落、二重 append、比較の非厳密化である。添字据え置きと append 脱落は、それぞれ累積長が新しい添字を一つ上回る／下回る反例になる。filter の二重 append は `length(acc) = i` の場合に累積の上限を破り、`i <= n` の比較は `i = n` で再帰先の添字の上限を破る。append 脱落の E0475 は手数の打ち切りであり、偽を証明したという期待ではない。旧テストと同じく、公開 filter の開始はこの Rust の写しの正例には含まれない。旧 tail の `None` の腕の負例は消え、新しい出口だけを変えた負例は担当記録にあるが、コミットした表には入っていない。
- 証拠台帳の 524 行を構造で比較した。更新した 24 件はすべて目録への参照で、差分は `bytes` と `sha256` のみ。旧新それぞれの値は 1,879,545 バイトの基準の目録と、1,882,979 バイトの現目録に一致する。判定・理由・位置・承認の欄は不変。現台帳の全 1,117 参照を現ファイルと照合した不一致は、上記の診断ゴールデン一件だけだった。
- `prelude_only_hidden.diag.json` 自体は、副位置の開始・終了オフセットのみが `2975..2982` から `2990..2997` へ移った。新位置のバイト列は `mapFrom` で、74 行の宣言名と一致する。E0330、文言、主位置、行と列、注記は不変。
- 03-06 の map と mapFrom の宣言・本体をコメントを除いて比較し、英日とも `List.bnt` 70–82 行との一致を確認した。 `git hash-object` による英語版の blob は 03-06 が `d0853b4fca6ca0f37c91a61bc333e4789eb71287`、01-12 が `37904ffa350ca8f0751e89fc3a4f5df34954e172`、07-04 が `071337bda972ca65652468fe9ec345757bd1f43b`。いずれも日本語版の訳元と一致し、見出しの水準と順序も一致する。

### 実行しないと分からない点

[処置の記録](RV-V10.07-perf-index-lean-handling.md)には `lake build`、列挙された定理の `#print axioms`、束 3 の実入口での受理の成功がある。[担当記録](../v10/v10.07/perf-fix-index.md)には、ゴールデン更新後の Rust の lib 全件と関連統合テストを含む検査の成功がある。これらの再現と、負例が実際に返す診断の位置・順序はこのレビューでは未確認である。文書と期待値が変更した本体に対応すること、証拠台帳が一箇所不一致であることは、実行結果に依存しない。
