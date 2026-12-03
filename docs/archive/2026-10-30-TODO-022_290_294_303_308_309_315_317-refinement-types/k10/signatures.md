# 署名と交換の形

J-K10-1・J-K10-2 と K10-P.01 後の束縛の決定を反映した起動用の指定である。公開 Rust API は S01/S15 の読取りと S12 の構文木の欄を除いて変えない。通常の check/run/test の CLI 引数・終了区分と `testCheckReport` 版 1 は保つ。S01〜S15 のほかに公開署名・比較の出力の形を変える必要があれば、差と読者を示して止める。

## Rust の型検査と書き出し

1. **S01** `typeck/mod.rs` の `TypeckOutput` に `pub(crate) selected_body_proof_steps: BindingMap<crate::proof::query::StepLimit>` を加え、`impl TypeckOutput` に `pub fn selected_body_proof_steps(&self, body: crate::base::BindingId) -> Option<crate::proof::query::StepLimit>` を加える。段の外の統合テストと本番 CLI が同じ書き出しを使うので読み取りだけを公開する。本体上限を読む新しい公開関数はこの一つである。未検査・未到達の本体は `None`。実在する書き出し対象の本体に `None` なら交換の誤りである。
2. **S02** `context.rs::Body::for_definition` の署名は維持する。既存の `definition: BindingId`、`proof_limit_for_module`、`function_limit` が決めた `StepLimit { value: u64, source: LimitSource }` を `generate.rs::check_function` で保存する。再試行の同一束縛は等値のみ許す。利用者の関数と `reachable.rs` が同じ `check_function` へ渡す実装メソッドで、`CoreDef.binding` と照合する。表示名やパッケージ名、照会の有無から選び直さない。生成 accessor/tester、定数、body のない宣言と標準の固定表をこのキーの対象に追加しない。定数の支配する上限が実入口で相違して P1 に影響する例が出れば、同じ設計判断へ戻る。
3. **S03** `tests/desugar_export/exchange.rs` に `fn selected_surface_limit(p: &CheckedProgram, binding: BindingId, is_method: bool) -> Result<(Option<u64>, u64), String>` を置く。第一要素は明示の属性値のみ、第二は検査時の実効値。0、欠落、属性値と実効値の不一致を拒む。`is_method` が真の場合も、対応する実装メソッドの束縛の明示属性を使う。型クラスの宣言や上位クラス用の単位の値は使わない。両者を `definition` が書く。コアの Header、宣言だけの Header、標準のカタログは変更しない。実 corpus は設定表を使った検査からだけ書く。設定付き入力を低水準の設定表なしの出力から書く場合は拒否する。[Rust の入口の目録](limits.md#rust-の入口の目録)を .02 で更新する。固定表用の writer へ流れる場合は corpus の利用者本体と区別して既存の標準固定値を検査する。`program::typed_input`、`catalog_parts`、`formal_check.rs::exchange_material` の署名は保つ。

   2026-11-28 の取りまとめの追記。`TypeckOutput` に非公開の欄 `used_proof_limit_table: bool` を加え、公開の読取り `pub fn used_proof_limit_table(&self) -> bool` を一つ加える。本体の型検査に証明の上限の設定表を渡した場合に限り真であり、設定ファイルの有無や選んだ上限の出どころは示さない。CLI とクレート外の統合テストが使う共有の書き出しが読む。S01 の読取り、ほかの署名、公開の JSON は変えない。

## Corpus と Lean

4. **S04** corpus の版を 19 から 20 とする。table・stdlib は 10、proof steps の数え方、coverage と interval の版は据え置く。利用者の `definitions[].scope.inScope.surface` に `effectiveProofSteps: integer | null` を一欄加える。生成した Rust の比較入力の利用者本体では必須の正整数（1〜2⁶⁴−1）。独立した手書きの入力では明示の `null` が従来の継承を表す。欠落と null を区別し、実入力での null は生成直後の入力検査で失敗とする。合成側も束の生成記録を照合する。scope が accessor/outOfScope の行には欄を置かない。固定標準本体は既存のカタログの由来と固定値・倍率 1 を保つ。利用者の関数と実装メソッドの `header.proofSteps` は明示属性の値、属性がなければ null である。`effectiveProofSteps` はその本体で選択済みの値であり、明示属性があれば両欄を等しくする。実装メソッドの独立材料は、属性なしの場合にだけ `effectiveProofSteps:null` を許す。宣言だけの Header、上位クラス用の単位と標準の固定表に実装メソッドの属性を移さない。版 19 の読者を残さず、旧版の入力には再生成を求める。版番号を変えるだけで既存の独立入力を省かない。
5. **S05** `Benitoite.Exchange.SurfaceDef.effectiveProofSteps : Option Nat := none`。既存の Lean 内部の直接構築には既定を残し、厳密な JSON 読者で版 20 の欄の存在を要求する。`CheckInput.normalizeV19` の標準名への正規化で値を保持し、実装名・メソッド名は正規化後の鍵に対応させる。同じ属性・実効値の関係を `Convert`／形成器で確認する。JSON の 0・負・桁あふれ・余分な欄・旧版を拒む。
6. **S06** `Benitoite.Release.Refinement.Surface.Check.Input` に `selectedProofFunctions : List FunName := []` と `selectedProofMethods : List (ImplName × MethName) := []` を加える。`CheckInput` の形成時に正規化済み利用者本体から鍵と値を一度組み立て、重複・欠落と固定標準との衝突を拒否し、既存の `functionSteps : FunName → Nat` と `methodSteps : ImplName → MethName → Nat` に設定する。未指定の独立材料と固定本体は従来どおり（`StandardProofs.limit = 40960`）。
7. **S07** `CertificateScan.withInheritedLimit (q : Check.Input) (limit : Nat) : Check.Input` を、固定表と S06 の選択済み本体は保持し、独立入力の未指定分にだけ既定を補う形に変える。`comparisonInput (q : Check.Input) (p : Program) (multiplier : Nat) : Check.Input × Program` は選択済みの利用者本体にも倍率を一度だけ掛ける。積は u64 最大で止める。属性のある関数は `comparisonDefinition` と関数の継承値の一方だけを単一の照会の有効値として読む。実装メソッドの Header は明示属性の照合にだけ使い、比較では `methodSteps` の実効値にだけ倍率を掛ける。`prepareWithProofSteps`、`proofRecheck_sound`、`inheritedPreparation`、`inheritedRecheck`、`inheritedStrict` の前提と結論を保つ。Lean の既存署名に新しい未証明の仮定を足さない。

## 比較の入口・最終読者

8. **S08** `tests/desugar_export/proof_queries.rs` の `body_limits(input: &Value, stdlib: &Value, catalog: &Value) -> Result<BodyLimits, String>` は利用者本体の実効値を、正規化した既存の `[0, functionIndex, 1, …]` と `[1, implIndex, 1, methodIndex, …]` に一対一に対応させる。属性の照合と空・重複・異なる所有者の拒否を Lean と揃える。固定標準と独立の継承は既存の分岐を保つ。`Bundle::read` は corpus 20 を SHA-256 付きで読む。`productionLimit` と `comparisonLimit` の両値が corpus からの計算と違えば答えを作らない。この照合だけでは corpus 自体の誤りを検出できない。S10 の独立照合は corpus の外から期待値を求める。隣の候補や呼出し先の値を使わない。公開の `formal-check <entry> [--lean-bin <path>]` は変えず、`proof.steps` は比較の入口に指定する全体の補助値であり本体別の選択の証拠にしない。
9. **S09** `formal_plan.py` の `_DOCUMENT_VERSIONS["corpus"]` と実際の読者の版表を更新する。CLI の引数、計画の版 2、部分・合成・ルート manifest の形は変えない。`prepare --plan P --output B`、`run --plan P --input B --part ID --output OUT`、`merge --plan P --input B --results STORE --output MERGED [--final]`、`verify --plan P --output MERGED [--final]` を保つ。既存の `formal_proof_compare.py` の比較は前後の説明に使い、P1 の終端判定に置き換えない。
10. **S10** 改造内の `p1-acceptance.jsonl` は一入力・一条件につき一行。以下の欄を全行に持つ。 `(key, condition)` は一意。 `condition` は採取計画で固定した比較条件の識別子（N1/E-fix2 の前後、境界値等）。終端のない行は結果を補わず、必ず理由を記す。
11. **S11** V10 が読む F-CLOSE の欄は、現存の `results.json` の `planSha256`、`counts`、`parts`、`failed`、`notReached`、`attemptP1Violations` と `judgment.reused`、 C16 の各行、三区画の `manifests/{desugar,coverage,interval}.json` の `{version:1,root,planSha256,artifacts:[{path,bytes,sha256}]}`、S10、引用票である。V10 は D10/V10 の差を改めて照合する。途中の写しが入る合成は `--final` に使わない。F-CLOSE が無再利用で最終候補と関係状態が一致する場合も、最終の選択と `--final` の要件は 07-03 に従う。

### S08 の追記（2026-11-28）

取りまとめは、K10.03 で実装した応答器の内部型を正とする。`Bundle::body_limit` は `Result<BodyLimit, String>` を返す。非公開の `BodyLimit` は、独立入力や旧来の標準実装の継承を表す `Inherited`、利用者本体の選択済み上限を表す `Selected(u64)`、標準の固定表を使う `Fixed` の三つを区別する。応答器はこの区別を使って、同じ本体の `productionLimit` と `comparisonLimit` を照合し、固定本体には比較倍率を掛けない。[K10.03 の実装と検査](k10.03/results.md#変更と署名)

`BodyLimits` は `(Vec<DefinitionBody>, BTreeMap<(u32, u32), BodyLimit>, Vec<String>)` とする。三つ目は正規化した位置に対応する実装名の列である。`Bundle::read` がこの列を `EntryTarget::read` に渡し、名前付きの比較入口で指定した実装と照会の本体の所有者を照合する。`body_limits` と `Bundle::read` の引数、言語の規則、公開の CLI と交換 JSON の欄は変えない。

### S10 の JSON

```text
Row = {
  key: {group: string, input: string, kind: string, name: string|null},
  condition: string, fixtureSha256: sha256,
  entry: {requested: string, form: "singleFile"|"project", root: string},
  bodyLimits: [{definition: string, owner: string, value: u64, source: string,
                expectedOwner: string|null, expectedValue: u64|null, expectedSource: string|null,
                declaration: Ref|null, independentEvidence: Ref|null,
                comparison: "match"|"mismatch"|"unresolved"}],
  beforeHead: gitId|null, afterHead: gitId, before: RustVerdict|null, after: RustVerdict,
  lean: {
    status: "accepted"|"rejected"|"unknown"|"preparationFailed"|"outOfScope"|"notRun",
    resultOk: bool|null, productionResultOk: bool|null, proofStatus: "complete"|"incomplete"|"notRun",
    rejectedCertificates: uint|null, terminalArtifact: Ref|null,
    limits: [{entry: object, path: [uint], index: uint, candidate: Candidate, priority: uint|null,
              productionLimit: u64, comparisonLimit: u64, aboveProductionLimit: bool|null,
              usedOperations: u64|null, responseStatus: string|null}]
  },
  classification: "unchanged"|"newAccepted"|"newRejected"|"entryRejected"|"internal"|"notComparable"|"currentOnly",
  reason: string|null
}
RustVerdict = {exit: uint, status: "accepted"|"rejected"|"failed"|"notRun",
               code: string|null, location: C16Location|null, artifact: Ref}
Ref = {path: string, bytes: uint, sha256: sha256}
Candidate = {bindingMode: "related"|"ordinary", closeValues: bool, operatorRelations: bool}
```

`C16Location` は既存の `{source,start,end,path,index}` の形、 `limits[].entry` は証明交換の既存の `{mode,target,variant}`。`bodyLimits` は照会の有無によらず、交換に含まれる全利用者本体を載せる。`value` は corpus から、`source` は S01 の検査時の記録から採る。元ソースの宣言と、通常の検査報告または元資料から別に構成した期待値を保存した資料を参照する。[独立照合](limits.md#rust-の独立照合)で全本体の所有者・値・出どころを突き合わせ、欠落・重複・不一致・解決不能を 0 件にする。交換の値を自身の期待値に使わない。証拠が欠けて `unresolved` となった行では、得られない欄を null として理由を付ける。

`limits` は問い合わせがない場合にだけ空を許し、照会した出現の上限が欠けたら理由付きで未完にする。対象未到達は `resultOk:null`。倍率 1 の終端は、K10.08 の `surface-all` で比較対象になった全プログラムについて、`_production_result` が確認した `production.json` の `result.ok` を `productionResultOk` に写す。停止を含む `false` の理由は元報告を残し、通常の拒否と区別する。倍率 1 を割り当てない行は `productionResultOk:null` とし、倍率 10 の結果から補わない。割り当てた終端の欠落・準備失敗は未割り当ての null と区別し、検査を不合格とする。新受理の完了条件は現行の Rust が 0、Lean が `accepted`、 `resultOk:true`、 `proofStatus:"complete"`、 `rejectedCertificates:0`、終端の参照があること。新受理を含む Rust の全受理行で、超過の有無と照会別の上限・手数・応答の使用状態を生の交換に照合する。J-K10-8 の決定では超過だけで `matched` を変更せず、該当行と件数を別掲する。超過の欄だけでは倍率 1 での採否は分からない。倍率 1 の終端があっても、その実入口は比較の証明書表を使わないため、採否の差が上限だけに由来することや、超過した応答が受理に必要だったことまでは示さない。

`before:null` は旧版に対応がない場合、J-K10-10 の採取対象外の場合、または旧版の証拠が未取得の場合に理由とともに使う。現行の P1 を検査し、前後では `currentOnly` として件数を分け、`unchanged` や `newAccepted` に数えない。 `fixtureSha256` は元ソース群と設定の改造内索引の指紋で、完全なコミット ID とファイルの SHA-256 を混ぜない。大きな生報告は相対参照・大きさ・SHA-256 と保管先の記録を残す。

### S10 の追記（2026-11-28）

取りまとめは、`limits[].candidate` を証明交換の既存の候補のオブジェクト（`Candidate`。Lean の `candidateJson` が書く `bindingMode`・`closeValues`・`operatorRelations` の三欄）とする。最初の版の `uint` は、実際の照会と終端応答の形と合わなかった（K10.12 の保存済みの実報告で、照会と終端応答の全件がオブジェクトだった）。照会と終端応答は、元報告の `path`・`index`・`candidate` を鍵として結ぶ。`priority` は照会の別欄の整数を写し、終端応答だけにあり照会が無い出現では null とし理由を付ける。`priority` を候補の代わりに使わない。交換 JSON・CLI・言語の規則は変えない。[K10.04 の停止理由](k10.04/results.md#停止理由)

## 実装メソッドの属性

12. **S12** 実装メソッドの見出しで `@proofSteps(n)` を一つ許す。 `syntax::ast::ImplFn` の公開の形は下記とする。 `id` と `decl.id` の意味は変えず、`TraitDecl` と `MethodSig` に欄を足さない。属性の引数や重複は既存の `parse_attributes` を使い、本体は引き続き必須とする。属性と `function` の間の改行の扱いはトップレベルと同じとし、文書コメントは属性を挟んでもメソッドに付く。
13. **S13** `TypeckOutput.proof_steps: BindingMap<ProofSteps>` へ、実装メソッドの `decl.id` に対する `BindingId` を鍵として本体検査前に登録する。`ProofSteps { value: u64, span: Span }` の `span` は数字を含む整数リテラルの位置。 `Body::for_definition`、`function_limit`、`StepLimit` の署名と固定の前処理予算を保つ。報告の欄と優先順は下表に従う。
14. **S14** Lean の `Header.proofSteps : Option Nat` の型と `MethSig` は変えない。実装メソッドだけは、実装とメソッドの両鍵が存在し、宣言と範囲パラメータが一致した場合に限り明示値を許す。 `SurfaceDef.toSurface` が作る脱糖用の `Def` にメソッドの属性を持ち込まず、 `prepareCheckedParts` の本体別の対応で実効値を保持する。 `methodInput` は引き続き `q.methodSteps i m` だけを読む。 `ClassEntry.convert` などの型クラスのメソッド宣言、上位クラス用の単位、操作・外部署名・標準固定表の制限を緩めない。 `proofRecheck_sound`、`proofRecheck_completed_sound`、`prepare_sound`、`methodInput_sound` と表層・核の主定理の前提・結論を保ち、公理を足さない。

```rust
pub struct ImplFn {
    pub id: NodeId,
    pub doc: Option<DocComment>,
    pub attrs: Vec<Attribute>,
    pub decl: FnDecl,
}
```

2026-11-28 の設計者の追加決定に従い、実装メソッドに許す属性は `@proofSteps` だけとする。`n` はトップレベルの関数と同じ正の十進の整数リテラル一つ（1〜18,446,744,073,709,551,615）である。先頭が 0 の字面を許さず、下線を数値に含めず、幅の接尾辞は値に影響しない。

| 属性または形 | 実装メソッド | 型クラスのメソッドの宣言 |
|---|---|---|
| `@proofSteps(n)` | 受理。その本体だけに適用する | E0802。実装へ継承しない |
| `@test` | E0802 | E0802 |
| `@deprecated` | E0802 | E0802 |
| `@external` | E0802 | E0802 |
| `@builtin`（`SourceKind::Prelude`） | E0802 | E0802 |
| `@builtin`（`SourceKind::Prelude` 以外） | E0807 | E0807 |
| `@extensible` | E0802 | E0802 |
| `@opaque` | E0802 | E0802 |
| 未知の小文字始まりの名前（例 `@foo`） | E0801 | E0801 |
| 有効な名前の同じ属性を二度指定 | 二つ目は E0803 | 二つ目は E0803 |
| `@proofSteps` の引数なし、空、複数、0、負、非十進、文字列、u64 の上限超過 | E0201 | E0201 |

位置の診断を単独で確認するときは、既知の属性にその属性の規則を満たす引数を書く。`syntax/parser/items.rs::parse_attributes` と `attribute_name_error` の順に従い、名前の診断（E0801、E0807 など）、重複、引数の診断を位置の検査より先に行う。`check_decl_header` と `attribute_reported` と同様に、既に診断した属性に E0802 を重ねない。既存の名前の検査を使い、新しい診断コードは増やさない。

`@builtin` は `SourceKind::Prelude` 以外なら名前の位置に E0807 を出し、E0802 は出さない。E0801 も主位置は名前である。E0802 の主位置は属性全体とし、`what` は実装メソッドでは `an implementation method`、型クラスのメソッドの宣言では `a type-class method declaration` とする。E0803 は二つ目の属性全体を主位置、最初を副位置にし、二つ目を除く既存の修正案を保つ。最初の属性自体が禁止位置にあれば、その属性の E0802 は残す。不正な値や重複のある宣言を型検査へ進めない。

トップレベルの関数は従来どおり `@proofSteps(n)` を受理し、`implement` 全体やその他のトップレベルの非関数では E0802 とする。`trait` には引き続き既定の実装を許さない。正しい形式の `@proofSteps(n)` を宣言に書き、署名と同じ行に `return` を続けた場合は、属性の E0802 と構文の E0201 を区別する。`effect` の操作の宣言は変更しない。`syntax/parser/effects.rs::push_op` は属性を読まずに署名を読むので、先頭の `@` は従来どおり E0201 である。実装メソッドの本体は引き続き必須とする。

E0802 の解説は `@proofSteps` を許す二つの位置を示す。E0475 は実装メソッドにも `raise_limit` を案内し、属性が実際の上限に使われた場合は整数リテラルを `function_limit` の副位置にする。属性を書けない宣言では `no_attribute` を保ち、文言は「this declaration cannot set its own limit with `@proofSteps`」とする。E0481 には上限を上げる修正案を出さない。期待の照合は [K10.05 の採否表](checks.md#実装メソッドの比較入力)に従う。

| 本体の所属 | 優先順 |
|---|---|
| 入口のパッケージまたは単体 | 本体の属性 → CLI → 入口の設定 → 既定 100,000。単体では従来どおり入口のパッケージ設定を読まない |
| 依存のパッケージ | 本体の属性 → 依存自身の設定 → CLI → 既定 100,000。入口の設定を継承しない |

JSON の証明上限は既存の `StepLimitValue = {value: u64, source: "function"|"commandLine"|"entryPackage"|"dependencyPackage"|"default"}` を保つ。`function` は `LimitSource::Function(Span)` に対応し、実装メソッドの属性でも同じ値を使う。`attribute` は追加しない。人向けの上限の出どころは既存の `LimitSource::text` を共有する。

`proofSteps.functions[]` に明示属性を持つ実装メソッドを一行ずつ加える。`pipeline/proof_steps.rs::summarize_with_aliases` と `cli/check_report.rs::proof_steps_value` が使う既存の `{symbol, location, limit: StepLimitValue, package?, alias?}` を保つ。`symbol` は解決済み束縛の名前のままとし、実装名などを付けない。一つの報告対象で同じ所有先に属する行は、メソッド宣言の名前の `location`（`file`、`start.offset`、`end.offset`）を鍵にして区別する。読者は `symbol` だけで一意に引かず、この位置を元ソースの実装・メソッドに対応させる。依存の場合のみ `package` と `alias` を対で添え、所属の照合に使う。宣言名の位置を E0475 の属性の副位置と混同しない。属性のないメソッドは配列へ加えない。

`checkReport` 版 1、`testCheckReport` 版 1 の対象、実行前の確認 `runPreflight` 版 1 は既存の `proofSteps` を共有する。報告の欄・値の型・版を変えず、`testCheckReport` 版 2 の省略、`limits` とその null の条件、文書例の位置の戻し方、実行許可の判定を保つ。

### 変えない Rust の署名

体裁のため行を分けた。以下は本文で実装上の変更を割り当てた既存の入口であり、引数・戻り値は保つ。

```rust
pub(super) fn check_function(d: &mut Decls<'_>, f: &FnDecl)
pub(super) fn for_definition(
    decls: &'a mut Decls<'d>,
    definition: BindingId,
    scope: Scope,
    scheme: Scheme,
) -> Result<Self, InternalError>
fn definition(
    p: &CheckedProgram,
    core: &c::CoreProgram,
    d: &c::CoreDef,
    decl: &a::FnDecl,
    implementation: Option<(&c::ImplDef<c::Comp>, BindingId)>,
    constants: &ConstantTable,
    coverage: &mut CoverageExport,
) -> Result<Value, String>
pub(crate) fn headers(identity: &Value, annotations: &BTreeMap<String, [usize; 2]>) -> [Value; 3]
fn read(basis: &Value, corpus: &[u8], builtins: &[u8], stdlib: &[u8]) -> Result<Self, String>
fn body_limit(&self, path: &[u32]) -> Result<BodyLimit, String>
fn body_limits(input: &Value, stdlib: &Value, catalog: &Value) -> Result<BodyLimits, String>
```

`read` と `body_limit` は `Bundle` の実装である。戻り値の内部型と各構成子の意味は [S08 の追記](#s08-の追記2026-11-28)に定める。raw ポインタ・VM の値は扱わない。

| 既存の保証 | 変更後の対応 |
|---|---|
| 旧版を混ぜない。入力三文書と回答の結び付けを SHA-256 で検査する | corpus 20 を三文書の既存の鍵に含める。19 を受理する互換分岐を置かない。旧 fixture の個数と新 fixture の個数、独立期待各行を記録する |
| 型クラスのメソッドの宣言・操作・上位クラス用の単位には属性を許さない | 実装メソッド本体の Header だけ例外にする。実効値は Header の外に置き、明示属性と照合する |
| 標準の固定表（40,960）は利用者の上限・倍率から独立する | 固定鍵と選択済みの鍵を分け、倍率 1 の対照を保つ |
| 倍率 1 と 10、停止、再照会、証明書の独立検査を区別する | 同じ欄と鍵を読み、両値・拒否件数・終端を別に比較する。有効値で上限を変える以外の期待は据え置く |
| 六入口、独立の期待・対象外の承認・再読を残す | reader と fixture の棚卸しを全入口で行う。読者漏れ・対応できない fixture・増えた対象外は件数と反例を示し、未完とする |

## 束縛型の書き出し

15. **S15** `typeck/context.rs::BindingValue` に `pub(super) node: crate::base::NodeId` を置き、`typeck/generate.rs::bind_stmt` が `BindStmt.id` を渡す。`typeck/mod.rs::TypeckOutput` に `pub(crate) related_binding_types: crate::base::NodeMap<crate::types::Ty>` を置き、同じ `impl TypeckOutput` に `pub fn related_binding_type(&self, node: crate::base::NodeId) -> Option<&crate::types::Ty>` を置く。`finish_binding_values` が実際に新しく確定した関係を含む局所の型だけを、左辺の名前のノードや右辺のノードではなく束縛文のノードで保存する。同じ検査内の再記録は等値だけを許す。未検査、既存の規則で関係を作らない形、すでに元の型に同じ関係がある形は `None` とし、作った関係の保存や変換の失敗に `None` を使わない。通常の `expr_types` は維持する。

`exchange.rs::Surface::statements_in(&mut self, ss: &[a::Stmt], env: &[SurfaceSlot], position: Position) -> Result<Value, String>` の署名と、corpus 20 のタグ・欄は保つ。独立区間交換（`record_origins`）を除く表層の、注釈のない通常名の `bind.ty` と `lastBind.ty` にその型を、右辺と同じ束縛前の文脈で書く。関係を作らなかった場合には現行の型選択を保つ。算術やコレクションの既存の型の選択と重なる場合は両方の関係の保存を確認し、優先順で一方を捨てない。`bindPat` / `lastPat`、`discard` / `lastDiscard`、注釈付きの束縛の既存の扱いは変えない。Lean の型と検査、独立区間の版、公開 CLI の出力は変えない。この形が先行確認で成立しない場合は K10.13 の停止条件に従う。
