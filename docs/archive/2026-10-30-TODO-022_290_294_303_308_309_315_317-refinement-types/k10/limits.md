# 証明の上限を選ぶ入口と照合

## Rust の入口の目録

基準版の入口を、型検査へ渡す設定表で分けた。行番号は K10 の段の基準版に対応する。

| 入口と呼出し先 | 設定表と書き出しの扱い |
|---|---|
| `src/cli/formal_check.rs::execute`（102 行）→ `pipeline.rs::check_reachable` / `check_reachable_with_details` → `check_with_details` → `check_stages_counted` | 実ファイルまたはプロジェクトとして解決した入口と依存の設定表を使う。CLI の上限指定はない。`exchange_material` は同じ検査済みプログラムを共通 writer に渡す |
| `tests/desugar_export.rs::check_golden_for_export`（1093 行）→ `pipeline::check`、および `check_path` の呼出し（同ファイル、`desugar_export/{named,interval}.rs`、`tests/coverage_export.rs`） | 実ファイルとディレクトリは `entry_spec` の入口を使う。整形の header だけは writer が `Project` に変更する。同じ形を再現して照合する |
| `pipeline.rs::{check,check_with_limits,check_path,check_files,check_files_in_project,check_text,check_text_on_current_thread}` → `check_stages_counted`（同一スレッドの測定用入口は `check_stages` 経由） | 設定表あり。仮想の複数ファイル・単一テキスト・`exchange.rs::complete_stdlib` も、渡す `EntrySpec` とファイル集合の範囲で設定表を組み立てる。実ファイルと仮想の入口を同じものとみなさない |
| `src/cli/mod.rs::prepare_script` と`cli/tools/test_runner/check_report.rs::prepare_all` → `pipeline::check_reachable_with_details` / `check_with_details` | 設定表あり。通常検査の報告は交換 writer を通さない。文書例の設定の再生も `check_stages_counted` で明示して選ぶ |
| `tests/desugar_export/at_entry.rs::source_scope_inputs`（278 行）→ `typeck::typecheck` | 設定表なし。拒否例の Scope 入力を得るための直接検査。これは製品の選択の証拠にならない |
| `tests/desugar_export/interval.rs::export_interval_identity`（672 行）、`interval/manifest.rs::Export::push`（86 行）、`interval/vm.rs::export_vm`（95 行）→ `typeck::typecheck_with_interval_observations` → `typecheck_observed(..., None)` | 観測のための再検査には設定表なし。同じ入口の最初の `pipeline` 検査とは分ける。観測の再検査結果を設定付きの入力の実効値に使わない |
| `src/pipeline/interval_inventory.rs::observe` → `typeck::typecheck_observed(..., Some(&limits))` | 設定表のある観測の対照。読み込みと `resolve_limits` を経てから観測する。比較用 corpus の writer ではない |
| `src/typeck/mod.rs::{typecheck,typecheck_with,typecheck_observed}` → `decls.rs::check_recorded` | 設定表を渡すのは `typecheck_with` と `Some` の観測だけ。`Body::for_definition` は、表がなければ有効な所有者に既定値を用い、その後で関数属性を適用する。表がある場合に、欠けた所有者を既定値で補わない |

`check_recorded` は本体の型検査に設定表を渡したかを `TypeckOutput` に保存する。`program::typed_input` と `catalog::export` は `used_proof_limit_table()` が真の検査出力を要求する。設定ファイルを読み込んだ低水準経路の出力は、定義の変換だけを呼んでも拒否する。設定表を使わない独立の区間観測と、手で本体を組み立てた比較入力は、設定表付きの利用者本体の証拠にしない。書き出しの各呼び出し元が実際に渡す検査出力は [K10.02 の入口の照合](k10.02/results.md#書き出しと独立照合の入口)に記す。

`pipeline.rs::resolve_limits` は、入口では CLI 指定、入口設定、既定値の順に選ぶ。依存では依存自身の設定、CLI 指定、既定値の順であり、入口設定を依存へ流さない。`proof_limit_for_module` はモジュールの種別と設定の所有者で値を選ぶ。`typeck/context.rs::Body::for_definition` は `refine_query.rs::function_limit` を通して属性を適用する。`generate.rs::check_function` の関数・実装メソッドのほか、`consts.rs` の定数も同じ `Body::for_definition` を使う。S01〜S03 が書き出すのは利用者の関数・実装メソッドであり、定数・生成アクセサ等は含まない。Rust の標準本体の通常検査の既定値と、Lean の交換で扱う標準の固定値とを同一視しない。

## Rust の独立照合

通常の `check --report=json`、`test --check --report=json` は交換の corpus を読まない。版 1 の現行の `cli/check_report.rs::limits_value` の `limits` はスタックと WASM の欄であり、証明の上限は同ファイルの `proof_steps_value` が出す `proofSteps.limit`、`proofSteps.packages[].{package,alias,limit}`、`proofSteps.functions[].{symbol,location,limit}` にある。 `pipeline/proof_steps.rs::summarize_with_aliases` は設定の所有者を別名に対応させ、関数の欄は属性表を列挙する。したがって、報告の関数欄を全本体の目録には使えない。 `typeck` に達していない報告の `proofSteps:null` も、既定値の証拠ではない。

取りまとめは入力の入口形、起点、ファイルのバイト列、依存とその別名、型検査のオプションを固定する。照合台本は、元ソースと設定の索引から、入力とソース位置（開始・終了）、関数または実装・メソッド、所有パッケージの別名を対応させる。writer の本体表・束縛 ID・選択済み属性表から逆算しない。報告が出せる入力では、継承値を入口または依存の `proofSteps` から取得し、元ソースの関数または実装メソッドの属性を優先する。さらに設定・CLI 指定と前節の優先順から期待値と出どころを別に求め、報告の値とも照合する。属性行は [S13](signatures.md#実装メソッドの属性) の宣言名の `location` で対応させ、依存の `alias` で所属も確認する。`symbol` や配列の順では引かない。対応する属性行や実際の葉の会計があれば、その値も比較に加える。版 1 の `testCheckReport` では同じ欄を対応する `targets[]` の中から読む。実装メソッドは属性がなければ所有先の継承値を使う。問い合わせがない本体も同じ計算で照合する。

`check` が求める `main` がない、仮想の入口や変換後の入力を通常の CLI で同一に再現できない、またはディレクトリや別名だけでは所有者が決まらない場合がある。K10.02 でどの入口に該当するかを確かめる。CLI 報告が同条件で取れない場合は、固定した元バイトと入口・依存・設定の目録から、writer とは別のコードで所有者と期待値を組み立てる。同じ検査条件で取得できる独立の観測があれば併記する。報告を得るために `main` を足したり、入口形・依存・設定を置き換えたりしない。元資料から一意に決まらない本体は未完とし、重 1 の証拠に数えない。

比較器は独立に組み立てた全利用者本体の表と、corpus の本体の鍵・所有者・`effectiveProofSteps` を一対一で照合する。照会がある本体は交換の `productionLimit` と倍率から求めた `comparisonLimit` も照合する。設定 17,000 を誤って既定 100,000 として writer と応答器と Lean の三者に渡した対照を拒む。メソッドの所有者の入替、同名の別依存、照会のない本体の欠落も拒む。完了条件は、期待した本体と観測した本体の件数が等しく、欠落・重複・未解決・値または所有者の不一致がすべて 0 件であること。入力の準備や Rust の検査で corpus ができない行は、理由と実際の終端を別欄に残す。

## Lean の事実構築と証明書検査

以下の Lean のファイルは `formal/Benitoite/Release/Refinement/Surface/` にある。件数は基準版で `q.proofSteps` を含む行の数であり、実行時の呼出しの数ではない。 `limit` と `searchLimit` に渡した先も分類した。

| Lean の定義と上限を読む箇所 | Rust の対応と判定 |
|---|---|
| `CertificateScan.lean`（4 行）の `comparisonInput` と本体の走査、`CheckDeclarations.lean`（2 行）・`CheckOpenDeclarations.lean`（3 行）の `definitionInput` と失敗、`CheckDeclarationsSound.lean`（2 行）、`CheckEntrypoints.lean`（2 行）の停止と失敗の報告。 `CheckDeclarationBase.methodInput` は `methodSteps` から設定し、`Exchange/ProofRecheckSound.lean` は準備で予算を写す | 本体別の設定、比較の倍率、診断または証明での伝達。事実構築の予算ではない。標準固定本体は別に扱う |
| `CertificateDraftCheck.lean`（58 行）の `subtype`・`joins` → `subtypeDraftAs` / `LeCertificateDraft`、`CheckSupport.lean`（1 行）の `subtype` → `LeCertificate.checkAs`、`CertificateDraftInfer.lean` の部分型・不可能性の候補、`CheckInfer.lean`（19 行）・`CheckOpenInfer.lean`（13 行）の部分型・候補・探索、`CheckInferCertificates.lean`（1 行）の `Certificates.forInput` → `searchLimit` → `CheckPropositional.automatic` | Rust の葉の含意と、合流で含意を問う場合は本体の予算。リストの要素の関係を先に作る処理とは別。同じ関数に両種の処理があれば呼出しごとに分類する |
| `CertificateDraftCheck` の `Closed` / `Opened` の `arg`・`elems`・`valsTys`・`valsTel`、`hintedvalsTys`・`hintedvalsTel`、`checkSpreadAt`・`checkJoinAt`・`checkJoinPartsAt`・`checkInterpAt`、`CheckOpen.lean`（14 行）・`CheckNoRangeClauses.lean`（14 行）・`CheckInterpolation.lean`・`CheckOpenInterpolation.lean`（各 14 行）の引数・要素検査 | `limit` は `arg` の篩導入の `proofDraft` と部分型検査へ渡る。通常の引数の義務は本体の予算。Rust の `finish_slot_values` による関係構築に由来する証明書まで同じ予算で検査する箇所は要確認。一律に固定予算へ移さない |
| `CheckValueBinding.lean::valueBindingType`、`LetBindingSource.lean::relation?` / `completeLetType` の関係の式と、その篩を検査する上記の案内 | 関係の式自体と、その式に依存した証明書の検査は別である。Rust の `refine_check.rs::accessor_predicate`、`refine_ctx.rs::field_relation_pred`、`context.rs::relation_type` は `FIELD_RELATION_BUILD_STEPS = 100_000` を使う。R70.14 は射影・照合を、R70.C-fix はスロット・注釈なしの束縛・リストの値の関係を固定した |
| `CertificateDraftInfer.lean`（10 行）の `branchProofs` は `c.result q.proofSteps` で枝の候補を選ぶ。 `CertificateDraftCheck` の両 `checkExprAt` は短絡と条件分岐で `CertificateScan.factsEntailed` → `proofDraft` に同じ値を渡す。 `CheckOpen` / `CheckNoRangeClauses` の `checkExprAt` は `CheckSupport.factsEntailedAt` → `factsEntailed` → `c.check limit premise p` を使う。 `CheckInfer` / `CheckOpenInfer` にも枝の `c.result` がある | Rust の `context.rs::resolve_pending_facts` の閉じた評価は `BRANCH_FACT_BUILD_LIMIT`（`limits.rs` の固定値 100,000）。Lean の枝の証明書は本体の予算を読み、候補や後続の判定に影響する |
| `CertificateDraftCheck` の両 `checkExprAt` からの直接の `proofDraft`（篩、リスト、組込みの案内等）、`CheckOpen` / `CheckNoRangeClauses` からの `LogicCertificate.checkAt`、`CertificateScanBase.lean::proofDraft` | `CheckSubtyping.LogicCertificate.result` は `checkAccounted` で操作列を検査する。予算の停止は `unknown` となり、`check` とタグなしの `proofDraft` では成功にならない。タグ付きでは未回答・停止・拒否を分ける。事実構築と利用者の義務は検査関数の名前だけでは分類できない |

`SurfaceCheck/Main.lean::runQueries` と `SurfaceCheck/Batch.lean::Target.check` は比較条件を使う。9,000 の本体で Rust が固定予算内で事実を構築でき、Lean が対応する証明書を 90,000 では検査できず、100,000 なら検査できる場合を考える。事実を採用できなければ後続の判定も通らない場合がある。Rust が受理し、Lean の実入口が完了して拒否すれば現在の P1 の違反である（`formal_plan.py::_is_p1_violation` は program 行を判定する）。停止や未完だけなら違反の確定ではないが、F-CLOSE の成功にもならない。小上限でこの経路の差が生じうることは定義から分かる。該当する実入力の有無、証明書の操作数と Rust の手数の関係、別候補で受理できるかは要確認である。

K10-P.01 では、R70.C-fix の `preprocessing_facts_survive_a_small_proof_budget` から、束縛 `bind y <- 1` とスロット、リスト `[1, one()]`、`if b then need(n: x)`（`b: Boolean{v | v = true and 0 < x}`）を一つずつ残した小入力を作る。同試験が確かめたのは事実の保持であり、プログラム全体の受理ではない。まず 1 と 10 で局所の経路を見分け、`settings-entry` の属性付き関数で 9,000 と 90,000（倍率 1 と 10）、固定値の対照として 100,000 を当てる。まだ本体別の交換がない段では、対象を一つの本体に絞った局所対照で `Check.Input` の上限を変える。これを設定付き入力全体の実入口での再現と扱わない。9,000 の実入力で差が出なければ「未再現」と記し、同じ証明書と操作列を小上限では検査できず、十分な上限では通せる Lean の局所対照を併記する。事実を一定にした別の対照では必須の葉だけが上限不足で止まり、不正な証明書は予算を増やしても通らないことを確かめる。試行時の観測と未確認の範囲は [K10-P.01 の結果](k10-p.01/results.md) に記した。J-K10-9 の決定 (c) に従い Lean の事実構築の上限は変えず、K10.04 の直後に [本体別の上限で取り直す](checks.md#j-k10-9-の再試行)。
