# R30 の完全署名（下書き）

2026-11-17。[detail.md](detail.md) の第4節に当たる。R30 で新しく置く・変える Rust の型（enum の構成子と欄を含む）と公開の関数の署名を固定する。R40・R50・R60 が読む形を先に固定する。各項に Lean の対応する定義の名前を添える（`L/` は `formal/Benitoite/Release/Refinement/`）。

再開4（2026-11-17、Claude の独立レビュー RV-R30-plan-claude の処置）で、第6節（`CoreProgram` の発行を持つ効果の集合と IR の検査器、J-R30-10 の根拠）、第8.0節・第8.1節・第8.2節・第8.4節（Map の鍵・Set の要素の代わりの鍵、sort の無い層、`Ty::Rigid`・`Ty::App`、`ObservesUnobserved` の定義、根拠の引用先）、第11節を改めた。再開3（2026-11-17、二回目の処置の確認の今回所見1と R30.05 の実装で見つかった不足）で、第6節（`EffectDef.issuers`）、第8.0節〜第8.2節（関数の型パラメータの位置を写さない `CheckNode::Unobserved`）、第11節を改めた。再開2（2026-11-17、処置の確認の再所見1・2）で、第8.0節〜第8.3節・第8.5節・第11節を改めた（宣言した構成子の欄型を渡す `DeclaredTypes`、環境の変数の型を渡す `EnvLocal`・`ExternalParams`）。再開1（2026-11-17、RV-R30-plan の処置）で、第4.1節・第4.2節（所見6・7）、第8節（所見1〜4）、第9節（所見5）、第10節（所見9）、第11節を改めた。R30.01〜.03 は済み（`r30.01`〜`r30.03/results.md`）であり、第1節〜第3節は実装した形である。

「確かめた」は基準のソースを読んで、既存の型・関数と矛盾しないことを確かめた形である。「未確定」は R30 の最初の群（方式の確認）で確かめる形であり、確かめる単位を書く。どの単位も、本書の型の欄・構成子・関数の引数と戻り値を変える必要が生じたら、実装を進めずに報告する（units.md の止める条件 (1)）。非公開の補助の関数と型は自由に足してよい。

## 1. 範囲の式と起点: 新しいモジュール `src/types/scope/expr.rs`（R30.01）

`src/types/scope.rs` に `pub mod expr;` を足す（`ip_text` と同じ形の子のモジュール）。確かめた: `src/types/scope/` に `ip_text.rs`・`tests.rs` があり、子のモジュールを置ける。

```rust
/// 相対形の起点。設計書 01-07「閉じた範囲引数」のパス変数と一対一（D54・U02 S16）。
/// Lean の `PathBase`（L/ScopeSyntax.lean）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PathBase { Root, Cwd, Home, Work, Tmp }

/// 範囲の式。絶対形の原子・起点からのパスの条件・secrets の一覧。
/// Lean の `RangeExpr`（L/ScopeSyntax.lean）。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RangeExpr {
    Absolute(super::Range),
    Based(PathBase, super::PathPattern),
    Secrets,
}

/// 実行ごとに一度解決して固定した基準（D54）。全ての語は根からの要素列。
/// Lean の `PathEnv`（L/ScopeSyntax.lean）と `PathEnv.Valid`（L/PathResolution.lean）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathEnv {
    root: super::Path,
    cwd: super::Path,
    /// R30.01 では必須の `Path`。R30.04a で `Option` へ変える（J-R30-9。HOME の無い環境では None）。
    home: Option<super::Path>,
    work: Option<super::Path>,
    tmp: Option<super::Path>,
    /// None は未指定、Some(空) は明示の空一覧（D60）。要素は絶対形のパスの条件。
    secrets: Option<Vec<super::PathPattern>>,
}

/// At の対象の入力。Lean の `TargetInput`（L/ScopeSyntax.lean）。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TargetInput {
    Absolute(super::Target),
    /// cwd からの要素列（`.` は空列）。
    RelativePath(Vec<String>),
    /// home からの要素列（`~` は空列）。
    HomePath(Vec<String>),
}
```

```rust
impl RangeExpr {
    /// Top。`RangeIndex::TOP` と同じ一つの表現の中身。
    pub const TOP: RangeExpr = RangeExpr::Absolute(super::Range::Top);
    /// Lean の `RangeExpr.FitsKind`。起点付きと secrets はパスだけ。
    pub fn fits_kind(&self, kind: super::Kind) -> bool;
    /// 起点。Lean の `RangeExpr.base?`。
    pub fn base(&self) -> Option<PathBase>;
    /// 一原子の被覆。外側を self とする。Top は全てを覆う。起点付きは同じ起点の同じ種類の
    /// パスの条件だけを覆う。secrets は secrets だけを覆う。異なる起点の解決先が同じでも覆わない
    /// （D56・DET-R08）。Lean の `RangeExpr.Covers`（L/Atoms.lean）。
    pub fn covers(&self, inner: &RangeExpr) -> bool;
    /// σ で解決した絶対形の原子の列。起点が未束縛・secrets が未指定なら None。
    /// Lean の `RangeExpr.resolve`（L/PathResolution.lean）。
    pub fn resolve(&self, env: &PathEnv) -> Option<Vec<super::Range>>;
    /// 名前に続ける表示（`Range::suffix` と同じ書式。起点付きは `"{cwd}/data/**"` のように
    /// 起点の名前を前に付け、root は `"data/**"` ではなく `"{root}/data/**"` と明示する（D55 の
    /// 「契約表示は root を明示」）。secrets は `"{secrets}"`）。
    pub fn suffix(&self) -> String;
}

impl PathEnv {
    /// 全ての語が整形式であることを確かめて作る（Lean の `PathEnv.Valid`）。
    /// secrets の各条件は絶対形であること。失敗は `InvalidScope::Path`・`PathPattern`。
    pub fn new(
        root: super::Path,
        cwd: super::Path,
        home: Option<super::Path>,   // R30.04a で変える
        work: Option<super::Path>,
        tmp: Option<super::Path>,
        secrets: Option<Vec<super::PathPattern>>,
    ) -> Result<PathEnv, super::InvalidScope>;
    /// Lean の `PathEnv.lookup`。
    pub fn lookup(&self, base: PathBase) -> Option<&super::Path>;
    /// Lean の `σ.secrets`。
    pub fn secrets(&self) -> Option<&[super::PathPattern]>;
}

impl TargetInput {
    /// Lean の `TargetInput.resolve`。絶対形はそのまま、相対形は cwd、home 形は home から。
    /// home が未束縛なら None（R30.04a で戻り値を `Option` へ変える。Lean の `resolveTargetSnapshot` の
    /// None の腕に当たる。J-R30-9）。
    pub fn resolve(&self, env: &PathEnv) -> Option<super::Target>;
    /// Lean の `TargetInput.base?`。
    pub fn base(&self) -> Option<PathBase>;
}

/// σ が無い（旧 API）・有る（At）のどちらでも使う所属。Lean の `SnapshotMem`。
/// None のときは絶対形だけが所属を持つ。
pub fn snapshot_member(
    env: Option<&PathEnv>,
    kind: super::Kind,
    range: &RangeExpr,
    target: &super::Target,
) -> bool;
```

`src/types/scope.rs` に足す二つの関数（確かめた: `Path` は要素列の非公開の欄を持ち、`PathPattern` は `stem()`・`kind()` を持つ）。

```rust
impl Path {
    /// 要素列から作る。各要素が `Path::parse` の要素の条件（空・`.`・`..`・NUL・`\` でない）を満たすこと。
    pub fn from_parts(parts: Vec<String>) -> Result<Path, InvalidScope>;
    /// 二つの要素列をつなぐ。Lean の `base ++ s`。
    pub fn join(&self, rest: &[String]) -> Path;
}
impl PathPattern {
    /// 起点の語を幹の前へ付ける。Lean の `PathPattern.atBase`。
    pub fn at_base(&self, base: &Path) -> PathPattern;
}
```

## 2. 文字列の解析: 新しいモジュール `src/types/scope/text.rs`（R30.02）

```rust
/// パターンの文字列を範囲の式として読む。Lean の `parsePatternText`（L/AtInput.lean）。
/// パス: 絶対形、`{root}`・`{cwd}`・`{home}`・`~`・`{work}`・`{tmp}` からの形、`{secrets}`、
/// 裸の相対形（`data/a`・`./data/a`・`.`・`./**`。root から）。`..`・途中の `.`・空の要素・
/// 余分な末尾の `/`・`~user`・未知の `{name}` は None。ホストは `HostPattern::parse` と同じ。
/// endpoint は文字列の書き方を持たないので None。
pub fn parse_pattern_text(kind: super::Kind, text: &str) -> Option<super::expr::RangeExpr>;

/// 対象の文字列を読む。Lean の `parseTargetInput`（L/TargetText.lean）。
/// パス: `/` と絶対形、`.` と `./` で始まる形と裸の相対形（cwd から）、`~` と `~/` で始まる形
/// （home から）。`~user`・`..`・途中の `.`・空の要素・余分な末尾の `/` は None。
pub fn parse_target_text(kind: super::Kind, text: &str) -> Option<super::expr::TargetInput>;
```

旧 API の入口（`checked_scope::check_path` の `PathPattern::parse`・`Path::parse`）は変えない。Lean の `ScopeDelta.parsePattern_eq`（`= parseAbsolutePathPattern`）のとおり、絶対形の読み方は新しい解析と同じ定義である。R30.02 で、絶対形の入力について `parse_pattern_text(Kind::Path, s)` と `PathPattern::parse(s).map(Range::Path)` が一致する試験を置く。

## 3. 型の範囲の添字（`src/types/builtin.rs`、R30.03）

```rust
// 非公開の中身を変える。
enum Index {
    Fixed(super::scope::expr::RangeExpr),   // 旧: Fixed(super::scope::Range)
    Var(u32),
    Clause { clause: crate::base::NodeId, index: u32, kind: super::scope::Kind },
}

impl RangeIndex {
    pub const TOP: Self;                                     // 変えない（None）
    /// 絶対形の原子から作る。旧の署名を保ち、`RangeExpr::Absolute` へ包む。
    pub fn fixed(range: super::scope::Range) -> Self;        // 変えない
    /// 範囲の式から作る（新）。`RangeExpr::TOP` は `TOP` にそろえる。
    pub fn fixed_expr(range: super::scope::expr::RangeExpr) -> Self;
    /// 閉じた添字の範囲の式（変える。旧: Option<&scope::Range>）。範囲変数・節の変数は None。
    pub fn range(&self) -> Option<&super::scope::expr::RangeExpr>;
    /// 閉じた絶対形の原子（新）。起点付き・secrets・変数は None。
    pub fn absolute_range(&self) -> Option<&super::scope::Range>;
    /// 署名の範囲変数を閉じた範囲の式の列で具体化する（変える。旧: &[scope::Range]）。
    pub fn instantiate(&self, ranges: &[super::scope::expr::RangeExpr]) -> Self;
    /// 被覆（中身だけ変える）。Fixed どうしは `RangeExpr::covers`。他の腕は変えない。
    pub fn covers(&self, inner: &Self) -> bool;
    pub fn covers_at_clause_boundary(&self, inner: &Self, closing: &[crate::base::NodeId]) -> bool; // 変えない
    pub fn suffix(&self) -> String;                          // Fixed は RangeExpr::suffix
    pub fn suffix_named(&self, names: &[String]) -> String;  // 同上
    pub(crate) fn allocation_bytes(&self) -> usize;          // 起点付きの幹の文字列を数える（保守的な上限）
}
```

`range()` の戻り値の型を変えるので、`.range()` の読者（基準で `src` の試験の外に25箇所。`bytecode/codegen/emit.rs` 5・`types/signature.rs` 4・`refinterp/eval.rs` 4・`types/mod.rs` 3・`typeck/solve.rs` 2・`typeck/decls.rs` 2・`ir/decision/arena.rs` 2・`typeck/scoped_calls.rs` 1・`ir/check.rs` 1・`cli/inspection.rs` 1）と、`instantiate` の呼び出し元は、型の誤りで全て洗い出される。各読者を「範囲の式のまま使う」「絶対形だけを受け、起点付きは明示の誤り（診断か `Stop::Internal`・`InternalError`）」に分け、`r30/r30.03/readers.md` に書く。`is_none()` だけの読者（開いているかの判定）は意味が変わらない。

## 4. 実行時の範囲の列（R30.03・.06〜.08）

### 4.1 閉じた列の要素の型（R30.03。確かめた形）

```rust
// src/bytecode/program.rs
pub struct BuiltinRef {
    pub id: BuiltinId,
    /// 型検査で受理し、コア IR から保存した範囲の列（変える。旧: Vec<scope::Range>）。
    /// R30.03 の後は `Vec<RangeExpr>`、R30.06 で開いた位置を表す `Vec<RangeArg>`（4.2）へ置き換える。
    pub ranges: Vec<RangeArg>,
    pub arity: u16,
    pub capability: Capability,
    pub op: Option<OpIdx>,
    /// 通常の引数（`arity` 個）の後に置く隠れた値の個数（新、R30.06）。範囲の値（`RangeArg::Hidden` の数）、
    /// 続けて `Refinement.check` の環境の値（第8.1節の `EnvSource::Hidden` の数）。生存情報と VM は
    /// `arity + hidden` 個を読む。
    pub hidden: u16,
    /// `Refinement.check` の検査の計画（第8節）。他の組込みは None（新、R30.24）。
    pub refine: Option<std::sync::Arc<crate::types::check_plan::RefineCheckPlan>>,
}

// src/builtins/iface.rs（CallCtx・PureCtx・IoCtx の範囲の列の要素を変える）
pub fn with_ranges(self, ranges: &'c [crate::types::scope::expr::RangeExpr]) -> Self;
pub fn ranges(self) -> &'c [crate::types::scope::expr::RangeExpr];          // PureCtx
pub fn ranges(&self) -> &'c [crate::types::scope::expr::RangeExpr];         // IoCtx
/// `Refinement.check` の計画（新。他の組込みでは None）。
pub fn refine_plan(self) -> Option<&'c crate::types::check_plan::RefineCheckPlan>; // PureCtx
/// `Refinement.check` の環境の値（隠れた値のうち範囲の値の後ろ。新、R30.24）。
pub fn hidden_values(self) -> &'c [Value<'e>]; // PureCtx
```

### 4.2 開いた列の受け渡し（R30.06〜.08。未確定）

推す方式（J-R30-1 の案 A、第9節）: 範囲パラメータを、型クラスの辞書と同じく**隠れた引数**として渡す。範囲の値は、プログラムの範囲の表（新しい `CompiledProgram.ranges: Vec<RangeExpr>`）の番号を持つ `Value::Int` とする。言語の型を持たず、言語の値として観測できない。GC が辿る対象を持たないので、ヒープの不変条件に触れない。

```rust
// src/bytecode/program.rs
/// 組込みの範囲の列の一つの位置。閉じた式か、呼び出しの隠れた範囲の引数の何番目か。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RangeArg {
    Closed(crate::types::scope::expr::RangeExpr),
    /// 呼び出しの引数の並びの、通常の引数の後に置いた範囲の値の何番目か。
    Hidden(u16),
}
pub struct CompiledProgram {
    // 既存の欄に加える
    /// 範囲の値（`Value::Int` の番号）が指す閉じた範囲の式の表。番号は u32 に収まる。
    pub ranges: Vec<crate::types::scope::expr::RangeExpr>,
}
pub struct Proto {
    // 既存の欄に加える
    /// 隠れた範囲の引数の個数。辞書の後、通常の引数の前に置く。
    pub range_params: u16,
}
```

- 呼び出しの並び: `[辞書..., 範囲の値..., 通常の引数...]`。範囲パラメータを持つ関数・メソッド・操作の節の本体は、宣言順の範囲の値をこの位置で受ける。
- 閉じた具体化は、範囲の表へ登録して `LOAD` の定数（`ConstDesc::Int(番号)`）で置く。開いた具体化（呼出し元の範囲変数）は、呼出し元の隠れた範囲の引数のレジスタを写す。
- 閉包: ラムダが外側の範囲変数を使うなら、範囲の値を通常の捕捉と同じく捕える（コード生成の捕捉の鍵に範囲変数を足す）。
- 組込みの呼び出し: `BuiltinRef.ranges` の `Hidden(i)` は、引数の並びの `arity + i` 番目の範囲の値を読む。VM は範囲の表を引いて閉じた列を作り、`CallCtx::with_ranges` へ渡す。範囲の表の外の番号・整数でない値は `Stop::Internal`。生存情報（`src/bytecode/liveness.rs` の `Opcode::Prim`・`Opcode::Io` の腕）は `arity + hidden` 個を読む使用として数える。待つ IO（`src/vm/dispatch/tasks/io.rs` の `call_ranges`）は、開始と完了の両方で、待つタスクの枠に残る同じ引数の並びから `Hidden` を読み直す（完了の処理は既に `args` で同じ枠から通常の引数を読み直している。枠は待つ間変わらない）。
- 組込みを値として使う（`ValKind::Builtin` で開いた列）: 開いた位置の範囲の値を捕えた閉包にする（`builtin_value` の鍵に開いた位置の数を足す）。

配置の表（所見6）。呼び出しの種類ごとに、レジスタの並びと、誰がどれを数えるかを固定する。

| 呼び出し | レジスタの並び（base から） | 数える欄 | 読む処理 |
|---|---|---|---|
| 利用者の関数（`Call`・`TailCall`） | 関数値、辞書（`dict_params`）、範囲の値（`Proto.range_params` 個）、通常の引数 | 呼び出しの `n` は辞書＋範囲の値＋通常の引数 | `src/vm/dispatch.rs` の既存の枠の作り方（変えない）。本体は範囲の値を辞書の後のレジスタで受ける |
| メソッド（`Method`・`TailMethod`） | 辞書、メソッドの辞書、範囲の値、通常の引数 | 同上（メソッドの範囲パラメータの数を `MethodInfo` から引く。欄が無ければ R30.07 で止める） | 同上 |
| 操作（`Perform`） | 辞書、範囲の値、通常の引数 | 操作の arity に範囲の値を含める（`OpInfo.arity`） | 節の本体は節の枠の同じ位置で受ける（`src/vm/dispatch/handlers.rs` の `invoke_clause`） |
| 組込み（`Prim`・`Io`） | 通常の引数（`arity` 個）、範囲の値、環境の値 | `BuiltinRef.arity` と `BuiltinRef.hidden` | `execute_builtin` と `call_ranges` が `Hidden(i)` を `arity + i` から読む。生存情報は `arity + hidden` |
| 組込みを値にした閉包 | 閉包の捕捉に範囲の値と環境の値を置き、呼び出しで組込みの並びへ並べ直す | `builtin_value` の鍵に開いた位置の数を足す | コード生成が作る小さな原型（既存の `builtin_value` の原型と同じ形） |
| 待つ IO の再開 | 待つタスクの枠の同じ並び | — | `call_ranges` が枠から読み直す |

構造体の初期化の箇所（再開1で数えた。`git grep` から宣言の行を除く）: `BuiltinRef {` は `src/bytecode/asm.rs` 2・`codegen/tables.rs` 1・`liveness.rs` 4・`verify.rs` 2、`CompiledProgram {` は `src` に27（多くは試験）、`Proto {` は `src` に7（`asm.rs` 1・`codegen/state.rs` 2・`codegen/tests.rs` 1・`program.rs` 1・`verify.rs` 2）。

確かめる単位: R30.06（関数の参照と組込み）で、範囲パラメータを持つ関数から開いた列の組込みを呼ぶ最小の形を VM で実行し、範囲の値の番号の受け渡しと `Proto.range_params` の配置が既存の辞書の配置と衝突しないことを確かめる。衝突する・VM の呼び出しの規約（`src/vm/dispatch.rs` の `Call`・`TailCall`・`Perform`）を変える必要が出たら、止めて報告する（J-R30-1 の案 B へ切り替えるかを取りまとめが決める）。

参照インタプリタ（R30.08）は、範囲変数の値を枠の環境に持つ（`refinterp/eval.rs` の値の環境と同じ形で、範囲の番号から閉じた式を引く）。`FunctionCode::Builtin(.., Rc<[RangeExpr]>)` の要素を範囲の式にする。

## 5. 実行ごとの σ（R30.04）

```rust
// src/runtime/io/services.rs
pub struct RunInput {
    pub arguments: Vec<String>,
    pub working_directory: PathBuf,
    pub script_directory: PathBuf,
    /// 実行の前に一度解決して固定した基準（新。D54）。
    pub path_env: crate::types::scope::expr::PathEnv,
}

// src/builtins/iface.rs の IoServices に足す
/// 実行ごとに固定した σ（新）。`IoView` は `RunInput::path_env` を返す。参照インタプリタと
/// 試験の実装は、渡された RunInput の値を返す。
fn path_env(&self) -> &crate::types::scope::expr::PathEnv;

// src/runtime/run.rs（変える）
/// root は入口のパスの親（`canonicalize` 済み）、cwd は `working_directory` を一度 `canonicalize`、
/// home は環境変数 HOME を一度 `canonicalize`。work・tmp・secrets は R70 が CLI から供給するまで None。
/// R30.04 は HOME が無い・解決できない・UTF-8 でない場合に Err を返す形で実装した。R30.04a で、
/// これらの場合は home を None（未束縛）にし、root・cwd の失敗だけを Err にする（J-R30-9）。
pub fn run_input(
    entry: &EntrySpec,
    arguments: Vec<String>,
    working_directory: PathBuf,
) -> std::io::Result<RunInput>;
```

`PathEnv` の試験用の構築は `PathEnv::new` を使う。`RunInput` の構造体の式（基準で `src` に45箇所、クレート全体で74箇所。`git grep -n 'RunInput {'` から構造体の宣言の行を除いて数えた）は全て `path_env` を書く。

## 6. PathBases（R30.05）

```rust
// src/types/builtin.rs
impl BuiltinTypeId {
    /// `Scope.PathBases`。構成子・等号・鍵・Show・sort を持たない不透明型（U02 S13）。
    pub const PATH_BASES: BuiltinTypeId;   // 番号は既存の最大の次（基準の最大は R30.05 で数える）
}

// src/builtins/funcs/process.rs
builtin! {
    /// `Process.pathBases` の本体。σ を一度読んだ値を返す。Environment の操作ではない（U02 S13 の案 A）。
    name = "Benitoite.IO.Process.pathBases",
    io fn path_bases(ctx) -> IoReply<'e>;
}

// src/builtins/funcs/scope/bases.rs（新。scope.rs を scope/ へ分けるのは R30.05 の判断）
/// PathBases の値を作る。tags::RECORD の六欄（root・cwd の String、home・work・tmp の
/// Option[String]、secrets の Option[List[String]]）。確保の前に大きさを数える。
pub(crate) fn alloc_path_bases<'e>(ctx: &ValueCtx<'e>, env: &PathEnv) -> Result<Value<'e>, Stop>;
/// PathBases の値から σ を読み直す。形が違えば Stop::Internal。
pub(crate) fn read_path_bases<'e>(ctx: &ValueCtx<'e>, value: Value<'e>) -> Result<PathEnv, Stop>;
```

標準ソース（`src/prelude/stdlib/IO/Process.bnt`、`effect Environment` の外）:

```benitoite
/// Returns the path bases fixed for this run. Not an operation of Environment: a handler of Environment does not remove this effect.
@builtin("Benitoite.IO.Process.pathBases")
public function pathBases() -> Scope.PathBases uses Environment
```

効果の所属と操作の表を分ける（再開3。R30.05 の実装で見つかった不足）:

```rust
// src/types/mod.rs
pub struct EffectDef {
    pub binding: BindingId,
    pub name: EffectName,
    pub display_name: String,
    /// ハンドラが節で扱える操作の束縛の番号（宣言の順）。脱糖はこれだけを `CoreProgram.ops` へ書く。
    pub ops: Vec<BindingId>,
    /// 効果に属するが操作でない組込み（発行。今は `Process.pathBases` だけ）の束縛の番号（新）。
    /// 効果の行の所属（Lean の `B.effects`）には含め、ハンドラの節と `CoreProgram.ops` には含めない。
    /// 一つでもあれば、どのハンドラもこの効果を差し引かない（Lean の `issuesSelected`）。
    pub issuers: Vec<BindingId>,
}
```

- 効果の所属: `ops` と `issuers` の和（Lean の `B.effects l` に当たる。`Builtins.CoreAssumptions.pathBases_membership`）。呼び出しの効果の行は、従来どおり宣言の `uses Environment` から来る。
- 全ての操作を扱うハンドラが効果を差し引くか（`src/typeck/effects/handle.rs` の `select` の `handled`）: `issuers` が空で、`ops` が空でなく全て扱われているときだけ差し引く。Lean の `handled` は `(o::os).all (handles h) && !issuesSelected P B l` であり、`issuesSelected` が真のラベルは、節の有無によらず差し引かれない（`L/HandlerContracts.lean` の `handled`・`issuesSelected`・`Builtins.issuesIn`、`L/BuiltinEffects.lean` の `Builtins.CoreAssumptions.pathBases_never_handled` は任意の節の列で成り立つ）。Lean の核は発行の節を型付けうる（`L/HandlerTyping.lean` の `Builtins.CoreAssumptions.pathBases_clause_signature`）が、差し引かない理由は節の有無ではなく `!issuesSelected` である。処理系が発行の節を断る（U02 S13。発行は操作でない）のは Lean より狭い側であり、受理の原則 P1 に反しない。したがって `Environment` の全ての操作を扱う `handle` の中でも、`Process.pathBases()` の効果は残る（`typeck::effects::tests::environment_handler_does_not_remove_path_bases_effect`）。同じ理由で、その `handle` は本体の `Environment` の操作の呼び出しの効果も差し引かない（ラベルが同じなので分けられない。J-R30-10）。
- 実行: 発行はハンドラを探さない（Lean の `E_PathBasesApply`・`stepRun`）。VM は `BuiltinRef.op` が None の `Io` を直接実行する（第5.2節 C5）。
- 登録: `src/typeck/decls.rs` の `path_bases_membership`（R30.05 で足した）は `issuers` へ入れる（R30.05 は `ops` へ入れたので、`ops` を書く脱糖が発行を操作にした）。
- IR と IR の検査器（再開4。RV-R30-plan-claude の所見4）: IR の検査器 `src/ir/check.rs` の `handle`（C-Handle）は、`CoreProgram.ops` を効果ごとにまとめて全ての操作の節がそろった効果を `handled` として独立に計算し、脱糖が書いた `handle.handled` と比べる。発行は `CoreProgram.ops` に入らないので、そのままでは Environment の4操作を全て扱う `handle` で IR の検査器だけが Environment を差し引く。そこで IR に発行を持つ効果の集合を持たせ、検査器も Lean の `!issuesSelected` を写す。

```rust
// src/ir/core_ir.rs の Program<C> に足す
/// 発行（効果に属するが操作でない組込み）を持つ効果の名前（新）。脱糖が `EffectDef.issuers` が空でない
/// 効果から書く。IR の検査器の `handle` は、この集合の効果を `handled` に入れない（Lean の `issuesSelected`）。
pub issuer_effects: Vec<crate::types::EffectName>,
```

- 脱糖（`src/ir/desugar/decls.rs`）は `issuer_effects` を書き、`ops` には発行を書かない。IR の検査器（`src/ir/check.rs` の `handle`）は、`issuer_effects` に入る効果を、節がそろっても `handled` に入れない。R50 の交換の版は、この集合（又は効果ごとの印）を組込みの効果の所属とともに書き出す。

コード生成（`src/bytecode/codegen/tables.rs` の `scoped_builtin`）は、操作の束縛を持たない `Io` の組込みを、名前の表 `IO_BUILTINS_WITHOUT_OPERATION`（新、`builtins/table.rs`。要素は `Benitoite.IO.Process.pathBases` だけ）に載ったものに限って `op: None` で登録する。表に無い `Io` の組込みに束縛が無ければ、今の `internal("builtin operation has no binding")` を保つ。

Lean: `Ty.pathBases`・`Val.pathBases`・`Comp.issuePathBases`・`ScopeSignatures.pathBases_shape`・`Builtins.CoreAssumptions.pathBases_membership`。

## 7. At（R30.09・.13・.14）

### 7.1 内部の保存（`src/builtins/funcs/scope/at.rs`、新）

```rust
/// Lean の `AtFailure`。`outsideScope` は At が返さないので持たない（U02 の決定）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AtFailure { Unbound(PathBase), SecretsUnbound, InvalidPattern, InvalidTarget, DynamicCondition, StaticIndex }

/// 元の入力。Lean の `Detail` の `originalPattern : Raw` の公開写し `AtInput`。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AtOriginal { Text(String), Pattern(RangeExpr) }

/// Lean の `Detail Val` の九欄（`AtError.save`）。保存値を切り詰めない（D61）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AtDetail {
    pub failure: AtFailure,
    pub original_pattern: AtOriginal,
    pub original_target: AtOriginal,
    pub parsed_pattern: Option<RangeExpr>,
    pub parsed_target: Option<TargetInput>,
    pub resolved_patterns: Option<Vec<Range>>,
    pub resolved_target: Option<Target>,
    pub pattern_base: Option<PathBase>,
    pub target_base: Option<PathBase>,
}

/// Lean の `checkAt` と `AtPrepare` の順の判定。成功は解決済みの絶対の対象。
pub(crate) fn check_at(
    env: &PathEnv,
    pattern: AtOriginal,
    target: &str,
    bound: &RangeExpr,
) -> Result<Target, Box<AtDetail>>;
// 誤りの側を箱に入れる（clippy::result_large_err。AtDetail は 368 バイト。R30.14 の停止の後に
// 取りまとめが変えた。2026-11-17）。

/// 内部の九欄を公開の `Scope.ScopeError.At(Scope.AtDetail)` の値へ写す（Lean の `Detail.publicTree`）。
/// 確保の前に全体の大きさを数える。
pub(crate) fn alloc_at_error<'e>(ctx: &ValueCtx<'e>, detail: &AtDetail) -> Result<Value<'e>, Stop>;
```

### 7.2 組込み（`src/builtins/funcs/scope/at.rs`）

```rust
builtin! {
    /// σ を渡した PathBases で解決して検査し、解決済みの絶対パスを保存する（設計書 03-06「Scope」）。
    name = "Scope.checkPathInAt",
    pure fn check_path_in_at(ctx, bases: Value<'e>, pattern: Value<'e>, path: Value<'e>) -> Value<'e>;
}
```

範囲位置（`src/builtins/table.rs` の `builtin_range_positions`）: `"Scope.checkPathInAt" => Some(&[(RangePosition::ReturnArgument(0), BuiltinTypeId::PATH_IN)])`。`RangeAdmission::Any`。

### 7.3 公開の宣言（`src/prelude/stdlib/Scope.bnt`。U02 の決定のまま）

[u02/candidates.md](../u02/candidates.md) S16「完全な宣言の候補」の19型（`AtDetail`・`AtInput`・`PathBase`・`AtFailure`・`RangeExpression`・`TargetInput`・`RangeAtom`・`Target`・`PathPattern`・`NamePattern`・`IPFamily`・`IPAddress`・`CIDR`・`IPPattern`・`HostTarget`・`HostPattern`・`PortRange`・`Endpoint`・`EndpointPattern`）と `ScopeError.At(AtDetail)` をそのまま置く。名前は P2（[u02/decisions.md](../u02/decisions.md) S16）。`AtFailure` は `@extensible` にしない。加えて次の二つ。

```benitoite
/// Path bases fixed for one run. Obtain them with Process.pathBases. They have no equality, key, or Show.
/// （組み込みの不透明型。宣言は PathIn と同じく組み込みの型の表で行う）

/// Checks the pattern and the path against the path bases, then the static scope, and retains the resolved absolute path.
@builtin("Scope.checkPathInAt")
public function checkPathInAt(bases: PathBases, pattern: String, path: String) -> Result[PathIn, ScopeError]
```

構成子のタグ: `builtins/table.rs` の `tags` に、`SCOPE_ERROR_AT = 6` と、19型の構成子の宣言順の番号を足す（既存の `SCOPE_ERROR_*` と同じ形）。

`Trait.bnt` の `implement Show[Scope.ScopeError]` に `At` の腕を足す（J-R30-4）。

## 8. 篩の実行時の検査（R30.10・.10a・.23〜.27。再開1で改めた）

### 8.0 方式（所見1〜4）

- **計画を作る段階**: 篩を消す前に作る。`Refinement.check` は脱糖（`src/ir/desugar.rs` の `targs` が `type_args` の篩を消す前）、外部の関数の結果は外部の宣言の照合（`src/external/check.rs` の `check_all` が `ExternalSpec` を作るところ。型検査の出力 `TypeckOutput` の篩付きの `decl_types` と `adts` を読める）で作る。どちらも同じ構築の関数（第8.2節）を使う。
- **保存する欄**: `Refinement.check` は IR の新しい値の形 `ValKind::RefineCheck { plan }`（第8.3節）に、外部の関数は共有の `ExternalSpec::result_check`（第8.5節）に置く。どちらも VM のコード生成と参照インタプリタが分かれる前の段階の値であり、両方の実行経路が同じ `Arc` を読む（所見2）。
- **読む段階**: VM は `BuiltinRef::refine`（コード生成が IR から写す）と `ExternalTable` の `ExternalRef.spec`、参照インタプリタは IR の `ValKind::RefineCheck` と、IR の `ValKind::External` の `spec` から作る自分の外部の表（`src/refinterp/convert.rs`）。外部の結果の検査の位置は、VM と参照インタプリタの外部の呼び出しの唯一の入口 `src/external/runtime.rs` の `call` の下の `call_with_usage` で、`call_inner` が `Ok` を返した直後とする。typed・dynamic・stateful・adapter の全ての受信の経路がここを通る（`call_inner` の `adapter` の早期の `return` も `call_with_usage` へ戻る）。
- **環境（所見3）**: 述語の自由変数（自分の束縛の外）は、計画の `env` に、その値の出どころとともに並べる。`Refinement.check` では、脱糖が局所の束縛（`TermVar::Local`）の IR の変数を隠れた値として呼び出しへ渡す（`EnvSource::Hidden`）。外部の結果では、結果型が参照する引数（`TermVar::Bound` の引数の番号）を外部の呼び出しの引数から読む（`EnvSource::ExternalArgument`）。実行時は、検査の直前に環境の値を閉じた項へ写して代入の列を作り、`proof::closed::eval_pred_with` で評価する。閉じた項は Rust の所有値で、安全点を越えない（第6節）。`Refinement.check` を関数値として使うと、脱糖が環境の値を捕えるラムダで包む（通常の捕捉を使う）。
- **宣言した構成子の欄型（再所見1）**: 型検査の `check_data` は、data の構成子の欄の篩付きの宣言型を `TypeckOutput.record_field_types`（構成子の束縛を鍵）にだけ残し、`CtorDef.fields` と構成子の `decl_types` には篩を除いた基の型（`field_base`）を置く。`AdtTable` だけを読む構築では欄の篩が届かない。そこで構築関数は、ADT の定義と**宣言した構成子の欄型**を返す読み口 `DeclaredTypes`（`types` に置くトレイト）を受け取り、`typeck` が `TypeckOutput` に実装する。脱糖と外部の宣言の照合はどちらも `&TypeckOutput` を持つので、同じ実装を渡す。欄型の選び方は Lean の宣言の展開に合わせる。data の構成子は宣言した欄型（Lean の `ConDecl.args` は篩を持ち、`E_ConCall` が構築で確かめ、`externalCheck` が辿る）。record の構成子は篩の頂上の層を除いた型（Lean の `RecordDecl.conDecl` は `fieldBase`。欄の頂上の篩は `RecordDecl.refinement` へ移り、`E_Record`・`E_RecordUpdate` の構築の式の型 `.refined (.data ..) (rd.refinement c)` にだけ付く）。したがって裸の record の型の検査は、欄の頂上の篩と record 全体の篩を確かめず、欄の内側の篩だけを確かめる。record 全体の篩を確かめるのは、型そのものが篩付き（別名 `type ValidSpan = Span{s | ...}` など）のときの外側の層である。
- **環境の変数の型（再所見2）**: 環境の値を項へ写す形（`EnvSlot.shape`）は、自由変数の型から作る。構築関数は、Refinement.check では局所の束縛ごとに隠れた値の番号と型（`EnvLocal`。脱糖の `self.locals` の IR の変数の型）を、外部の結果では宣言の `Scheme.params`（`decl_types` の外部の関数の scheme）を受け取る。値は Lean の `Val.toTerm?` と同じく全体を写す。ただし、**関数の型パラメータの位置**（環境の変数の型や検査する値の型に現れる、囲む関数の型パラメータ。例: 型パラメータ `A` を持つ関数の引数 `xs: List[A]` の要素）は写さず、その位置の項を `None` の slot にする（再開3の案 2。次の項目）。
- **関数の型パラメータの位置を写さない（再開3、二回目の処置の確認の今回所見1。案 2）**: 処理系は単相化せず、実行時の辞書にも型引数を含めないので、`EnvLocal.ty` の `List[Param(0)]` の要素の型を実行時に知る経路が無い。構成子のタグは型の宣言の中の番号なので、値だけからも補えない。そこで、構築は環境の型と検査する値の型（ADT の宣言の行の外）に現れる、実行時に具体型が分からない型、すなわち `Ty::Param`（関数の型パラメータ）・`Ty::Rigid`（`handle` の節の中の操作の型パラメータ）・`Ty::App`（型構成子の型パラメータの適用 `F[A]`）を `CheckNode::Unobserved` にし（再開4で `Rigid`・`App` を足した。どれも `sort_of_ty` は None で、Lean の `.tvar`・`.tapp` に当たる）、実行時の写しはその位置を `None` の slot にする。入れ子の位置の `CheckNode::Opaque`（関数・資源・外部の handle・PathBases）も、その位置を `None` の slot にする（Lean の `Val.toTermSlots` が項にできない値を `none` にするのと同じ。全体を偽にしない）。ADT の宣言の行の中の `Ty::Param(i)` は従来どおり `CheckNode::Param(i)`（`Data.args` で解決）であり、`Data.args` に `Unobserved` が入ってよい（`Box[A]` の欄は写さない）。**評価の結果が Lean の `Val.toTerm?` による評価と一致する条件と根拠**: Lean の述語が値の内側を読む形は、`Term.field r t`（`t` は sort `data` の項で、欄の sort は `r.result`）、`Term.measure m t`（`listLength` は slot の数だけを数える。`mapSize`・`setSize` は鍵の符号化 `keyCode?` で重複を除いて数える（`L/Observation.lean` の `Observation.measure`・`mapKeys`・`keySetCodes`）ので、鍵の slot が `none` だと評価不能になる。これは下の「Map の鍵・Set の要素」で扱う。`stringBytes`・`stringCharacters`・`bytesLength`・`characterCode` は sort が string・bytes・character の項だけ）、`Pred.constructorIs t c`（`t` は sort `data`）、`Pred.compare s`（`Comparison.Allowed` は character・decimal・float と、boolean・string・unit の等号だけで、list・map・set・data は比べない）、`Pred.member`（sort が target か string）だけである（`L/TermSyntax.lean`・`L/ScopeSyntax.lean` の `Measure`、`L/Context.lean` の `Term.Shape`・`Pred.Sorted`）。リスト・Map・Set の要素を取り出す項は無い。関数の型パラメータの型 `A` は sort を持たない（`L/Context.lean` の `Ty.sort?` は `.tvar` で none）ので、述語が書かれた位置の静的な型で `A` の位置にある項（変数・欄）は `Term.Shape` を満たさず、述語に現れない。欄の参照で型パラメータの位置を読めないことを保証するのは、Lean では `L/Declared.lean` の `FieldRef.Declared`（`(a.subst ts []).HasSort ref.result`。`ts` が囲む関数の型変数なら `Ty.sort?` が none）と、それを型の注釈の整形式へ入れる `Pred.Declared` であり、同じファイルの `Term.HasData.widen`（`DataObservationLe`）が型変数の引数を sort を持つ型へ読み替えないこと（確かめていない。R30.10 で `TypeArgsLe` の定義を辿って確かめる）である（`L/Context.lean` の `Term.Shape` は `.field r t` に `r.result` しか求めない）。処理系では `src/typeck/decls.rs` の `TermContext::field`（`result: sort_of_ty(&substituted)?`）が sort の無い欄を参照させない。したがって、述語が `Unobserved` の slot を直接読むことは無く、`listLength` の slot の数は `None` でも `Some` でも同じである。
  - **`ObservesUnobserved` の定義（再開4）**: 述語の項が表す節点（変数の写す形、`Field` の鎖の行き先、measure の引数）が `Unobserved` **そのもの**なら誤り（`PlanError::ObservesUnobserved`。呼び出し側で `InternalError`。黙って偽にしない）。`Unobserved` を内に含む節点を読むのはよい（`listLength` の引数が `List(Unobserved)` であるのはよい）。`mapSize`・`setSize` の引数で鍵が `Unobserved` を含むものは、下の代わりの鍵で扱うので誤りにしない。
  - **Map の鍵・Set の要素（再開4、案 (a)。RV-R30-plan-claude の所見1）**: 鍵・要素の形が `Unobserved`（又は入れ子の `Opaque`）を内に含む Map・Set は、構築が「大きさだけを観測する」形（`KeyView::Counted`）に印す。実行時は各項目の鍵の位置に、項目ごとに互いに異なる代わりの項（項目の順の番号の `Term::Integer`）を置き、値の位置は通常の写しか `None` の slot にする。Lean と一致する根拠: (i) Lean の `mapSize`・`setSize` は、全ての鍵が `keyCode?` を持つとき、`keyCode?` の異なる鍵の数を返す。(ii) 処理系の Map・Set の値は、鍵の等しさで重複を除いて作られているので、項目の数は「処理系の鍵の等しさで異なる鍵」の数である。(iii) したがって、処理系の鍵の等しさが Lean の `keyCode?` の等しさと一致し、かつ `Key` を満たす型の全ての値が `keyCode?` を持つ（Float・Float32 と対象の値と項にできない値を含まない。Float の鍵は E0423 で断られる）なら、項目の数は Lean の大きさと等しく、代わりの項も互いに異なるので `distinct_keys` は同じ数を返す。(ii)(iii) の条件（Decimal の正規化 `decimalNormal` と処理系の Decimal の鍵の等しさ、data・List・Map・Set の入れ子の鍵、Float を含む型が `Key` に入らないこと）は確かめていない。R30.10a の最初に、`L/Observation.lean` の `keyCode?` と、処理系の鍵の比較（`src/runtime/` の Map・Set の鍵の等しさ）と、型検査の鍵の要約（`AdtDef.key_summary`、E0423）を読んで確かめ、一つでも一致しなければ止めて報告する（Lean より多く受理しうるので、代わりの鍵を置かない）。止めた場合の代案は、(b) `Key` の辞書から写す形を得る経路（辞書に写す形を足す規模の見積もり）か、(c) 型検査で断る独立の問い（書ける形を Lean より狭める）であり、取りまとめが設計者に諮る。鍵の形が `Unobserved` を含まない Map・Set は、従来どおり鍵を写す。外部の関数は型パラメータを持てない（E0811）ので、外部の結果の計画に `Unobserved` は現れない。
- **sort の無い層（再開4。RV-R30-plan-claude の所見2）**: Lean の `RefinementCheck.accepts`（`L/RefinementCheck.lean`）と `externalCheck`（`L/ExternalCheck.lean`）は、`.refined a p` で `a.sort?` が none なら値を項にせず `p.closedTrue` を返す（`p` は自分の変数を使えないが、環境の変数は使える）。計画の層の `sort` が None なら、値を写さず、環境の代入だけで述語を閉じた評価にかける。内側の節点が `Opaque`（関数型 `(Integer -> Integer){g | 0 < n}` など）でも、根の `Unobserved`（多相関数の中の `T{x | 0 < List.length(xs)}` など）でも同じである。根が `Unobserved` の層は、Lean では実行時の型引数で `T` が具体化されて sort を持ちうるが、型変数の下で書いた `p` は自分の変数を含まない（`Pred.Sorted` が自分の項に sort を求める）ので、`p.open t` の判定は `p` と同じであり、一致する。
- **再帰する ADT（所見4）**: 計画は、型の木を展開せず、**宣言の表**（ADT ごとに一つの行。構成子の欄は宣言の型パラメータの番号 `Param(i)` を使う）と、それを指す節点の arena で持つ。実行時は値に沿って辿り、data の値に入るときに宣言の行を引き、型パラメータの具体化を呼出し元の節点の列で解決する（値に沿った宣言の遅延参照）。宣言の行の数は計画の型から構文で届く ADT の数に限られるので、多相再帰の data（探り p09 の `Nest[T]`。今の処理系は受理する）でも計画の構築は終わる。

### 8.1 計画の型（`src/types/check_plan.rs`、新。R30.10）

`types` に置き、実行時へ依存しない（O081）。

```rust
/// 篩の実行時の検査の計画。Lean の `RefinementCheck.accepts`（外側の層だけ）と
/// `externalCheck`（全入れ子）の型に導かれる部分を、有限の arena で表す。
#[derive(Debug, PartialEq)]
pub struct RefineCheckPlan {
    /// 期待型の表示（診断と同じ書式）。
    pub expected: String,
    /// 検査する型の根の節点。
    pub root: CheckId,
    /// 節点の arena。
    pub nodes: Vec<CheckNode>,
    /// ADT の宣言の表。一つの ADT に一つの行。
    pub decls: Vec<DataDecl>,
    /// 述語の自由変数と、その値の出どころ。
    pub env: Vec<EnvSlot>,
    /// true は外側の篩の層だけ（Refinement.check）、false は全入れ子（外部の結果）。
    pub outer_only: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclId(pub u32);

#[derive(Debug, PartialEq)]
pub enum CheckNode {
    /// 篩の層。内側を先に検査し、値の項で述語を評価する。
    Refined { inner: CheckId, layer: Layer },
    /// 整数の各幅・Character・Float の二幅・Decimal・Boolean・Unit・String・Bytes（値が自分の種類を持つ）。
    Scalar(crate::types::refine::Sort),
    List(CheckId),
    /// 鍵・値。`keys` が `Counted` なら、鍵の位置に項目ごとに異なる代わりの項を置く（再開4。第8.0節）。
    Map { key: CheckId, value: CheckId, keys: KeyView },
    Set { element: CheckId, keys: KeyView },
    /// 宣言の行と、型パラメータの具体化。
    Data { decl: DeclId, args: Vec<CheckId> },
    /// 囲む宣言の行の型パラメータの番号（宣言の欄の中だけに現れる）。`Data.args` で解決する。
    Param(u32),
    /// 実行時に具体型が分からない位置（環境の変数の型・検査する値の型に現れる `Ty::Param`・`Ty::Rigid`・
    /// `Ty::App`。再開3、再開4で `Rigid`・`App` を足した）。
    /// 実行時は写さず、その位置の項を `None` の slot にする。述語はこの位置を読めない（第8.0節）。
    Unobserved,
    /// 対象の値（PathIn・RequestIn）。項は `Term::TargetValue`。
    Target(crate::types::scope::Kind),
    /// 項にできない値（関数・資源・外部の handle・PathBases）。項を作らない。入れ子の位置では `None` の
    /// slot にする。sort の無い層は値を読まずに評価する（第8.0節の「sort の無い層」）。
    Opaque,
}

/// Map の鍵・Set の要素の写し方（再開4）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyView {
    /// 鍵を写す。
    Full,
    /// 鍵の形が `Unobserved` か `Opaque` を内に含む。大きさだけを観測できるので、項目ごとに異なる代わりの
    /// 項（項目の順の番号の整数）を置く。第8.0節の条件を満たすことを R30.10a で確かめる。
    Counted,
}

#[derive(Debug, PartialEq)]
pub struct DataDecl {
    pub adt: crate::base::BindingId,
    /// 構成子のタグの順。欄は `DeclaredTypes::ctor_fields` が返す型から作る（data は宣言した欄型、
    /// record は頂上の篩を除いた型。第8.0節）。裸の record の型は record 全体の篩の層を持たない
    /// （再開1の `record_layer` の欄は再開2で除いた）。
    pub ctors: Vec<CtorShape>,
}

#[derive(Debug, PartialEq)]
pub struct CtorShape {
    pub tag: u32,
    pub name: crate::types::refine::ConName,
    /// 欄の節点（宣言の型パラメータは `Param`）。
    pub fields: Vec<CheckId>,
}

/// 篩の一つの層。`pred` の中で検査する値を指す変数が `self_var`、ほかの自由変数は計画の `env` の `var`。
#[derive(Debug, PartialEq)]
pub struct Layer {
    pub pred: crate::types::refine::Pred,
    pub self_var: crate::types::refine::TermVar,
    pub sort: Option<crate::types::refine::Sort>,
}

#[derive(Debug, PartialEq)]
pub struct EnvSlot {
    /// 述語に現れる変数（全ての層で同じ変数を指すよう、構築が de Bruijn の番号を層ごとに合わせる）。
    pub var: crate::types::refine::TermVar,
    pub source: EnvSource,
    /// 値から項へ写す形。
    pub shape: CheckId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvSource {
    /// `Refinement.check` の呼び出しの隠れた値の何番目か（範囲の値の後ろ）。
    Hidden(u16),
    /// 外部の関数の呼び出しの引数の何番目か。
    ExternalArgument(u16),
}
```

### 8.2 計画の構築（`src/types/check_plan.rs`、R30.10）

```rust
/// 篩付きの型から計画を作る。篩が一つも無ければ None（検査不要）。ADT の欄は `decls` の
/// `ctor_fields` から読む（`AdtTable` の `CtorDef.fields` を直接読まない）。環境の変数の写し方の形は
/// `env` の型から作る。`ty` と `env` の型に現れる `Ty::Param`・`Ty::Rigid`・`Ty::App` は `Unobserved`
/// に、宣言の行の欄の `Ty::Param(i)` は `Param(i)` にする（再開3・4）。鍵の形が `Unobserved`・`Opaque` を含む
/// Map・Set は `KeyView::Counted` にする。表に無い自由変数・残った `ArgSlot` は `Err`（呼び出し側で `InternalError`）。
/// 型の入れ子は再帰で辿ってよいが、ADT は宣言の表へ一度だけ登録し、展開しない。
pub fn build(
    ty: &crate::types::Ty,
    decls: &dyn DeclaredTypes,
    outer_only: bool,
    expected: String,
    env: &EnvBinding<'_>,
) -> Result<Option<RefineCheckPlan>, PlanError>;

/// 計画の構築が読む宣言の読み口。`types` から `typeck` へ依存しないためのトレイトで、
/// `typeck` が `TypeckOutput` に実装する（`src/typeck/check_plan_view.rs`、新）。
pub trait DeclaredTypes {
    /// ADT の定義（`TypeckOutput.adts`。篩を消す前）。
    fn adt(&self, binding: crate::base::BindingId) -> Option<&crate::types::AdtDef>;
    /// 構成子の欄の型（宣言の型パラメータは `Ty::Param`）。data の構成子は宣言した欄型
    /// （`record_field_types` に構成子の束縛の行があればその `types`、無ければ `CtorDef.fields`。
    /// 行が無いのは欄に篩が無いとき）。record の構成子は `CtorDef.fields`（頂上の篩を除いた型。
    /// Lean の `RecordDecl.conDecl`）。
    fn ctor_fields<'s>(&'s self, adt: &'s crate::types::AdtDef, ctor: &'s crate::types::CtorDef) -> &'s [crate::types::Ty];
}

/// 環境の局所の変数。Refinement.check の脱糖が作る。
pub struct EnvLocal {
    pub binding: crate::base::BindingId,
    /// 隠れた値の番号（範囲の値の後ろ）。
    pub hidden: u16,
    /// 変数の型（脱糖の IR の変数の型。篩は消えていてよい。写す形だけを作る）。
    pub ty: crate::types::Ty,
}

pub enum EnvBinding<'a> {
    /// 局所の束縛と、それを渡す隠れた値の番号と型。
    Locals(&'a [EnvLocal]),
    /// 外部の宣言の引数の型（`decl_types` の scheme の `params`。宣言順）。`TermVar::Bound` の番号から
    /// 引数の番号を決め、その型から写す形を作る。
    ExternalParams(&'a [crate::types::Ty]),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    /// 写し先の無い自由変数。
    UnboundVariable(crate::types::refine::TermVar),
    /// 番号が u16・u32 に収まらない。
    Size,
    /// 述語の項が表す節点が `Unobserved` そのものである（再開3、定義は再開4。第8.0節）。型検査を通った
    /// プログラムでは起きない。
    ObservesUnobserved,
    /// 篩付きの型が指す ADT の行が宣言の読み口（`DeclaredTypes::adt`）に無い。型検査を通った
    /// プログラムでは起きない。検査を省く `None` や `Opaque` に落とさない（R30.10 の停止の後に
    /// 取りまとめが足した。2026-11-17）。
    MissingDeclaration(crate::base::BindingId),
}
```

### 8.3 IR（`src/ir/core_ir.rs`、R30.23・.24）

```rust
// ValKind に足す構成子。呼び出しの関数の位置にだけ現れる（ValKind::External と同じ扱い）。
/// `Refinement.check` の呼び出し。引数の並びは [value, 環境の値...]。計画は篩を消す前に作った。
RefineCheck {
    plan: std::sync::Arc<crate::types::check_plan::RefineCheckPlan>,
},
```

脱糖（`src/ir/desugar.rs`・`src/ir/desugar/exprs.rs`）は、`Refinement.check` の呼び出しを、消す前の型引数 `U`（`self.types.type_args`）と `DeclaredTypes` としての `self.types`（`&TypeckOutput`）から計画を作って `RefineCheck` の呼び出しに写し、環境の局所の束縛を `self.locals` の IR の変数として引数の後ろへ並べる。`EnvLocal.ty` はその IR の変数の型である。関数値としての `Refinement.check` は、引数一つのラムダ（本体は同じ呼び出し）に包む。`ValKind` の網羅的な照合（`ValKind::External` の照合と同じ箇所。再開1で `src` の試験の外に14箇所: `bytecode/codegen/analysis.rs` 1・`emit.rs` 2・`ir/check.rs` 1・`ir/decision.rs` 4・`ir/desugar/decls.rs` 1・`refinterp/eval.rs` 2・`refinterp/index.rs` 3）はコンパイルの誤りで洗い出す。

### 8.4 実行時の評価（`src/runtime/refine_check.rs`、新。R30.10a）

```rust
/// 計画に従い値を閉じた項へ写す（Lean の `Val.toTerm?`）。値を明示の積み重ねで辿り、data の値では
/// 宣言の行を引いて型パラメータを呼出し元の具体化で解決する。項にできなければ None。
pub fn value_term<'e>(ctx: &ValueCtx<'e>, value: Value<'e>, plan: &RefineCheckPlan, node: CheckId) -> Result<Option<crate::types::refine::Term>, Stop>;
/// 環境の値を項へ写して代入の列を作る。`values` は EnvSlot の順の値。
pub fn environment<'e>(ctx: &ValueCtx<'e>, plan: &RefineCheckPlan, values: &[Value<'e>]) -> Result<Vec<(crate::types::refine::TermVar, crate::types::refine::Term)>, Stop>;
/// 篩を確かめる。`plan.outer_only` が真なら外側の層だけ（Lean の `accepts`）、偽なら全入れ子
/// （Lean の `externalCheck`）。層の `sort` が None なら値を写さず環境の代入だけで評価する（Lean の
/// `p.closedTrue`）。評価不能は偽。`ProofStop` は Stop::Internal。
pub fn accepts<'e>(ctx: &ValueCtx<'e>, value: Value<'e>, plan: &RefineCheckPlan, env: &[(crate::types::refine::TermVar, crate::types::refine::Term)]) -> Result<bool, Stop>;
```

閉じた評価は `crate::proof::closed::eval_pred_with` を使う。メーターの上限は `u64::MAX`。`ProofStop` と、計画と値の形の食い違い（タグが宣言の行に無いなど）は `Stop::Internal`。

### 8.5 外部の結果（R30.26・.27）

```rust
// src/external/mod.rs の ExternalSpec に足す（初期化は src で11箇所。うち本番は check.rs 1、
// 試験の部品は liveness.rs・verify.rs・convert.rs・runtime.rs・adapter の試験）
/// 結果型の全入れ子の篩の検査の計画。篩が無ければ None。外部の宣言の照合（`check_all`）が、
/// 篩を消す前の結果型（`decl_types` の scheme.ret）と、`DeclaredTypes` としての `&TypeckOutput`、
/// `EnvBinding::ExternalParams(&scheme.params)` から作る。結果型の外側に篩が無くても、data の欄の
/// 宣言型に篩があれば計画を作る。
pub result_check: Option<std::sync::Arc<crate::types::check_plan::RefineCheckPlan>>,

// src/external/runtime.rs（非公開の補助）
/// call_inner の Ok の結果を、result_check があれば accepts で確かめる。偽なら
/// ExternalFailure::Stop(Stop::Runtime(RuntimeError::ExternalRefinement { .. }))。
fn check_result<'e>(spec: &ExternalSpec, ctx: &NoGcCtx<'e>, args: &[Value<'e>], result: Value<'e>) -> Result<Value<'e>, ExternalFailure>;

// src/runtime/mod.rs の RuntimeError に足す（J-R30-3 の案 A）
ExternalRefinement { function: String, expected: String },
```

`src/typeck/external.rs` の E0821 の腕を外し、`src/diag/codes.rs` の E0821 の行を外して欠番にする（J-R30-2）。撤去は、計画が篩を失わないことと両方の経路へ届くことの試験（units.md の R30.26 の完了条件）と同じ単位で行う。

### 8.6 `Refinement` モジュール（`src/prelude/stdlib/Refinement.bnt`、新。R30.23）

```benitoite
//! Explicit runtime checks of refinement types. Unofficial.
/// The expected type, shown in the same format as diagnostics. Do not parse this text.
public record CheckError
  expected: String
end record

/// Checks `value` against the refinement of the expected result type. The refinement is determined by the expected type; annotate when it is not unique.
@builtin("Refinement.check")
public function check[T, U](value: T) -> Result[U, CheckError]
```

公開の綴りは `Refinement.check(value:)`、置き場所は `Benitoite.Unofficial.Refinement`（U02 S11）。`U` の許容は型検査の組込みの許容の検査に置く。`implement Show[Refinement.CheckError]` を同じファイルに置く。宣言の形は R30.23 で既存の型引数の推論と照合して確かめる（未確定）。

## 9. 準備（R30.17。再開1で改めた。所見5）

収集は、型と宣言の参照が残る IR（`LowerProgram`。篩は消えているが範囲の添字・効果・`schemes` は残る。`src/ir/core_ir.rs` の `Program`・`Def`）で、入口から辿って行う。Lean の `PathEnv.Required` は初期状態から参照される宣言と、その型・効果の契約を辿る。

```rust
// src/ir/required.rs（新）
/// 入口の定義から、呼ぶ・参照する定義（関数の参照・操作・メソッドの実装・定数）を辿り、その
/// 引数の型・結果型・効果・局所の型の注釈・呼び出しの範囲の具体化に現れる起点と secrets を集める。
/// 参照されない定義は辿らない。動的な pattern の文字列は型に現れないので集めない。
pub fn required_bases(program: &crate::ir::LowerProgram, entry: crate::base::BindingId) -> Result<RequiredBases, crate::ir::InternalError>;

// src/types/scope/expr.rs に置く（実行時と型の両方が読む）
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RequiredBases { pub bases: std::collections::BTreeSet<PathBase>, pub secrets: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingBase { Base(PathBase), Secrets }
impl RequiredBases {
    /// σ が必要な基準を全て束縛しているか（Lean の `PathEnv.Ready`）。足りなければ最初の欠け。
    pub fn ready(&self, env: &PathEnv) -> Result<(), MissingBase>;
}

// src/bytecode/program.rs の CompiledProgram に足す
/// 入口の原型（main とテストの関数）ごとの必要な基準。コード生成が `required_bases` で作る。
pub entry_bases: std::collections::BTreeMap<ProtoIdx, RequiredBases>,
```

`src/runtime/run.rs` の `run_entry` は、入口（`Entry::Main` は `program.main`、`Entry::Test` はテストの原型）の行を引き、`ready` が失敗したら main を一行も実行せずに J-R30-5 の報告（`R0302`）で終える。行が無い入口は `Stop::Internal`。

## 10. 型検査（R30.11〜.16・.23。再開1で所在を直した。所見9）

| 変更 | ファイル | 形 |
|---|---|---|
| 範囲引数の解決の結果の型 | `src/resolve/mod.rs` | `ResolveOutput.scopes: NodeMap<crate::types::scope::Range>` を `NodeMap<crate::types::scope::expr::RangeExpr>` へ（R30.11） |
| 範囲引数の解決 | `src/resolve/scope.rs`（`scopes.insert` の3箇所） | `ScopeArgKind::String(s)` を `parse_pattern_text(kind, s)` で読む。起点付き・secrets は種類がパスのときだけ |
| 解決の結果の読者 | `src/typeck/decls.rs`（`resolved.scopes.get` の3箇所）、`src/typeck/effects/declarations.rs`（1箇所）、`src/resolve/tests.rs` | `RangeIndex::fixed(range)` を `RangeIndex::fixed_expr(range)` へ |
| 既知の直接の pattern | `src/typeck/scope/accept.rs`・`local.rs` | 旧 API は絶対形だけの今の経路を保つ。At は `parse_pattern_text` |
| 宣言の分類 | `src/typeck/scope/mod.rs` の `ScopeDeclaration` | 構成子 `CheckPathAt` と `name()` の腕 `"Scope.checkPathInAt"` を足す（R30.13） |
| 標準宣言の登録 | `src/typeck/scope/input.rs` の `standard_declarations` | `("Benitoite.Scope", CheckPathAt)` の行を足す（R30.13） |
| 分類の読者 | `src/typeck/scoped_calls.rs`（26箇所）・`scope/accept.rs`（7）・`scope/local.rs`（7）・`scope/input.rs`（3）・`typeck/mod.rs`（1） | 網羅的な照合はコンパイルの誤りで洗い出す（R30.13） |
| 旧 API の起点付きの上限 | `src/typeck/scoped_calls.rs` | 静的に確定した `checkPathIn` の添字が起点付き・secrets なら E0520（R30.15） |
| `Refinement.check` | `src/typeck/` の組込みの型引数の検査（R30.23 で場所を確かめる） | `U` を期待型から決め、一意でなければ E0407 |

## 11. 件数（再開1）

| 区分 | 新規 | 変更 |
|---|---:|---:|
| 公開の Rust の型（enum・struct・トレイト） | 21（再開4の `KeyView`。`DeclaredTypes`・`EnvLocal` を再開2で足した。`PathBase`・`RangeExpr`・`PathEnv`・`TargetInput`・`RangeArg`・`RefineCheckPlan`・`CheckId`・`DeclId`・`CheckNode`・`DataDecl`・`CtorShape`・`Layer`・`EnvSlot`・`EnvSource`・`EnvBinding`・`PlanError`・`RequiredBases`・`MissingBase`。前の4つは済み） | 7（`BuiltinRef`・`CompiledProgram`・`Proto`・`RunInput`・`ValKind`、再開3の `EffectDef`、再開4の IR の `Program`） |
| 非公開・crate 内の型 | 3（`AtFailure`・`AtOriginal`・`AtDetail`） | 1（`builtin::Index`。済み） |
| enum の構成子 | 2（`RuntimeError::ExternalRefinement`・`ValKind::RefineCheck`） | — |
| 公開の関数・関連関数 | 29（第1節〜第3節の済みの19（`RangeExpr` の5と `TOP`、`PathEnv` の3、`TargetInput` の2、`snapshot_member`、`Path::from_parts`・`join`、`PathPattern::at_base`、`parse_pattern_text`・`parse_target_text`、`RangeIndex::fixed_expr`・`absolute_range`）、`check_plan::build`、`value_term`・`environment`・`accepts`、`required_bases`、`RequiredBases::ready`、再開2の `DeclaredTypes::adt`・`ctor_fields` とその `TypeckOutput` への実装の2） | 6（`RangeIndex::range`・`instantiate`、`CallCtx::with_ranges`、`PureCtx::ranges`・`IoCtx::ranges`、`run_input`） |
| 済みの R30.01 の署名を R30.04a で変えるもの（J-R30-9） | — | 3（`PathEnv` の `home` の欄、`PathEnv::new` の `home` の引数、`TargetInput::resolve` の戻り値） |
| トレイトの関数 | 1（`IoServices::path_env`） | — |
| crate 内の関数 | 7（`alloc_path_bases`・`read_path_bases`・`check_at`・`alloc_at_error`・`PureCtx::refine_plan`・`PureCtx::hidden_values`・`check_result`） | — |
| 組込み | 3（`Process.pathBases`・`Scope.checkPathInAt`・`Refinement.check`） | 1（`Scope.checkPathIn` の範囲の要素。済み） |
| 欄 | 8（再開4の `Program::issuer_effects`。`ExternalSpec::result_check`・`BuiltinRef::refine`・`BuiltinRef::hidden`・`CompiledProgram::ranges`・`CompiledProgram::entry_bases`・`Proto::range_params`、再開3の `EffectDef::issuers`） | — |
| 標準の公開の宣言 | 23（19型・`ScopeError.At`・`PathBases`・`checkPathInAt`・`Process.pathBases`）＋ `Refinement` の3 | 1（`Show[ScopeError]`） |
| 組込みの型の番号 | 1（`PATH_BASES`） | — |

新規の Rust の署名（型・構成子・関数・欄・組込み・型の番号）は **21＋3＋2＋29＋1＋7＋3＋8＋1＝75**、変更は **7＋1＋6＋1＋3＝18** である（`CheckNode::Unobserved`・`PlanError::ObservesUnobserved` は新しい型の構成子なので数えない）（本体だけを変える関数と標準の宣言の行は含めない。欄は `ExternalSpec::result_check`・`BuiltinRef::refine`・`BuiltinRef::hidden`・`CompiledProgram::ranges`・`CompiledProgram::entry_bases`・`Proto::range_params` の6）。
