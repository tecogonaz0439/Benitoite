# R30 保持値・σ・IO と節の起動単位（下書き）

2026-11-17。段 R30（plan の段の表の「R30 保持値・σ・IO/節」）の詳細の下書きである。Claude Opus 5.5 のサブエージェントが、基準 `46f3ff1ea104039c1a1cb777f94b91e864ab0f91`（R10b を閉じた取り込み）のソース・設計書・Lean・改造の記録を読んで書いた。実装・ビルド・Lean のビルドはしていない。試行と検査は [results.md](results.md) にある。作業単位は [units.md](units.md)、完全署名は [signatures.md](signatures.md) に分けた。`<repo>` は作業ディレクトリ、`<tmp>` は一時の作業場所を指す。`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `formal/Benitoite/Release/Refinement/Surface/`、`src/` は `crates/benitoite/src/` を指す。

本書の見込みは能動時間であり、実測ではない。

**再開4（2026-11-17）**: Claude の独立レビュー [RV-R30-plan-claude](../reviews/RV-R30-plan-claude.md)（不可、重2・中2・軽5・情報1）の全所見と、同日の設計者の J-R30-10 の回答（案 A）を処置した。Map の鍵・Set の要素の位置は代わりの鍵で大きさを保ち（案 (a)。条件は R30.10a の最初に確かめ、合わなければ止める）、sort の無い層は Lean の `p.closedTrue` のとおり値を読まずに評価し、`Ty::Rigid`・`Ty::App` も `Unobserved` にし、IR の検査器に発行を持つ効果の集合を渡す。処置の表は [RV-R30-plan-handling](../reviews/RV-R30-plan-handling.md) の「Claude の独立レビューの後の処置（再開4）」。基準は `90f75c916`。

**再開3（2026-11-17）**: 二回目の処置の確認（RV-R30-plan の末尾の「二回目の処置の確認の回答」。条件付き可、中1）の条件と、R30.05 の実装で見つかった不足を処置した。関数の型パラメータの位置の値は写さず `None` の slot にする（案 2。signatures.md 第8.0節に Lean の述語の言語による一致の条件と根拠）。効果の所属と操作の表を `EffectDef.issuers` で分け、R30.05 の続きの単位 .05b を足した。Environment の全ての操作を扱う `handle` が効果を差し引かなくなることを、書ける形を狭める問い J-R30-10 として立てた。処置の表は [RV-R30-plan-handling](../reviews/RV-R30-plan-handling.md) の「二回目の確認の後の処置（再開3）」。基準は `48414c054`。

**再開2（2026-11-17）**: 処置の確認（RV-R30-plan の末尾の「処置の確認の回答」。ChatGPT Pro、不可、重1・中1・軽2）の再所見を処置した。data の構成子の欄の宣言型を構築へ渡す読み口 `DeclaredTypes`（再所見1）、環境の変数の型（再所見2）、必要な基準の収集の data と型クラスの枝（再所見3）、待つ IO の lib の試験の gc-stress の指定（再所見4）、J-R30-9 の保証の範囲の書き方（回答の第3節）を直した。処置の表は [RV-R30-plan-handling](../reviews/RV-R30-plan-handling.md) の「処置の確認の後の処置（再開2）」。基準は `9b5a4dce4`（R30.04・.04a の取り込みの後）。

**再開1（2026-11-17）**: 独立レビュー [RV-R30-plan](../reviews/RV-R30-plan.md)（ChatGPT Pro、不可、重2・中7）の全所見を処置した。処置の表は [RV-R30-plan-handling](../reviews/RV-R30-plan-handling.md) にある。同日の設計者の回答（第9.0節）と、取りまとめが R30.04 の結果から挙げた HOME の扱い（J-R30-9）を反映した。作業ディレクトリは `<repo>`（ブランチ `m014/r30-plan2`、基準 `1f41c4e2c`）で、R30.01〜.03 を取り込み済みのソースで触るファイルと読者を数え直した。

## 1. 入口の点検

### 1.1 起動条件の状態

plan の段の表の R30 の行の起動条件は「R10b、L50、公開名/完全署名、詳細追記」である。

| 起動条件 | 状態 | 根拠 |
|---|---|---|
| R10b | 済み。R10b.00〜.44 を取り込み、段末のレビューを ChatGPT Pro に三回頼み、三回目の後に取りまとめのレビューで締めた（2026-11-17） | plan「計画の変更と取りまとめへの確認点」2026-11-17 の項、[r10b/results.md](../r10b/results.md) |
| L50 | 済み。2026-11-05 に設計者が段末を受け入れた | README「設計者の決定」2026-11-05、[l50/stage-results.md](../l50/stage-results.md) |
| L60・L70 | 済み。L70 は 2026-11-09 に受け入れ。R30 が読む F07（動的な pattern）・`Detail.publicTree`・`RefinementCheck.delta`・`externalCheck` は既定ビルドに入っている | plan 2026-11-09 の項、[l70/stage-results.md](../l70/stage-results.md) |
| 公開名と完全署名 | U02 は確定（2026-11-05・06）。At の失敗の公開形は案 B（`Scope.ScopeError.At(Scope.AtDetail)`、新しい公開型19と PathBases の計20）、`Process.pathBases()`・`Scope.checkPathInAt(bases:, pattern:, path:)`・`Refinement.check(value:)`・`Refinement.CheckError`、PathBase の5構成子、命名 P2 | README 2026-11-05・06、[u02/decisions.md](../u02/decisions.md)、[u02/candidates.md](../u02/candidates.md) S11・S13〜S16、[l50/u02-options.md](../l50/u02-options.md) |
| 詳細の追記 | 本書。RV-R30-plan（不可）を再開1で処置した。処置の確認は未実施 | — |
| 分岐する判断の答え | J-R30-2〜10 は回答済み（2026-11-17、第9.0節） | — |
| 済んだ単位 | R30.01〜.04・.04a を取り込んだ（`r30.01`〜`r30.04a/results.md`） | 枝 `m014/r30-plan2` の履歴 |

### 1.2 処理系に既にあるもの

基準のソースを読んで確かめた。「作り直す」は型や表現を置き換えるもの、「広げる」は既存の入口に構成子・欄・腕を足すもの、「そのまま使う」は R30 の後も同じ定義を使うものである。

| R30 の項目 | 既にあるもの（ファイルと型・関数） | 扱い |
|---|---|---|
| 範囲の原子 | `src/types/scope.rs` の `Range`（`Top`・`Path`・`Host`・`Endpoint`）、`PathPattern`・`Path`・`Kind`・`Target`、`Range::covers`・`matches_kind`・`fits_kind` | **そのまま使う**: 絶対形の原子として残す。Lean の `Scope.Domain.Range` に当たる |
| 起点付きの範囲 | 無い。`PathPattern::parse` は絶対形だけを読み、相対形を拒む（`src/types/scope.rs`）。篩の中の相対形は `src/typeck/refine_lower.rs` が `REFINEMENT_RELATIVE_PATTERN`（"use `Scope.At`"）で断る | **作る**: Lean の `RangeExpr`（`absolute`・`based`・`secrets`）・`PathBase`・`PathEnv`・`TargetInput` に当たる型（R30.01） |
| 型の範囲の添字 | `src/types/builtin.rs` の `RangeIndex`（非公開の `Index::Fixed(Range)`・`Var(u32)`・`Clause{..}`）、`range()`・`covers`・`covers_at_clause_boundary`・`instantiate`・`instantiate_indices` | **作り直す**: `Index::Fixed` の中身を範囲の式にする（Lean の `RangeIx.fixed RangeExpr`）。`range()` の戻り値の型を変え、全ての読者をコンパイルの誤りで洗い出す（R30.03） |
| 範囲引数の解決 | `src/resolve/scope.rs`（`ScopeArgKind::String` を `PathPattern::parse` で読む）、`src/typeck/scope/accept.rs`・`local.rs`（既知の直接の pattern を `PathPattern::parse` で読む） | **広げる**: 相対形・基準・`{secrets}` を範囲の式へ（R30.11・.13） |
| 篩の述語の所属 | `src/types/refine.rs` の `Pred::Member { kind, value, range: scope::Range }`・`Term::TargetValue(scope::Target)`、`src/proof/closed.rs` の評価 | **そのまま使う**（第2.3節）。R10a の署名の未確定 #2・#3 は、篩の中の pattern がリテラルの絶対形に限られること（J70-10、`refine_lower.rs`）から、起点を持たない形で閉じる |
| 実行時の範囲の列 | `src/bytecode/program.rs` の `BuiltinRef.ranges: Vec<scope::Range>`、`src/bytecode/codegen/tables.rs` の `scoped_builtin`、`src/bytecode/codegen/emit.rs` の `builtin_value`・`closed_ranges`、`src/builtins/iface.rs` の `CallCtx::with_ranges`・`PureCtx::ranges`・`IoCtx::ranges`、`src/refinterp/eval.rs` の `FunctionCode::Builtin(.., Rc<[Range]>)` | **作り直す**: 列の要素を範囲の式にし（R30.03）、開いた列を実行時に閉じる表現を足す（R30.06〜.08）。今は開いた列が届くと `"open range reached the bytecode generator"`・`"... reference interpreter"` の処理系の不具合で止まる（`emit.rs` の5箇所、`refinterp/eval.rs` の4箇所） |
| 実行ごとの基準 | `src/runtime/io/services.rs` の `RunInput`（`arguments`・`working_directory`・`script_directory`）、`IoServices::working_directory`・`script_directory`、`src/runtime/run.rs` の `run_input`（入口のパスを `canonicalize` して親を `script_directory` にする） | **広げる**: `RunInput` に σ の欄を足し、`IoServices` に σ を読む口を足す（R30.04）。`RunInput` の構造体の式は `src` で45箇所、クレート全体（`tests/`・`examples/` を含む）で74箇所 |
| PathIn の保持値 | `src/builtins/funcs/scope.rs` の `path_in_result`（`tags::RECORD` の一欄に検査した String を保存）、`path_in_value`、`widen_path_in`、`src/builtins/funcs/file.rs` の `retained_path` | **そのまま使う**（第6節の確かめた形 C1）。At の成功値は解決した絶対パスを同じ一欄に置く |
| RequestIn の保持値 | `src/builtins/funcs/http_client/checked_request.rs`（`[request, normalizedHost, port]` の三欄）、`src/builtins/funcs/http_client.rs` の `send_in` | **そのまま使う**。要求の At は公開しない（U02 Q1） |
| 旧 API | `Scope.checkPath`・`Scope.checkPathIn`・`Http.checkRequestIn`（`src/builtins/funcs/scope.rs`・`checked_request.rs`、`src/prelude/stdlib/Scope.bnt`・`Network/Http.bnt`） | **広げる**: 静的な上限が起点付きのときの拒否を足す（Lean の `ScopeLegacyContracts.checkPathIn` は記号付き上限で δ が定義されない）。実行時の振る舞いは変えない（R30.15） |
| ScopeError | `Scope.bnt` の6構成子、`Trait.bnt` の `implement Show[Scope.ScopeError]` | **広げる**: `At(AtDetail)` と U02 案 B の19型（R30.09） |
| PathBases・At | 無い（`git grep` で `PathBases`・`pathBases`・`checkPathInAt`・`AtDetail`・`AtFailure` は0件） | **作る**（R30.05・.13・.14） |
| `Refinement.check` | 無い（`Refinement.check`・`Unofficial.Refinement` は0件）。閉じた評価は R20 の `src/proof/closed.rs`（`eval_pred_with`・`closed_true`） | **作る**: 宣言・型付け・δ。閉じた評価は**そのまま使う**（R30.10・.23〜.25） |
| 外部の結果型の篩 | `src/typeck/external.rs` の `check` が `scheme.ret.has_refinement()` で E0821。`ExternalSpec` は外部の宣言の照合（`src/external/check.rs` の `check_all`）が `TypeckOutput`（篩付きの `decl_types`・`adts`）を読んで作り、IR の `ValKind::External` に入り、VM のコード生成と参照インタプリタ（`src/refinterp/convert.rs`）が別々に自分の外部の表を作る。脱糖は式の型・型引数・scheme・ADT の欄の篩を消す（`src/ir/desugar.rs` の `ty`・`targs`、`desugar/decls.rs` の `erase_scheme`・`erase_adts`） | **作り直す**: 篩を消す前（外部の照合）に計画を作って共有の `ExternalSpec` に置き、両方の経路の唯一の入口 `external::runtime::call` の下で検査する（R30.26。所見1・2） |
| `Process.Environment` の操作 | `src/prelude/stdlib/IO/Process.bnt` の `effect Environment`（4操作）、`src/builtins/funcs/process.rs` の `ENVIRONMENT_DECLS` | **広げる**: 操作でない組み込みの関数 `pathBases` を足す（S13 の案 A）。`BuiltinRef.op` が `None` の `Io` の呼び出しは VM（`src/vm/dispatch.rs` の `Opcode::Prim`・`Opcode::Io` の腕）が既に直接実行するが、コード生成の `scoped_builtin`（`tables.rs`）は `Io` に操作の束縛を要求する |
| 範囲位置のある組込みの表 | `src/builtins/table.rs` の `FILE_IN_OPERATIONS`・`builtin_range_positions`・`builtin_range_signature`（13項目） | **広げる**: `Scope.checkPathInAt` を足して14項目 |

### 1.3 Lean の側で同じ形を作る相手

読んで確かめた（ビルドはしていない）。

| 処理系に作るもの | Lean の定義（ファイル） |
|---|---|
| 起点・σ・範囲の式 | `PathBase`・`PathEnv`・`RangeExpr`・`RangeIx`・`TargetInput`・`AtFailure`・`AtCheckError`・`Detail`（`L/ScopeSyntax.lean`） |
| 解決・所属・被覆 | `PathEnv.Valid`・`lookup`・`RangeExpr.resolve`・`TargetInput.resolve`・`RangeExpr.Mem`・`SnapshotMem`・`resolveSnapshot`・`checkAt`（`L/PathResolution.lean`）、`RangeExpr.Covers`（`L/Atoms.lean`）、`RangeExpr.FitsKind`・`WF`・`Canonical`（`L/PathResolution.lean`） |
| 文字列の解析 | `parsePatternText`・`parsePathPatternText`・`parseBasedRest`・`pathBasePrefixes`・`parseAtPattern`・`parseAtInput`・`parseTargetInput`（`L/AtInput.lean`）、例（`L/AtPatternText.lean`） |
| 値と計算 | `Val.pathBases`・`Val.checkedAt`・`Val.atError`・`Val.checked`・`Val.checkedRequest`・`Comp.issuePathBases`・`Comp.checkAt`（`L/Syntax.lean`）、`AtError.save`・`AtError.fromCheck`・`Detail.publicTree`（`L/Syntax.lean`） |
| 準備 | `PathEnv.Required`・`PathEnv.Ready`（`L/Preparation.lean`）、`AtPrepare`（`L/AtPrepare.lean`） |
| 旧 API | `ScopeLegacyContracts.pathInput`・`checkPath`・`checkPathIn`・`relative_rejected`・`absolute_input`（`L/ScopeLegacyContracts.lean`） |
| 明示の検査 | `RefinementCheck.accepts`・`run`・`delta`・`errorValue`・`ok`（`L/RefinementCheck.lean`）、`RefinementCheck.response`（`L/RefinementCheckResponse.lean`）、`PublicNames.checkName`・`checkErrorDecl`（`L/PublicNames.lean`） |
| 外部の結果の検査 | `externalCheck`・`externalCheckEach`・`externalCheckFields`・`externalCheckedOutcome`（`L/ExternalCheck.lean`） |
| 範囲の具体化 | `Val.prim b tys effs rs`・`Val.fnRef f tys effs rs`・`Val.op o tys rs`・`Comp.meth .. rs`・`Clause.mk .. nranges`（`L/Syntax.lean`） |
| 所属の述語 | `Pred.member (kind) (value) (range : RangeExpr)`・`Term.targetValue (bases : Option PathEnv) (target)`（`L/TermSyntax.lean`）、`API.run`・`matchString`（`L/PredicateResponse.lean`） |

## 2. 再棚卸し

plan「後段を作業単位へ具体化するときの条件」の R30 の段落にある構築経路と範囲位置を持つ組込みを、基準のソースで数え直した。試作の棚卸し（[spikes/P3/runtime-audit.md](../spikes/P3/runtime-audit.md) の「3.2 の構築経路の全行照合」「範囲位置のある builtin 全項目」「内部の値・テスト表と信頼境界」）の行を出発点にし、行番号ではなくファイルと関数の名前で引き直した。行番号は試作の時点から動いているので使わない。

点検する不変条件は試作と同じである。PathIn[R] の値は、有効な対象の同じ保持パスを持ち、その対象が R に属する（R が起点付きなら、同じ実行の σ で解決した R に属する）。RequestIn[R] の値は、同じ要求全体と解析した endpoint を保持し、要求の送信先と endpoint が一致し、endpoint が R に属する。PathBases の値は、同じ実行の σ だけを持つ。射影・部分型・格納・再開は保持値を差し替えない。

### 2.1 構築経路（14行）

plan の列挙を14行に分けた。「信頼の根拠」は、ソースで型検査した値の保存（言語の型が守る）か、Rust の中で作る値（処理系の実装が守る）か、信頼する内部構築（テストの表・手組みの値。所属を主張しない）かを区別する。

| # | 経路 | 今のソース | 信頼の根拠 | R30 の受け持ち | 単位 |
|---|---|---|---|---|---|
| K01 | checkPath/checkPathIn の Ok | `src/builtins/funcs/scope.rs` の `check_path`・`check_path_in`・`path_in_result`、`src/builtins/checked_scope.rs` の `check_path` | Rust の中で作る値。動的 pattern の所属と静的な範囲 `ctx.ranges()` の所属の後だけ Ok | 静的な上限が起点付き・secrets のときの扱い（Lean の `ScopeLegacyContracts.checkPathIn` は δ が無い）。旧 API の絶対形だけの契約（D57・DET-R13） | .15 |
| K02 | checkRequestIn の Ok | `src/builtins/funcs/http_client/checked_request.rs` の `check_request_in` | Rust の中で作る値。三欄を保持 | 変えない。起点を持たない（endpoint の種類）。同じ要求が sendIn まで届くことを試験で確かめる（H04・H05） | .19 |
| K03 | checkPathInAt の Ok・Error（新） | 無い | Rust の中で作る値。Lean の `checkAt`・`AtPrepare` と同じ順の検査の後だけ Ok。Error は `AtError.save` の九欄 | 作る | .13・.14 |
| K04 | 拡大（widenPathIn・widenRequestIn） | `scope.rs` の `widen_path_in`、`checked_request.rs` の `widen_request_in` | 同じ値を返す。被覆は静的（`RangeAdmission::Covers`）で、実行時は範囲の形の照合だけ | 範囲の式の被覆（同じ起点だけ、D56）へ（.03）。R30.03 は入口を `RangeExpr::Absolute` に限った（それ以外は `Stop::Internal(text::ABSOLUTE_RANGE)`）ので、`widen_path_in` の限定を .12 で外す（所見8）。`widen_request_in` は絶対形のまま | .03・.12・.14 |
| K05 | 射影（pathInValue・requestInValue） | `scope.rs` の `path_in_value`、`checked_request.rs` の `request_in_value` | 保持した欄を返す | At の成功値でも解決済みの絶対パスを返す（D58・DET-R20） | .14 |
| K06 | 利用者の構築・定数・関数・ADT | 標準対象型は構成子を持たない opaque（`src/types/builtin.rs`）。型の比較は `src/typeck/solve.rs`、定数は `src/typeck/consts.rs` | ソースで型検査した値の保存 | PathBases も構成子を持たない opaque にする。定数の型に PathBases・PathIn を書いた形の扱いを試験で固定する | .05・.22 |
| K07 | JSON・Codec・derive | `src/builtins/funcs/json.rs`（`Json.Value` の構成子だけを作る）、`src/prelude/stdlib/Json/Codec.bnt`、`tools/derive/derive.py` の `derive.opaque_target` | ソースで型検査した値の保存。derive は opaque の対象を拒む | PathBases・PathIn・RequestIn・AtDetail を含む型の Codec と derive の扱いを照合する。AtDetail 等の19型は公開の data で Codec の対象になりうるが、At へ渡す入口が無いので偽造にならない（u02/candidates.md S16） | .22 |
| K08 | 実ハンドラ（組み込みの IO 実行器） | `src/runtime/io/`・`src/builtins/funcs/file.rs`・`http_client.rs` | Rust の中の値。File の6本は `retained_path` の String を読み、旧入口と同じ実処理へ渡す | 同じ σ の対象（At の値の絶対パス）を読む。IO の時点で再解決しない | .18・.19 |
| K09 | 模擬ハンドラ（ソースの handle の節） | 操作の引数は `src/vm/dispatch/handlers.rs` の節の呼び出しで同じ値のまま節の枠へ写る | ソースで型検査した値の保存 | 節の範囲パラメータの実行時の値（R30.07）、節の中の保持値の射影（runtime-cases L1〜L5・R1〜R2） | .07・.20 |
| K10 | 外部変換 | `src/external/convert.rs` の `from_wasm`、`src/external/types.rs`（標準対象型と非 Top の添字を拒む）、`src/external/runtime.rs` の `call`（VM と参照インタプリタの唯一の入口）・`call_with_usage`・`call_inner`（typed・dynamic・stateful と adapter の早期の戻り） | Rust の中で作る値。篩の述語は信用しない（Lean の `ExternalCarrier`） | 外部の照合で篩を消す前に計画を作り、共有の `ExternalSpec::result_check` に置く。`call_with_usage` の `call_inner` の `Ok` の直後に全入れ子の篩を検査する（Lean の `externalCheck`。所見1・2）。PathIn・PathBases を外部の型に書けないことは保つ | .10・.10a・.26・.22 |
| K11 | ストア・Lazy・閉包・継続・GC | `src/builtins/funcs/reference.rs`、`src/vm/dispatch/cell.rs`・`lazy.rs`、`src/vm/handler.rs`、`src/vm/unwind.rs`、`src/runtime/heap/core/mark_sweep.rs` | 値を辿るだけで差し替えない | PathBases の値（構成子の値）と範囲の値（整数）が同じ経路を通ることを heap-verify・gc-stress で確かめる。ヒープの内部の層は変えない | .05・.06・.07・.20 |
| K12 | δ（組み込みの本体） | `src/builtins/table.rs` の `call_builtin_scoped` と各本体 | Rust の中の値 | checkPathInAt・pathBases・Refinement.check の δ を Lean の定義と同じ順で書く。Refinement.check の計画は脱糖で篩を消す前に作り、IR の `ValKind::RefineCheck` に置く（所見1） | .05・.14・.23・.24 |
| K13 | 参照インタプリタ | `src/refinterp/convert.rs` の `call_scoped`・`call_decl_scoped`・外部の表、`src/refinterp/eval.rs` | 実物の組込みを呼ぶ。構成子の全欄を双方向に変換する | 開いた範囲の列（R30.08）、`Refinement.check` の δ（IR の計画を読む。R30.25）、外部の結果の検査（共有の `ExternalSpec` を読む。R30.26）、σ の供給（R30.04） | .04・.08・.25・.26 |
| K14 | Lean の葉 | L50 の13 API の δ と IO 応答（`ScopeResponse.delta_typed`・`ScopedIOResponse.*`）、L70 の `RefinementCheck.response`・`externalCheckedOutcome_typed` | 形式化の側の定理 | 処理系の δ を同じ定義に合わせ、対応表（R30.28）に Lean の定義名を書く。全体の比較は R50 | .28 |

### 2.2 範囲位置を持つ組込み（13項目と R30 で足すもの）

`src/builtins/table.rs` の `builtin_range_positions` を数え直した。基準では13項目で、試作の棚卸しと同じ集合である。

| # | 組込み | 範囲位置・関係 | 今の本体 | R30 の受け持ち | 単位 |
|---|---|---|---|---|---|
| B01 | File.readTextIn | 引数0の PathIn、効果へ同じ範囲 | `file.rs` の `read_text_in`（`retained_path` → `start_read_text`） | 同じ保持パスを読む（変えない）。起点付きの効果の添字の被覆 | .18 |
| B02 | File.readBytesIn | 同上 | `read_bytes_in` | 同上 | .18 |
| B03 | File.writeTextIn | 同上 | `write_text_in` | 同上 | .18 |
| B04 | File.appendTextIn | 同上 | `append_text_in` | 同上 | .18 |
| B05 | File.writeBytesIn | 同上 | `write_bytes_in` | 同上 | .18 |
| B06 | File.appendBytesIn | 同上 | `append_bytes_in` | 同上 | .18 |
| B07 | Http.sendIn | 引数0の RequestIn、効果へ同じ範囲 | `http_client.rs` の `send_in` | 変えない。同じ要求の試験 | .19 |
| B08 | Scope.checkPathIn | Result の戻りの型引数0 | `scope.rs` の `check_path_in` | 静的な上限が起点付きなら静的に拒否、実行時は不具合（K01） | .15 |
| B09 | Scope.pathInValue | 引数0 | `path_in_value` | 変えない | — |
| B10 | Scope.widenPathIn | 引数0・戻り、戻りが引数を被覆 | `widen_path_in` | 範囲の式の被覆へ | .03・.12 |
| B11 | Http.checkRequestIn | Result の戻りの型引数0 | `check_request_in` | 変えない（範囲は endpoint の絶対形だけ） | .03 |
| B12 | Http.requestInValue | 引数0 | `request_in_value` | 変えない | — |
| B13 | Http.widenRequestIn | 引数0・戻り | `widen_request_in` | 範囲の式の被覆へ（endpoint は絶対形だけ） | .03 |
| B14（新） | Scope.checkPathInAt | Result の戻りの型引数0 | 無い | 作る | .13・.14 |

範囲位置を持たないが R30 が足す組込みは、`Process.pathBases`（結果 PathBases、効果 `Process.Environment`、操作でない io の組込み）と `Refinement.check`（型引数 `[T, U]`、範囲なし）の二つである。`Scope.pathMatches`・`Scope.hostMatches` は R40 が足す（第3.2節の境界）。R30 の後の範囲位置を持つ組込みは14項目である。

N-9（[r10a/r10a-e-fix/results.md](../r10a/r10a-e-fix/results.md) 第10.6節。開いた範囲の腕の効果は型引数・行の置換を経ない）は、B01〜B14 のどれも型引数と行引数を持たないので、R30 の後も差は出ない。R30 は型引数を持つ単一対象の組込みを足さない。R30.28 で `builtin_range_positions` の全項目の型引数の個数が0であることを試験で固定し、足すときに気付けるようにする。

### 2.3 Rust の値・手組みの表・test override の信頼境界

| 内部入口 | 今のソース | 扱い |
|---|---|---|
| Rust から組込みの本体へ直接渡す値 | `src/builtins/table.rs` の `call_builtin_scoped`、`tests/runtime_builtins.rs` | 任意の Rust の値の所属を主張しない。PathIn の一欄の RECORD や PathBases の構成子の値は、形が合えば Rust から偽造できる。試験の否定の入力は不良と明示する。所属の保証は、ソースで型検査した値と、R30 の組込みが作る値に限る |
| 手組みのハンドラの表・操作の表 | `src/vm/dispatch/handlers/tests.rs` の `OpInfo`・`ClauseDesc` の構築、`src/bytecode/program.rs` の節と操作 | 信頼する内部構築である。範囲の値（R30.06・.07 の範囲の表の番号）を手組みの表へ置く試験は、番号の有効性を試験の側が保つ |
| バイトコードの検証器 | `src/bytecode/verify.rs` | 値の種類と所属を保証しない。R30 の範囲の値の番号の範囲は、検証器が確かめる項目に足す（範囲の表の長さ未満）が、それを PathIn の不変条件の根拠にしない |
| 参照インタプリタの test override | `src/refinterp/convert.rs` の `cfg(test)` の差し替え | 差し替え先の応答の所属は試験の責任。元の δ の性質を引き継がない |
| CLI の σ の供給 | `src/runtime/run.rs` の `run_input`、`src/cli/` | σ の値（root・cwd・home の解決済みの絶対パス）は処理系の実装が守る。リンクの実体の隔離は保証しない（D54） |
| 範囲の値の番号（新） | R30.06 の `Value::Int` の範囲の表の番号 | コード生成が作り、組込みとVMだけが読む。言語の値として観測できない（型が無い）。範囲の表の外の番号は `Stop::Internal` |

ソースで型検査した値の保存（K06・K07・K09・K11）は、R10b までの型検査と R30 の組込みの型で守る。Rust の値（K01〜K05・K08・K10・K12）は各本体の検査で守る。信頼する内部構築（本表）は所属を主張しない。

## 3. 範囲の確定

### 3.1 R30 が受け持つもの

L50・L60・L70 の定義と定理に一つずつ対応づける。

| 項目 | R30 で作る・変えるもの | Lean の相手 | 単位 |
|---|---|---|---|
| 範囲の式 | 起点付きの範囲、secrets、被覆（同じ起点だけ）、解決、所属、整形式、種類 | `RangeExpr`・`RangeExpr.Covers`・`resolve`・`Mem`・`FitsKind`・`WF`・`Canonical` | .01 |
| 文字列の解析 | pattern の文字列（絶対形・`{root}`・`{cwd}`・`{home}`・`~`・`{work}`・`{tmp}`・`{secrets}`・裸の相対形）と対象の文字列（絶対形・相対形・`~`） | `parsePatternText`・`parsePathPatternText`・`parseTargetInput` | .02 |
| 型の範囲の添字 | 範囲の式を添字に持つ | `RangeIx.fixed` | .03 |
| 範囲引数の解決 | 効果・PathIn の添字・範囲パラメータの具体化のリテラルの相対形 | `RangeExpr` の表層の写し（L70 の表層） | .11 |
| 静的な被覆 | 同じ起点の exact/tree、一覧の自己被覆、Top への拡大だけ（D56・DET-R08・R09） | `RangeExpr.Covers`、`Eff.Covers` | .12 |
| σ | 実行ごとに一度解決して固定（D54）。root・cwd・home は CLI の今の入口から、work・tmp・secrets は R70 が供給するまで None | `PathEnv`・`PathEnv.Valid` | .04 |
| PathBases | 型・発行・偽造の拒否 | `Ty.pathBases`・`Val.pathBases`・`Comp.issuePathBases`・`pathBases_shape`・`Val.Source` | .05・.22 |
| 範囲の列の実行時の表現 | 開いた列を呼出し元の具体化で閉じる（J-R10a-5 の案 A の R30 分） | `Val.prim/fnRef/op .. rs`・`Comp.meth .. rs`・`Clause.mk .. nranges` | .06〜.08 |
| At | 宣言・範囲位置・型付け・本体（準備・解決・二つの所属・失敗の保存） | `Comp.checkAt`・`AtPrepare`・`checkAt`・`AtError.save`・`fromCheck` | .13・.14・.16 |
| At の失敗の公開形 | `ScopeError.At(AtDetail)` と19型、内部の九欄からの変換、Show | `Detail`・`Detail.publicTree`・`AtErrorReaders` | .09 |
| 旧 API | 絶対形だけ。起点付きの上限の拒否 | `ScopeLegacyContracts` | .15 |
| 準備 | 必要な基準の未束縛を実行前に断る | `PathEnv.Required`・`PathEnv.Ready` | .17 |
| 範囲付き IO | File の6本と Http.sendIn が同じ σ の同じ対象を使う | `ScopedIOResponse.*`、`ModelTargets.io_exists`・`ModelHttp.send_response` | .18・.19 |
| 保持値の経路 | 節・Lazy・閉包・継続・Reference・GC | L50 H26・H29、L70 の保存 | .20 |
| U1 の値の流れの期待 | 旧位置制限の拒否を新しい契約へ（R10b が型の側を済ませた残り） | U1 の7位置と5具体化行（`l50/k/connections.md`） | .21 |
| 偽造の拒否 | PathBases・PathIn・RequestIn を record・JSON・Codec・derive・外部から作れない | `Val.Source`・`Val.SourceScoped`、DET-R12・R15 | .22 |
| 明示の検査 | `Refinement.check` の宣言・型付け（DET-L23）・δ | `RefinementCheck.accepts`・`delta`、`PublicNames.checkName` | .10・.23〜.25 |
| 外部の結果の篩 | 受信の後の全入れ子の検査、E0821 の撤去 | `externalCheck`・`externalCheckedOutcome` | .10・.26・.27 |
| 依存の境界 | 中核から OS・Http・Wasmtime への依存なし、64ビットだけを前提にするコードを足さない | O081 | .29 |

### 3.2 前後の段との境界

| 項目 | 受け持つ段 | R30 との境界 |
|---|---|---|
| 推論・解く段・含意の判定・変性・`try` の失敗型 | R10b（済み） | R30 は推論の規則を変えない。範囲の式の被覆（R30.12）は `RangeIndex::covers` の中身だけを変え、呼び出し元の分類（R10b.00 の境界の三箇所と通常）を保つ |
| 判定の手続き・閉じた評価 | R20（済み） | `src/proof/closed.rs` を読むだけにする（R30.10 は非公開の補助を `proof` の外に置く）。`src/proof` から実行時への依存を足さない（O081） |
| 標準本体（Range・NonEmptyList・List・Bytes・String・Map・Set・Codec・Property）、衝突18名、Float の分類・`String.charactersIn`・生成判定関数、`Scope.pathMatches`・`Scope.hostMatches` の宣言と δ | R40 | R30 は `Scope.pathMatches`・`hostMatches` が使う解析（R30.02 の `parse_pattern_text`）と所属（R30.01）を公開の Rust 関数として置く。R40 はそれを使う。L70 の第8.4節が「第2.9節の新しい関数の δ の行」を R40 に置いたことに従う |
| `Refinement.check` の宣言と型付け | **R30**（取りまとめの判断。設計者の見直しの対象） | [r10a/detail.md](../r10a/detail.md) の境界の表は「`Refinement.check` の宣言と本体」を R40 に置いたが、δ は R30 であり、宣言と型付け（DET-L23）が無いとソースから δ を確かめられない。DET-L23 の型付けはどの段の詳細にも割り当てられていない（`git grep DET-L23` で r10a・r10b・r20 の文書は0件）。R30.23 に入れる |
| 交換の書き出し（起点付きの範囲・PathBases・At・外部の結果の篩・`Refinement.check`）と F-CONN | R50 | R30 は書き出しを広げない。起点付きの範囲・PathBases・`Refinement.check` が書き出しに届いたら、今の書き出しは版の外として明示に止める（R10a.30 の「開いた範囲の `prim`・`fnRef` の交換の書き出し」と同じ扱い）。黙って Top や空の列に落とさない。L70 の申し送り #13（At で準備の段に断った22入力）の0件の確認は R50 の F-CONN で行う |
| 診断の文言・反例の表示・JSON・起点差警告（D62）・W0405 | R60 | R30 は符号と、`diag::codes` の表の仮の文言まで（第9節 J-R30-2）。ScopeError.At の Show は R30（stdlib の網羅性のため。第9節 J-R30-4）、文言の照合は R60 |
| CLI の `work`・`tmp`・`secrets` の登録、設定、入口の形ごとの root（project・test・directory）、祖先探索をしないことの CLI 照合 | R70 | R30 は σ の型と実行時の受け渡し、`run_input` が今の入口（ファイル）から作る root・cwd・home、準備の検査の仕組みまで。R70 は CLI の値を σ へ入れる。O092・O164 の CLI の部分は R70 |
| 07-04 の「処理系が形式化より狭く受理する点」の節 | D10 | R30 は第3.3節の表に R30 で増減した点を足す |
| 32 ビットの実行照合 | V10 | R30 は依存の境界の grep と、範囲の表の番号を `u32` で持つこと（R30.29） |

### 3.3 Lean より狭い・広い点（R30 で増減するもの）

| 点 | R30 の後 | 根拠 |
|---|---|---|
| 篩の中の所属の述語の範囲は絶対形だけ | Lean の `Pred.member` は `RangeExpr` を持つが、表層の `Scope.pathMatches` は pattern を絶対形のリテラルに限る（J70-10）。処理系は起点付きの `Pred::Member` を作らない。狭い点ではない（表層から作れない） | `L/PredicateResponse.lean` の `matchString`、`src/typeck/refine_lower.rs` |
| 対象の値の項の起点 | Lean の `Term.targetValue` は `Option PathEnv` を持つ。処理系の `Term::TargetValue` は持たない。起点付きの所属の述語を作らないので、評価の結果は同じ（絶対形の所属は `SnapshotMem` の `none`・`some σ` のどちらでも同じ値。`σ.Valid` は実行の σ で成り立つ） | `L/PathResolution.lean` の `SnapshotMem`、R30.04 の `PathEnv::new` の検査 |
| 外部の結果の篩 | R30 で E0821 を外し、Lean と同じく受理して実行時に検査する。R10b.39 の対応表第3.1節の行は閉じる | J-R10b-6 の案 A |
| home が未束縛の σ | Lean の `PathEnv` は home を必須の語として持ち、`lookup .home` は常に値を返す。処理系は J-R30-9 の案 A で home を未束縛にできる（HOME が無い・解決できない・UTF-8 でない場合。R30.04a で実装済み）。Lean と対応するのは、有効な home が束縛された σ の実行だけである。home が未束縛の実行に、既存の Lean の定理を適用したとは扱わない。そこで処理系が返す `Unbound(Home)` の At の Error と `R0302` は、Lean の失敗の種類と同じ形だが、Lean の模型が保証した振る舞いではない | J-R30-9、R50 の比較の対象の境界（第9.1節） |
| 範囲パラメータを持つ関数の値・開いた範囲の実行 | R30 で実行できるようになる。R10a.31 の対応表の二行（終了状態 3）は閉じる | J-R10a-5 の案 A |

### 3.4 段の終わりの入口の状態

| 入口 | R30 の段の終わりの状態 |
|---|---|
| 利用者のプログラム（型検査） | 起点付きの範囲を効果・PathIn の添字・範囲パラメータの具体化に書ける。静的な被覆は同じ起点だけ。`Scope.checkPathInAt`・`Process.pathBases`・`Refinement.check` を型付ける。旧 API に起点付きの上限を渡す形は静的に断る。`@external` の結果型の篩を受理する |
| 実行（VM・参照インタプリタ） | 開いた範囲の列を呼出し元の具体化で閉じて実行する（終了状態 3 で止まる形は0）。At は渡した PathBases の σ で解決し、成功値は解決済みの絶対パス。File の6本と Http.sendIn は保持値の対象を読む。`Refinement.check` と外部の結果の検査は、篩を消す前に作った同じ計画を VM と参照インタプリタの両方が読み、閉じた評価で篩を確かめる |
| CLI の `run`・`test` | σ の root・cwd を一度解決して固定する。home は HOME が有効な語に解決できれば固定し、できなければ未束縛（J-R30-9）。work・tmp・secrets は未束縛（R70 で供給）。入口から参照される契約が必要とする基準が未束縛なら実行の前に `R0302` で断る |
| 交換の書き出し・区間解析 | 書き出しは R30 の新しい形に届いたら版の外として止める（R50 が広げる）。区間解析は変えない |
| 設計書 | 01-07「閉じた範囲引数」、03-06「Scope」、03-07「File」「Process」、02-05・02-08・02-09 の該当節、07-04 の R30 の範囲を、実装した内容だけで更新（R30.30） |

### 3.5 義務の対応

大きさのため [obligations.md](obligations.md) 第1節に分けた。plan の義務の対応表で受け持ちに R30 を含む行は15行である。

### 3.6 申し送りの処分

[obligations.md](obligations.md) 第2節に分けた。

### 3.7 保証の対応表（置き換える判断）

R30 は次の三つの既存の判断を置き換える。置き換える前に、旧の保証ごとの新しい対応と、置き換えを受け入れる条件を示す。再開1で、所見1・2・6・7の受入条件を足した。

| 置き換える判断 | 旧の保証 | 新しい対応 | 受け入れる条件 | 欠け |
|---|---|---|---|---|
| `RangeIndex::Fixed(scope::Range)` を範囲の式へ（.03。済み） | 閉じた添字は絶対形の原子で、`covers` は原子どうしの被覆 | 絶対形は `RangeExpr::Absolute(Range)` に包み、同じ `Range::covers` を呼ぶ。Top は `Absolute(Range::Top)` の一つの表現 | `r30.03/readers.md` の全読者の分類（済み） | 無い |
| `E0821`（外部の結果型の篩を宣言で断る、.26） | 外部から受けた値に篩の証拠が無い形を型検査で作らない | 外部の照合で篩を消す前に作った計画を共有の `ExternalSpec` に置き、VM と参照インタプリタの唯一の入口の下で、受信の全経路の後に全入れ子の篩を閉じた評価で検査する。不成立は `ExternalRefinement` | (1) 篩の情報を失わない: 外側・型引数・別名・ADT の欄・引数に依存する篩が計画に残る試験（`external::check::tests::result_check_plan_keeps_nested_layers`）と、外側に篩が無く data の構成子の欄だけに篩がある宣言の欄の述語が、通常のソースから計画に残る試験（`external::check::tests::data_field_only_refinement_reaches_spec`、`typeck::check_plan_view::tests::data_field_refinement_reaches_plan_from_source`。手で `AdtTable` を組む試験は証拠に数えない。再所見1）。(2) 両方の経路へ届く: 同じ不成立の結果を VM と参照インタプリタの両方が `ExternalRefinement` で止める試験（data の欄の篩だけを満たさない結果を含む）。(3) 受信の全経路（typed・dynamic・stateful・adapter）で止まる試験。(1)〜(3) を E0821 の撤去と同じ単位（.26）で満たす | 篩の評価ができない値は不成立として止める。受理を広げる向きの欠けは、(1)〜(3) が満たされれば無い |
| 開いた範囲の列を処理系の不具合で止める（.06〜.08・.14a） | 実行の段に開いた列が届かない（届いたら終了状態 3） | 呼出し元の具体化で閉じた列だけが組込みに届く。閉じられない列は引き続き `Stop::Internal` | (1) 全読者: 隠れた値を読む生存情報（`liveness.rs`）と待つ IO（`tasks/io.rs` の `call_ranges`）を含む全ての読者と構造体の初期化を .06 に割り当てた（所見6）。(2) 取り違えの観測: 具体化 A・B で組込みの結果が変わる試験（同じ呼び出し箇所・複数の範囲引数・逆順の閉包・継続の再開をまたぐ形）を、差し替えの試験（.06〜.08）とソースの At の試験（.14a）の両方で置く（所見7）。(3) VM と参照インタプリタの一致を、範囲を観測する出力で比べる | 無い。File の6本の試験は保持対象の一致だけを確かめ、範囲の受け渡しの証拠に数えない |

## 4. 完全署名の固定

大きさのため [signatures.md](signatures.md) に分けた。新規の Rust の署名は48、変更は12である（signatures.md 第11節の表の Rust の行の和）。R40 が読む形（`parse_pattern_text`・`RangeExpr`・`snapshot_member`）、R50 が読む形（`RangeExpr`・`RangeArg`・`CompiledProgram.ranges`・`AtDetail` の公開写し）、R60 が読む形（`AtDetail`・`RuntimeError::ExternalRefinement`・J-R30-2 の符号）を先に固定した。組込みは AGENTS.md「組み込みの関数の書き方」に従い、`builtin!` の宣言のマクロで書く。純粋な `Scope.checkPathInAt`・`Refinement.check` は時計・乱数・リソースに触れない `pure` の文脈、`Process.pathBases` は `io` の文脈を受け取る。値を作る本体（`alloc_path_bases`・`alloc_at_error`・`CheckError` の値）は確保の前に大きさを確かめる。作業用のスレッドへ渡す仕事を新しく作る組込みは無い（`pathBases` は σ を読むだけで待たない）。

## 5. 作業単位

### 5.0 各単位の依頼に付ける共通の指示

取りまとめは、単位ごとに新しいセッションで担当を起動し、依頼文に次の全文と units.md の冒頭の六段落と当該の単位の節を写す。長いセッションの続きでは進まなくなることがあるので、処置で再開するときも新しいセッションで、処置の内容だけで読める依頼文に書き直す。

1. **読むもの**: AGENTS.md「実装の規約」「テストの運用」、本節、units.md の冒頭と当該の単位の節、そこに挙げた signatures.md の節と Lean のファイル。他の単位の節は読まなくてよい。
2. **触るファイル**: 単位の節の「触るファイル」に限る。他のファイルを直す必要が生じたら、直さずに報告する。署名を変える必要が生じたら、実装を進めずに報告する。非公開の補助の関数と型は自由に足してよい。
3. **黙って弱める形を書かない**。次のどれかに当たる変更は、どの理由でも書かない。必要に見えたら、その時点で止めて報告する。R10b の段末のレビューの所見の多く（RV-R10b-stage-chatgpt の1〜6、-2 の R1・R2、-3 の R3）はこの形だった。
   - 失敗を真として返す: 評価不能・解析の失敗・範囲の解決の失敗・値から項への変換の失敗を、成功・所属・Ok として返す。
   - 検査を外す: 静的添字の検査（At の `StaticIndex`）、外部の結果の内側の検査、範囲の値の番号の範囲の検査を、「届かない」「型検査が守る」を理由に省く。
   - 層や義務を捨てて受理する: 篩の層を消して受ける、範囲の添字を落として受ける。
   - 範囲を `TOP` や空の列に落とす: 開いた列・起点付き・解決できない範囲を Top・空の列・最初の具体化で埋める。
   - 型の外形が想定と違うと検査を正常に抜ける: 値の構成子の欄の数・タグが想定と違うときに `Ok(true)`・`continue`・既定値で抜ける。想定と違う形は `Stop::Internal`（実行）か `InternalError`（脱糖・コード生成）にする。
   - 生成の時点の型の見え方で後段の処理を省く: コード生成の時点で範囲が閉じて見えることを理由に、開いた位置の受け渡しを省く。篩を消した後の型（脱糖の後の IR・`LowerProgram`）から検査の計画を作る（篩が無く見えて None になる。計画は篩を消す前に作る。第8.0節の署名）。片方の実行経路（VM のコード生成だけ）で計画や範囲を設定する。
   - 試験を弱める: 試験を消す、`#[ignore]` を後から付ける、期待を実装の出力に合わせて書き換える、拒否の行を減らす、gc-stress の構成で落ちる試験を除く。
4. **報告と実装を一致させる**。results.md の「済み」は、完了条件の各項目について、実行したコマンドと出力の行を写したものだけとする。走らせていない項目は「未実施」、sandbox で落ちる既知の項目は「sandbox の既知の失敗」と書く。取りまとめは取り込みの前に、完全名を自分で実行し直し、grep の条件を数え直し、R10b の反例の台本（`r10b/sweep/`）の `final` の列を走らせる。
5. **実装の規約**（AGENTS.md の写し）: 言語の規則の失敗を panic で表さない。`unwrap`・`expect`・添字を使わない（試験のモジュールを除く）。`as` の数値の変換は値が収まることが明らかな箇所に限る。実行時の値を辿る処理（値から項への変換、検査の計画の適用）は明示の積み重ね（`Vec`）で書く。型と AST の入れ子は再帰で辿ってよいが、大きな分岐は `#[inline(never)]` の補助へ出し、誤りのときだけ通る処理は `#[cold]` と `#[inline(never)]` の関数に出す。再帰の関数（式・型・値を辿る関数）に局所や欄を足すと一段ごとの枠が増える（R10b.44 は `calls::generate` の枠の増加で lib の `stages_fit_the_measured_stack_*` が落ちた）。そうした関数に足す局所は補助の関数へ出す。英語の文は `diag::codes` と各モジュールの `text` にまとめる。コメントは日本語で「なぜ」を書き、根拠は今の設計書の節か本書の節で示す。作業 ID（R30.nn）を本番のコードへ残さない。`unsafe`・大域の可変状態・`todo!()` を使わない。
6. **試験**: test-audit（`.claude/skills/test-audit/SKILL.md`）の作成時の関門の四つの問いに答え、results.md に書く（SKILL.md の文のまま）。Lean の定義を行にした表の形の試験では、行ごとに Lean の定義名をコメントに書く。受理の行を足したら、同じ表に拒否の行を少なくとも一つ足す。深い入れ子・長いリストの試験は `cfg!(feature = "gc-stress")` で大きさを下げ、gc-stress の構成で一件が数十秒以内であることを確かめる。10 秒を超える試験を足すときは長い試験にするかを results.md で判断する。
7. **完了条件の確かめ方**: 各完全名について `cargo test -p benitoite --lib -- --exact <名前>`（統合試験は `--test <ターゲット> -- --exact <名前>`）を実行し、出力の `test result: ok. 1 passed` を results.md に写す。表の形の試験は行の一覧も写す。
8. **試験を置く場所**: 範囲の式と解析は `src/types/scope/` の各ファイルの `mod tests`、範囲の型検査は `src/typeck/scoped_calls_tests.rs`、効果とハンドラは `src/typeck/effects/tests.rs`、篩の型検査は `src/typeck/tests/refinement.rs`、組込みの本体は各ファイルの `mod tests`、実行の統合試験は `tests/scoped_calls/`・`tests/vm_handlers.rs`・`tests/runtime_builtins.rs`・`tests/refinement_domains.rs`、参照インタプリタは `src/refinterp/tests.rs`。
9. **作業末の記録**: `git diff <B_WORK> -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` の各行を results.md に写し、試験のモジュールの外の行には理由を書く。
10. **検査**: 途中は単位の節の「途中の検査」だけを実行し、作業末に第7.2節の work を一度実行する。結果は `r30/<小文字作業ID>/results.md` に書く。
11. 見込みの上端の 2 倍を超えたら、ビルドと関係する検査が通る区切りで止め、済んだ範囲・原因・残り・再見込みを報告する。

原則 P1（受理の範囲）: どの単位の後も、処理系の受理は Lean の実入口の受理の範囲に収まる。R30 で受理が広がるのは、起点付きの範囲（.11）、At（.13）、`Refinement.check`（.23）、外部の結果型の篩（.26）、開いた範囲の実行（.06〜.08）の五つで、どれも Lean の定義（第1.3節）が受ける形である。

### 5.1 単位と群の一覧

| 群 | 単位 | 内容 | 群の完了条件（要約） |
|---|---|---|---|
| A 方式の確認 | .01〜.10a（12単位。.01〜.03 は済み） | 範囲の式・解析・添字の型・σ・HOME の無い σ・PathBases・範囲の列の実行時の表現（三単位）・At の公開形・篩の検査の計画と評価 | 開いた範囲で終了状態 3 になる形が0。範囲の取り違えを観測する差し替えの試験。第5.2節の各行を確かめた形か止めた形に判定 |
| B At と静的な入口 | .11〜.17（8単位） | 範囲引数の解決（解決の結果の型）・起点ごとの被覆と起点付きの拡大・At の宣言と登録と型付けと本体・ソースの At で範囲を観測・旧 API の契約・既知の At の静的な検査・必要な基準の収集と準備 | DET-R の群 B の行の試験の表 |
| C IO と保持値 | .18〜.22 | File の6本・Http.sendIn・保持値の経路・U1 の期待の更新・偽造の拒否 | 実の送受信を sandbox の外で確かめた結果 |
| D 篩の実行時の検査 | .23〜.27 | `Refinement.check` の宣言・型付け・脱糖での計画・δ（VM と参照インタプリタ）・外部の結果の検査（共有の仕様）・報告 | R10b.39 の `external-result` が受理。同じ不成立の外部の結果を両方の経路が止める |
| E 段の締め | .28〜.31 | 再棚卸しの表・依存の境界・設計書・段の検査 | 第7.6節の段の検査 |

単位の詳細は [units.md](units.md)。36単位（再開1で .04a・.10a・.14a、再開3で .05b を足した）、単位の見込みの和は41時間45分〜60時間（済みの .01〜.04a を除く残りは36時間45分〜53時間）である。各単位は30〜60分を基本にしたが、.03・.04・.06・.07・.09・.10・.10a・.13・.14・.17・.23・.26 は層をまたいで一度に通さないとコンパイルできないので90〜180分とし、超える理由を units.md に書いた。

### 5.2 方式の確認の状態

最初の群で確かめる形と、この下書きの間に確かめた形を分ける。この下書きの間は、空き容量（`df -h /` で 27 GiB、作業の規則の 30 GB を下回る）を考え、`<tmp>` の写しでの `cargo check` は行わなかった。確かめたのはソースを読んだ形と、既存の実行ファイル（`<repo>/target/debug/benitoite`、B_WORK の最後のソースの変更より後に作られた）での探りだけである（[results.md](results.md)）。

| # | 形 | 状態 | 根拠・確かめる単位 |
|---|---|---|---|
| C1 | PathIn の保持値は一欄の RECORD（解決済みの絶対パスの String）のままでよい | **確かめた** | PathIn は等号を持たない（探り p02 が E0406）。Show・鍵も持たない。保持値の観測は `pathInValue` と File の6本だけで、どちらも絶対パスを読む。Lean の `Val.checkedAt` の range・snapshot は型付けの前提で、観測されない（`Val.toTerm?` は `targetValue` の snapshot を作るが、処理系は起点付きの所属の述語を作らない。第3.3節） |
| C2 | RequestIn の保持値は三欄のまま | **確かめた** | 要求の At を公開しない（U02 Q1）。endpoint は起点を持たない |
| C3 | 範囲の式を `Index::Fixed` の中身にし、`range()` の型を変えれば読者がコンパイルの誤りで洗い出せる | **確かめた**（読者の数） | `.range()` の試験の外の読者は25箇所。`is_none()` だけの読者は意味が変わらない。数は R30.03 で数え直す |
| C4 | σ を `RunInput` の欄にする | **確かめた**（構造） | `RunInput` は `Clone`・`Debug` で、構造体の式は `src` で45箇所、クレート全体で74箇所。`IoServices` の実装は6つ（`IoView`・参照インタプリタの `Io` と試験の `TestIo`・`FixedIo`・`samples.rs` の `TestIo`・`process/tests.rs` の `Environment`） |
| C5 | `Process.pathBases` を操作でない `Io` の組込みにする | **確かめた**（VM 側）・未確定（コード生成側） | VM の `Opcode::Prim`・`Opcode::Io` の腕は `reference.op.is_some()` のときだけ節を探す。コード生成の `scoped_builtin` は `Io` に束縛を要求するので、表で限った例外を足す（R30.05） |
| C6 | PathBases の値は tags::RECORD の六欄の構成子の値（String と Option と List） | **確かめた**（ヒープへの影響） | 言語の値だけで作るので、GC が辿る対象と規則を変えない。`runtime/heap` の内部の層を変えない |
| C7 | 範囲の値を隠れた引数（`Value::Int` の範囲の表の番号）で渡す。生存情報は `arity + hidden` を読み、待つ IO は枠から読み直す | **未確定** | 今の失敗は探り p08 で再現した（型検査は終了0、実行は終了3、`open range reached the bytecode generator`）。R30.06 で、辞書の後・通常の引数の前の配置、`Proto.range_params`、組込みの `RangeArg::Hidden` の読み出しを、最小の形で確かめる。VM の呼び出しの規約を変える必要が出たら止める（J-R30-1） |
| C8 | 節の範囲パラメータを操作の引数の並びで渡す | **未確定** | R30.07。`OpInfo`・`ClauseDesc` に範囲の個数の欄が要るかを確かめる。要るなら署名の変更として止める |
| C9 | ScopeError の At 用の公開構成子と19型を標準ソースに置ける | **確かめた**（宣言の形）・未確定（タグと網羅性） | U02 の宣言の候補をそのまま置く。標準の構成子のタグは宣言順の番号（`SCOPE_ERROR_*` が 0〜5）。`Trait.bnt` の Show の網羅性のため R30.09 で Show の腕を同時に足す |
| C10 | 計画の型と構築を `types::check_plan` に、評価を `runtime::refine_check` に置き、`proof::closed` を読む | **確かめた**（依存の向き） | `types` と `proof` から実行時への依存は増えない。`runtime` は `proof` を読んでよい（O081 の grep は `src/proof` と `src/types` の側だけ） |
| C11 | `@external` の結果の検査の入口を `ExternalSpec` の欄に置く | **確かめた**（構造）・未確定（外部の試験の部品） | `ExternalSpec` は `Arc` で共有され、呼び出しの完了で結果を `from_wasm` で作る。golden の `testdata/external/` で成立しない結果を返す外部の関数を既存の部品で作れるかは R30.26 で確かめる |
| C13 | 検査の計画を篩を消す前に作る（Refinement.check は脱糖、外部は外部の照合） | **確かめた**（入力の所在） | 脱糖は `src/ir/desugar.rs` の `targs` で `types.type_args` の篩を消し、`ty` で式の型の篩を消す。消す前の型引数は同じ関数の中で読める。外部の照合 `src/external/check.rs` の `check_all` は `TypeckOutput` を受け取る。どちらも VM と参照インタプリタに分かれる前である（所見1・2） |
| C14 | 外部の結果の検査の位置を `external::runtime::call_with_usage` の `call_inner` の `Ok` の直後にする | **確かめた**（経路） | `call` は VM と参照インタプリタの外部の呼び出しの唯一の入口と注記され、`call_with_fuel`→`call_with_usage`→`call_inner` を通る。`call_inner` は adapter を早期に `return` するが、`call_with_usage` へは戻る |
| C15 | 述語の環境を隠れた値と外部の引数から作り、代入して評価する | **未確定** | `proof::closed::eval_pred_with` は `(TermVar, Term)` の代入を受ける（確かめた）。層ごとの de Bruijn の番号の写しは R30.10 で確かめる |
| C16 | 計画を宣言の表で持ち、値に沿って型パラメータを解決する | **未確定** | 今の処理系は多相再帰の data を受理する（探り p09 が終了0）ので、具体化ごとに展開する表は有限にならない。宣言の行の数は構文で届く ADT の数で有限。R30.10・.10a で確かめる |
| C17 | 必要な基準を IR（`LowerProgram`）で入口から辿って集める | **確かめた**（入力の所在）・未確定（テストの入口の原型） | IR の `Program` は `defs`・`impls`・`consts`・`ops`・`schemes`・`main` を持ち、`Def` は `params`・`ret`・`eff` を持つ（篩は消えても範囲の添字と効果は残る）。テストの入口の原型の決め方は R30.17 で確かめる（所見5） |
| C18 | home を未束縛にできる σ | **確かめた**（実装済み） | R30.04a で `PathEnv.home: Option<Path>` と `run_input` を直した（`r30.04a/results.md`。`runtime::run::tests::missing_home_leaves_home_unbound`・`program_without_home_runs_without_home`、子のプロセスの `path_env_is_fixed_once_from_entry` の HOME の四つの場合） |
| C19 | 宣言した構成子の欄型を `DeclaredTypes` で構築へ渡す | **確かめた**（入力の所在） | `typeck/decls.rs` の `check_data` は data の構成子の宣言型を `TypeckOutput.record_field_types`（構成子の束縛を鍵）に、基の型を `CtorDef.fields` と `decl_types` に置く。record は `record_field_types`（record の束縛を鍵）と `record_refinements` に置き、`CtorDef.fields` は頂上の篩を除いた型。脱糖と外部の照合はどちらも `&TypeckOutput` を持つ。Lean は data の `ConDecl.args` に篩を持ち、record は `RecordDecl.conDecl` で `fieldBase` を使う（再所見1） |
| C20 | 環境の変数の型から写す形を作る | **確かめた**（入力の所在） | 局所は脱糖の `self.locals` の IR の変数（`Var` は型を持つ）、外部は `decl_types` の scheme の `params`（再所見2） |
| C21 | 実行時に具体型が分からない位置（`Ty::Param`・`Ty::Rigid`・`Ty::App`）を写さない（案 2）。Map の鍵・Set の要素は代わりの鍵で大きさを保つ。sort の無い層は値を読まない | **確かめた**（Lean の述語の言語・処理系の項の表現）・未確定（構築の検査、`Term.HasData.widen`、鍵の等しさの一致） | Lean の `Measure` は `listLength` が slot の数、`mapSize`・`setSize` が `keyCode?` で重複を除いた数（`L/Observation.lean`）。`Comparison.Allowed` は list・map・set・data を比べず、`Ty.sort?` は型変数で none（`L/TermSyntax.lean`・`L/Context.lean`）。欄の参照は `L/Declared.lean` の `FieldRef.Declared`・`Pred.Declared` が sort を求め、処理系は `src/typeck/decls.rs` の `TermContext::field` が `sort_of_ty` で同じ。Lean の `Val.toTerm?` は項にできない値を `none` の slot にし、`accepts`・`externalCheck` は sort の無い層で `p.closedTrue`。処理系の `Term::ListValue` は `Vec<Option<Term>>`、`distinct_keys` は `None` で評価不能（`src/proof/closed.rs`）。外部の関数は型パラメータを持てない（E0811）。未確定: `ObservesUnobserved` の検査と `Term.HasData.widen` は .10、処理系の鍵の等しさと `keyCode?` の等しさの一致は .10a の最初（合わなければ止める） |
| C22 | 効果の所属と操作の表を `EffectDef.issuers` で分け、IR に発行を持つ効果の集合を持たせる | **確かめた**（読者と Lean の規則） | `EffectDef.ops` の読者は `typeck/effects/handle.rs` の差し引き、`ir/desugar/decls.rs` の操作の書き出し、`typeck/decls.rs`・`generate.rs`・`traits/collect.rs`・`cli/tools/doc_examples/source.rs`（AST の `e.ops` で、`EffectDef` ではない）。`CoreProgram.ops` から効果の完全さを導く読者に IR の検査器 `src/ir/check.rs` の `handle`（C-Handle）がある（再開4。RV-R30-plan-claude の所見4）。交換器 `tests/desugar_export/exchange.rs` は組込みの効果を書き出さない。Lean は `handled` で `issuesSelected` のラベルを差し引かない（`L/HandlerContracts.lean`）。R30.05 の lib の失敗4件の原因と分類は `r30.05/results.md` |
| C12 | `Refinement.check[T, U]` の宣言で、`U` を期待型から決める既存の推論が使える | **未確定** | R30.23。型引数が引数に現れない組込みの推論（`U` は結果にだけ現れる）が、今の推論で期待型から決まるかを確かめる |

## 6. ヒープと VM の不変条件

R30 は `runtime/heap` の内部の層（`core.rs`・`core/`）を変えず、`unsafe` を足さない（止める条件 (6)）。確保・回収・ポインタの生存・根・書き込みの障壁の不変条件は変えない。値の保持・Lazy・閉包・継続・GC に触れる単位と、07-03「四水準の責任と例外」の例外の表に従った検査の割り当ては次のとおりである。

| 単位 | 触れるもの | heap-verify | gc-stress | check-heap.sh | doc_default |
|---|---|---|---|---|---|
| .05 | PathBases の値の確保（構成子の値） | `vm::` と `builtins::funcs::process` | `--test runtime_builtins` | 対象外（内部の層・根・障壁を変えない） | 対象外（確保の API を変えない） |
| .06 | 範囲の値をレジスタ・閉包へ置く（整数の値）、組込みの値の閉包、生存情報で隠れた値を数える、待つ IO の枠から読み直す | `vm::` | `--test scoped_calls` と、lib の `vm::tests::hidden_ranges_survive_io_wait` を `cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify,gc-stress -- --exact vm::tests::hidden_ranges_survive_io_wait` で一度（再所見4） | 対象外（安全点を越える値は既存のレジスタと閉包の欄に置く。保存の仕組みを変えない。整数の値は GC の対象でないが、生存情報からは省かない） | 対象外 |
| .07 | 節の枠・継続・メソッドの呼び出しで範囲の値を写す | `vm::` | `--test vm_handlers`・`--test scoped_calls` | 対象外（同上） | 対象外 |
| .09 | 公開の At の値の確保（入れ子の構成子） | `builtins::funcs::scope` | — | 対象外 | 対象外 |
| .10a | 値と環境の値を読むだけ（`value_term`・`environment`）。項は Rust の所有値で安全点を越えない | `runtime::refine_check` | lib の `runtime::refine_check`（長いリストの試験の大きさを下げる） | 対象外 | 対象外 |
| .23 | `Refinement.check` の環境の値を通常の IR の値として呼び出しへ渡し、関数値ではラムダが捕える（既存のレジスタと閉包の欄。新しい根の仕組みを作らない。所見3） | `ir::` | — | 対象外 | 対象外 |
| .14 | At の成功値・失敗の値の確保 | `builtins::funcs::scope` | `--test scoped_calls` | 対象外 | 対象外 |
| .20 | 節・Lazy・Reference・閉包・GC を通る保持値 | `vm::` | `--test vm_handlers`・`--test vm_lazy`・`--test vm_reference_cells`・`--test scoped_calls` | 対象外 | 対象外 |
| .24 | `CheckError` の値の確保、環境の値の読み出し | `builtins::funcs::refinement` | `--test refinement_domains` | 対象外 | 対象外 |
| .26 | 外部の結果の値と引数の値を読む（`call_with_usage` の中、同じ区間） | `external::` | — | 対象外 | 対象外 |

heap-verify は `cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify <絞り込み>`、gc-stress の統合は `cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --test <ターゲット>` とする（plan の「局所heap/stress・doc_default」の行）。統合の heap/stress は段の検査 S-V の `heap_local,stress_local` と同じ対象を名指しする。これらは次の単位が依存する前に閉じる（plan の段の表の R30 の完了条件）。

check-heap.sh は全単位で対象外とする。根拠は上表の各行（物理 GC・確保・根・障壁・epoch の不変条件を変えない）であり、各単位の results.md に同じ根拠を書く。いずれかの単位で内部の層や根の扱いを変える必要が生じたら、止める条件 (6) で止め、取りまとめが check-heap.sh の割り当てを決め直す。V10 へ引用する「最後の関係変更の成功」は R30 では無い（plan の check-heap.sh の行の「R30詳細化でどちらかを確定」の答えは「対象外」）。

## 7. 検査の割り当て

大きさのため [checks.md](checks.md) に分けた。節の番号（第7.1節〜第7.8節）はそのまま使う。

## 8. Lean の変更

R30 は Lean を変えない。第1.3節の定義をそのまま写す。写す途中で Lean の定義と違う判定が要ると分かったら、止める条件 (2) で止め、取りまとめが Lean の合意へ戻すかを設計者に諮る（共通依頼文「Rust で規則の変更が必要になれば Lean の合意へ戻る」）。

## 9. 分岐する判断

設計者の判断が要る点を独立の項目にした。U02 は回答済み（README 2026-11-05・06、[u02/decisions.md](../u02/decisions.md)）であり、R30 の公開 API の名前と完全署名（`Process.pathBases`・`Scope.checkPathInAt`・`Scope.PathBases`・`ScopeError.At(AtDetail)` と19型・`Refinement.check`・`Refinement.CheckError`）は U02 の決定をそのまま使う。新しく問うのは、U02 が決めていない診断の符号と報告の形、Show の書式、Lean との食い違い一件、動的な pattern の At の添字（書ける形）、レビューの担当である。

### 9.0 設計者の回答（2026-11-17）

| 判断 | 回答 | 本書・units.md への反映 |
|---|---|---|
| J-R30-2 診断の符号 | 推す案（案 A） | E0520・E0459・E0460・E0462・E0407 を使う。E0821 は表から外し欠番にする（.15・.16・.23・.26） |
| J-R30-3 外部の結果の不成立 | 推す案（案 A） | `RuntimeError::ExternalRefinement`（.26・.27） |
| J-R30-4 At の Show | 推す案（案 A） | .09 |
| J-R30-5 実行前の拒否 | 推す案（案 A） | `R0302`（.17） |
| J-R30-6 レビューの担当 | 推す案 | 群 A〜E は Claude Opus 5.5 のサブエージェント、段末は ChatGPT Pro、詳細のレビューは ChatGPT Pro（RV-R30-plan）。処置の確認までを群の完了条件に含める |
| J-R30-7 芯の不一致 | 推す案（案 A） | `Stop::Internal`（.24）。R50 の比較の対象の境界を下の J-R30-7 に足した |
| J-R30-8 動的な pattern の At の添字 | 案 A | .13・.14a |
| J-R30-10 Environment の全ての操作を扱う handle | 案 A（2026-11-17） | .05b・.30。根拠の文と実用への影響を再開4で直した |
| J-R30-9 HOME の無い環境 | 案 A（2026-11-17） | .04a（済み）・.05・.14・.17。保証の範囲の書き方は下の J-R30-9 を処置の確認の回答第3節に合わせて直した |

### 9.1 設計者に問う判断

#### J-R30-2: 静的な拒否の診断の符号

R30 で新しく現れる静的な拒否に、既存の符号を使うか新しい符号を足すか。文言は R60 が照合する。

| 拒否 | 案 A（推す）: 既存の符号 | 案 B: 新しい符号 |
|---|---|---|
| 旧 `checkPathIn` の静的に確定した添字が起点付き・secrets | E0520（invalid scope arguments for `{name}`）。範囲引数の種類の誤りと同じ扱い | 新しい E05xx「the legacy check needs an absolute scope; use `Scope.checkPathInAt`」 |
| At の既知のリテラルの pattern・対象の形式不良 | E0459・E0460（旧 API と同じ） | 新しい二符号 |
| At の絶対形どうしの不所属（全 σ で不所属） | E0462（D62 の決定どおり） | — |
| `Refinement.check` の結果の篩が期待型から一意に決まらない | E0407（the type of this expression cannot be determined） | 新しい E04xx「add an annotation for the checked type」 |
| E0821 の撤去 | 符号を表から外し、番号を使い回さない（R10b の DG04 の撤去と同じ扱い） | 表に残し、出さない符号にする |

推す案: A。理由: どれも既存の符号の意味（範囲引数の種類の誤り・定数の範囲の形式不良・不所属・型が決まらない）に収まり、利用者と LLM が覚える符号を増やさない（設計原則5）。案 B は help の文で At へ案内しやすいが、同じ案内は R60 が既存の符号の help に書ける。実用への影響: どちらも書ける形を変えない。

#### J-R30-3: 外部の関数の結果が篩を満たさないときの報告

Lean は `externalCheckedOutcome` で `.err "ExternalRefinement"`（実行時の誤り）にする。処理系での報告の形を決める。

- 案 A（推す）: 新しい実行時の誤り `RuntimeError::ExternalRefinement { function, expected }`。終了状態は既存の実行時の誤りと同じ。報告は「外部の関数 `f` の結果が型 `T` の篩を満たさない」。理由: 外部の trap・資源の上限と区別でき、どの宣言の契約が破れたかを示せる（設計原則3）。
- 案 B: 既存の `RuntimeError::ExternalTrap` に理由を足す。符号の種類は増えないが、ゲストの trap と契約の不成立が同じ種類になり、利用者が原因を取り違えやすい。
- 実用への影響: どちらも受理を変えない。

#### J-R30-4: `ScopeError.At` の Show の書式

U02 は Show に既存の規則（引用・エスケープ・4096 バイトの上限）を当て、secrets を含む原子を一覧名と件数に要約すると決めた（u02/candidates.md S16 の注記）。書式の細部を決める。

- 案 A（推す）: `At(DynamicCondition, pattern: "data/**", target: "../x", resolved: ["/home/u/proj/data/**"], target resolved: "/home/u/cwd/x")`。失敗の種類、元の pattern と対象（引用）、解決した原子（secrets は `{secrets} (3 patterns)`）、解決した対象を、取得できたものだけ並べる。理由: 実行後の結果を読む人間が、どの起点で解決して外れたかを読める（設計原則3）。保存値は切り詰めず、Show だけが上限を持つ。
- 案 B: `At(DynamicCondition, "data/**", "../x")`。失敗の種類と元の二入力だけ。短いが、起点の違いで外れたこと（D62 の起点差）を Show から読めない。
- 実用への影響: Show の文字列は公開の観測なので、後で変えると利用者の出力が変わる。

#### J-R30-5: 必要な基準が未束縛のときの実行前の拒否の報告

D57 は「既知契約なら準備時拒否」と決めたが、報告の形は決めていない。R30 の間は CLI が `work`・`tmp`・`secrets` を供給しない（R70）ので、これらの起点を静的な契約に書いたプログラムは R30〜R70 の間は実行の前に断られる。

- 案 A（推す）: 実行の開始の誤りとして新しい符号 `R0302`（「the program needs the path base `{work}`, but this run does not set it」）を足し、終了状態は `R0301`（引数の誤り）と同じにする。main を一行も実行しない。理由: 実行の前の入力の不足であり、`R0301` と同じ族に置くと、利用者が「起動の仕方を直す」誤りと読める（設計原則3）。
- 案 B: 検査の誤り（終了状態 2）として報告する。`check` は σ を持たないので同じ誤りを出せず、`check` と `run` の結果が食い違う。
- 実用への影響: どちらも受理を変えない。R70 が CLI の供給を足すと、この誤りは登録を忘れた場合だけに出る。

#### J-R30-6: 群と段末のレビューの担当

- 案（推す）: 群 A〜E の本レビューと処置の確認は Claude Opus 5.5 のサブエージェント（R10b の群と同じ）。段末は ChatGPT Pro（R10b の段末と同じ）。理由: R10b の段末の ChatGPT Pro の三回のレビューは、群のレビューが見落とした黙って弱める形（RV-R10b-stage-chatgpt の1〜6、-2 の R1・R2、-3 の R3）を見つけた。R30 の詳細（本書）のレビューも、実装の前に一回入れる案を推す（R10b の詳細のレビュー RV-R10b-plan は不可で、重5・中7を処置した）。
- 決めるのは設計者である。

#### J-R30-7: `Refinement.check` の芯が一致しない入力（Lean との食い違い）

Lean の `RefinementCheck.run` は、`T` と `U` の芯が違う入力にも `Err(CheckError)` を返す。型付きのプログラムでは、`U` の許容（芯が `T` の篩付き）によりこの入力は来ない。

- 案 A（推す）: 処理系は `Stop::Internal`（処理系の不具合）にする。理由: AGENTS.md「失敗を panic で表さない」の「型検査を通ったプログラムでは起きないはずの状態は `Stop::Internal`」に当たる。型付きのプログラムの観測は Lean と同じ。不具合を Err に紛れさせない。
- 案 B: Lean と同じく Err を返す。不具合の入力でも利用者のプログラムが続く。
- 実用への影響: 型検査を通ったプログラムでは差が無い。
- R50 の比較の対象の境界: R50 の交換の比較は、型付けを通った入力の δ だけを対象にする。`T` と `U` の芯が違う入力は型付けで到達しない（`U` の許容が芯の一致を要求する）ので、Lean の `Err(CheckError)` と処理系の `Stop::Internal` の違いは比較の対象の外であり、既知の差に数えない。比較の入力を作るときに、この入力を型付けの外から直接与えない。この境界を R30.28 の `inventory.md` と、R50 の詳細の比較の対象の表に写す。

#### J-R30-8: 動的な pattern の At の静的な添字（書ける形の問い）

Lean の `AtCallAdmissible.text`（`L/Typing.lean`）は、動的な文字列の pattern の At に、種類に合う任意の閉じた添字か範囲変数の添字を許す。範囲パラメータの具体化は `AtCallAdmissibleR`（`L/RangeTyping.lean`。全ての適合する範囲の列 `rs` について、範囲を具体化した文脈で `AtCallAdmissible` が成り立つ）が扱う。どちらも、実行時の `checkAt` が静的添字への所属を確かめる（`AtFailure.staticIndex`）。処理系の旧 `checkPathIn` は、動的な pattern の静的な添字を Top に決める局所の規則を持ち、狭い注釈の期待（`Result[Scope.PathIn["/data/**"], ..]`）を unknownSource の E0519 で断る（探り p06）。範囲パラメータの R の期待も断る（探り p04）。At の添字の決め方を問う。

- 案 A（推す）: At は、既知のリテラルの pattern なら解析した範囲の式、動的な pattern なら期待型の添字（注釈・範囲パラメータの具体化）から一度だけ決め、期待が無ければ Top にする。実行時に静的添字への所属を確かめる。理由: Lean の受理の範囲に収まり（原則 P1）、`StaticIndex` の失敗が動的な pattern でも起こりうる形になる。範囲パラメータを持つ汎用の検査関数（`function checkUnder[range R: path](bases:, pattern:, path:) -> Result[Scope.PathIn[R], ..]`）を書ける（設計原則6）。旧 `checkPathIn` の規則は変えない（同じ役割の二つの入口で添字の決め方が違うことは、旧 API を互換のために残す D57 の扱いと同じ理由で受け入れる）。
- 案 B: At も旧 `checkPathIn` と同じく、動的な pattern の添字を Top にする。書ける形が Lean より狭い。実用への影響: 動的な pattern（CLI の引数や設定から受け取る範囲、U02 S15 の例）で検査した値は常に `PathIn`（Top）になり、狭い効果 `File.Read["data/**"]` の本体の File の6本へ渡せない。範囲パラメータで汎用の検査関数を書けない。
- どちらも R30.13 の単位の大きさは同じ程度である。案 A のときは R30.21 の期待の表に、動的な pattern の At の行を足す。

#### J-R30-9: HOME の無い環境での `run`（再開1で足した）

R30.04 は `run_input` で HOME を必須として読み、無いときは `std::io::Error` を返す形で実装した（signatures.md 第5節の下書きのとおり）。この形では、`~`・`{home}` を一度も使わないプログラムも、HOME の無い環境（コンテナ・サービスの管理の下・CI など）で全て実行できなくなる。DET-R11 は「**必要な**基準の未束縛は拒否又は明示 Error」と定めている。Lean の `PathEnv` は home を必須の語として持ち、`lookup .home` は常に値を返す（`L/ScopeSyntax.lean`・`L/PathResolution.lean`）。

- 案 A（推す）: σ の home を未束縛にできるようにする（`PathEnv.home: Option<Path>`）。HOME が無い・解決できない・UTF-8 でないときは home を未束縛にし、root・cwd の失敗だけを実行の失敗にする。入口から参照される契約が home を必要とすれば（`{home}`・`~` を効果・型の添字・範囲パラメータの具体化に書いた）、必要な基準の収集（所見5、R30.17 の `required_bases`）が home を集め、実行の前に `R0302` で断る。動的な入力（At の pattern や対象の `~`）だけに現れれば、At の `ScopeError.At` の `Unbound(Home)`。cwd や `/` で代用しない。
  - Lean との対応（再開2で処置の確認の回答第3節に合わせて直した）: Lean と対応する条件は「環境変数 HOME があること」ではなく、**有効な home が束縛されていること**（σ の home が `Some`）である。案 A では、HOME があっても解決できない・UTF-8 でない場合は未束縛になる。有効な home が束縛された実行の σ は Lean の `PathEnv` と一対一であり、R50 の比較の対象である。home が未束縛の実行は Lean の模型の外にある（Lean の σ は全て home を持ち、`lookup .home` は値を返す）。そこで処理系が返す二つの結果（At の `Unbound(Home)`、`R0302`）は Lean の失敗の種類と同じ形だが、**既存の Lean の定理を home が未束縛の実行に適用したとは扱わない**。処理系の試験（下の表）だけが、その振る舞いを確かめる。R50 の比較の対象の条件は「有効な home が束縛された σ」と書く。D10 は 07-04 にこの模型の外の点を書く。Lean を変えない。将来「対応する全ての実行環境が Lean の保証の範囲にある」と主張するなら、home が未束縛の環境を模型に含める作業（案 C）が要る。
  - 四つの状態の試験（処置の確認の回答第3節の表。.04a は済み、足りない行は .14・.17 に足した）:

    | 状態 | 確かめる結果 | 試験 |
    |---|---|---|
    | home 未束縛、入口から参照される契約も実行も home を使わない | 実行できる | .04a の `runtime::run::tests::program_without_home_runs_without_home`（`run_input_with_home` で未束縛の σ を作って実行。済み）、.17 の `unset_home_child_process_follows_required_bases`（HOME を消した子のプロセスで `run_input` を通して実行） |
    | home 未束縛、参照される既知の契約が home を要求する | main の実行前に `R0302` | .17 の `missing_home_rejects_only_home_contracts` と `unset_home_child_process_follows_required_bases` |
    | home 未束縛、妥当な動的入力の `~`・`{home}` で home が要る | At の `Unbound(Home)` | .14 の `at_unbound_home_is_error`（対象 `~/x` と pattern `{home}/x`） |
    | 有効な home が束縛済み | 固定した同じ σ を使い、Lean との比較の対象になる | .04 の `path_env_is_fixed_once_from_entry`（子のプロセス、HOME のリンクを一度解決）と .04a の `missing_home_leaves_home_unbound` の valid の行（済み）、.14 の `at_home_target_uses_fixed_home`。Lean との比較は R50 |
  - 理由: DET-R11 の「必要な」に合い、0.0.13 で HOME の無い環境で動いたスクリプト（`~` を使わないもの）を引き続き実行できる。必要な場合だけ実行前に断るので、設計原則1（実行前の報告）も保つ。
  - 単位: R30.04a（`PathEnv` と `run_input` を直す。済んだ R30.01・.04 の直し）、.05（PathBases の home を `Option[String]` の欄に）、.14（`at_unbound_home_is_error`）、.17（`missing_home_rejects_only_home_contracts`）。見込みは .04a の 45〜60 分。
- 案 B: R30.04 の形のまま、HOME を全ての実行に要求する。Lean と同じく home を常に束縛する。実用への影響: HOME の無い環境では、home を使わないプログラムも実行できない。0.0.13 で実行できたスクリプトが実行できなくなるので、実行できる環境を狭める変更であり、DET-R11 の「必要な」と合わない。
- 案 C: 案 A に加え、Lean の `PathEnv.home` も `Option` にして模型の内に入れる。Lean の `lookup`・`TargetInput.resolve`・`PathEnv.Valid` とそれを読む定理の直しが要り、R30 の枠の外の Lean の作業になる（見込みは確かめていない）。案 A の観測は案 C でも変わらないので、R30 では行わず、必要なら後の改造の項目にする。

#### J-R30-10: Environment の全ての操作を扱う `handle` が効果を差し引かなくなる（書ける形の問い。再開3で足した）

R30.05 の実装で、Lean の `Builtins.CoreAssumptions.pathBases_membership` に従って発行 `Process.pathBases` を Environment の効果の所属に含めると、処理系の「全ての操作を扱うハンドラが効果を差し引く」判定（`src/typeck/effects/handle.rs` の `select`）が、発行を扱えないので Environment を差し引かなくなった。Lean の `handled`（`L/HandlerContracts.lean`）も `!issuesSelected P B l` で同じ扱いであり、`issuesSelected` が真のラベルは節の有無によらず差し引かれない（`Builtins.CoreAssumptions.pathBases_never_handled` は任意の節の列で成り立つ。Lean の核は `L/HandlerTyping.lean` の `pathBases_clause_signature` で発行の節を型付けうるので、差し引かない理由は節が書けないことではない）。`pathBases_never_handled` と 07-04 の `HandlerContracts` の段落がこれを書いている。効果の行はラベルの単位なので、本体が発行を呼ばない場合も、Environment の4操作の呼び出しの効果は差し引かれない。0.0.13 の処理系は、4操作を全て扱う `handle` で Environment を差し引いた。

- 案 A（推す）: Lean と 07-04 のとおり、発行を含む効果はどのハンドラも差し引かない（`EffectDef.issuers` が空でない効果）。理由: Lean の受理の範囲に収まり（原則 P1）、U02 S13 の案 A（発行を Environment の操作にせず、`uses Process.Environment` の組込みの関数にする）の決定から導かれる。実用への影響: 4操作を全て扱う `handle` で囲んだ関数（例: 試験で `arguments()` を差し替えて Environment を宣言しない関数として扱う）は、R30 の後は `uses Process.Environment` の宣言が要る。宣言を足せば同じ処理を書け、実行の振る舞いは変わらない。権限の表示にも影響する: そうした関数や `@test` の関数の効果に `Process.Environment` が残るので、`check --report=json` の効果と `run --allow-effects` の権限の確認に、実際には外部へ触れない場合も Environment が現れる（設計原則3）。`git grep` では、既存の `.bnt`・golden・文書の例に Environment の操作の節は見つからなかった（RV-R30-plan-claude の所見6。`case Process.arguments() of` の形は `case` 式で別物）。既存の例・golden にこの形があれば .05b で一覧にする。
- 案 B: 発行に別の効果のラベル（例: `Process.PathBases`）を与え、Environment の差し引きを今のままにする。U02 S13 の公開の署名（`uses Process.Environment`）と、Lean の `pathBases_shape`・`pathBases_membership`・`issuesIn` とそれを読む定理の変更が要り、R30 の枠の外である（見込みは確かめていない）。
- 案 C: 本体が発行を呼ばないときだけ差し引く。効果の行はラベルの単位なので、Lean の `handled` の形（節の一覧とラベルだけで決まる）を変える必要があり、R30 の枠の外である。
- どちらでも .05b の大きさは同じ程度である。R50 への申し送り: 交換の書き出しは今は組込みの効果を書き出さない（`tests/desugar_export/exchange.rs`）。R50 は組込みの効果の所属（`ops` と `issuers`。Lean の `B.effects`）と、IR の発行を持つ効果の集合（`Program.issuer_effects`）と、差し引きの判定（Lean の `issuesSelected`）を交換の版に入れ、処理系の型検査と IR の検査器の `handled` を Lean の `handled` と比べる。
- 設計者の回答（2026-11-17）: 案 A。

### 9.2 取りまとめが推す案で進める判断（設計者の見直しの対象）

言語の規則・書ける形・診断・公開 API に当たらない方式と段の境界の判断である。

| 判断 | 推す案 | 理由と代案 |
|---|---|---|
| J-R30-1 開いた範囲の列の実行時の表現 | 案 A: 範囲パラメータを型クラスの辞書と同じく隠れた引数として渡す。範囲の値は範囲の表の番号の整数 | 操作の節とメソッドは呼び出しの時点まで具体化が決まらない（ハンドラと辞書は実行時に選ぶ）ので、実行時の受け渡しが要る。案 B（トップレベルの関数だけ具体化ごとに複製し、操作とメソッドだけ隠れた引数）は二つの方式を持つ。案 C（範囲の値をヒープの値にする）は GC の対象が増える。R30.06 で確かめ、呼び出しの規約を変える必要が出たら止める。RV-R30-plan は案 A を支持し、読者（生存情報・待つ IO）と取り違えを観測する試験を補う条件を付けた（第3.7節、.06〜.08・.14a） |
| `Refinement.check` の宣言と型付けを R30 に入れる | R30.23 | r10a/detail.md の境界の表は宣言を R40 に置いたが、δ は R30 であり、DET-L23 の型付けはどの段にも割り当てられていない。宣言が無いとソースから δ を確かめられない |
| `Scope.pathMatches`・`hostMatches` は R40 | R40 | L70 の第8.4節が新しい関数の δ の行を R40 に置いた。Lean でも Float の分類・`charactersIn` と同じ `PredicateResponse` の族である。R30 は共通の解析と所属を公開の関数として置く |
| `work`・`tmp`・`secrets` の CLI の供給は R70 | R70 | plan の段の表の R70 の完了条件に σ がある。R30 は σ の型・受け渡し・準備の検査まで |
| PathIn の保持値の表現を変えない | 一欄の RECORD | 第5.2節 C1 |
| `Pred::Member`・`Term::TargetValue` に起点を持たせない | 持たせない | 第3.3節。表層から起点付きの所属の述語を作れない |
| check-heap.sh を R30 で割り当てない | 対象外 | 第6節 |

### 9.3 書ける形を狭める判断

J-R30-10 は、案 A を選んでも Lean と同じ受理であるが、0.0.13 の処理系より書ける形を狭める（Environment の全ての操作を扱う `handle` で効果が消えなくなる）。第9.1節に独立の問いとして立てた。関数の型パラメータの位置を写さない方式（再開3の案 2）は、述語の評価の結果を変えないので書ける形を狭めない。J-R30-8 は案 A に決まったので、動的な pattern の At の書ける形は Lean と同じである。J-R30-9 の案 B を選ぶと、HOME の無い環境で実行できるプログラムを狭める（第9.1節）。案 A なら狭めない。所見3（述語の環境）は、閉じたリテラルだけの述語に限る案を採らず、環境の値を渡す方式にした（第8節の署名）ので、書ける形を狭める問いは立てない。U02 S13（発行を Environment の操作にせず、発行の節を断る）は、Lean の核が発行の節を型付けうる（`pathBases_clause_signature`）ので Lean より狭い決定であり、0.0.13 との比べでは新しい形である（RV-R30-plan-claude の所見5）。差し引きの結果は Lean と同じである。ほかに R30 が断る形（旧 API への起点付きの上限、`{secrets}` の接尾辞、PathBases の等号・鍵・Show・構成子、`Process.pathBases` をハンドラで差し替えること）は、どれも R30 で新しく現れる形か、決定済み（D57・D60・DET-R10・DET-R12・U02 S13）である。改造の途中の状態として、R30 から R70 までの間は `{work}`・`{tmp}`・`{secrets}` を静的な契約に書いたプログラムを実行できない（J-R30-5）。公開の版の範囲は変えない。

## 10. 見込み

### 10.1 R30 の枠との関係

| 項目 | 見込み（能動時間） |
|---|---|
| 単位の積上げ（36単位） | 41時間45分〜60時間（済みの .01〜.04a の 5時間〜7時間を含む） |
| 群の処置（5群） | 5時間〜12時間 |
| 段末のレビューの処置 | 3時間〜8時間 |
| 計 | 49時間45分〜80時間（中心 約65時間。済みの .01〜.04a を除く残りは 44時間45分〜73時間） |
| plan の R30 の枠 | 47〜110時間（中心 78.5。P3 行9 の 16〜36 と TODO-303 の Rust 31〜74） |

計の中心は枠の中心より小さい。再開1で、篩の検査の計画（.10・.10a・.23・.26 の作り直し）、範囲の受け渡しの全読者と観測（.06〜.08・.14a）、必要な基準の収集（.17）、HOME の無い σ（.04a）、解決の結果の型と At の登録（.11・.13）の分で、単位の和が 6時間30分〜10時間 増えた。再開2で、宣言の読み口と環境の型（.10）、data の欄の篩の外部の試験（.26）、収集の枝（.17）の分で、さらに 1時間 増えた。再開3で、R30.05 の続き .05b（75〜120 分）を足した。関数の型パラメータの位置の扱いは .10 の見込みの内に収めた。再開4で、IR の検査器（.05b）、`Rigid`・`App` と代わりの鍵（.10）、鍵の等しさの確かめと sort の無い層（.10a）、多相の試験（.24）、ハンドラの規則の三節の反映（.30）の分で、1時間30分〜2時間 増えた。枠を縮めない。理由は次の第10.2節の実績である。取りまとめの待ち（レビューの往復、反例の台本・short・sandbox の外の work の実行）は含めない。

### 10.2 前段の実績の使い方

R10b の詳細は41単位、計 43時間30分〜77時間45分（中心 約61時間）を見込んだ（[r10b/detail.md](../r10b/detail.md) 第9.1節）。effort-ledger.md の R10b の行では、実装の単位の ID は63（`R10b.00`〜`.44` と `.04a`・`.38c` などの枝番。処置と三相化で足した単位を含む）で、新しいセッションの行 67件の外側の時間の和は約30.5時間、続き・処置の行 55件の和は約17時間、レビューの行のうち時間を記録した18件の和は約4.3時間だった。外側の時間は実装のセッションの壁時計の時間であり、能動時間の見込み（取りまとめの点検と作業末の work の待ちを含む）とは測る量が違う。比を一律に掛けない。

R10b から読めることは二つである。(1) 単位の数は詳細の時点の1.5倍に増えた。原因は段末のレビューの処置（R10b.42〜.44）と、群のレビューで見つかった設計の整理（三相化 .38c）であり、どちらも「黙って弱める形」と「再帰の関数の枠の増加」の発見による。R30 は第5.0節の指示でこの二つを先に防ぐが、増える余地として群の処置と段末の処置の幅を R10b の第9.1節と同じ程度に取った。(2) R30.06・.07（範囲の列の実行時の表現）は、R10a の J-R10a-5 の見込み 6〜12時間（確かめていない）を、三単位の 4時間30分〜7時間で積み上げた。方式の確認で C7・C8 が未確定のまま止まった場合は、群 A の終わりで見込みを出し直す。

測るためだけの作業は置かない。所要は各単位の results.md の外側の時間と、effort-ledger.md への記録から読む。

### 10.3 残りの手順

| 手順 | 担当 | 見込み | 検査・レビュー・受け入れ |
|---|---|---|---|
| 本書の処置の確認（ChatGPT Pro、J-R30-6 の回答） | 設計者が依頼、取りまとめ | 不明 | 処置の確認一回 |
| 分岐する判断 J-R30-10 の回答 | 設計者 | 不明 | — |
| 群 A の残り（.05〜.10a） | Codex | 13時間15分〜19時間45分 | 群のレビュー、short、反例の台本 |
| 群 B | Codex | 8時間45分〜12時間15分 | 同上 |
| 群 C | Codex | 4時間〜6時間 | 同上と sandbox の外の Http の試験 |
| 群 D | Codex | 7時間15分〜10時間15分 | 同上と、同じ不成立の外部の結果（data の欄の篩だけの不成立を含む）を両方の経路で止める試験 |
| 群 E と段の検査 | Codex・取りまとめ | 3時間30分〜4時間45分（担当）、段の検査は取りまとめの待ち（R10b の段の終わりの work は外側 643 秒、release_stack 95 秒、S-T 59 秒、short 236 秒） | S-V、release_stack、stack_probe、short、段末のレビュー、設計者の受け入れ |
