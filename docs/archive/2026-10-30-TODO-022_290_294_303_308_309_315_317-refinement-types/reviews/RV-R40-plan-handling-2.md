# RV-R40-plan-2 の処置

2026-11-18。[RV-R40-plan-2](RV-R40-plan-2.md)（ChatGPT Pro、二回目、不可。重は所見1）の全所見を受けて、R40 の詳細の下書きを直した（再開2）。作業ディレクトリは `<repo>`（ブランチ `m014/r40-plan`、基準 `18c3237cfdabe275540947f96ce45047720d910a`）。処理系・形式化・設計書・plan と前回の処置の文書（[RV-R40-plan-handling](RV-R40-plan-handling.md)）を変えず、git の書き込み操作と Lean のビルドもしていない。前回の処置の文書の誤り（所見5 の読み、J8 の時期）は、この文書の該当の項で訂正する。

所見の事実の主張は、レビューが挙げたファイルと行を読み直して確かめた。`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/`、`src/` は `crates/benitoite/src/`、`tests/` は `crates/benitoite/tests/` を指す。

## 要約

| 所見 | 重さ | 処置 | 主に直した節 |
|---|---|---|---|
| 1 | 重 | 受ける | detail 第3.2節・第4節・第7節 A13・J-R40-15 を作り直した。units に交換の書き出しの単位 R40.34〜.36 と Lean の R40-L.11a・.11b を足した。到達の表は detail 第7.1節 |
| 2 | 中 | 受ける（前回の読みの誤りを認める） | detail 第1.3節・第3.3節・第4節・A12・J-R40-13、units R40.13・R40-L.08a〜.08c、signatures 第2.3節 |
| 3 | 中 | 受ける | 新しい判断 J-R40-18、units R40-L.12a・.12b・R40.37、.05b・.22 の String の部分を条件付きに、obligations O130・O119 |
| 4 | 中 | 受ける（二案のうち一つ目を推す） | signatures 第3.2節、units R40.02・R40.07、detail J-R40-14 |
| 5 | 中 | 受ける | units R40.06d・R40.22 |
| 6 | 中 | 受ける | 表の6行を直した。全ての単位 ID を突き合わせた（results.md 第8.3節） |
| 7 | 軽 | 受ける | detail 第6.1節・第11節、results 第6.2節の訂正 |
| J13〜J16 の条件 | — | 受ける | detail 第10節 |

反論した所見は無い。

## 所見1【重】標準関数の精密化と既存の交換試験

- **確かめた事実**: `tests/desugar_export/exchange.rs:3454` の `named_stdlib_declarations` は、書き出す入力の定義が参照する標準の関数（`funName`・`funDicts`・`funRef`）の宣言の型を `p.types.decl_types` の Scheme から `s.header(scheme)` で出し、3525行で `s.outside` が空であることを要求する（空でなければ panic）。`exchange.rs:961` の `Surface::ty` は `Ty::Refined` を版の外として記録する。911行の例外は演算子の結果の関係（`is_operator_refinement`、`v = lhs + rhs` などの形）だけで、区間の `and` には当たらない。組込みの表（`tests/desugar_export/builtins.rs:323` の `named_builtin_tables`）も、使われた組込みの型を `decl_types` か `builtin_scheme` から出し、540行で `outside` が空であることを要求する。`tests/desugar_export/named.rs:351` は `List.map` の宣言を書き出す試験、`named.rs:463` の `export_generated_record_property` は `tools/derive/examples/People.bnt` を書き出す。全 corpus の書き出し `export_desugar_corpus`（`tests/desugar_export.rs:658`、`#[ignore = "formal: …"]`）は `testdata/` の全てを書き出し、`scripts/check-formal.sh`（R50 の F-CONN）が走らせる。Lean の交換の層は篩型を既に読む（`formal/Benitoite/Exchange/Syntax.lean:70`・`110` の `.refined` の符号化と復号、`Exchange/Refined.lean`・`RefinedJson.lean`）。足りないのは Rust の書き出しの側（述語の出力の関数が無い）である。レビューの読みのとおりである。
- **到達の表**: R40 で署名を精密にする標準の関数の全てについて、交換の書き出しを通る試験の入力のソースでの参照の数を、台本で数えた（台本と全表は [r40/results.md](../r40/results.md) 第8.1節、要約は [r40/detail.md](../r40/detail.md) 第7.1節）。必ず行う単位で精密にする関数のうち、通常の（ignored でない）書き出しの試験から参照されるのは、List.length・List.map・Map.fromList（derive の例）・Range の検査と射影の全て・NonEmptyList の5関数・Property.integer である。全 corpus の書き出しからは、List・Map・Set の精密にする関数の全てと Range.checkInteger 等が参照される。数えたのはソースの字面の参照で、検査に失敗する入力や外部の関数を持つ入力（書き出しで除く）も数えた上への近似である。
- **処置**: 受ける。J-R40-15 を作り直した。案 A（Rust の交換の書き出しに述語の出力を足し、標準の宣言と組込みの型に現れる篩型を書き出す。Lean の交換の入口が受けることを先に局所確認する）を推した。単位は Lean の R40-L.11a・.11b と Rust の R40.34（述語の出力）・.35（標準の宣言と組込みの型の篩型）・.36（篩付きの標準の record の data の宣言の扱いと corpus の部分の確認）。標準の宣言に篩を置く全ての単位は、R40.35 の取り込みの後にだけ取り込む（在庫の R40.06b と同じ形の制約）。案 B（既存の API の署名を保ち篩付きの API を別に置く）は、到達の表のとおり精密にする関数の大半が既存の試験から参照されるので、ほぼ全ての関数を二重にすることになり、J70-3（衝突18名の公開名は R40 の後は精密側を指す）と D34 に反する。案 C（標準の署名の精密化を R50 の交換の対応の後へ回す）は、R40 の群 B〜D を R50 の後へ動かすことになる。いずれも推さない。篩を黙って消す・宣言を外す・試験を無効にする案は置かない。

## 所見2【中】R11 の断定

- **確かめた事実**: `S/Syntax.lean:8` の説明のとおり、表層の篩の注釈は型の側の `Ty.refined` で表す。`S/CheckFormation.lean:34` の `declaredTerm` は `.field ref t` を `declaredTerm` と `fieldCheck`（`CheckDataHint.fieldValid` で欄の宣言と型を確かめる）で検査し、`Program.lookupFun` を通らない。`S/PredicateAccessorTargets.lean` の「通常の定義が無い」は、欄の取り出しの**式**を判定の対象として解析する条件である。レビューの読みのとおりである。
- **訂正**: 前回の処置の文書（RV-R40-plan-handling の所見5）と下書きの「Lean は定義を持つ `Range.minimum` を篩の中で欄へ写さないので断る」は誤りであった。Lean の入力の篩の注釈は既に名前解決の後の `Term.field` を持つので、`Range.minimum(c)` を篩に書いた利用者のプログラムを Lean が受理するかは、処理系（又は交換の書き出し）がその名前をどの `FieldRef` と観測の項へ写すかと、その項を `fieldCheck` が受けるかで決まる。今言えるのは「公開名から正しい欄の観測の項への写しと、その実入口での確認がまだ確定していない」ことである。
- **処置**: 受ける。R40-L.08 をレビューの順の三単位にした。.08a（9名の公開名について `FieldRef` と観測の項を固定し、その写しによる `Ty.refined` を含む入力を今の `checkProgramAccepted` へ渡す局所例を作る）、.08b（必要な作業を「名前から項への対応の形式化」「注釈規則・判定器の変更」「追加変更なし」に分類する）、.08c（規則の不足が確認されたときだけ、その変更を Rust より先に行う）。R40.13 は .08a・.08b の後（.08c が要るならその後）に置く順を保つ。`lengthValues`・`indexValues` は List を返すので、その観測は長さの等号（`L(r) = L(欄)` など）であり、本体が欄を取り出すこととは分けて書いた（signatures 第2.3節）。J-R40-13 の説明を「型規則の不足」と断定しない形へ直した。

## 所見3【中】String の生成と `fromCharacters` の変換の関係

- **確かめた事実**: `std/String.bnt:83` の `fromCharacters(cs: List[Character]) -> String` は通常の署名である。`L/StandardModelSignatures.lean` の p309（`String.fromCharacters`）の参照先は `source5`（`StandardStringOrdinaryResponse.table`、通常の署名）。J-R40-2 の21関数にこの関係の行は無い。R40.05b は String の文字数の生成を「.05a で成り立ったなら」とし、R40.22 は String の生成を目的に含めたままだった。レビューの読みのとおりである。
- **処置**: 受ける。新しい判断 J-R40-18 を足した。案 A は `fromCharacters` に `characterCount(r) = List.length(cs)` の精密な行を足し（Lean の R40-L.12a・.12b を先に、Rust の R40.37 をその後）、.05b・.22 の String の部分をその後に置く。案 B は String の生成を延期し、`String.characterCount` の篩を持つ欄を derive が `derive.unsupported_refinement` で断り、`Property.stringOfLength` を置かず、O119・O130 の該当の分を未完として後の作業を docs/todo に回す。推す案は A。.05b・.22 の String の部分は J-R40-18 の回答に従う条件付きにした。J-R40-11 の延期の区分に、J-R40-18 の案 B を足した。

## 所見4【中】`builtin_precise_scheme` の入力

- **確かめた事実**: `src/builtins/table.rs:1061` の `builtin_scheme` は、ソースに宣言の無い項目だけを文脈なしで作る。`src/types/refine.rs:85` の `FieldRef` の `owner`・`constructor` は `BindingId`、`ConName::declared` も束縛の番号を持つ。標準の束縛は `src/resolve/mod.rs:244` の `ResolveOutput::stdlib(full_name)` で引ける。レビューの読みのとおりである。
- **処置**: 受ける。二案のうち一つ目（解決済みの束縛を受け取る）を推した。完全署名を `builtin_precise_scheme(id: BuiltinId, names: &StandardNames) -> Option<Scheme>` にし、`StandardNames` は `Option`・`Option.Some`・`Option.None` の束縛を `ResolveOutput::stdlib` から引いて作る（引けなければ `InternalError`）。理由: 型検査は既に `ResolveOutput` を持ち、標準の束縛を引く既存の関数があるので、未解決のテンプレートの型と具体化の手続きを新しく作らずに済む。R40.07 の旧指示（三つを `.bnt` で精密にし A2 の綴りを使う）を、append の宣言の変更と head・tail の組込みの表の統合確認へ書き直し、参照先を `source0` に合わせた。

## 所見5【中】有限基底の先行単位と後続の生成

- **処置**: 受ける。R40.06d は、有限基底の有無・最小費用・`derive.no_finite_base` の判定までで閉じ、試験は型の木を直接渡して最小費用を確かめる形にした。篩の基の型を辿る処理は .06d で前倒しすると書いた。`size = 0` でも下限の個数を作って篩を満たす試験は R40.22 へ移した。J-R40-16 の案 a は変えない。

## 所見6【中】単位の分割後の同期

| 箇所 | 確かめた事実 | 処置 |
|---|---|---|
| R40.06b の触るファイル | 在庫の版は `examples/derive_inventory/mod.rs:503` の `json!({"version":4,…})` に直接書かれている | `mod.rs` を足し、出力の版と `derive.py` の読みの版を同時に変える単位にした |
| checks 第8節の末尾 | 「R40-L.06 は読むだけで、ビルドを要さない」が残っていた | 読むだけの例外を R40-L.00 に直し、L.06 には通常のビルド・公理確認・四条件を適用すると書いた |
| checks 第2節の Property | .05b が固定集合に無く、第1節の `property_library` の行に旧 `.05` が残っていた | .05a・.05b・.22〜.25 を名指しし、`property_library` を .05a・.05b の追加試験にした |
| J8 の決定の時期 | J-R40-8 の本文は「R40.06b の起動前」、入口表（detail 第1.1節 U05）と前回の処置の文書は「R40.06c の後」だった | 入口表を本文の順へ直した。前回の処置の文書は変えず、この文書で「R40.06b の起動前」が正しいと訂正する |
| R40.07 | 三つを `.bnt` で精密にし A2 の綴りを使う旧指示が残っていた | 所見4 の処置のとおり書き直した |
| detail 第6.2節の Lean の順 | L.00 → L.01a〜.01c と書き、L.03a が抜けていた | L.00 → L.03a → L.01a1・.01a2 → L.01b → L.01c と書き、必須の .03a と条件付きの .03b を分けた |

上の6行のほかに、units・checks・detail・obligations の全ての単位 ID を台本で突き合わせた（方法と結果は r40/results.md 第8.3節）。

## 所見7【軽】見込みの集計の基準

- **確かめた事実**: R30 の「Lean 2行・2,135秒」は、二列目に Lean の語を含む Rust の作業（R30.33 の一回目 888秒と R30.35 の 1,247秒）を分類したものだった（effort-ledger.md の1143・1162行）。必ず行う Lean の単位は、L.03a を含めて7（再開1の時点）で、第6.1節の6と食い違っていた。
- **処置**: 受ける。第11節を、済みの実績・残りの見込み・判断による追加の三つの欄に分けた。R30 は実装担当 65 行・59,670 秒、レビュー 1 行・384 秒、Lean L1 の 10 行・21,259 秒を別に示した。30〜60 分を大きく超える単位（L.01a・L.02b・L.08・L.03b〜.06・L.12）を区切り、分けた成果の全ての条件がそろうまで Rust を起動しない構成を保った。所見1・3 の追加分を判断ごとの積み上げに入れた。

## J-R40 の評価の反映

| 判断 | レビューの評価 | 反映 |
|---|---|---|
| J13 | 先行確認の順は妥当、現状分析を要修正 | 所見2 の処置。案 A の Lean の作業を .08a〜.08c の分類の手順にした |
| J14 | 案 a は妥当、解決済みの束縛を渡す完全署名が要る | 所見4 の処置 |
| J15 | 現行の案 a の根拠では承認できない | 所見1 の処置で作り直した（新しい案 A を推す） |
| J16 | 案 a は妥当、判定と実生成の担当を分ける | 所見5 の処置 |
| J2・J11 | String の変換の関係は別に補う、延期なら J11 の区分へ | J-R40-18 を足し、J-R40-11 に案 B を加えた |
| J1・J3〜J10・J12・J17 | 維持 | 変えない（J8 は所見6 の同期だけ） |
