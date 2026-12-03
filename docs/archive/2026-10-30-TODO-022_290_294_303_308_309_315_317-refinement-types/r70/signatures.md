# R70 の署名と形式（承認案）

S01〜S35 は起動前に固定する項目である。名前、型、公開範囲、構成子、欄や引数が合わない場合は、差分と読む側を取りまとめへ示し、承認なしに別の形で接続しない。補助の非公開の関数は各単位で決めてよい。依存の追加はない。以下の Rust 断片は署名を示すためのものであり、実装又はコンパイル済みの宣言ではない。

## 設定の入力と検証

**S01 設定の構文。** ファイル先頭の `language/dependency/package` と同じ並びに、`package.bnt` に限り `limits` を一つ書ける。順は自由、空ブロック可。値は他のヘッダ欄と同じ補間のない文字列一つ。鍵は ASCII 小文字とハイフン区切り（空節なし）。鍵と値は同じ行。鍵中に空白を許さない。`proof-steps` は既存の `LowerIdent`・`Minus`・`LowerIdent` を位置が隣接するときだけヘッダの解析で連結する（J-R70-1）。lexer の字句、減算、一般の名前は変更しない。言語の予約語には足さない。単独の `limits` の行を開きとして認識し、`end limits` で閉じる。通常の関数内の名前 `limits` は変えない。`dependency` 又は `package` の欄に鍵を書いた場合は不正。値の文として解釈しない。

```text
limits
  proof-steps "25000"
  max-call-stack "512MiB"
  wasm-memory "64MiB"
  wasm-fuel "1000000"
  wasm-transfer "256MiB"
end limits
```

**S02 構文木 `syntax::ast`。** 既存の欄の型と位置を再利用する。書いていない名前を作らない。

```rust
pub enum HeaderItem {
    Language(LanguageDecl),
    Dependency(HeaderBlock),
    Package(HeaderBlock),
    Limits(LimitsBlock),
}
pub struct LimitsBlock {
    pub id: NodeId,
    pub span: Span,
    pub fields: Vec<HeaderField>,
}
// HeaderField { span: Span, name: Name, value: StrArg }
// StrArg { span: Span, value: String }
```

**S03 鍵と配置。** `modules::settings` に置く。`parse_config_limits` は位置付きの診断を返し、不正な値を欠落として返さない。非文字列又は値の欠落は `string` と同じ E0201 の回復で扱い、`StrArg` を捏造しない。パーサの構文診断・重複診断があれば、読み込み段もその結果で検査を止める。設定の I/O・ハッシュ・互換性の検査を省かない。

```rust
pub(crate) enum LimitKey { ProofSteps, MaxCallStack, WasmMemory, WasmFuel, WasmTransfer }
pub(crate) enum ConfigRole { Entry, Dependency }
pub(crate) fn parse_config_limits(
    module: &Module, role: ConfigRole,
) -> Result<LimitOverrides, Vec<Diagnostic>>;
```

**S04 値。** 共通の変換を `modules::settings` に置き、CLI はエラーの表示だけを担当する。エラーにしなかったものはすべて検証済み。

```rust
pub(crate) enum LimitValueError { Syntax, Range }
pub(crate) fn parse_steps(value: &str) -> Result<NonZeroU64, LimitValueError>;
pub(crate) fn parse_fuel(value: &str) -> Result<NonZeroU64, LimitValueError>;
pub(crate) fn parse_stack_size(value: &str) -> Result<NonZeroU64, LimitValueError>;
pub(crate) fn parse_wasm_size(value: &str) -> Result<NonZeroU64, LimitValueError>;
// 既存の cli::parse_size(value: &str) -> Option<u64> は公開の互換ラッパー。
```

proof/fuel は ASCII 十進、1〜u64::MAX。正符号、小数、空白、区切り、0、無制限の特別値は不可。先頭の 0 は許す。stack は ASCII の正整数に `KiB/MiB/GiB` を続け、u64 の積が正であること。wasm size はバイトだけ又は同じ単位、1 MiB〜4 GiB。積は checked_mul。32 ビットの構成でここから usize へ変換しない。wasm 非搭載でも設定の検証と値の報告は同じ。関数の属性は従来の値の検査を保つ。

**S05 検証済み指定。**

```rust
pub struct SizeLimitInput { pub text: String, pub bytes: NonZeroU64 }
pub struct LimitOverrides {
    pub proof_steps: Option<NonZeroU64>,
    pub max_call_stack: Option<SizeLimitInput>,
    pub wasm_memory: Option<SizeLimitInput>,
    pub wasm_fuel: Option<NonZeroU64>,
    pub wasm_transfer: Option<SizeLimitInput>,
}
```

両型は `modules::settings`、`Clone + Debug + PartialEq + Eq`。LimitOverrides の既定は全欄 None。メモリや CLI で構築する場合も同じ値の検証を行う。値の元位置は設定を検証するときに使い、診断の主位置にする。有効な値の出どころは選択のときに付ける。

**S06 読み込みの結果。** `LoadOutput` の既存欄と署名を保ち、`pub(crate) limits: LoadedLimits` を追加する。ソース表の行を隠さない。所有者の表は import 解決が採用した依存の構成時に埋める。パッケージ名ではなく設定モジュール ID で識別する。

```rust
pub(crate) struct LoadedLimits {
    pub(crate) entry: LimitOverrides,
    pub(crate) dependencies: BTreeMap<ModuleId, LimitOverrides>,
    pub(crate) dependency_owners: BTreeMap<ModuleId, ModuleId>,
}
```

keys は順に依存の設定モジュール ID、依存から来たソースのモジュール ID。値はそれぞれの設定と、その設定モジュール ID。検証した空の設定も表に入れる。依存の未設定鍵と欠けた所有者を区別する。依存のモジュールに所有者又は設定 ID がない場合は内部不変条件の失敗、利用者の不正設定の場合は読み込みの元診断と終了 2。ロードに誤りのある結果の空欄を既定値の選択へ渡さない。

**S07 出どころと解決済み値。**

```rust
pub enum ExecutionLimitSource { CommandLine, EntryPackage, Default }
pub struct ResolvedSizeLimit { pub text: String, pub bytes: u64, pub source: ExecutionLimitSource }
pub struct ResolvedFuelLimit { pub value: u64, pub source: ExecutionLimitSource }
pub struct ExecutionLimits {
    pub max_call_stack: ResolvedSizeLimit,
    pub wasm_memory: ResolvedSizeLimit,
    pub wasm_fuel: ResolvedFuelLimit,
    pub wasm_transfer: ResolvedSizeLimit,
}
```

`modules::settings` の上記は `Clone + Debug + PartialEq + Eq`。変更しない `proof::query::LimitSource::{Function(Span), CommandLine, EntryPackage, DependencyPackage, Default}` と `StepLimit { value: u64, source: LimitSource }` を証明の側で使う。実行の側には function/dependencyPackage を作れない。設定の製品既定値は `vm::DEFAULT_MAX_CALL_STACK` と `external::Limits::default()` から得る。サイズの設定値と CLI は元字面、既定値は既存の size_text 相当。値の等しさから出どころを逆算しない。

**S08 選択。**

```rust
pub(crate) struct ProofLimits {
    pub(crate) entry: StepLimit,
    pub(crate) dependencies: BTreeMap<ModuleId, StepLimit>,
    pub(crate) dependency_owners: BTreeMap<ModuleId, ModuleId>,
}
pub(crate) fn resolve_limits(
    loaded: &LoadedLimits, cli: &LimitOverrides,
) -> (ExecutionLimits, ProofLimits);
pub(crate) fn proof_limit_for_module(
    limits: &ProofLimits, modules: &ModuleTable, module: ModuleId,
) -> Result<StepLimit, InternalError>;
```

入口と User は入口予算、Package は所有者で引く。Prelude/Stdlib の本体の葉の判定は CLI・設定の値を継承せず、処理系既定値に従う。U04 で既定値が変わるときは標準本体の全件を新値で確認する。欄の観測の述語を作る前処理は .14 の `typeck::limits::FIELD_RELATION_BUILD_STEPS: u64 = 100_000` を共用し、製品既定値と切り離す。Config/PackageConfig を本体の所有元として渡したら内部不変条件違反。関数属性はこの後で呼び出し側ではなく本体の所有者へ重ねる。宣言の篩を依存から参照する入口の問い合わせも入口の予算である。単体の場合に無効な設定は読まない。project の場合は CLI がある場合も無効な下位の候補を先に拒否する。

## 入口・型検査・計上

**S09 EntrySpec。**

```rust
pub enum EntryForm { SingleFile, Project }
pub struct EntrySpec {
    pub path: PathBuf,
    pub display_name: String,
    pub root: PathBuf,
    pub requested: PathBuf,
    pub form: EntryForm,
}
```

既存と同じ Clone/Debug/PartialEq/Eq。EntryForm は Copy も持つ。`entry_spec(path: &Path) -> Result<EntrySpec, EntryError>` は署名を保つ。ディレクトリの requested/root は指定そのもの、path は main を補ったパス。ファイルの requested/path は同じ。型付き入力を main という名前で project にしない。ディレクトリ内の収集・メモリ・合成の各 root は [一覧](inventory.md) のとおり。

**S10 メモリと実ファイルの公開入口。**

```rust
pub fn check_files_in_project(files: &[(&str, &[u8])], opts: CheckOptions) -> CheckResult;
pub fn check_with_limits(
    entry: &EntrySpec, fs: &(dyn ModuleFs + Sync), opts: CheckOptions,
    cli: &LimitOverrides,
) -> CheckResult;
```

`check`・`check_path`・`check_files`・`check_text`・`check_text_on_current_thread` は変更しない署名。CLI 未指定の共通経路へ委譲する。メモリは最初の名前（空集合なら main.bnt）を入口、仮想 root `/root`。project の requested は仮想 root、単体は最初の名前。メモリ project に実 OS の設定を読ませない。

**S11 検査結果と内部の共通入口。**

```rust
// pipeline::CheckResult に追加
pub limits: Option<ExecutionLimits>,
// pipeline::CheckRequest（crate 内）
pub(crate) struct CheckRequest<'a> {
    pub(crate) options: CheckOptions,
    pub(crate) limits: &'a LimitOverrides,
    pub(crate) proof_attempts: bool,
}
pub(crate) fn check_reachable_with_details(
    entry: &EntrySpec, fs: &(dyn ModuleFs + Sync), request: CheckRequest<'_>,
) -> (CheckResult, CheckDetails);
pub(crate) fn check_with_source_origin(
    entry: &EntrySpec, fs: &(dyn ModuleFs + Sync), request: CheckRequest<'_>,
    origin: Option<DocOrigin<'_>>, bodies: StdlibBodies,
) -> (CheckResult, u64);
```

`CheckOptions { require_main: bool, deny_warnings: bool }` は変更しない。limits は読み込みを完了し解決済みなら型の拒否でも Some、構文・読み込み失敗で解決しなければ None。全 CheckResult 構築箇所で明示。調査目的の `proof_attempts` は既存の判定・採用順や問い合わせの予算を変えない。

**S12 型検査の内部入口。**

```rust
pub(crate) struct ProofCheckOptions<'a> {
    pub(crate) limits: &'a ProofLimits,
    pub(crate) record_attempts: bool,
}
pub(crate) fn typecheck_with(
    modules: &ModuleTable, asts: &[Module], sources: &SourceTable,
    resolved: &ResolveOutput, require_main: bool, bodies: StdlibBodies,
    proofs: ProofCheckOptions<'_>,
) -> (TypeckOutput, Vec<Diagnostic>);
```

`typecheck` と `typecheck_with_interval_observations` の署名を変えない。直接の読者が同じ project の予算を必要とする場合は同じ内部経路を選び、対になる入口の期待と比較する。型検査の本文は `Body` を作るときに所有者の値を一度保持し、`context.rs` の義務と `solve.rs::join_limit` に同じ値を渡す。関数でない本体・ラムダ・実装メソッドの扱いを広げない。候補の型を作るための補助問い合わせでも失敗を成功へ変換しない。固定の構築/下げの予算は [検査の表](checks.md#固定の内部予算)で別に扱う。

**S13 記録の型。**

```rust
pub enum ConditionAttempt { Narrowed, Full, Reduced }
pub enum ConditionRoute { Value, Type }
pub struct ConditionQuery {
    pub attempt: ConditionAttempt,
    pub route: ConditionRoute,
    pub leaf: LeafRecord,
}
pub struct ConditionWork {
    pub obligation: u32,
    pub total_used: u64,
    pub queries: u64,
    pub attempts: Option<Vec<ConditionQuery>>,
}
// TypeckOutput に追加
pub condition_work: Vec<ConditionWork>,
// pipeline::proof_steps::ProofStepsSummary に追加
pub work: ProofWorkSummary,
pub struct ProofWorkSummary {
    pub queries: u64,
    pub total_used: u64,
    pub max_per_condition: u64,
    pub condition_details: Option<Vec<ConditionWorkDetail>>,
}
pub struct ConditionWorkDetail {
    pub location: Span,
    pub symbol: String,
    pub alias: Option<String>,
    pub total_used: u64,
    pub attempts: Vec<ConditionQuery>,
}
```

`Condition*` は typeck（LeafRecord と同じ公開境界）で保持する。選択済みの葉は既存の `refine_leaves` のまま。集計の単位は問いを立てた篩の義務一つ（位置が同じでも別の義務は別行）。値・型の経路、絞った文脈、全節、必要なときの事実を減らした文脈で**実行した問い合わせだけ**を加算する。全節は文脈が同じなら再試行なし、行った場合は新予算。自明・問い合わせ構築不能・debug_assert の照合は問い合わせ 0 とし、明示計測で必要な範囲を別記する。不正証明書は内部失敗であり数え落として成功にしない。合計の加算のあふれを隠さず内部の報告にする。文脈・判定・証明書をログ用に複製しない。公開の詳細に内部 ID は出さない。所有者別の measures と旧 R60 欄は維持。標準本体の記録・合流・スロットの補助は既存報告と同様に対象外で、実時間はそれらを含む。

## CLI と起点

**S14 run/check の型。** `cli::Options`（既存欄は下記以外も維持）へ `pub proof_steps: Option<NonZeroU64>`、`pub path_registrations: PathRegistrations`、`pub preflight: Option<PreflightFormat>` を追加する。`WasmOptions` の既存欄を保ち、`pub(crate) memory_text: Option<String>` と `pub(crate) transfer_text: Option<String>` を足す。max_call_stack の既存二欄は保持し、解析時に一度だけ値を決める。強制にはパイプラインで選んだ値だけを使う。

**S15 test/fmt の型。** `cli::tools::args::PathArgs` に `pub proof_steps: Option<NonZeroU64>`、`pub path_registrations: PathRegistrations`、`pub preflight: Option<PreflightFormat>`、`pub max_call_stack_text: Option<String>` を追加。fmt は値を一切受理しないため全て None/未登録。`parse_test_invocation` と公開の `parse_path_args` で同じ規則を使う。

**S16 共通の引数形。** `--proof-steps=N` は run/check/test に一度。別引数は現行の既知値の走査規則で消費するが、使い方の誤りとする。パス以後の run の引数を奪わない。重複、0、+1、u64 を超える値、分離指示を拒否。現行の allow-effects の例外と wasm の対象コマンドは変えない。認識済みの `--report=json` があれば既存の usageError、なければ二行と終了 2。予約の doc コマンドを起動しない。

**S17 起点指定の型。** `runtime::run` に置く。単純な文字列は構文の検証前に型へ入れない。実パスの存在とリンクはスナップショットを作る段階で検証する。

```rust
pub enum RegistrationPath {
    Absolute(crate::types::scope::PathPattern),
    HomeRelative { suffix: Vec<String>, kind: crate::types::scope::PathKind },
}
pub enum SecretsRegistration { Unspecified, Empty, Patterns(Vec<RegistrationPath>) }
pub struct PathRegistrations {
    pub work: Option<RegistrationPath>,
    pub tmp: Option<RegistrationPath>,
    pub secrets: SecretsRegistration,
}
pub enum RegistrationError {
    Work(String),
    Tmp(String),
    Secrets(String),
}
```

全て Clone/Debug/PartialEq/Eq、PathRegistrations の既定は未登録。語は絶対形又は `~`、`~/...`。既存の `PathPattern` で検証し、`.. / 途中のドット / 空要素 / 余分な末尾のスラッシュ / 一般 glob / 非 UTF-8 / NUL / 逆斜線 / 起点の自己参照` を正常化する前に拒否する。work/tmp は exact の既存ディレクトリのみ。一つずつ。`--secrets=` 一回なら明示空、一回以上の非空は一引数が一 exact/tree（末尾 `/**` だけ）。空と非空、二つの空は拒否する。秘密の範囲は絶対の語を一覧へ保存する。既存の幹はリンクを一度解決し、未作成の幹は、存在する最長の親までを解決して検証済みの接尾辞を加える案（J-R70-5 で確認）。権限・I/O・リンク切れを未作成扱いしない。下位リンクによる実体の隔離を約束しない。

**S18 スナップショット。**

```rust
pub enum RunInputError {
    Input(std::io::Error),
    Registration(RegistrationError),
}
pub fn run_input_registered(
    entry: &EntrySpec, arguments: Vec<String>, working_directory: PathBuf,
    registrations: &PathRegistrations,
) -> Result<RunInput, RunInputError>;
```

従来の `run_input` の署名を保持して空登録で同じ経路へ渡す。HOME は一起動一度の値を解決し、home が取得不能なら未束縛。明示 `~/...` が解決不能なら登録の誤り（終了 2）とする。物理 scriptDirectory は実スクリプトの正規化後の親、単体 root は同じ親、project root は指定元 root の正規化。test は複数の入口で cwd/home/work/tmp/secrets を実行直前に再取得しない。最初に共通の基準を固定し、root を正規化した指定元ごとに保持し、各 doc は元 RunInput を継承する。check 側は非実行で各入口の観測を行い、固定値と名乗らない。

**S19 実行の準備の照合。**

```rust
pub(crate) fn check_run_bases(
    program: &CompiledProgram, test: Option<&TestTarget>, env: &PathEnv,
) -> Result<(), Box<RunEnd>>;
```

取りまとめの承認（2026-11-28）: `clippy::result_large_err` のため `Box` にした。

既存の `preparation_failure` を共通化する。テストの target の proto/main と `entry_bases` の参照を変えず、欠けは内部、必要だが未束縛は R0302（終了 1）。確認を出した後で初めて気付く形を作らない。VM 起動前の同じ値を確認と実行へ渡す。出力先の書込み失敗では実行しない。

**S20 実行の上限。** `ExecutionLimits` の四欄から `VmConfig.max_call_stack_bytes` と `external::stats::ExecutionOptions.limits` の memory/fuel/transfer を作る。同じ起動内で統計の古い overrides は CLI 指定の真偽のまま、値は実際に適用した値。test の複数 Target が異なる設定を持つ場合に、一つの上限へまとめて偽の統計を出さない。J-R70-14 で次の形を確認する。従来のトップレベル limits/overrides は各 Target の値が同じなら維持し、異なれば両欄 null と `targetLimits`（順に `{requestIndex, entry, limits, overrides}`、その limits/overrides は既存の三鍵）を追加する。

## 報告

**S21〜S22 非実行の基本。** S21 は `checkReport` 版 1。成功条件・既存の `contracts.version=1`、`basis=declaredUpperBound` と既存の欄の型を維持。使用法の誤りの形を変えない。limits が未解決なら null。S22 は `test --check` の版 1 の各 Target のみ同欄。版 2（doc）の既存の contracts/proofSteps/limits の省略を維持。状態、実行なし、順序、元位置と診断の対応を維持する。

J-R70-15 の案では版を上げず、選択できた各 Target に任意欄 `entryForm: "singleFile" | "project"` と `rootSource: "entryParent" | "projectRoot"` を組で足す。未選択の使用法エラーには足さない。`targets[].requestIndex` で `requestedTargets[].requestIndex` と結び、元パスは `requestedTargets[].path`、解決した入口と読み込みの root は既存の `entry`・`root` に置く。test で一つのディレクトリから選ぶ複数対象は同じ requestIndex。doc の版 2 は Target の組だけを足し、例は既存の対象 ID と元のソース位置で結び付ける。root の由来を表す値は S27 と共通で、単体は `entryParent`、project は `projectRoot` とする。この報告の `root` は読み込みの root であり、S27 で実行時に固定する絶対パスとは限らない。

**S23 上限の JSON。** `limits` に `maxCallStack, wasmMemory, wasmFuel, wasmTransfer`。サイズは `{value: string, bytes: integer, source: string}`、燃料は `{value: integer, source: string}`。source は `entryPackage/commandLine/default` のうち一つ。依存は四上限を持たない。旧 `for_test_check()` は廃止。

**S24 証明の JSON。** `proofSteps` の旧欄 `counting, limit, packages, functions, conditions, maxUsed, measures` を維持。limit は `{value: integer, source: string}`、source は S07 の五値。package の識別は alias（表示用の同名 package を併記）。関数の location は元の関数名、属性エラーは属性位置。新しい `work` は `{queries: integer, totalUsed: integer, maxPerCondition: integer}`。実測を選んだ場合だけ下記を加える。型検査前は proofSteps が null。

```text
proofSteps.work.conditionDetails: array of
  {location, symbol: string, alias: string | null, totalUsed: integer,
   attempts: [{context: narrowed | full | reduced, route: value | type,
               outcome: proved | refuted | unproved | stepsExceeded | representation,
               used: integer, limit: {value, source}, certificateNodes: integer}]}
```

location は既存の `location_value` の形、篩の義務の元ソース位置。同位置の複数行を別として数える。条件行の順は義務順、問い合わせは実行順。測定専用の製品公開 CLI は追加せず、取りまとめが開発用 `BENITOITE_DEV_PROOF_ATTEMPTS=1` で `check --report=json` を実行する。`cli::CliEnv` に `pub dev_proof_attempts: bool` を追加し、既定は false。`read_development_environment` から設定し、S11 の request を作る。`BENITOITE_DEV_IO_MODE` と同様にデバッグと最適化したビルドの両方で読み、`BENITOITE_DEV_PANIC` のビルド条件は使わない。無指定では詳細欄とその割当てを省く。不正値は既存の開発環境の誤りの扱いに合わせる。check/run の測定用だけのチェックを追加しない。

**S25〜S27 実行前確認の形式。** S25 は `pub enum PreflightFormat { Text, Json }`（Clone/Copy/Debug/PartialEq/Eq）と `--preflight=text|json`。run と実行する test/doc に一度。診断の形式とは独立し、標準エラー出力へ出す。JSON は一対象一行、text は同じ値を見出しと行で表示。どちらも opt-in、確認待ちをせず自動続行する。test は既存の全体の許可照合の前後関係を保ち、対象を実行する前の準備の時点で出す。先に拒否した対象の成功確認を出さない。

S26 は一対象の形。ここでの `executed: false` は報告時点であり、この後の成功や停止を表さない。test の対象ごとに function 名、doc は元例の位置の見える名前、main は null。declaredEffects は既存の契約に含まれる正規の効果名 ID の表示名の重複なし配列。`contracts` は宣言上限だけを載せる。型検査の段で元位置を描画し、起点を持つ宣言の原子の解決だけを実行前に行う。allowEffects は null 又は `{source:"commandLine", names: string[]}`。ここには証明書番号を含めない。

```text
{schemaVersion: 1, kind: "runPreflight", executed: false,
 requested: string, entry: string, root: string,
 targetKind: "main" | "test" | "doc", target: string | null,
 declaredEffects: string[], allowEffects: object | null,
 contracts: PreflightContractsJson,
 limits: ExecutionLimitsJson, proofSteps: ProofStepsJson,
 pathBases: FixedPathBasesJson}
```

S26 の `contracts` は `{version:1,basis:"declaredUpperBound",atoms:[{name,written,scope,origins,fixed}]}`。最初の四欄は check の `contracts.atoms[]` と同じ型。 `fixed` は絶対形・Top 等は null、起点に基づく範囲は `{at:"run",path:string}`、secrets は `{at:"run",name:"secrets",count:integer}`。必要な起点の未束縛は S19 で拒否し、値のないまま固定と表示しない。展開したパスと元字面を交換しない。

S27 は `pathBases`。形は `{at:"run", root, cwd, home, work, tmp, secrets}`。root/cwd/home/work/tmp は `{source,path}`、path は解決済み文字列又は null。取得できなかった home は `homeEnvironment` と null にし、任意の work/tmp の未登録とは分ける。source は S09 由来の `entryParent/projectRoot`、`workingDirectory`、`homeEnvironment`、`commandLine`、`notRegistered`。secrets は `{name:"secrets",source,count}`、未指定は notRegistered と count null、空は commandLine と 0。公開の既定出力と確認の両方で秘密のパスの列は出さない。詳細の元一覧は起動側の引数と解決済み `RunInput.path_env` にあり、プロセス内の診断は既存の表示規則。check の既存の observed は `at:"check"` と path 又は未確定理由。check 時点と実行の値の一致を要求したとは報告しない。

## 診断

**S28 E0901。** 既存の未知欄。主位置は鍵。例は `allow-effects ""`、`proof-step "100"`。`block=limits`、許される鍵の一覧はそのブロックの役割から得る。依存に既知の入口限定鍵を書いた場合は未知扱いにせず E0931。

**S29 E0902。** 既存の重複。二つ目の鍵又は limits 開きが主位置、最初が補助。重複した値を後勝ちにしない。

**S30 E0930。** Check、`invalid value for limit \`{key}\`: {reason}`、ラベル `invalid limit value`。構文上は正しい文字列の全体が主位置。reason は形式と境界を示す定型文（decimal / stack units / wasm size）。展開した値全体への書換え案を出さない。非文字列・補間・値なしは構文段の E0201 とし、予期しない字句（欠落ならその位置）を示す。

**S31 E0931。** Check、`\`{item}\` is not allowed in {place}`、ラベル `invalid placement`。limits の誤位置ではヘッダの語、依存側の入口限定鍵は鍵が主位置。place は `a starting file`・`an imported module`・`a dependency package` 等の固定文。設定内の dependency/package 欄に置いた既知の上限は鍵を指し、限度ブロックへ移す案内はその場に書ける場合だけ。J-R70-2 の推奨形は既存の E0909/E0910 を変更しない。

**S32 E0932。** Check、`dependencies require a project entry`、ラベル `dependency in a single-file entry`。dependency の語が主位置、案内は `specify the project directory`。ファイル指定に隣の設定への警告を加えない。language の互換検査は残す。package add/update の他ファイルへの生成は既存 E0927 を用いる。

**S32a E0933。** S32 の補足。Check、`` documentation example needs unobserved settings `{path}` ``、ラベル `dependency not loaded by the original entry`。文書例が元の入口の検査で観測しなかった設定を必要とするときの準備エラーである。依存宣言から設定を要求した場合は依存の別名が主位置。案内は `Declare the dependency in the original project entry or its settings, not only in the documentation example. This preparation error cannot satisfy a documentation example's expected static error.`（2026-11-27 の設計者の決定）。

**S33 保持する失敗の組と既存診断の文言。** E0474（条件が示せない/反例）、E0475（steps/出どころ/版）、E0481（係数表現外）、E0519・W0406・E0512 の位置と分類、R0302・CLI 使用法の状態を保持。不正証明書、所有者が消えた等の内部失敗と利用者の設定誤りを交換しない。E0474 の入れ子位置で値全体への help を出さず、元の位置のバイト範囲を報告する。英語の文は `diag::codes` と `cli::text` に集める。

S33 の文言の更新は二つ。E0912 の主文は「`package.bnt` can contain only `language`, `dependency`, `package`, and `limits`」（各語をバッククォートで囲む）。主位置、ラベル、終了状態は保持。E0927 の `entry` の案内は `specify a project directory containing main.bnt, or create package.bnt`。主文の符号や編集の条件は変えない。

## 収集と文書例の追加署名

**S34 収集した実行の共通基準。** `runtime::run` に置く。基準を固定する関数と、入口だけを選ぶ関数を分ける。

```rust
pub(crate) struct RunBases {
    pub(crate) working_directory: PathBuf,
    pub(crate) cwd: crate::types::scope::Path,
    pub(crate) home: Option<crate::types::scope::Path>,
    pub(crate) work: Option<crate::types::scope::Path>,
    pub(crate) tmp: Option<crate::types::scope::Path>,
    pub(crate) secrets: Option<Vec<crate::types::scope::PathPattern>>,
}
pub(crate) fn resolve_run_bases(
    working_directory: PathBuf, registrations: &PathRegistrations,
) -> Result<RunBases, RunInputError>;
pub(crate) fn run_input_at(
    entry: &EntrySpec, arguments: Vec<String>, bases: &RunBases,
    project_root: Option<&crate::types::scope::Path>,
) -> Result<RunInput, RunInputError>;
```

project_root は正規化した選択元を入口群が共有するための引数であり、CLI からの上書きではない。単体で Some、project で入口の選択元と異なる値を渡さない。None の project は通常の一入口の経路で選択元から解決する。

**S35 文書例の設定の写し。** `modules::settings` の `pub(crate) struct ConfigSnapshot { pub(crate) files: BTreeMap<PathBuf, Arc<[u8]>>, pub(crate) missing: BTreeSet<PathBuf> }`。読み込みで観測した path とバイト又は不在を保持する。path は `read_config` が読むファイルの実パス（既存の表示名とは別）。`LoadOutput` と `pipeline::CheckDetails` に `pub(crate) config_snapshot: Option<ConfigSnapshot>` を追加する。文書例を行う経路だけ `CheckRequest` に `pub(crate) capture_config: bool` を立てる。通常の実行や全比較で二重確保しない。既存の `VirtualInput::new` を保ち、`pub(crate) fn with_configs(self, snapshot: &'a ConfigSnapshot) -> Self` を足す。既知の設定の `list_dir` と `read_file` は同じ有無・バイトを使う。未知の設定を読む必要が出たら例の準備を失敗として返す。元入口自身が設定不正のときは E093x 等の元診断を返し、例を空の設定として成功扱いしない。位置を例のソースへ変換するのは仮の本文だけで、設定や依存の診断は変換しない。依存の通常モジュールまで全実行で固定したとは説明しない。

S01〜S35 のうち S21/S22、S25/S26/S27 はそれぞれ独立に数える。合計 35 項目。
