# RV-R50-L06-redesign: R50-L.06 の再設計のレビュー（Claude）

- 対象: 作業木 `<repo>-r40lean`、ブランチ `m014/r50-l.06`、HEAD `b6316c9ebf1d132c8c25ea6566ec6edfcf8c9a36`。改造の `r50/r50-l.06/redesign.md`（以下「設計」）。
- 背景として読んだもの: 同じディレクトリの `results.md`（五回の停止）、`reviews/RV-R50-L06-chatgpt.md`（以下「助言」）、依頼文。依頼文が挙げる plan.md の 2026-11-21 の決定は、本体と作業木のどちらの plan.md にも見当たらず、依頼文の三項目を決定として読んだ（情報-1）。
- 照合したコード: `formal/Benitoite/Exchange/CheckInput.lean`（`checkCanonical_linked_transfer`）、`Release/Refinement/` の `MainStatements`・`Semantics`・`RuntimeSyntax`・`Syntax`・`ProgramExtension`・`StandardModelNameLists`・`StandardModelCompletion`・`StandardModelGeneral`・`StandardModelWellFormed`・`BuiltinEffects`・`ResourceReleaseModel`、`crates/benitoite/src/prelude/stdlib/IO/File.bnt`・`Network/Http.bnt`、`builtins/funcs/file.rs`・`http_server.rs`、`runtime/io/http.rs`、`vm/state.rs`、`tests/desugar_export/{builtins,exchange}.rs`、設計書 01-12・07-04。ビルドは走らせていない。

## 判定

**条件付きで可。** 全件の静的な表（第2節）、前提の供給の表（第3節）、16 名の分類（第4節）は、助言の 2.3・5.2・5.5・6.5 に沿っており、コードとの照合でも誤りは見つからなかった。一方、資源の状態と主な定理（第5節）は、言明を変えない立て方を比べておらず、01-12 の現行の規範（資源の開閉は外部の状態とする）との関係も扱っていない。重-1・重-2 を直し、諮る点 1 を選択肢の比較に改めてから設計者に諮ることを条件とする。中の所見は、単位の起動の前に直せばよい。

| 区分 | 件数 |
|---|---:|
| 重 | 2 |
| 中 | 7 |
| 軽 | 5 |
| 情報 | 3 |

## 所見

### 重-1 言明を変えない立て方を比べておらず、旧の言明との関係も書いていない

- **節**: 第5節「状態と遷移」「主定理の言明の変更（要了承）」、第7節の 1。
- **問題**: 設計は、実行の構成を `State × ResourceState` の組にし、`Step`・`ioResponse`・`releaseResponse` の型に資源の表を足す案だけを示す。依頼文が求めた「言明を変えずに済む別の立て方」の比較がなく、変えた言明から旧の言明（または旧の保証の内容）が導けるかも書いていない。
- **根拠**:
  1. 状態を持つ組込みには前例がある。`Reference.new/get/set/update` と `Lazy.force` は専用の `PrimKind`（`refNew` など）と専用の遷移（`E_RefNew` など）を持ち、値は `State` の中の `Store` に置く。処理系の書き手も名前で kind を割り当てている（`desugar_export/builtins.rs` の `"Reference.set" => "refSet"`）。資源のセルを `Store` に置き、5 件に専用の kind を与えれば、`ProgressStatement` などの字面は変わらない。
  2. 01-12 は、解放済みかどうかを「プログラムの外部の状態の一部」とし、IO の応答と事象の列で表す（「解放の枠と実行時エラーの継続：`with`」の箇条）。この枠組みでは、旧の `Step` を状態を持たない過大近似として残し、資源の表をその上の層（事象と資源に関わる遷移を見る状態機械との積 `StepR`）に置ける。消去の補題 `StepR (s,R) l (s',R') → Step s l s'` があれば、エフェクトの健全性は旧の定理から射影で得られ、保存の `StateTy` の部分も旧の定理から得られる。資源に関わる証明は、`ResourceWF` の保存と、資源の呼出しでの応答の存在（進行）に限られる。
  3. 設計の案は、作り直しの範囲が大きい。`formal/Benitoite` で `ioResponse` を参照するファイルは 98、`releaseResponse` は 74、`ioResponse`・`releaseResponse`・`B.delta`・`Step P B`・`Steps P B`・`StateTy P B` のどれかを参照するファイルは 169 ある（読み取りの grep で数えた）。2. の層の案では、旧の関係の型を変えずに済む。
  4. 旧の言明との関係: 設計の新しい言明は、`CoreAssumptions` に資源の応答の契約を加える（前提が強まる）。旧の `Step` を置き換えるので、旧の言明は残らない。旧の保証が新の保証に含まれるのかどうかを、どの補題で示すかが書かれていない。
- **修正の案**: 第5節に次の三案の比較表を置き、諮る点 1 をその選択の問いに改める。各案について、言明の字面の変化、旧の三定理の扱い（残る・射影で新を導く・作り直す）、作り直すファイルの数（上の数え方で）、Rust との対応で言える範囲、01-12 の変更点を並べる。
  - 案 A（設計の案）: 構成を組にし、関係の型を変える。
  - 案 B: 旧の `Step` を、5 件を状態を持たない応答の関係（任意の型付きの応答を許す）で表す過大近似として残す。資源の表は積の層 `StepR` に置き、消去の補題で旧から新を導く。
  - 案 C: 資源のセルを `Store` に置き、5 件に専用の `PrimKind` と遷移を与える（参照のセルの前例に倣う）。

  どの案でも、「旧の言明（またはその内容）を新の言明からどう得るか」を一行ずつ書く。案 A を推し続けるなら、案 B・C を退ける理由を書く。

### 重-2 01-12 の現行の規範との不整合と、変える文を挙げていない

- **節**: 第5節「状態と遷移」の表、単位 o・p・t の「01-12 の対応箇所」「07-04 の対応箇所」。
- **問題**: 設計の案は、01-12 の規範の文と食い違う。設計は変える文を挙げず、仕様の変更を設計者に諮る点にもしていない。
- **根拠**: 01-12「解放の枠と実行時エラーの継続：`with`」の箇条は、次を定める。
  - 「リソースが解放済みかどうかは、プログラムの外部の状態の一部とする」。設計は資源の表を抽象機械の構成へ移す。
  - 「解放したリソースの使用は、…IO の応答 `error(r)`（E-IOErr）として扱う。δ は引数だけで値が決まる関数なので、…δ では表さない」。設計は `requestOf` の解放後の使用を、状態付きの δ の実行時エラーで表す。
  - 「解放済みの V についての `release(V)` は、…観測できる振る舞いの IO の事象の列にも数えない」。設計は明示の close に新しい事象 `.resourceClose` を加え、二重 close の何もしない成功も記録する。事象の列は 01-12 で観測できる振る舞いに結び付いているので、事象の種類を足すと、観測できる振る舞いの定義も変わる。既存の `.release v r` は `Event.Covered` で既に `State` を要求しており（`BuiltinEffects.lean`）、新しい構成子が要る理由も書かれていない。
- **修正の案**: 01-12 で変える文（上の三つと、E-Prim・E-Err の説明、事象の観測の箇条）と、加える規則の名前を表にする。07-04 では「形式化で仮定するもの」と主な定理の段落（`progress`・`preservation`・`effect_soundness` の記述）を挙げる。明示の close の事象を新設するか既存の `.release` を使うかを、`Event` を場合分けする証明の数と観測の比較への影響とともに比べる。01-12 の変更は規範の変更なので、重-1 の選択と合わせて設計者に諮る（どの案でも 01-12 の該当の文は直す必要がある）。

### 中-1 5 件を遷移がどう識別するかが決まっていない

- **節**: 第4節の表の「実行区分」、第5節の δ の行。
- **問題**: 設計は 5 件を `.pure` のままとし、「旧 δ の規則からこれらの名前への素通りを防ぐ」とする。`Semantics` の規則は `B : Builtins` と `PrimSig.kind` だけで分岐するので、名前の一覧（`L.state`）は使えない。`Builtins` に欄を足すのか、`PrimKind` を足すのかが書かれていない。
- **根拠**: `PrimKind` は `pure | io | exit | refNew | refGet | refSet | refUpdate | force | pathBases` であり、状態を扱う組込みには専用の kind がある（`Syntax.lean`）。`E_Prim` は `s.kind = .pure` と `B.delta` の結果だけを条件にする（`Semantics.lean`）。
- **修正の案**: 専用の kind（例えば解放と要求の読み出しの二つ）をカタログの実行区分の欄に置く案を推す。kind は利用者に見えず、01-07 の契約（`State` を持つ普通の関数、ハンドラで扱えない）は潜在効果と `opEff = none` で保たれる。`Completion` の条件（`kind = .pure ∧ opEff = none ∧ eff = State`）も新しい kind に合わせて書き直す。`embedPrimKind`（旧の Release の層）と書き手の kind の対応も単位に含める。

### 中-2 信頼条件の追加と、最後の入口定理に残る仮定の形が書かれていない

- **節**: 第5節「主定理の言明の変更」の前置き、第3節の段階 D の行、単位 u。
- **問題**: 言明の比較表は結論の形だけを並べ、前提の `CoreAssumptions`（`ResponseAssumptions` など）に資源の応答の契約を加える変更を表に入れていない。前提が強まると定理は弱まるので、了承の対象にはこの変更も入る。第3節の D の行と単位 u も「応答の契約」を残る仮定とするが、その型（どの関係について何を量化するか）を定めていない。合成表の側の `StandardModel.core` が新しい欄をどう満たすかも書かれていない。
- **修正の案**: 比較表に「前提（信頼条件）」の行を加え、追加する欄を列挙する（存在、全応答での保存、新規 ID の登録、`requestOf` の読取り専用）。最後の入口定理の言明の案（残る仮定の型を含む）を第3節に書く。`StandardModel.statement_premises` を新しい欄でどう満たすかと、07-04「形式化で仮定するもの」の変更を単位に含める。

### 中-3 作り直しの範囲を数えておらず、単位が具体のモデル群を含まない

- **節**: 第5節「証明の変更範囲と Rust との対応」、単位 o〜t、第6節の見込み。
- **問題**: 依頼文は「既存の証明のうち作り直しになるものの範囲」を求めたが、設計は単位 n の試行で数えるとする。範囲は grep で今数えられる。単位 o〜t の「触るファイル」には、応答の関係を具体に作るモデルと移送の証明（`Model`・`ModelHttp`・`ModelTargets`・`ScopeModels`・`BuiltinResponseTransport`・`ExternalModelTransport`・`RangeScopedIOResponses`・`NormalReplyExamples`・`HandlerStoreExamples` など）がない。
- **根拠**: `Release/Refinement` で `ioResponse` か `releaseResponse` を参照するファイルは 94 あり、そのうち名前が `Model`・`Scope`・`Example`・`Transport`・`Leaves` を含むものは 59 である。R40-L.13b は遷移の追加で 68 ファイルに 4,773 秒を要した。案 A の o〜t の合計 5時間15分〜8時間15分は、関係の型の変更が 100 前後のファイルに及ぶことを織り込んでいない可能性がある。
- **修正の案**: 案ごとに、型の変更が及ぶファイルを grep で数えて単位へ割り振り、具体のモデル群の単位を足す。重-1 の比較表の費用の欄にこの数を使う。単位 n は、数えた範囲のうち代表の 2〜3 ファイルの修正時間を測る試行にする。

### 中-4 `dataInfoOld` の決定が処理系の書き手の事実を確かめていない

- **節**: 第2節「dataInfoOld の決定」、単位 a・f。
- **問題**: 設計は、標準 data の正規の metadata を `StandardModel.program` と結合先の両方に入れる案を推す。処理系の書き手が標準 data に出す metadata の中身を確かめていない。
- **根拠**: 書き手は、組込みの表の data の行に、型引数の数だけの `invariant` と空の `requirements`・`publicBoundary` を入れる（`desugar_export/exchange.rs` の `insert("variances", json!(vec!["invariant"; count]))`。注記は「現行の処理系は型引数を不変の一致で検査し」）。Lean の既定 `Program.varianceFor` も、`dataInfo = none` のとき不変の列を返す。一方、`StandardModel.program` の `dataInfo` は全域で `none` であり、`dataInfo_none` は `rfl` で証明されている。この等式は `StandardModelGeneral`（変性の検査）と `StandardModelWellFormed`（`metadata`）が使う。標準の側に `some` を入れると、これらの証明を作り直すことになる。
- **修正の案**: 結合先で標準 data の metadata を `none` に正規化し、交換の値が既定と同値（全て不変、制約と公開境界が空）であることを準備で照合する案を比べる。この案なら `Program.Extends.dataInfoOld` は `rfl` で得られ、`StandardModel.program` は変わらない。標準 data に不変以外の変性を持たせる予定が R50 にあるなら、それを根拠として書いたうえで設計の案を採る。単位 a は二案の差を確かめる試行にする。

### 中-5 全件の表の正と生成の向きがあいまいで、照合が循環するおそれがある

- **節**: 第2節「表の型と配置」の表の後の二段落。
- **問題**: 設計は「仕様と解決済みの標準 `.bnt` を正」とし、「Rust の宣言を全件採取する独立の出力を使う」とし、「表を再生成して…再生成差分が空になること」を確かめるとする。Lean のカタログを Rust の出力から生成するのか、手で書いて照合するのかが読み取れない。生成するなら、Rust の出力とカタログの照合は同じ出どころどうしの比較になり、誤った書き手を検出しない。また、合成済みの署名・本体は「既存の定義を共有」するとあり、生成する部分と既存の定義を引く部分の境界も書かれていない。カタログの大きさと、Lean での評価・`decide` の時間と常駐量も見積もっていない。
- **修正の案**: 次の三つを分けて書く。(1) カタログの各欄の出どころ（生成か、既存の Lean の定義か）。(2) 循環しない照合（カタログの射影と既存の合成表の 143 名の行・130 本体の署名が等しいことの Lean の証明。生成する欄では、Rust の型検査器の結果と `.bnt` の宣言を別の経路で採取した比較）。(3) 食い違ったときの扱い（01-07 と `.bnt` を正とし、Lean と Rust の一方に合わせて直さずに止めて諮る）。単位 b の完了条件に、カタログの行数と、`lake env lean -M 12288` での評価の時間と最大常駐量を加える。

### 中-6 Rust との実行の対応を確かめる仕掛けが具体的でない

- **節**: 第5節「証明の変更範囲と Rust との対応」、単位 v。
- **問題**: 比較の項目（open・close・二重 close・`requestOf` の繰返しなど）は挙がっているが、比較の仕掛けがない。Rust がどの記録（呼出しごとの資源 ID・種別・開閉・戻り値か停止の理由）を出すのか、Lean の側で何がその記録を判定するのかが書かれていない。Lean の応答の関係は `Prop` なので、判定には決定手続きとその健全性の補題が要る。比較を F-LOCAL と F-CONN のどちらで行うかも書かれていない。
- **修正の案**: 記録の形式（版を含む）、Lean の判定関数と健全性の補題の名前、比較の入口と置き場所（`checks.md` のどの群か）を単位 v に書く。既存の試験で観測できない分岐（下の軽-3 の Reader の解放の失敗など）を、比較の対象から外すか、モデルで固定するかもここで決める。

### 中-7 標準本体と実装の全件の規模は今数えられる

- **節**: 単位 g、第6節の見込みの第3項。
- **問題**: 設計は全件の本体の枠数を「不明」とし、g の初回で測るとする。全件の規模は、静的に今数えられる。数えれば、合計の見込みに入らない最大の部分の幅を示せる。
- **根拠**: 標準ライブラリの `.bnt` には `implement` が 68 件あり、交換の台帳の 13 件の約 5 倍である。`function` の宣言は 622 行ある（本体を持たない組込みの宣言と操作を含む）。
- **修正の案**: `.bnt` を読み取りで走査し、本体を持つ関数・実装・super の件数を、既存の 130 本体との重なり、`outsideNames` への依存、Lean の表層の検査器が扱わない構文の有無で分けた表を設計に加える。g の単位の数をその件数と初回の実測から見積もる。

### 軽-1 諮る点 6 は設計者が既に決めている

- **節**: 第7節の 6。
- **問題**: 設計者の決定 1 は「閉包の絞り込みは、接続ができた後の最適化とする」である。諮る点 6 は同じ事項を問い直している。
- **修正の案**: 諮る点から外し、第2節に「決定 1 のとおり」と書く。測る項目（準備・検査の時間、最大常駐量）は単位 w の記録に入れる。

### 軽-2 一呼出しの境界の範囲の根拠を書き足すとよい

- **節**: 第5節「状態と遷移」の第3段落、第7節の 3。
- **問題**: 範囲を「完了する一呼出しの境界まで」とする理由が、別の改造に回す事項の列挙だけである。
- **根拠**: `Task.*`・`TaskGroup.*` は `outsideNames` にあり、形式化の対象のプログラムは一つのタスクで走る。Rust の `begin_release`・`begin_close` の待機（`Blocking`・`AfterReturn`・`InProgress`）の間に別のタスクが資源を触ることは、対象のプログラムでは起きない。`Http.serve` は `TaskGroup` を使うので対象外になる。
- **修正の案**: この理由を書き、一呼出しの境界が、対象のプログラムについては近似でなく厳密であることを示す。`serve` が対象外になることも諮る点 4 の範囲に明記する。

### 軽-3 Reader の解放の失敗は Rust で起きない

- **節**: 第4節の `File.closeReader` の行、第5節の比較の一覧の第1項。
- **問題**: 比較の一覧は「Reader／Writer の…close の成功と失敗」を挙げる。Reader の解放の失敗は Rust では起きない。
- **根拠**: `FileReader` の `release` は常に `Ok(())` を返す（`file.rs`。「File は drop で閉じ、閉じる失敗は返さない」）。`close_reader` は `begin_release` を使い、失敗は `Result.Error` でなく `Stop::Runtime(ReleaseFailed)` になる（`vm/state.rs`）。設計の表の「停止の契約」はこれと合う。
- **修正の案**: 比較の一覧から Reader の close の失敗を外すか、観測できない分岐として記録する。Lean の応答の契約で Reader の解放を成功に固定するかどうかを中-6 の判断に含める。

### 軽-4 全件の表では `Reads` を経由せずに七射影の全域の等式を示せる

- **節**: 第2節「完成表への射影」の最後の段落、単位 l。
- **問題**: 設計は、両表の全 lookup の定義域の和で `Reads` を作り、`Reads.LocalAdditions` と `Reads.Agrees` を示すとする。全件の表では、交換の側の表と、同じカタログから構成した `A` を持つ完成表とで、lookup の定義域が一致する。
- **修正の案**: `Builtins.TypingFieldsEq input.B (StandardModel.complete L T A)` を全域で示し、`BuiltinTypingTransport` を直接使う形を比べる。`A.sig` を同じカタログの関数から作れば、`sig` の欄は定義から等しくなり、`ShapeEq` と `admits` の同値を経由しなくてよい。`checkCanonical_linked_transfer` の `Reads` の三前提は、`reads` を全体とする自明な場合として供給できる。

### 軽-5 一部の完了条件が機械的でない

- **節**: 第6節の表の i・j・u・x・y。
- **問題**: i・j・u の「…が得られる」は、得る定理の名前と言明を示していない。x・y の「記録する」「判定する」は、何が揃えば済むのかを示していない。
- **修正の案**: Lean の単位には、追加する定理の名前、言明の案、`#print axioms` で確かめる宣言の一覧を書く。x・y には、処置の記録の置き場所と、受け入れの条件の表（重・中の所見が 0 件、または設計者の了承の記録）を書く。

### 情報-1 plan.md に 2026-11-21 の決定の記録がない

本体と作業木の `plan.md` のどちらにも、依頼文が挙げる 2026-11-21 の三つの決定（全件の静的な表、完成表の側の分類の直し、資源の状態の形式化）の行が見当たらない。取りまとめが plan.md へ記録するとよい。

### 情報-2 16 名の対照表と前提の表はコードと一致した

- 第4節の 16 名は、`StandardModelNameLists.stateNames` の名前と一致した。署名・潜在効果・操作の所属は `File.bnt`（`effect Read` の 3 件、`effect Write` の 4 件、`closeReader`・`closeWriter` は `uses State`）と `Http.bnt`（`effect Listen` の 4 件、`closeListener`・`closeExchange` は `uses State`、`requestOf` は効果なし）と一致した。`requestOf` の解放後の使用が `Stop::Runtime(ReleasedResourceUsed)` になること、`closeWriter` と `closeListener`・`closeExchange` が `begin_close` の失敗を `Result.Error` で返すことも、`http_server.rs`・`file.rs` と合う。
- 第3節の表は、`checkCanonical_linked_transfer` の 17 の引数（`accepted`・`defs`・`impls`・`members`・`extension`・`wellFormed`・`linked`・`realizes`・`values`・`wf`・`T`・`completion`・`includes`・`externalWF`・`sourceLocal`・`targetLocal`・`agreement`）をすべて供給元へ割り当てている。

### 情報-3 見込みの合計の計算は正しい

25 単位の下限の和は 1,170 分（19時間30分）、上限の和は 1,920 分（32時間）であり、設計の値と一致した。参照した実績（R50-L.04a の 1,708 秒、R50-L.05 の 1,495 秒、R40-L.13b の 4,773 秒、R40-L.13c の 3,460 秒、R40-L.01a1 の 1,415 秒、R40-L.11c の続きの 3,512 秒）も、`effort-ledger.md` と未転記の台帳の値と一致した。見込みの妥当さについては中-3・中-7 を参照。
