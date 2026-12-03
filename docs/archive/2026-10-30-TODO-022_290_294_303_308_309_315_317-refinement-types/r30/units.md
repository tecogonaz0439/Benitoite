# R30 の作業単位（下書き）

2026-11-17。[detail.md](detail.md) の第5節の単位の一覧を、大きさのためにこのファイルへ分けた。再開1（RV-R30-plan の処置）で、.06〜.08・.10〜.14・.17・.23〜.26 を直し、.04a・.10a・.14a を足した。再開2（処置の確認の再所見）で、.06・.10・.10a・.14・.17・.23・.24・.26 を直した。再開3（二回目の処置の確認と R30.05 の実装で見つかった不足）で、.05b を足し、.10・.10a・.23〜.25 を直した。再開4（Claude の独立レビュー RV-R30-plan-claude）で、.05b・.10・.10a・.24・.25・.30 を直した（処置の表は [reviews/RV-R30-plan-handling.md](../reviews/RV-R30-plan-handling.md)）。R30.01〜.04・.04a は済み（`r30.01`〜`r30.04a/results.md`）であり、本書の該当の節は書き換えていない。済んだ単位の直しは後の単位の手順と触るファイルに入れた（.03 の `widen_path_in` の限定の解除は .12、.04 の HOME の扱いは .04a）。各単位の依頼には detail.md 第5.0節の共通の指示の全文と、本書の冒頭の六段落と当該の節を写す。署名は [signatures.md](signatures.md) の節を指す。`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `formal/Benitoite/Release/Refinement/Surface/`、`src/` は `crates/benitoite/src/`、`tests/` は `crates/benitoite/tests/` を指す。見込みは能動時間であり実測ではない。実装担当は Codex（GPT-6.1-Sol、reasoning effort high、`workspace-write` の sandbox）で、一つずつ直列に起動する。

並べ方の規則: 各単位は、その時点で取り込み済みのソースと signatures.md の固定署名だけでコンパイルでき、完了条件へ届く。前の単位の完了条件に後の単位の機能を入れない。完了条件の入力は、その単位の時点で狙った検査へ届く形にする（届かない経路の試験を置かない）。どの単位の後も、受理は Lean の実入口の受理の範囲に収まる（detail.md 第5.0節の原則 P1）。新しいファイルとモジュールの宣言は、そのファイルを初めて使う単位の「触るファイル」に入れる。

途中の状態の扱い: R30 の途中で、まだ実装していない形（例: 起点付きの範囲が交換の書き出しに届く）に届いたら、黙って Top・空の列・`continue` に落とさず、版の外として明示に止める（`InternalError`・`Stop::Internal`・既存の「版の外」の誤り）。その止め方を results.md に書き、後の単位の完了条件で外す。

各節の「途中の検査」は単位の途中に走らせてよい局所の検査で、作業末の work（detail.md 第7節）とは別である。lib の試験は `cargo test -p benitoite --lib -- --exact <名前>` で一件ずつ、統合試験は `cargo test -p benitoite --test <ターゲット> -- --exact <名前>` で確かめる。試験のフィルタを二つ渡すときは、コマンドを二つに分ける。ソースの grep は `grep -rn`（又は `rg -n`）で再帰的に行う。**lib の全件**（`cargo test -p benitoite --lib`）は、型・再帰の関数・実行の表現を変える単位（.03・.04a・.06〜.08・.10・.10a・.11〜.14・.17・.23・.24・.26）では途中の検査にも入れる（R10b.44 は lib の `pipeline::tests::stages_fit_the_measured_stack_*` と等号の位置の監査表で初めて落ちた）。

sandbox の制約: 担当の sandbox はソケットの操作を断るので、`runtime::io::http::tests` の6件と golden の `network/` の10入力は担当の環境で落ちる（既知）。担当はこれらの失敗を results.md に「sandbox の既知の失敗」と書いて区別し、他の失敗と混ぜない。Http の実の送受信を確かめる試験（.19 の `l32_http_client` と golden の `network/`）は、取りまとめが sandbox の外で走らせる。

止める条件（全単位に共通）: 次のどれかに当たったら、実装を進めずに報告する。(1) signatures.md の型の欄・構成子・関数の引数と戻り値を変える必要（「未確定」と書いた形を確かめた結果、違う形が要る場合を含む）。(2) Lean の定義（単位の節が名指ししたもの）と違う判定を書かないと完了条件へ届かない。(3) 既存の受理の規則を狭める必要（単位の節が名指しした形を除く）。(4) 利用者の書ける形を広げる・狭める新しい規則が要る（単位の節が名指しした形を除く）。(5) 標準の組み込みの表（`builtins/table.rs`・標準の `.bnt`）の署名を、単位の節が名指ししたもの以外で変える必要。(6) `unsafe` を足す必要、`runtime/heap` の内部の層（`core.rs`・`core/`）を変える必要、VM の呼び出しの規約（`Call`・`TailCall`・`Perform`・`Return` の枠の配置）を変える必要。

## 群 A: 方式の確認（範囲の式・σ・PathBases・範囲の列の実行時の表現・At の公開形・篩の検査の部品）

後で作り直すと波及が大きいものをこの群に置く。群の終わりのレビューで、detail.md 第5.2節の「確かめる形」の各行が確かめた形か、止めて報告した形かを判定する。

### R30.01 範囲の式と起点の型

- 目的: Lean の `RangeExpr`・`PathBase`・`PathEnv`・`TargetInput` と、被覆・解決・所属を、型検査と実行の両方が使う一つの定義として置く。この単位は既存の読者を変えない。
- 読むもの: signatures.md 第1節、`L/ScopeSyntax.lean`（`PathBase`・`PathEnv`・`RangeExpr`・`TargetInput`）、`L/PathResolution.lean`（`FitsKind`・`WF`・`Canonical`・`PathEnv.Valid`・`lookup`・`PathPattern.atBase`・`RangeExpr.resolve`・`TargetInput.resolve`・`RangeExpr.Mem`・`SnapshotMem`）、`L/Atoms.lean` の `RangeExpr.Covers` と `Covers.refl`・`trans`・`covers_top_iff`、`src/types/scope.rs`（`Path`・`PathPattern`・`Range`・`covers`・`matches_kind`）、`src/types/scope/tests.rs`。
- 触るファイル: `src/types/scope.rs`（`pub mod expr;`、`Path::from_parts`・`join`、`PathPattern::at_base`）、新 `src/types/scope/expr.rs`、新 `src/types/scope/expr/tests.rs`（又は同じファイルの `#[cfg(test)] mod tests`）。
- 署名: signatures.md 第1節。
- 手順: (1) 四つの型を置く。(2) `covers` は Lean の `RangeExpr.Covers` の場合分けをそのまま写す（外側が Top なら真、絶対形どうしは `Range::covers`、起点付きどうしは同じ起点かつパスの条件の被覆、secrets どうしは真、他は偽）。(3) `resolve`・`TargetInput::resolve`・`snapshot_member` は Lean の定義の順で書く。(4) `PathEnv::new` は `PathEnv.Valid` の各条件を確かめる。
- 完了条件: `types::scope::expr::tests::covers_follows_lean_range_expr_covers`（表の形。行: Top が起点付き・secrets・絶対形を覆う、絶対形どうし、同じ起点の木が exact を覆う、**root と cwd の同じ幹は覆わない**、home と root、secrets どうし、secrets と起点付き、起点付きが Top を覆わない。行ごとに Lean の定理名か定義の腕をコメント）、`types::scope::expr::tests::covers_never_crosses_bases`（5起点の全ての順序対で、幹を同じにしても異なる起点は偽。O165・DET-R08）、`types::scope::expr::tests::covers_is_reflexive_and_transitive`（Lean の `Covers.refl`・`trans` の小さな全数の確かめ）、`types::scope::expr::tests::resolve_follows_lean`（起点の束縛あり・なし、secrets の未指定と空一覧、`atBase`）、`types::scope::expr::tests::snapshot_member_without_env_accepts_only_absolute`（Lean の `SnapshotMem` の `none` の腕）、`types::scope::expr::tests::path_env_rejects_invalid_words`。
- 起こりやすい弱め方（書かない）: 異なる起点を解決先で比べて同じとみなす。secrets の未指定（None）を空一覧として扱う。`resolve` の失敗を Top や空の列で返す。
- 依存: なし（B_WORK `46f3ff1ea`）。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib types::scope`。

### R30.02 パターンと対象の文字列の解析

- 目的: At の pattern と対象の文字列、範囲引数のリテラルを読む一つの解析を、Lean の `parsePatternText`・`parseTargetInput` と同じ定義で置く。DET-R02〜R07・R23 の拒否をこの関数で行う。
- 読むもの: signatures.md 第2節、`L/AtInput.lean` の `pathBasePrefixes`・`parseBasedRest`・`parsePathPatternText`・`parsePatternText`・`parseAtPattern`、`L/AtPatternText.lean` の例（`{work}/out/**`・`./data/a`・`data/**`・`.`・`{cwd}/data/**`・`~/notes`・`{secrets}`・`/data/**`、`~user/x`・`{root}/`・`a/../b`・`{base}/a`）、`L/TargetText.lean` の `parseTargetInput`、`src/types/scope.rs` の `PathPattern::parse`・`Path::parse`・`HostPattern::parse`、decisions.md の D55・DET-R02〜R07・R23。
- 触るファイル: `src/types/scope.rs`（`pub mod text;`）、新 `src/types/scope/text.rs`、その試験。
- 署名: signatures.md 第2節。
- 手順: (1) Lean の定義の場合分けの順で書く（`{secrets}` → 絶対形 → 既知の起点の前置き → `{` で始まる未知 → `.` → `./` → 裸の相対形）。(2) 絶対形の部分は既存の `PathPattern::parse` を呼ぶ。(3) 対象は `parseTargetInput` の順。
- 完了条件: `types::scope::text::tests::pattern_text_follows_lean_parse_path_pattern_text`（`L/AtPatternText.lean` の全ての例の行と、`..`・途中の `.`・空の要素・余分な末尾 `/`・中間の `**`・`~user`・`{name}`・NUL・逆斜線の拒否の行。行ごとに DET-R の番号をコメント）、`types::scope::text::tests::target_text_follows_lean_parse_target_input`（`/`・`.`・`~`・`./a`・`~/a`・`a/b`・`/a/b` の受理、`~user/a`・`a/../b`・`a//b`・`a/` の拒否）、`types::scope::text::tests::absolute_pattern_text_agrees_with_legacy_parse`（絶対形の入力で `PathPattern::parse` と一致。Lean の `ScopeDelta.parsePattern_eq`）、`types::scope::text::tests::endpoint_has_no_text_form`、`types::scope::text::tests::secrets_suffix_is_rejected`（`{secrets}/x` は None。DET-R10）。
- 起こりやすい弱め方（書かない）: `..` を正規化して受ける。未知の `{name}` を root からの相対形として読む。末尾の `/` を落として受ける。
- 依存: .01。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib types::scope`。

### R30.03 型の範囲の添字と組込みの範囲の列を範囲の式へ

- 目的: `RangeIndex` の閉じた添字と、組込みへ渡す閉じた範囲の列を、範囲の式にする（Lean の `RangeIx.fixed RangeExpr`、`Val.prim .. rs`）。この単位では起点付きの式を作る入口（.11）はまだ無いので、受理は変わらない。全ての読者を型の誤りで洗い出して分類する。
- 読むもの: signatures.md 第3節・第4.1節、`src/types/builtin.rs` の `RangeIndex` と `Index`、`git grep -n '\.range()' -- src`、`git grep -n 'instantiate(' -- src/types src/typeck`、`src/bytecode/program.rs` の `BuiltinRef`、`src/bytecode/codegen/tables.rs` の `scoped_builtin`、`src/bytecode/codegen/emit.rs` の `builtin_value`・`closed_ranges`、`src/builtins/iface.rs` の `CallCtx`・`PureCtx`・`IoCtx`、`src/builtins/funcs/scope.rs`、`src/builtins/funcs/http_client/checked_request.rs`、`src/refinterp/eval.rs`・`convert.rs`。
- 触るファイル: `src/types/builtin.rs`、`src/types/mod.rs`、`src/types/signature.rs`、`src/typeck/solve.rs`・`decls.rs`・`scoped_calls.rs`・`text.rs`（読者の型の追随だけ）、`src/ir/check.rs`・`src/ir/decision/arena.rs`・`src/ir/desugar.rs`（同）、`src/bytecode/program.rs`・`asm.rs`・`liveness.rs`・`verify.rs`・`codegen/tables.rs`・`codegen/emit.rs`・`codegen/mod.rs`、`src/builtins/iface.rs`・`table.rs`・`funcs/scope.rs`・`funcs/http_client/checked_request.rs`、`src/vm/dispatch/tasks/io.rs`、`src/refinterp/eval.rs`・`convert.rs`・`value.rs`、`src/cli/inspection.rs`、型が変わった試験の追随。
- 署名: signatures.md 第3節・第4.1節。この単位の後の `BuiltinRef.ranges` は `Vec<RangeExpr>` であり、`RangeArg` へは .06 で置き換える（signatures.md 第4.1節の注記。二段の置き換えは署名の変更に当たらない）。
- 手順: (1) `Index::Fixed` の中身を範囲の式へ。`fixed(Range)` は `Absolute` へ包む。(2) `range()` の戻り値を変え、コンパイルの誤りの全箇所を `r30/r30.03/readers.md` に「範囲の式のまま使う」「絶対形だけを受ける」の二つに分けて書く。絶対形だけを受ける読者は `absolute_range()` を使い、起点付き・secrets が来たら明示の誤り（型検査なら既存の診断、コード生成なら `internal(..)`、実行なら `Stop::Internal`）にする。(3) 旧 API の本体（`check_path_in`・`check_request_in`・`widen_*`）は `RangeExpr::Absolute` だけを受け、他は `Stop::Internal`（静的な拒否は .15）。(4) `widen_path_in` の被覆は `RangeExpr::covers`。
- 完了条件: `types::builtin::tests::fixed_absolute_round_trips`（`fixed(r).absolute_range() == Some(&r)`、`fixed(Range::Top) == TOP`）、`types::builtin::tests::fixed_expr_covers_follows_range_expr`（起点付きの添字どうしの被覆が `RangeExpr::covers` と一致し、`Var`・`Clause` の腕が変わらない）、`r30/r30.03/readers.md` の行数が `git grep -n '\.range()' -- src` の試験の外の行数と一致。lib の全件・`--test scoped_calls --test scope_annotations --test runtime_builtins --test vm_handlers` の失敗が0（受理は変わらない）。R10b の反例の台本（`r10b/sweep/`）の `final` の列で外れ0（取りまとめが走らせる）。
- 起こりやすい弱め方（書かない）: `absolute_range()` の `None` を Top として扱う。起点付きを読めない読者で `continue` する。`is_none()` の判定の意味を変える。
- 依存: .02。見込み: 90〜120 分。超える理由: 読者が約25箇所・14ファイルにまたがり、全てを一度に追随しないとコンパイルできない。途中の検査: `cargo build -p benitoite --all-targets`、`cargo test -p benitoite --lib`。

### R30.04 実行ごとの σ を RunInput と IoServices へ

- 目的: 実行の前に一度解決して固定した σ を、実行ごとの状態に置く（D54）。root は入口のパスの親（D53）、cwd は作業ディレクトリ、home は HOME。work・tmp・secrets は R70 が供給するまで None。
- 読むもの: signatures.md 第5節、decisions.md の D53・D54・D58、`src/runtime/io/services.rs` の `RunInput`・`IoView`、`src/runtime/run.rs` の `run_input`、`src/builtins/iface.rs` の `IoServices`、`git grep -n 'RunInput {'`（構造体の宣言を除き `src` に45箇所、クレート全体で74箇所）、`git grep -n 'impl.*IoServices for' -- src`。
- 触るファイル: `src/runtime/io/services.rs`、`src/runtime/run.rs`、`src/builtins/iface.rs`、`IoServices` の各実装（`src/refinterp/resources.rs`、`src/vm/dispatch.rs` の試験の `TestIo` など）、`RunInput` を作る全ての箇所（クレート全体で74箇所。多くは試験）、`IoServices` の6つの実装。
- 署名: signatures.md 第5節。
- 手順: (1) `RunInput` に欄を足す。(2) `run_input` は root・cwd・home を一度 `canonicalize` し、`PathEnv::new` で作る。HOME の取得の失敗は `std::io::Error` で返す（終了状態は既存の経路のまま。R70 で CLI の報告にする）。(3) 試験の `RunInput` は `PathEnv::new` で固定の絶対パスを使う（試験の補助を一つ置いてよい）。(4) 以後の実行で `current_dir`・HOME を読み直さない。
- 完了条件: `runtime::run::tests::path_env_is_fixed_once_from_entry`（入口のパスの親が root、作業ディレクトリが cwd。シンボリックリンクの入口では解決後の親。祖先の `package.bnt` を読まない。O164）、`runtime::run::tests::path_env_leaves_work_tmp_secrets_unbound`、`git grep -n 'RunInput {'` の全箇所（クレート全体）で `path_env` を書く（`cargo build -p benitoite --all-targets` が通る）。`git grep -n 'ancestor\|--root' -- src/runtime src/cli` で新しい行0。
- 起こりやすい弱め方（書かない）: HOME が無いときに cwd や `/` で代用する（DET-R11）。σ を `Option` にして試験の外で None を通す。
- 依存: .01。見込み: 75〜120 分。超える理由: `RunInput` の構造体の式がクレート全体で74箇所、`IoServices` の実装が6つあり、全てを一度に直さないとコンパイルできない。途中の検査: `cargo test -p benitoite --lib runtime::run`、`cargo build -p benitoite --all-targets`。

### R30.04a HOME の無い実行（J-R30-9 の案 A。再開1で足した）

- 目的: HOME が無い・解決できない環境でも、home を必要としないプログラムを実行できるようにする（DET-R11 は**必要な**基準の未束縛だけを拒否又は明示 Error とする）。R30.04 は `run_input` で HOME を必須として読み、無ければ `std::io::Error` で止める形で実装済みなので、それを直す。σ の home を未束縛にでき、At で home を読めば `AtFailure::Unbound(Home)`、静的な契約が home を必要とすれば実行前の拒否（.17）にする。
- 読むもの: detail.md 第9節 J-R30-9、signatures.md 第1節・第5節（再開1）、`src/types/scope/expr.rs`（R30.01 の `PathEnv`・`TargetInput::resolve`・`snapshot_member`）、`src/runtime/run.rs` の `run_input`（R30.04 の形）、`r30/r30.04/results.md`、`L/PathResolution.lean` の `resolveTargetSnapshot`・`checkAt` の `_, none, _` の腕（対象が解決できないときの `unbound (input.base?.getD .cwd)`）。
- 触るファイル: `src/types/scope/expr.rs` とその試験、`src/runtime/run.rs` とその試験、`PathEnv::new` の呼び出し元（R30.04 の後に `git grep -n 'PathEnv::new'` で数え、results.md に一覧を書く）。
- 署名: signatures.md 第1節（再開1の `PathEnv.home: Option<Path>`、`PathEnv::new` の `home: Option<Path>`、`TargetInput::resolve -> Option<Target>`）・第5節。
- 手順: (1) `PathEnv.home` を `Option` にし、`lookup(Home)` は未束縛で None。(2) `TargetInput::resolve` は home 形で home が無ければ None（Lean の `resolveTargetSnapshot` が None を返す形に当たる）。(3) `run_input` は HOME が無い・`canonicalize` できない・UTF-8 でない場合に home を None にし、他の基準（root・cwd）の失敗だけを `std::io::Error` にする。cwd や `/` で代用しない。(4) R30.04 の試験のうち HOME を必須とする行を、未束縛を確かめる行へ直す（期待を緩めるのでなく、J-R30-9 の決定に合わせる。旧と新の期待を results.md の表に書く）。
- 完了条件: `types::scope::expr::tests::home_may_be_unbound`（`lookup(Home)` が None、`{home}`・`~` の起点付きの範囲の `resolve` が None、home 形の対象の `resolve` が None、root・cwd は束縛）、`runtime::run::tests::missing_home_leaves_home_unbound`（HOME を消した子のプロセスの環境ではなく、`run_input` に渡す環境の読み口を差し替えられないなら、HOME の値を引数にとる非公開の補助を試験する。試験のためだけの公開の差し込み口は作らない）、`runtime::run::tests::program_without_home_runs_without_home`（統合で走らせられないなら lib で `run_input` の後の σ を確かめる）。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: HOME が無いときに cwd・`/`・空のパスで代用する。home を必要とする静的な契約を、HOME が無いのに受けて実行する（.17 が断る）。
- 依存: .04。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib types::scope`、`cargo test -p benitoite --lib runtime::run`、`cargo test -p benitoite --lib`。

### R30.05 Scope.PathBases と Process.pathBases の発行

- 目的: PathBases の型と、σ を一度読んだ値を返す発行の組込みを置く（D57、U02 S13 の案 A）。構成子・等号・鍵・Show・sort を持たない不透明型にする。
- 読むもの: signatures.md 第6節、[u02/candidates.md](../u02/candidates.md) S13、L50 の申し送り H11・H16・H23（detail.md 第3.6節）、`src/types/builtin.rs` の `BuiltinTypeId` と `PATH_IN`、`src/typeck/decls.rs` の sort の表（`PATH_IN` → `Sort::Target`）、`src/builtins/funcs/process.rs` の `working_directory`・`ENVIRONMENT_DECLS`、`src/bytecode/codegen/tables.rs` の `scoped_builtin`、`src/vm/dispatch.rs` の `Opcode::Prim`・`Opcode::Io` の腕（`reference.op.is_some()` で振り分ける）、`src/prelude/stdlib/IO/Process.bnt`、`L/Syntax.lean` の `Val.pathBases`・`Comp.issuePathBases`、07-04 の「PathBases の発行」の行。
- 触るファイル: `src/types/builtin.rs`、`src/typeck/decls.rs`（sort を持たない行）、`src/builtins/table.rs`（`IO_BUILTINS_WITHOUT_OPERATION`、型の表）、`src/builtins/funcs/process.rs`、新 `src/builtins/funcs/scope/bases.rs`（`scope.rs` を `scope/` の下へ移すなら `src/builtins/funcs/scope.rs` を `scope/mod.rs` へ）、`src/bytecode/codegen/tables.rs`、`src/prelude/stdlib/IO/Process.bnt`、`src/prelude/stdlib/Scope.bnt`（PathBases の文書コメント）、試験。
- 署名: signatures.md 第6節。
- 手順: (1) 型の番号と、等号・鍵・Show・Codec の不可を既存の不透明型（`IOError` など）と同じ表（`src/types/builtin.rs` の組込みの型の定義の表に `PathIn` と同じ `Opaque` の行）で宣言する。(2) `pathBases` の本体は `ctx.services().path_env()` を読み、`alloc_path_bases` で値を作る。home は `Option[String]` の欄にする（J-R30-9。.04a の後）。(3) コード生成は表に載った組込みだけ `op: None` で登録する。
- 完了条件: `builtins::funcs::process::tests::path_bases_returns_the_fixed_env`（二度呼んで同じ σ を読む。`read_path_bases(alloc_path_bases(σ)) == σ`）、`typeck::tests::path_bases_has_no_equality_key_or_show`（`=`・Map の鍵・補間・`Show` の要求が既存の符号で断られる。E0406・E0423・E0422）、`typeck::tests::path_bases_has_no_constructor`（`Scope.PathBases(...)` が断られる）、`typeck::effects::tests::environment_handler_does_not_remove_path_bases_effect`（Environment の全操作を扱う handle の中の `Process.pathBases()` の効果が残る。H11）、`bytecode::codegen::tests::io_builtin_without_operation_is_listed`（表に無い `Io` の組込みは今の内部の誤りのまま）、統合 `--test runtime_builtins` に `process_path_bases_runs_without_handler_search`。
- 起こりやすい弱め方（書かない）: `pathBases` を Environment の操作として宣言する（ハンドラで差し替えられる）。PathBases を record として公開する。`op: None` を全ての `Io` の組込みへ許す。
- 依存: .04a。見込み: 60〜90 分。途中の検査: `cargo test -p benitoite --lib builtins::funcs::process`、`cargo test -p benitoite --test runtime_builtins -- --exact process_path_bases_runs_without_handler_search`、heap-verify の `vm::`（第6節）。

### R30.05b R30.05 の続き: 効果の所属と操作の表を分け、契約表を直す（再開3で足した）

- 目的: R30.05 は、Lean の `Builtins.CoreAssumptions.pathBases_membership` に従って `Process.pathBases` を Environment の効果の所属へ登録した（`src/typeck/decls.rs` の `path_bases_membership`）。処理系の `EffectDef.ops` は「効果の所属」と「ハンドラが扱える操作の表」を兼ねるので、脱糖（`src/ir/desugar/decls.rs` の `types.effects` の `effect.ops` を `OpDef` にする箇所）が発行を `CoreProgram.ops` の操作にし、交換器の試験が `core operation binding is not an operation` で落ちた。所属と操作の表を `EffectDef.issuers` で分け（signatures.md 第6節）、R30.05 の lib の残りの三つの失敗（組込みの表の契約、名前解決の標準宣言の契約、組込みの型の変性の表）を直して R30.05 を閉じる。
- 読むもの: signatures.md 第6節（再開3の `EffectDef.issuers`）、detail.md 第9節 J-R30-10、`L/HandlerContracts.lean` の `effOps`・`handled`・`issuesSelected`・`Builtins.issuesIn`、`L/BuiltinEffects.lean` の `Builtins.CoreAssumptions.pathBases_never_handled`、`L/PathBasesTargets.lean` の `Builtins.CoreAssumptions.pathBases_membership`、`L/StandardVariance.lean`（PathBases の行）、07-04 の `HandlerContracts` の段落、`r30/r30.05/results.md`（「lib 全件の失敗の分類と停止の根拠」）、`src/types/mod.rs` の `EffectDef`、`src/typeck/decls.rs` の `EffectDef {` の2箇所と `path_bases_membership`、`src/typeck/effects/handle.rs` の `select`（`handled` を作る腕）、`src/ir/desugar/decls.rs` の操作の書き出し、`src/ir/core_ir.rs` の `Program`、`src/ir/check.rs` の `handle`（C-Handle。`self.program.ops` から `handled` を独立に計算し `handle.handled` と比べる）、`tests/desugar_export/exchange.rs` の効果の書き出し（`missing core operation` の照合。組込みの効果は書き出さない）、`src/builtins/table.rs` の `table_names_parts_capabilities_and_schemes_are_consistent`、`src/resolve/tests.rs` の `stdlib_source_and_table_contracts`、`src/typeck/tests/refine_check.rs` の `builtin_variances_match_d14`。
- 触るファイル: `src/types/mod.rs`（`EffectDef.issuers`）、`src/typeck/decls.rs`（`EffectDef {` の2箇所に空の `issuers`、`path_bases_membership` は `issuers` へ入れる）、`src/typeck/effects/handle.rs`（`issuers` が空のときだけ差し引く）、`src/ir/core_ir.rs`（`Program.issuer_effects`。`Program {` の初期化の箇所を `git grep` で数え直す）、`src/ir/desugar/decls.rs`（`ops` だけを書く今の形を保ち、`EffectDef.issuers` が空でない効果を `issuer_effects` へ書く）、`src/ir/check.rs`（`handle` の `handled` の計算で `issuer_effects` の効果を入れない。Lean の `!issuesSelected`）、`tests/desugar_export/exchange.rs`（照合は `ops` だけを読む今の形を保つ。発行が `core.ops` に無いことの照合を足す）、`src/builtins/table.rs` の試験（末尾の部分表と発行の分類の期待の行を足す。既存の番号・名前・能力の検査を保つ）、`src/resolve/tests.rs`（`IO_BUILTINS_WITHOUT_OPERATION` の発行だけを別の行に分類し、それ以外の旧制約を保つ）、`src/typeck/tests/refine_check.rs`（`(B::PATH_BASES, "PATH_BASES", 0, vec![])` の行。Lean の `StandardVariance` の0引数の行）、`src/ir/desugar/tests.rs` 又は `src/typeck/effects/tests.rs`（試験）、`EffectDef {` を作る試験の補助（`git grep -n 'EffectDef {'` で数え直す）。
- 署名: signatures.md 第6節（`EffectDef.issuers`）。
- 手順: (1) 欄を足し、`path_bases_membership` を `issuers` へ。(2) `handle.rs` の差し引きの条件に `effect.issuers.is_empty()` を足す。(2a) IR に `issuer_effects` を足し、脱糖が書き、IR の検査器が読む。(3) 脱糖と交換器が `ops` だけを読むことを確かめ、発行が操作の表に入らない試験を置く。(4) 三つの契約表の試験の期待を、Lean の定義（`StandardVariance` の行、発行の分類）で読んで直す。今の実装の出力に合わせて書き換えない。旧の制約（IO の能力と `Benitoite.` の接頭辞の規則、部分表の番号）は発行の行以外で保つ。(5) `golden` と `vm_handlers` を走らせ、Environment の全ての操作を扱う `handle` で効果が消える前提の既存の期待があれば、J-R30-10 の回答に従って直すか止めて報告する（期待の一覧を results.md に書く）。
- 完了条件: `typeck::effects::tests::environment_handler_does_not_remove_path_bases_effect`（R30.05 の試験。済み）、`typeck::effects::tests::issuer_keeps_label_even_without_path_bases_call`（Environment の全ての操作を扱う `handle` の本体が `Process.workingDirectory()` だけを呼ぶ形でも、`Environment` の効果が残る。Lean の `handled` の `issuesSelected`。J-R30-10 の案 A のとき）、`ir::desugar::tests::issuer_is_not_a_core_operation`（`CoreProgram.ops` に発行の束縛が無く、Environment の4操作はあり、`issuer_effects` に Environment がある）、`ir::check::tests::environment_handler_keeps_issuer_effect`（Environment の4操作を全て扱う `handle` を通常のソースから脱糖し、`check_program` の結果が空で、`handle.handled` に Environment が無い。RV-R30-plan-claude の所見4）、`exchange_tests::typed_try_exchange_matches_independent_corpus_ten`（R30.05 で落ちた試験）、`builtins::table::tests::table_names_parts_capabilities_and_schemes_are_consistent`、`resolve::tests::stdlib_source_and_table_contracts`、`typeck::tests::refine_check::builtin_variances_match_d14`。lib の全件で sandbox の既知の6件のほかの失敗が0。`--test runtime_builtins -- --exact process_path_bases_runs_without_handler_search`、`--test golden`、`--test vm_handlers` の失敗0。gc-stress の `--test runtime_builtins`。
- 起こりやすい弱め方（書かない）: 発行を操作として受け入れる。交換器の照合を消す・発行を黙って交換の対象から除く。契約表の旧制約を一律に緩める。変性の表の行を実装の出力から写す。
- 依存: .05、J-R30-10 の回答（案 A。2026-11-17）。見込み: 90〜150 分。超える理由: 型・効果の差し引き・脱糖・交換器・三つの契約表をそろえないと lib 全件が通らない。途中の検査: `cargo test -p benitoite --lib typeck::effects`、`cargo test -p benitoite --lib exchange_tests`、`cargo test -p benitoite --lib`。

### R30.06 範囲の列の実行時の表現 (1): 関数の参照と組込み

- 目的: 範囲パラメータを持つ利用者の関数を呼ぶとき、呼出し元の具体化を範囲の値として渡し、本体の中の開いた範囲の組込みの呼び出しを閉じる（J-R10a-5 の案 A の R30 分、J-R30-1 の案 A）。この単位は関数の参照（`ValKind::TopFn`）と組込み（`ValKind::Builtin` と組込みの呼び出し）を受け持つ。方式の確認の単位であり、signatures.md 第4.2節の「未確定」と配置の表を確かめる。
- 読むもの: signatures.md 第4.1節・第4.2節（再開1の配置の表）、[r10a/detail.md](../r10a/detail.md) の J-R10a-5、`L/Syntax.lean` の `Val.prim`・`Val.fnRef` の `rs`、`src/ir/core_ir.rs` の `ValKind::TopFn`・`Builtin`、`src/bytecode/codegen/emit.rs`（`"open range reached the bytecode generator"` の5箇所、`call` の辞書の配置 `dicts`、`builtin_value`、`closed_ranges`）、`src/bytecode/codegen/analysis.rs`（捕捉の鍵）、`src/bytecode/codegen/tables.rs` の `scoped_builtin`、`src/bytecode/program.rs` の `Proto`・`BuiltinRef`・`CompiledProgram`、`src/bytecode/liveness.rs` の `Opcode::Prim`・`Opcode::Io` の腕（`builtin.arity` 分を読む）、`src/vm/dispatch.rs` の `Opcode::Prim`・`Opcode::Io` の腕と `execute_builtin`、`src/vm/dispatch/tasks/io.rs` の `call_ranges`（待つ IO の開始と完了で範囲を読む2箇所）と `args`、`src/runtime/io/services.rs` の `builtin_overrides`（試験だけの差し替え。`tasks/io.rs` が読む）、`src/bytecode/verify.rs`、`src/bytecode/asm.rs`、`tests/scoped_calls/` の既存の範囲パラメータの試験、探り p08。
- 触るファイル（再開1で数え直した）: `src/bytecode/program.rs`、`src/bytecode/codegen/emit.rs`・`analysis.rs`・`tables.rs`・`mod.rs`・`state.rs`（`Proto` の初期化）、`src/bytecode/liveness.rs`（生存情報の `arity + hidden`、`BuiltinRef` の初期化4箇所）、`src/bytecode/verify.rs`（範囲の値の番号の範囲の確かめ、`BuiltinRef` の2箇所・`Proto` の2箇所）、`src/bytecode/asm.rs`（`BuiltinRef` 2・`Proto` 1・`CompiledProgram` 1）、`src/vm/dispatch.rs`（組込みの呼び出しで `Hidden` を読む部分）、`src/vm/dispatch/tasks/io.rs`（`call_ranges` が枠から `Hidden` を読む）、`CompiledProgram {` の初期化の全箇所（`src` に27。多くは試験。`git grep -n 'CompiledProgram {'` で数え直して results.md に一覧）、`src/bytecode/codegen/tests.rs`、`tests/scoped_calls/`（新しい試験）、範囲を観測する lib の試験の置き場所（`src/vm/tests.rs` 又は `src/runtime/run/tests/`）。
- 署名: signatures.md 第4.2節。
- 手順: (1) 範囲の表を置き、閉じた具体化を登録する。(2) 範囲パラメータを持つ関数の `Proto.range_params` と、呼び出しの並びの範囲の値の位置を辞書の後に置く（配置の表）。(3) 本体の中の `RangeIndex::var(i)` は i 番目の範囲の値のレジスタへ写す。(4) 組込みの `BuiltinRef.ranges` を `RangeArg` にし、`BuiltinRef.hidden` を数え、`Hidden` の値を VM が範囲の表で閉じる。生存情報は `arity + hidden` を読む。待つ IO の `call_ranges` は枠の同じ並びから読み直す。(5) 関数の参照の値（`TopFn` を値にする）と、開いた列の組込みの値は、範囲の値を捕えた閉包にする。(6) 五箇所の `open range reached the bytecode generator` のうち、関数の参照と組込みの三箇所を外す（操作・メソッドの二箇所は .07）。
- 完了条件:
  - 受け渡しの観測（所見7）: lib の試験 `vm::tests::hidden_ranges_reach_builtin_in_order`。試験だけの差し替え（`IoRuntime.builtin_overrides`）で `Benitoite.IO.File.readTextIn` を「`ctx.ranges()` の各要素の `suffix` を並べた文字列を `Ok` で返す」本体に替え、ソースの `readUnder[range R: path](path: Scope.PathIn[R])` を (a) 同じ呼び出し箇所から R=`"/a/**"` と R=`"/b/**"` で二度呼ぶ、(b) 二つの範囲パラメータ `[range R: path, range S: path]` を持つ関数が R と S を別の組込みの呼び出しへ渡す、(c) R=A と R=B の二つの関数の値を作り逆順で呼ぶ、の三つで、結果の文字列が具体化どおりに並ぶ。差し替えは信頼する内部構築であり、範囲の列が組込みへ届くことだけを確かめる（detail.md 第2.3節）。差し替えで書けない形が出たら止めて報告する。
  - 実行（保持対象の一致）: 統合 `--test scoped_calls` の `range_parameter_io_runs_with_caller_instantiation`（探り p08 の形。試験の一時ディレクトリのファイルを読み、内容が返る）、`range_parameter_function_value_runs`（R10a.31 の行）、`nested_range_parameter_call_passes_through`。これらは保持したパスを読むので、範囲の取り違えは観測しない（範囲の観測は上の lib の試験と R30.14a）。
  - 生存情報: `bytecode::liveness::tests::hidden_values_are_read_by_builtin_calls`（`hidden` 個のレジスタが呼び出しの命令で生きている）。待つ IO: `vm::tests::hidden_ranges_survive_io_wait`（差し替えた IO の組込みが待ちを返し、完了の処理でも同じ範囲の列を読む）。
  - `git grep -n 'open range reached the bytecode generator' -- src` が2。`bytecode::verify` の試験 `range_value_index_is_checked`。`--test call_allocations` の失敗0。lib の全件の失敗0。heap-verify の `vm::`、gc-stress の `--test scoped_calls`（第6節）と、待つ IO の lib の試験を同じ構成で `cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify,gc-stress -- --exact vm::tests::hidden_ranges_survive_io_wait`（差し替えは `cfg(test)` なので lib の試験として名指しする。再所見4）。
- 起こりやすい弱め方（書かない）: 開いた位置を Top で閉じる。範囲の値が無いときに最初の閉じた具体化を使い回す。範囲の表の外の番号を `0` に丸める。生存情報で隠れた値を数えない（GC の対象でないことを理由にしない）。待つ IO の再開で範囲を読み直さず開始時の列を別の場所に複写する（枠の値と食い違う）。
- 依存: .03。見込み: 150〜210 分。超える理由: コード生成・生存情報・検証器・VM・待つ IO の五つの層を一度に通さないと最小の形が実行できない。超えたら .06a（コード生成・生存情報・検証器）と .06b（VM・待つ IO と試験）に分ける区切りで止める。途中の検査: `cargo test -p benitoite --lib bytecode::`、`cargo test -p benitoite --lib vm::`、`cargo test -p benitoite --test scoped_calls`、`cargo test -p benitoite --lib`。
### R30.07 範囲の列の実行時の表現 (2): 操作・メソッド・閉包・継続

- 目的: 範囲パラメータを持つ操作（`Val.op o tys rs`）とメソッド（`Comp.meth .. rs`）の呼び出しで、範囲の値を節・メソッドの本体へ渡す。節の範囲パラメータ（`Clause.mk .. nranges`）を節の本体の範囲の値として受ける。
- 読むもの: signatures.md 第4.2節の配置の表、[r10a/method-range-params.md](../r10a/method-range-params.md)、`L/Syntax.lean` の `Val.op`・`Comp.meth`・`Clause.mk`、`src/bytecode/codegen/emit.rs` の `ValKind::Op` の腕と `method`、`src/bytecode/liveness.rs` の `Opcode::Method`・`Perform` の腕、`src/vm/dispatch/handlers.rs` の `invoke_clause`、`src/vm/handler.rs`、`src/vm/unwind.rs`、`src/bytecode/program.rs` の `OpInfo`・`ClauseDesc`・`MethodInfo`、.06 の差し替えの試験。
- 触るファイル: `src/bytecode/codegen/emit.rs`・`analysis.rs`、`src/bytecode/liveness.rs`（メソッドと操作の使用の数に範囲の値を含める）、`src/bytecode/program.rs`（`OpInfo.arity` に範囲の値を含めるだけで足りなければ、`MethodInfo` に範囲の個数の欄を足す必要があり、署名の変更なので止める）、`src/vm/dispatch/handlers.rs`（節の枠へ範囲の値を写す部分だけ）、試験。
- 署名: signatures.md 第4.2節。
- 手順: (1) 操作の引数の並びに範囲の値を置き、節の本体はそれを受ける。(2) メソッドの呼び出しは辞書のメソッドの本体へ同じ並びで渡す。(3) 継続の再開（`resume`）は範囲の値を運ばない（節の本体の枠の中にある）。(4) 残る二箇所の `open range reached the bytecode generator` を外す。
- 完了条件:
  - 受け渡しの観測（所見7）: .06 と同じ差し替えで、`vm::tests::clause_ranges_reach_builtin_in_order`（範囲パラメータを持つ操作を R=A と R=B で二度 perform し、節の中の組込みの結果が具体化どおり）、`vm::tests::method_ranges_reach_builtin_in_order`（メソッドを R=A・R=B で呼ぶ）、`vm::tests::closure_ranges_survive_reverse_calls`（範囲パラメータを持つ関数の中のラムダを R=A・R=B で二つ作り、逆順で呼ぶ）、`vm::tests::ranges_survive_resume`（節の中で `resume` した後、本体の続きで同じ R の組込みを呼ぶ）。
  - 実行: 統合 `--test vm_handlers` の `clause_range_parameter_reaches_open_io`、`--test scoped_calls` の `method_range_parameter_runs`・`lambda_captures_range_value`（保持対象の一致を確かめる）。
  - `git grep -n 'open range reached the bytecode generator' -- src` が0。lib の全件の失敗0。heap-verify の `vm::` と gc-stress の `--test vm_handlers`（第6節）。
- 起こりやすい弱め方（書かない）: 節の範囲パラメータを外側の Top で代用する。メソッドの範囲を辞書の作成時の具体化に固定する（呼び出しごとに違いうる）。
- 依存: .06。見込み: 90〜150 分。途中の検査: `cargo test -p benitoite --test vm_handlers`、`cargo test -p benitoite --test scoped_calls`、`cargo test -p benitoite --lib`。
### R30.08 範囲の列の実行時の表現 (3): 参照インタプリタ

- 目的: 参照インタプリタでも開いた範囲の列を呼出し元の具体化で閉じ、VM と同じ結果を出す。
- 読むもの: `src/refinterp/eval.rs`（`"open range reached the reference interpreter"` の4箇所、値の環境）、`src/refinterp/convert.rs` の `call_scoped` と試験だけの差し替え（`cfg(test)` の欄）、.06・.07 の試験。
- 触るファイル: `src/refinterp/eval.rs`・`value.rs`・`convert.rs`・`index.rs`、`src/refinterp/tests.rs`。
- 署名: signatures.md 第4.2節の最後の段落。
- 手順: 枠の環境に範囲変数の値（閉じた範囲の式）を持ち、`TopFn`・`Builtin`・`Op`・メソッドの開いた列を閉じる。
- 完了条件: `refinterp::tests::open_ranges_match_vm`（.06・.07 の受け渡しの観測の7入力を、参照インタプリタの差し替えで同じく範囲の列を文字列にし、VM と出力・終了状態が同じ。範囲を観測しない比較では取り違えを見つけられないので、差し替えの出力を比べる）、`.06`・`.07` の実行の試験の入力も同じく一致。`git grep -n 'open range reached the reference interpreter' -- src` が0。
- 起こりやすい弱め方（書かない）: 参照インタプリタだけ Top で閉じる。比較の試験で出力の一部だけを比べる。
- 依存: .07。見込み: 60〜90 分。途中の検査: `cargo test -p benitoite --lib refinterp::`、`cargo test -p benitoite --lib`。
### R30.09 At の失敗の公開型と内部の保存からの変換

- 目的: U02 案 B の19型と `ScopeError.At(AtDetail)` を標準ソースに置き、内部の九欄（Lean の `Detail`）から公開の値を作る。Show の腕を足す（J-R30-4）。
- 読むもの: signatures.md 第7.1節・第7.3節、[u02/candidates.md](../u02/candidates.md) S16 の「完全な宣言の候補」と注記、[u02/decisions.md](../u02/decisions.md)、[l50/u02-options.md](../l50/u02-options.md) 第2節・第4節、README 2026-11-05 の U02 の決定、`L/ScopeSyntax.lean` の `Detail`・`AtFailure`、`L/Syntax.lean` の `AtError.save`・`Detail.publicTree`、`L/AtErrorReaders.lean`、`src/prelude/stdlib/Scope.bnt`・`Trait.bnt`（`implement Show[Scope.ScopeError]` と `renderStrings`）、`src/builtins/table.rs` の `tags`、decisions.md の D61。
- 触るファイル: `src/prelude/stdlib/Scope.bnt`、`src/prelude/stdlib/Trait.bnt`、`src/builtins/table.rs`（`tags`）、新 `src/builtins/funcs/scope/at.rs`（`AtFailure`・`AtOriginal`・`AtDetail`・`alloc_at_error`。`check_at` は .14）、試験。生成 Skill（`cargo run -p benitoite --example gen_skill`）。
- 署名: signatures.md 第7.1節（`check_at` を除く）・第7.3節。
- 手順: (1) 19型と `At` を宣言する。(2) `tags` に構成子の番号を足し、標準ソースの宣言順と一致することを既存の照合（`SCOPE_ERROR_*` と同じ試験）に加える。(3) `alloc_at_error` は九欄を Lean の `publicTree` の形へ写す。secrets の原子は保存値では切り詰めない（Show で要約する）。(4) Show は D61（引用・エスケープ・4096 バイトの上限）を `At` にも当て、secrets を含む原子を一覧名と件数に要約する（J-R30-4 の推す形）。
- 完了条件: `builtins::funcs::scope::at::tests::public_tree_follows_lean_detail_public_tree`（失敗7種のうち At が返す6種、元の入力が Text と Pattern、解決済みの複数原子、両起点の有無の行。Lean の `Detail.publicTree` の定義の腕をコメント）、`builtins::table::tests::scope_error_tags_match_declaration_order`（既存の試験に `At` と19型の構成子を足す）、stdlib の文書の例（`Scope.bnt` の `benitoite test` の例に At の照合を一つ）、`typeck::tests::at_failure_is_exhaustive`（`AtFailure` の match の網羅性。`outsideScope` が無い）、`tests/scoped_calls` の `legacy_api_never_returns_at`（旧 `checkPathIn`・`checkPath` の Error は旧6構成子だけ。O097）、`--test stdlib_doc_examples`・`--test skill_docs` の失敗0（生成 Skill を作り直した）。
- 起こりやすい弱め方（書かない）: 保存値を Show の上限で切り詰めて持つ。`AtFailure` に `OutsideScope` を足す。secrets の全パスを Show に出す。
- 依存: .02（`RangeExpr` の公開写しに使う）。見込み: 90〜120 分。超える理由: 標準の宣言・タグ・Show・内部からの変換と生成 Skill を一度にそろえないと標準ソースの網羅性の検査が通らない。途中の検査: `cargo test -p benitoite --lib builtins::funcs::scope`、`cargo test -p benitoite --test stdlib_doc_examples`。

### R30.10 篩の検査の計画の型と構築（再開1で作り直した。所見1・3・4）

- 目的: 篩付きの型（消す前の型）と、宣言した構成子の欄型（`DeclaredTypes`。再所見1）と、環境の変数の型（`EnvBinding`。再所見2）から、実行時の検査の計画を作る一つの関数を置く。計画は ADT を宣言の表で持ち（多相再帰の data でも有限）、述語の自由変数を出どころとともに `env` に並べる。この単位では脱糖・外部の照合・実行に接続しない。
- 読むもの: signatures.md 第8.0節〜第8.2節、`L/RefinementCheck.lean` の `accepts`、`L/ExternalCheck.lean` の `externalCheck`・`externalCheckFields`（構成子の欄を宣言の型の具体化で辿る）、`src/types/mod.rs` の `Ty::Refined`・`RefinedTy`（`base`・`binder`・`pred`）・`AdtDef`・`CtorDef`、`src/types/refine.rs` の `TermVar`（`Bound`・`Local`・`ArgSlot`）・`Pred`・`Sort`、`src/typeck/decls.rs` の sort の表、`check_data`（構成子の欄の宣言型を `record_field_types` にだけ残し、`CtorDef.fields` と `decl_types` に基の型を置く）と record の宣言（`record_refinements`・`record_field_types`、`base_reads_earlier_field` の周りの注記）、`src/typeck/mod.rs` の `RecordFieldTypes`・`TypeckOutput`、`S/Basic.lean` の `fieldBase`・`RecordDecl.conDecl`・`RecordDecl.refinement`、`S/Rules.lean` の `E_ConCall`・`E_Record`、`src/typeck/text.rs` の型の表示、探り p09（`Nest[T]`）。
- 触るファイル: 新 `src/types/check_plan.rs`、`src/types/mod.rs`（`pub mod check_plan;`）、新 `src/typeck/check_plan_view.rs`（`DeclaredTypes` の `TypeckOutput` への実装）、`src/typeck/mod.rs`（`mod check_plan_view;`）、その試験。
- 署名: signatures.md 第8.1節・第8.2節。
- 手順: (1) 型を辿り、篩の層ごとに `Layer` を作る。層の自分の変数（`self_var`）と、その層から見た環境の変数の de Bruijn の番号を、層の入れ子に合わせて計算する（同じ環境の変数を全ての層で同じ `EnvSlot` に結ぶ）。(2) ADT は `BindingId` で一度だけ `DataDecl` に登録し、構成子の欄は `DeclaredTypes::ctor_fields` の型（data は宣言した欄型、record は頂上の篩を除いた型。`Ty::Param` を `CheckNode::Param` に）から作る。`AdtTable` の `CtorDef.fields` を直接読まない。具体化は `Data { decl, args }` の `args` に持つ。(3) 裸の record の型には record 全体の篩の層を置かない（Lean の `RecordDecl.conDecl` と `E_Record` の展開。篩付きの別名など型の外側の層は (1) で確かめる）。(3a) 環境の変数ごとに、`EnvBinding` の型から写す形の節点を作る。(3b) 検査する型と環境の型（宣言の行の外）に現れる `Ty::Param`・`Ty::Rigid`・`Ty::App` は `CheckNode::Unobserved` にする。宣言の行の欄の `Ty::Param(i)` は `Param(i)`。入れ子の位置の `Opaque` は実行時に `None` の slot になる。鍵・要素の形が `Unobserved` か `Opaque` を内に含む Map・Set は `KeyView::Counted` にする。述語の項が表す節点（変数の写す形、`Field` の鎖の行き先、measure の引数）が `Unobserved` そのものなら `PlanError::ObservesUnobserved`（内に含むだけならよい。signatures.md 第8.0節の定義）。(3c) Lean の `Term.HasData.widen`（`DataObservationLe`。`L/Declared.lean`）が型変数の引数を sort を持つ型へ読み替えないことを、`TypeArgsLe` の定義を辿って確かめ、results.md に書く。読み替えるなら止めて報告する。(4) `EnvBinding` に無い自由変数・残った `ArgSlot` は `PlanError::UnboundVariable`。(5) 篩が一つも無ければ None。`outer_only` が真なら外側の層の下を辿らずに `Scalar` などの形だけを置く（値から項を作るのに要る宣言は登録する）。
- 完了条件: `typeck::check_plan_view::tests::data_field_refinement_reaches_plan_from_source`（通常のソースを型検査した `TypeckOutput` から作る。外側に篩が無く、data の構成子の欄だけに篩がある宣言 `data Box Box(Integer{v | 0 < v}) end data` の型 `Box` の計画に、欄の述語が残る。手で `AdtTable` を組まない。再所見1）、`typeck::check_plan_view::tests::record_top_field_refinement_follows_lean_condecl`（通常のソースの record `Span` の欄の頂上の篩と record 全体の篩は、裸の `Span` の計画に現れず、欄の内側の篩（`items: List[Integer{v | 0 < v}]`）と、篩付きの別名 `type ValidSpan = Span{s | ...}` の外側の層は現れる。Lean の `RecordDecl.conDecl` の `fieldBase` と `E_Record`）、`types::check_plan::tests::plan_keeps_alias_type_argument_and_field_layers`（別名 `type Pos = Integer{v | 0 < v}`、型引数 `List[Pos]` の層が計画に残り、篩の無い同じ形の型は None）、`typeck::check_plan_view::tests::environment_shapes_follow_variable_types`（`EnvBinding::Locals` の変数 `xs: List[Shape]`（`Shape` は data）と `ExternalParams` の引数 `List[Box]` の写す形が、要素の data の宣言の行を指す。再所見2）、`types::check_plan::tests::recursive_data_plan_is_finite`（直接再帰 `Tree`、相互再帰の二つの data、多相再帰 `Nest[T]` で構築が終わり、`decls` の行の数が届く ADT の数）、`types::check_plan::tests::environment_slots_follow_binders`（`Integer{x | x < n}` の `n` が `Local` のとき `EnvSource::Hidden(0)`、外部の結果型 `List[Integer{x | x < n}]` の引数 `n` が `ExternalArgument(0)`、入れ子の層でも同じ `EnvSlot`）、`types::check_plan::tests::unbound_variable_is_an_error`、`typeck::check_plan_view::tests::function_type_parameter_is_unobserved`（通常のソースの多相関数 `function f[T](xs: List[T], n: Integer)` の中の `Refinement.check` の目標型 `Integer{x | x < List.length(xs)}` の環境 `xs` の写す形が `List(Unobserved)`、`Box[T]` の欄は `Data { args: [Unobserved] }`。再開3）、`types::check_plan::tests::observing_unobserved_is_an_error`（`Unobserved` の節点そのものを `Field` で読む述語を手で作ると `ObservesUnobserved`、`List(Unobserved)` の `listLength` は誤りにならない。表層からは作れないことの対照）、`typeck::check_plan_view::tests::rigid_and_applied_types_are_unobserved`（多相の操作の節の中の `Refinement.check` の環境 `xs: List[A]`（`A` は `Ty::Rigid`）の写す形が `List(Unobserved)`、`xs: List[F[Integer]]` の要素も `Unobserved`。RV-R30-plan-claude の所見3）、`types::check_plan::tests::counted_keys_follow_unobserved`（`Set[K]`・`Map[K, V]`（`K` は関数の型パラメータ）・`Set[Box[A]]` が `KeyView::Counted`、`Set[Integer]` は `Full`）。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: 環境の変数を見つけられない層を捨てる。再帰の ADT の欄を `Opaque` にして止める（値に沿って辿れば有限なので Opaque にする理由が無い）。篩の無い型と篩の有る型を同じ None にする。
- 依存: .03。見込み: 135〜195 分。超える理由: de Bruijn の番号の写し・宣言の表・宣言の読み口の実装を一度にそろえないと試験が書けない。途中の検査: `cargo test -p benitoite --lib types::check_plan`、`cargo test -p benitoite --lib`。

### R30.10a 値から閉じた項への変換と検査の評価（再開1で足した。所見3・4）

- 目的: 計画に従い、実行時の値と環境の値を閉じた項へ写し、篩を閉じた評価で確かめる（Lean の `Val.toTerm?`・`accepts`・`externalCheck`）。
- 読むもの: signatures.md 第8.4節、`src/proof/closed.rs` の `eval_pred_with`・`closed_true` と冒頭の注記、`src/runtime/heap/` の公開の層の読み出しの関数（`ValueCtx::str`・`field`・`fields_header`・リストの走査）、R30.10 の計画。
- 触るファイル: 新 `src/runtime/refine_check.rs`、`src/runtime/mod.rs`（`pub mod refine_check;`）、試験。
- 署名: signatures.md 第8.4節。
- 手順: (0) 最初に、signatures.md 第8.0節の「Map の鍵・Set の要素」の条件 (ii)(iii) を確かめる: `L/Observation.lean` の `keyCode?`（Decimal の `decimalNormal`、List・Map・Set・data の入れ子）と、処理系の Map・Set の鍵の等しさ（`src/runtime/` の Map・Set の鍵の比較）と、型検査の鍵の要約（`AdtDef.key_summary`、E0423）を読み、`Key` を満たす型の全ての値で、処理系の鍵の等しさと `keyCode?` の等しさが一致し、`keyCode?` が値を持つことを results.md に表で書く。一つでも一致しなければ、`KeyView::Counted` の代わりの鍵を実装せずに止めて報告する。(1) `value_term` は値を明示の積み重ね（`Vec`）で辿る。data の値に入るときに `DataDecl` を引き、`Param(i)` を呼出し元の `args` で解決する（解決の鎖も積み重ねに置く）。(2) `environment` は `EnvSlot` の順に値を写す。(3) `accepts` は `outer_only` で外側の層だけか全入れ子かを分ける。層の `sort` が None なら、値を写さず環境の代入だけで評価する（Lean の `p.closedTrue`）。`KeyView::Counted` の鍵の位置には項目の順の番号の整数を置く。(4) 評価不能は偽、`ProofStop` と形の食い違いは `Stop::Internal`。
- 完了条件: `runtime::refine_check::tests::value_term_follows_lean_to_term`（整数の各幅・Character・Float の二幅・Decimal・Boolean・Unit・String・Bytes・List・Map・Set・data・PathIn の対象の行と、関数・資源が None の行）、`runtime::refine_check::tests::environment_changes_the_result`（同じ値 4 と同じ計画 `Integer{x | x < n}` で、n=5 は真、n=3 は偽。所見3）、`runtime::refine_check::tests::unobserved_slots_keep_counts`（`List(Unobserved)` の写しで、要素は `None` の slot、slot の数は値の長さと同じ。`listLength` の評価が全体を写した項の評価と同じ。再開3）、`runtime::refine_check::tests::counted_keys_match_lean_size`（`KeyView::Counted` の Set・Map の `setSize`・`mapSize` の評価が、全体を写した項（具体型を知る場合）の評価と同じ。整数の鍵と data の鍵の両方。再開4）、`runtime::refine_check::tests::none_sort_layer_follows_closed_true`（根が `Opaque` の層と根が `Unobserved` の層で、環境が真にする述語は真、偽にする述語は偽。値を読まない。再開4）、`runtime::refine_check::tests::environment_data_collection_is_converted`（環境の `xs: List[Shape]` を Lean の `Val.toTerm?` と同じく構成子の名前を保った項へ写し、`x < List.length(xs)` と、構成子を読む述語の両方の評価が Lean の定義どおり。再所見2）、`runtime::refine_check::tests::recursive_values_follow_lean`（`Tree` と `Nest[T]` の有限の値で、record 全体の篩と欄の篩の評価が Lean の `externalCheck` の定義どおり。所見4）、`runtime::refine_check::tests::outer_only_ignores_inner_layers`、`runtime::refine_check::tests::unevaluable_predicate_is_false`、`runtime::refine_check::tests::deep_list_does_not_grow_the_stack`（長さ 100,000 の List。gc-stress では 1/100）。lib の全件の失敗0。heap-verify の `runtime::refine_check`。
- 起こりやすい弱め方（書かない）: 評価不能を真にする。環境の値が無いときに述語を真とする。項にできない値を既定の項にする。
- 依存: .10。見込み: 120〜150 分。超える理由: 鍵の等しさの条件の確かめを最初に行う。途中の検査: `cargo test -p benitoite --lib runtime::refine_check`、`cargo test -p benitoite --lib`。

群 A の完了条件: 上の13単位の完了条件。開いた範囲の列で終了状態 3 になる形が0（`git grep -n 'open range reached' -- src` が0）。detail.md 第5.2節の各行の判定（確かめた形・止めた形）を `r30/results.md` の群 A の節に書く。群 A の取り込みの後の性能 short（第7.5節）。群のレビュー（第7.7節）。見込み: 群の単位の和 18時間15分〜26時間45分（済みの .01〜.04a の 5時間〜7時間を含む）。

## 群 B: At と静的な入口

### R30.11 範囲引数の解決で相対形・起点・secrets を範囲の式へ

- 目的: 効果の範囲引数（`File.Read["data/**"]`）、PathIn の添字（`Scope.PathIn["{cwd}/out/**"]`）、範囲パラメータの具体化のリテラル（`[R: "data/**"]`）で、起点付きの形と `{secrets}` を受ける（D55）。種類がパスでない位置の起点付きの形は断る。解決の結果を型検査まで範囲の式のまま運ぶ（所見9-1）。
- 読むもの: signatures.md 第10節（再開1）、`src/resolve/mod.rs` の `ResolveOutput.scopes`、`src/resolve/scope.rs`（`ScopeArgKind::String` の経路と `scopes.insert` の3箇所）、`src/typeck/decls.rs` の `resolved.scopes.get` の3箇所、`src/typeck/effects/declarations.rs` の `resolved.scopes.get` の1箇所、`src/resolve/tests.rs` の `out.scopes` の試験、`src/typeck/scope/local.rs` の `ScopeArgument::String` の読み、D55・DET-R01〜R07。
- 触るファイル（再開1で数え直した）: `src/resolve/mod.rs`、`src/resolve/scope.rs`・`tests.rs`、`src/typeck/decls.rs`、`src/typeck/effects/declarations.rs`、`src/typeck/scope/local.rs`（At の経路が後で使う共通の読みだけ。旧 API の経路は変えない）、`tests/scope_annotations.rs`。
- 署名: signatures.md 第2節・第3節の `fixed_expr`・第10節。
- 手順: (1) `ResolveOutput.scopes` の型を範囲の式へ。(2) 文字列の範囲引数を `parse_pattern_text(kind, s)` で読む。起点付き・secrets はパスの種類だけ（`fits_kind`）。他は既存の E0520。(3) 型検査の読者は `RangeIndex::fixed_expr` で添字を作る。(4) 不正な文字列は既存の診断。
- 完了条件: `resolve::tests::relative_effect_argument_is_rooted`（`File.Read["data/**"]` の `scopes` の値が `Based(Root, tree data)`、`"./data/a"`・`"."`・`"{cwd}/x"`・`"~/x"`・`"{work}/out/**"`・`"{secrets}"`）、`resolve::tests::based_range_on_host_kind_is_rejected`（E0520）、`resolve::tests::invalid_relative_argument_is_rejected`、`typeck::scoped_calls_tests::based_index_reaches_typed_effect`（通常のソースから解決・型検査まで通し、関数の効果の添字と PathIn の添字に `Based` が残る。所見9-1）、`--test scope_annotations` の `relative_scope_annotation_is_accepted`。
- 起こりやすい弱め方（書かない）: 解析に失敗した相対形を Top として受ける。種類の合わない起点付きの形を無視する。解決の結果を絶対形へ丸めて保存する。
- 依存: .03。見込み: 60〜90 分。途中の検査: `cargo test -p benitoite --lib resolve::`、`cargo test -p benitoite --lib typeck::`、`cargo test -p benitoite --test scope_annotations`。
### R30.11a 同じ効果の、範囲だけが違う二つの原子の宣言を受ける（群 A のレビューの所見2。設計者の決定 2026-11-17）

- 目的: `uses File.Read[R], File.Read[S]` のように、同じ効果の名前で範囲（範囲変数・範囲の式）だけが違う二つの原子の宣言を受理する。処理系は今、効果の名前だけで重複を判定して E0419 で断る（`src/typeck/effects/declarations.rs` の `check_uses`）。Lean は効果の行を原子の集合（`EffR.mk (atoms : Atom → Bool) …`）として持ち、`.rvar 0` と `.rvar 1` は別の原子なので、この宣言を受理する（`改造/reviews/RV-R30.A.md` 所見2）。
- 読むもの: `改造/reviews/RV-R30.A.md` の所見2、Lean の効果の行の定義（`L/` の `EffR`・`Atom`、表層の `eff : Eff`）、`src/typeck/effects/declarations.rs` の `check_uses`、`src/types/mod.rs` の `EffectSet`（原子の列）と被覆・差し引きの関数、`src/typeck/effects/handle.rs` の `select`、R30.06 の `vm::tests::hidden_ranges_reach_builtin_in_order`（`File.Write[S]` に変えて避けた形）。
- 触るファイル: `src/typeck/effects/declarations.rs`、`EffectSet` の被覆・差し引き・具体化で原子の同一性を効果の名前だけで決めている箇所（`git grep` で数え、results.md に列挙する）、試験。
- 手順: (1) 重複の判定を「効果の名前と範囲の添字の組」が同じ原子に限る。全く同じ原子の重複は E0419 のまま断る。(2) 効果の行の被覆・差し引き・具体化・ハンドラの差し引きが、同じ効果の複数の原子を一つずつ扱うことを確かめ、名前だけで一つにまとめる箇所があれば原子の単位に直す。(3) R30.06 の観測の試験に、同じ効果の二つの範囲パラメータ（`File.Read[R]`・`File.Read[S]`）の行を足す。
- 完了条件: `typeck::effects::tests::same_effect_with_distinct_ranges_is_accepted`（`uses File.Read[R], File.Read[S]` と `uses File.Read["/a/**"], File.Read["/b/**"]` を受理し、全く同じ原子の重複 `uses File.Read[R], File.Read[R]` は E0419）、`typeck::effects::tests::distinct_range_atoms_are_covered_one_by_one`（R だけを読む本体は S を宣言しなくても受理、S を読む本体に S が無ければ断る）、`vm::tests::hidden_ranges_reach_builtin_in_order` の同じ効果の二範囲の行。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: 重複の検査を外して同じ原子の重複まで受ける。同じ効果の原子を一つにまとめて被覆を広げる（S の要求を R の宣言で覆う）。
- 依存: .10a。見込み: 60〜120 分。途中の検査: `cargo test -p benitoite --lib typeck::effects`、`cargo test -p benitoite --lib`。

### R30.12 静的な被覆を起点で分け、起点付きの拡大を実行できるようにする

- 目的: 効果の包含・PathIn の部分型・拡大の許容・節の境界の比較の全ての呼び出し元で、起点付きの範囲を同じ起点の範囲だけで覆う（D56・DET-R08・R09）。R10b.00 の分類（境界の三箇所と通常）を保つ。あわせて、R30.03 が `widen_path_in` の入口に置いた `RangeExpr::Absolute` の限定（`src/builtins/funcs/scope.rs`、それ以外は `Stop::Internal(text::ABSOLUTE_RANGE)`）を外し、同じ起点の広い範囲・Top への拡大を実行できるようにする（所見8）。`widen_request_in` の限定は残す（endpoint は起点を持たない）。
- 読むもの: `src/types/builtin.rs` の `RangeIndex::covers`・`covers_at_clause_boundary`、`src/types/mod.rs` の `EffectName::covers`・`EffectSet::covers`、`git grep -rn '\.covers(\|open_effects_covered' src`、[r10b/signatures.md](../r10b/signatures.md) 第14節の呼び出し元の表、`L/Atoms.lean` の `RangeExpr.Covers`、`src/builtins/funcs/scope.rs` の `widen_path_in` と `text::ABSOLUTE_RANGE`、`r30/r30.03/results.md`。
- 触るファイル: `src/types/mod.rs`（必要なときだけ）、`src/builtins/funcs/scope.rs`（`widen_path_in` の入口だけ）とその試験、`src/typeck/scoped_calls_tests.rs`、`src/typeck/effects/tests.rs`、`tests/scoped_calls/resolution.rs`。
- 署名: 変えない。
- 手順: (1) 全ての呼び出し元を R10b の表と照合し、起点付きの添字が来たときの意味を表に書く（`r30/r30.12/callers.md`）。(2) 一原子を複数原子の和で覆う判定が無いことを確かめる（DET-R09）。(3) `widen_path_in` は二つの範囲が `fits_kind(Path)` で、`destination.covers(source)`（`RangeExpr::covers`）なら同じ値を返し、それ以外は今の `Stop::Internal` を保つ。起点の解決はしない（σ を読まない）。
- 完了条件: `typeck::scoped_calls_tests::different_bases_are_not_identified_even_when_equal`（O165）、`typeck::scoped_calls_tests::split_cover_is_not_inferred`（DET-R09）、`typeck::effects::tests::based_clause_range_follows_boundary_rule`、`builtins::funcs::scope::tests::widen_path_in_accepts_same_base_and_top`（Rust の値で、`{root}/data/a` から `{root}/data/**` と Top への拡大が同じ値を返し、`{cwd}/data/**` への拡大は `Stop::Internal`。ソースからの試験は .14）、`r30/r30.12/callers.md` の行数が grep の行数と一致。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: σ の今の値で起点を解決して比べる。起点付きを Top 扱いして覆う。`widen_path_in` の検査を外して任意の範囲を通す。
- 依存: .11。見込み: 60〜90 分。途中の検査: `cargo test -p benitoite --lib typeck::scoped_calls_tests`、`cargo test -p benitoite --lib typeck::effects`、`cargo test -p benitoite --lib builtins::funcs::scope`、`cargo test -p benitoite --lib`。
### R30.13 Scope.checkPathInAt の宣言・範囲位置・型付け

- 目的: At の公開の入口を宣言し、静的な添字を選ぶ。既知のリテラルの pattern は解析した範囲の式。動的な pattern は期待型の添字（注釈・範囲パラメータの具体化）から一度だけ決め、期待が無ければ Top にする（J-R30-8 の案 A。2026-11-17 の設計者の回答）。旧 `checkPathIn` の規則（動的な pattern は Top、狭い注釈は unknownSource の E0519。探り p06）は変えない。
- 読むもの: signatures.md 第7.2節・第10節、[u02/candidates.md](../u02/candidates.md) S14・S15、`src/typeck/scope/mod.rs` の `ScopeDeclaration` と `name`、`src/typeck/scope/input.rs` の `standard_declarations`、`src/typeck/scoped_calls.rs`（`ScopeDeclaration` の照合26箇所、静的な添字の選択）、`src/typeck/scope/accept.rs`・`local.rs`（各7箇所）、`src/typeck/mod.rs`（1箇所）、`src/builtins/table.rs` の `builtin_range_positions`、`L/Typing.lean` の `AtCallAdmissible`（`mk` と `text`）、`L/RangeTyping.lean` の `AtCallAdmissibleR`。
- 触るファイル（再開1で数え直した）: `src/prelude/stdlib/Scope.bnt`（宣言）、`src/builtins/table.rs`、`src/typeck/scope/mod.rs`（構成子 `CheckPathAt` と `name()` の腕）、`src/typeck/scope/input.rs`（`standard_declarations` の行）、`src/typeck/scoped_calls.rs`、`src/typeck/scope/local.rs`・`accept.rs`、`src/typeck/mod.rs`（照合の追随）、試験、生成 Skill。本体は .14 で書くので、この単位では実行する試験を置かない。
- 署名: signatures.md 第7.2節（宣言）・第10節。
- 手順: (1) 宣言と範囲位置。(2) `ScopeDeclaration::CheckPathAt` と標準宣言の登録を足し、網羅的な照合の追随をコンパイルの誤りで洗い出す。(3) 静的な添字の選択は、リテラルなら `parse_pattern_text`、動的なら期待型の添字（無ければ Top）。旧 `CheckPath` の経路は変えない。
- 完了条件: `typeck::scope::tests::check_path_at_is_registered`（通常のソースの `Scope.checkPathInAt` の呼び出しが `ScopeDeclaration::CheckPathAt` として認識される。所見9-2）、`typeck::scoped_calls_tests::at_literal_pattern_selects_based_index`（`checkPathInAt(bases: b, pattern: "data/**", path: s)` の結果が `PathIn[{root}/data/**]`）、`at_dynamic_pattern_uses_expected_index`（動的な pattern で注釈の添字と範囲パラメータの R）、`at_dynamic_pattern_without_expectation_is_top`、`legacy_dynamic_pattern_rule_is_unchanged`（探り p06 の形が今と同じ E0519）、`at_requires_path_bases_argument`、`builtins::table::tests::range_positioned_builtins_are_inventoried` の14項目。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: 動的な pattern の添字を周囲の効果から逆算する（O074）。登録表に足さずに名前の文字列で特別扱いする。
- 依存: .09・.12。見込み: 75〜105 分。途中の検査: `cargo test -p benitoite --lib typeck::scope`、`cargo test -p benitoite --lib typeck::scoped_calls_tests`、`cargo test -p benitoite --lib`。
### R30.14 checkPathInAt の実行の本体

- 群 A のレビューの後の追記（2026-11-17、`改造/reviews/RV-R30.A.md` の所見1・3）: (a) この単位で、R30.05 の `src/builtins/funcs/scope/bases.rs` の `read_path_bases` と専用の補助、R30.09 の `src/builtins/funcs/scope/at.rs` の項目に付けた `#[cfg(test)]` を外す（本番の読み手ができるため）。`bases.rs` と `at.rs` を触るファイルに足す。(b) 実装の前に、ホストの pattern の解析（`HostPattern::parse`）と Lean の `parseHostPatternText` の一致を、表の形の照合の試験 `types::scope::text::tests::host_pattern_text_follows_lean`（接頭辞 `**.`・`*.`、全数字のラベル、IPv6 の正規形、CIDR の前置の 0・長さ・ホスト部、最大長）で確かめる。食い違えば止めて報告する。
- 目的: Lean の `AtPrepare` と `checkAt` の順で At を実行し、成功は解決済みの絶対パスを PathIn の一欄に、失敗は `ScopeError.At` を返す。
- 読むもの: signatures.md 第7.1節・第7.2節、`L/AtPrepare.lean`、`L/PathResolution.lean` の `checkAt`・`atDetail`・`missingRange`、`L/Syntax.lean` の `AtError.save`・`fromCheck`、`L/AtPatternText.lean` の `checkAt_based_unbound`、`L/ScopeLegacyContracts.lean` の root と cwd の例、`src/builtins/funcs/scope.rs` の `path_in_result`・`widen_path_in`（.12 の後）。
- 触るファイル: `src/builtins/funcs/scope/at.rs`、`src/builtins/funcs/scope.rs`（`DECLS` の末尾に足す。`scope/` へ分けたなら `scope/mod.rs`）、試験、`tests/scoped_calls/`。
- 署名: signatures.md 第7.1節の `check_at`・第7.2節。
- 手順: (1) `read_path_bases` で σ を読む。(2) pattern を解析（失敗は InvalidPattern、元の入力は Text）、対象を解析（失敗は InvalidTarget）。(3) Lean の `checkAt` の順（pattern の解決 → 対象の解決 → 上限の解決 → 対象の整形式と種類 → pattern と上限の整形式と種類 → 動的条件 → 静的添字）。home が未束縛の σ（J-R30-9）では home からの対象・pattern が解決できず、Lean の `checkAt` の腕のとおり `Unbound(Home)` になる。(4) 成功は `TargetInput::resolve` の絶対パスを `tags::RECORD` の一欄に置く。
- 完了条件: `builtins::funcs::scope::at::tests::check_at_follows_lean_order`、`--test scoped_calls` の `at_resolves_pattern_from_root_and_target_from_cwd`（O082）、`at_home_target_uses_fixed_home`（O094）、`at_projection_returns_resolved_absolute_path`（DET-R20）、`at_unbound_work_is_error`（DET-R11）、`at_unbound_home_is_error`（J-R30-9 の状態3。home が未束縛の σ で、動的な対象 `~/x` と動的な pattern `{home}/x` のそれぞれが `At` の `Unbound(Home)`。cwd や `/` で解決しない）、`at_secrets_unbound_and_bound`（O092）、`at_static_index_failure`、`at_value_widens_within_same_base_and_to_top`（At で作った `{root}/data/a` の値を同じ起点の `{root}/data/**` と Top へ拡大し、`pathInValue` が同じ絶対パスを返す。所見8）。lib の全件の失敗0。heap-verify の `builtins::funcs::scope` と gc-stress の `--test scoped_calls`。
- 起こりやすい弱め方（書かない）: 未束縛の起点を cwd で代用する。静的添字の検査を省く。失敗の保存値を切り詰める。
- 依存: .13・.05・.04a。見込み: 90〜120 分。途中の検査: `cargo test -p benitoite --lib builtins::funcs::scope`、`cargo test -p benitoite --test scoped_calls`、`cargo test -p benitoite --lib`。

### R30.14a 範囲の受け渡しをソースの At で観測する（再開1で足した。所見7）

- 目的: 動的な pattern には所属するが静的添字には外れる入力で、範囲パラメータの具体化によって成功と `StaticIndex` が分かれることを、VM と参照インタプリタの両方で確かめる。.06〜.08 の差し替えの試験と違い、通常のソースの合法な形で範囲の取り違えを観測する。
- 読むもの: .06〜.08 と .14 の試験、J-R30-8 の回答。
- 触るファイル: `tests/scoped_calls/`、`tests/vm_handlers.rs`、`src/refinterp/tests.rs`（試験だけ）。
- 署名: 変えない。
- 手順: `checkUnder[range R: path](bases: Scope.PathBases, path: String) -> Result[Scope.PathIn[R], Scope.ScopeError]` の本体を `Scope.checkPathInAt(bases: bases, pattern: dynamic, path: path)`（pattern は引数で `"/**"`）とし、対象 `/a/x` を R=`"/a/**"` で呼べば Ok、R=`"/b/**"` で呼べば `At` の `StaticIndex`。
- 完了条件: `--test scoped_calls` の `at_static_index_follows_caller_instantiation`（同じ呼び出し箇所を A と B で）、`at_static_index_follows_each_range_parameter`（二つの範囲パラメータの順を入れ替えた二つの呼び出し）、`at_static_index_in_reversed_closures`（A と B の二つの閉包を逆順に呼ぶ）、`--test vm_handlers` の `at_static_index_across_resume`（節の範囲パラメータで At を呼び、`resume` の前後）と `at_static_index_in_method`、`refinterp::tests::at_static_index_matches_vm`（同じ5入力で参照インタプリタと VM の結果が同じ）。
- 起こりやすい弱め方（書かない）: 期待を実装の出力に合わせる。片方の実行経路だけで確かめる。
- 依存: .14・.08。見込み: 45〜75 分。途中の検査: `cargo test -p benitoite --test scoped_calls`、`cargo test -p benitoite --test vm_handlers`、`cargo test -p benitoite --lib refinterp::`。
### R30.15 旧 checkPath・checkPathIn の絶対形だけの契約

- 目的: 旧 API を絶対形だけの純粋 API として残す（D57・DET-R13）。静的に確定した `checkPathIn` の添字が起点付き・secrets なら断る（Lean の `ScopeLegacyContracts.checkPathIn` は δ が無い）。相対形の pattern のリテラルは既存の E0459、相対形の対象のリテラルは E0460（J-R30-2）。
- 読むもの: `L/ScopeLegacyContracts.lean`、`src/typeck/scoped_calls.rs`、`src/typeck/scope/accept.rs`、`src/builtins/funcs/scope.rs`、`src/diag/codes.rs` の E0459・E0460・E0520、O166。
- 触るファイル: `src/typeck/scoped_calls.rs`、`src/typeck/scope/accept.rs`、試験。
- 署名: 変えない。
- 手順: (1) 静的な添字の確定の後に、旧 `checkPathIn` の添字の形を確かめる。(2) 旧 API の実行時の本体は変えない（.03 で起点付きは `Stop::Internal`）。
- 完了条件: `typeck::scoped_calls_tests::legacy_check_path_in_rejects_based_bound`（`bind p: Scope.PathIn["data/**"] <- try Scope.checkPathIn(...)` は J-R30-2 の符号）、`legacy_check_path_rejects_relative_literal`（E0459・E0460）、`--test scoped_calls` の `legacy_relative_dynamic_input_is_invalid_target`（動的な相対形の対象は `ScopeError.InvalidTarget`）、`legacy_check_stays_pure`（効果が空）。
- 起こりやすい弱め方（書かない）: 旧 API に σ を暗黙に渡して相対形を受ける。起点付きの上限を Top に丸める。
- 依存: .13。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib typeck::scoped_calls_tests`。

### R30.16 既知の At の入力の静的な検査

- 目的: 直接の At の既知のリテラルの不良（pattern・対象の形式）を実行前に報告する（設計原則1）。全ての有効な σ で不所属と示せる場合だけ E0462（D62）。起点差の警告（D62）は R60。
- 読むもの: `src/typeck/scope/accept.rs`・`local.rs`（旧 API の既知の不良の検査）、`L/AtPrepare.lean`、D62。
- 触るファイル: `src/typeck/scope/accept.rs`・`local.rs`、試験。
- 署名: 変えない。
- 手順: 旧 API と同じ「既知の不良をこの順で返す」規則（`checked_scope` の冒頭の注記）を At の解析へ当てる。起点付きの pattern と絶対形の対象の所属は σ に依るので、全 σ で不所属と言えるのは同じ種類の絶対形どうしだけ。
- 完了条件: `typeck::scope::accept_tests::at_known_invalid_pattern_is_reported`（E0459）、`at_known_invalid_target_is_reported`（E0460）、`at_absolute_outside_is_reported`（絶対形どうしの不所属は E0462）、`at_based_pattern_is_not_reported_as_outside`（起点付きの pattern は σ 次第なので E0462 にしない）。
- 起こりやすい弱め方（書かない）: 観測した cwd で所属を判定して E0462 にする（D62）。
- 依存: .14。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib typeck::scope`。

### R30.17 必要な基準の収集と実行前の拒否（再開1で作り直した。所見5・J-R30-9）

- 目的: 入口から参照される宣言の型・効果の契約が必要とする起点（`{home}`・`{work}`・`{tmp}`）と secrets を、型と宣言の参照が残る IR で集めてコンパイル結果に保存し、σ に無ければ実行の前に断る（D57 の「既知契約なら準備時拒否」、Lean の `PathEnv.Required`・`Ready`）。動的な入力だけに現れる未束縛は At の Error（.14）。root と cwd は常に束縛され、home は HOME が無い環境で未束縛になりうる（J-R30-9）。
- 読むもの: signatures.md 第9節（再開1）、`L/Preparation.lean` の `PathEnv.Required`・`Ready`（初期状態から参照される宣言と、その型・効果の契約を辿る）、`src/ir/core_ir.rs` の `Program`（`defs`・`impls`・`consts`・`ops`・`adts`・`traits`・`schemes`・`main`）と `Def`（`params`・`ret`・`eff`）、`L/Preparation.lean` の `PreparationNode`（data 型から全構成子の欄型へ、辞書の型から型クラスのメソッドの契約と上位の型クラスへ進む枝）、`src/ir/lower_ir.rs`、`src/bytecode/codegen/mod.rs`（原型と入口）、`src/bytecode/program.rs` の `CompiledProgram.main`、`src/runtime/run.rs` の `Entry`・`run_entry`、テストの入口の原型の決め方（`TestTarget`）、J-R30-5・J-R30-9。
- 触るファイル: 新 `src/ir/required.rs`、`src/ir/mod.rs`、`src/types/scope/expr.rs`（`RequiredBases`・`MissingBase`・`ready`）、`src/bytecode/program.rs`（`entry_bases`）、`src/bytecode/codegen/mod.rs`、`CompiledProgram {` の初期化の全箇所（.06 の後に数え直す）、`src/runtime/run.rs`、`src/diag/codes.rs`（`R0302`）、試験。
- 署名: signatures.md 第9節。
- 手順: (1) 入口の定義から、関数の参照・操作・メソッドの実装・定数を辿る（辿った定義の集合を持ち、参照されない定義を数えない）。型に現れた data 型は `Program.adts` で全ての構成子の欄型へ進み（使わない構成子も含む）、辞書の型は `Program.traits` で型クラスの全てのメソッドの契約と上位の型クラスへ進む（呼ばないメソッドも含む。Lean の `PreparationNode` の枝）。(2) 辿った定義の引数の型・結果型・効果・局所の変数の型・呼び出しの範囲の具体化に現れる `RangeExpr::Based` の起点と `Secrets` を集める。動的な文字列は型に現れないので集めない。(3) コード生成が main とテストの関数の原型ごとに `entry_bases` へ保存する。(4) `run_entry` が `ready` を確かめ、欠けていれば main を一行も実行せずに `R0302` で終える。
- 完了条件: `ir::required::tests::required_bases_follow_lean_required`（行: 契約にだけ `{work}` がある関数を main が呼ぶ／入れ子の型 `List[Scope.PathIn["{tmp}/x"]]` の引数／操作の効果 `{work}`／メソッドの効果 `{secrets}`／`{home}` の効果／参照されない関数にだけ `{work}`（要求しない）／動的な pattern にだけ `{work}`（要求しない）。行ごとに Lean の `PathEnv.Required` の構成子の名前をコメント）、`runtime::run::tests::unbound_required_base_stops_before_main`（main の最初の出力が無く `R0302`）、行: 参照された data 型の使わない構成子の欄に `{work}` がある（集める）／参照された辞書の型クラスの呼ばないメソッドの契約に `{secrets}` がある（集める）。`runtime::run::tests::missing_home_rejects_only_home_contracts`（J-R30-9 の状態1と状態2。home が未束縛の σ で、入口から参照される契約が `{home}` を要求するプログラムは main の前に `R0302`、home を使わないプログラムは実行する）、`runtime::run::tests::unset_home_child_process_follows_required_bases`（.04 の子のプロセスの試験と同じく HOME を消した子のプロセスで `run_input` を通し、状態1は実行し、状態2は `R0302`）、`runtime::run::tests::root_cwd_are_always_ready`。
- 起こりやすい弱め方（書かない）: 必要な基準が無いときに実行を続けて At の Error へ回す。全関数の範囲を集めて参照されない関数の起点まで要求する。work が無いときに tmp で代用する。入口の行が無いときに要求なしとして扱う（`Stop::Internal`）。
- 依存: .14・.06。見込み: 105〜135 分。途中の検査: `cargo test -p benitoite --lib ir::required`、`cargo test -p benitoite --lib runtime::run`、`cargo test -p benitoite --lib`。

### R30.17a 範囲変数を添字に持つ At の値の射影・拡大（群 B のレビューの所見2・6。取りまとめが足した）

- 目的: At の静的な添字が範囲変数（範囲パラメータ R、節の剛な範囲変数）のとき、成功値の射影（`Scope.pathInValue`）と拡大（`Scope.widenPathIn`）が型検査の由来の解析で `PendingIndex` のまま残り、`fixed_index` の `unresolved range reached fixed scope analysis` と `scope acceptance input was incomplete` の内部の診断（終了状態 3）になる（`改造/reviews/RV-R30.B.md` の所見2）。Lean の核はこの形を受理する。利用者の診断（受理、または既存の E0519）にする。あわせて、旧 `checkPathIn` の添字が範囲変数（`PathIn[R]`）の行を試験の表に足す（所見6）。
- 読むもの: `改造/reviews/RV-R30.B.md` の所見2・6、`src/typeck/scope/accept.rs`（`select_index`・`fixed_index`・`required_ranges`）、`src/typeck/scoped_calls.rs`、R30.14 の結果（At の値の由来の解析への接続）、Lean の `AtCallAdmissibleR`。
- 触るファイル: `src/typeck/scope/accept.rs`・`local.rs`、`src/typeck/scoped_calls.rs`、試験（`src/typeck/scoped_calls_tests.rs`、`tests/scoped_calls/`）。
- 手順: (1) 範囲変数を添字に持つ At の値の射影・拡大を、旧 `checkPathIn` の範囲変数の添字と同じ扱いで解析に通す（範囲変数どうしの被覆の規則に従う。Top への拡大は受ける、別の範囲変数への拡大は断る）。(2) 解析が範囲変数の添字を受けたとき、内部の診断で止める経路を無くす。読めない形は利用者の診断にする。(3) 旧 `checkPathIn` の `PathIn[R]` の行を足す。
- 完了条件: `typeck::scoped_calls_tests::at_range_variable_index_projection_and_widening`（`checkUnder[range R: path](..)` の中の At の値を射影・Top へ拡大して受理、別の範囲変数への拡大は断る。節の剛な範囲変数の行。内部の診断が 0）、`typeck::scoped_calls_tests::legacy_check_path_in_range_variable_index`（所見6）、統合 `--test scoped_calls` の実行の試験一つ（範囲パラメータの関数の中で At の値を射影して結果を返す。VM の二方式）。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: 範囲変数の添字を Top に落として受ける。内部の診断を消すだけで解析を通さず受理する。
- 依存: .17。見込み: 60〜90 分。途中の検査: `cargo test -p benitoite --lib typeck::scoped_calls_tests`、`cargo test -p benitoite --test scoped_calls`、`cargo test -p benitoite --lib`。

### R30.17b 式の中の At の値の射影（群 B のレビューの所見3。設計者の決定 2026-11-18）

- 目的: `Scope.checkPathInAt` の結果を、構成子の引数など式の中で直接射影・拡大する形を受ける。処理系は今、リテラルの pattern の添字を固定し、由来の解析が `bind` で束縛した形だけを追うので、この形を E0401 で断る（`改造/reviews/RV-R30.B.md` の所見3、`r30.14/results.md`）。Lean の核の `AtCallAdmissible` は添字を自由に選べ（Top を選べば受理）、同じ形を旧 `checkPathIn` は受理する（`tests/refinement_domains.rs` の「target membership is kept」の行）。
- 読むもの: `改造/reviews/RV-R30.B.md` の所見3、`src/typeck/scope/accept.rs`・`local.rs`（旧 `checkPathIn` の値の由来の扱い）、`src/typeck/scoped_calls.rs`（At の静的な添字の選択、R30.13）、`tests/refinement_domains.rs` の該当の行、Lean の `AtCallAdmissible`・`AtCallAdmissibleR`。
- 触るファイル: `src/typeck/scope/` の各ファイル、`src/typeck/scoped_calls.rs`、試験（`src/typeck/scoped_calls_tests.rs`、`tests/scoped_calls/at.rs`）。
- 手順: (1) 旧 `checkPathIn` の値が式の中で射影されるときの由来の扱いを読み、At の値にも同じ扱いを当てる。(2) 期待型が At の結果の添字を決める場合（J-R30-8）と、リテラルの pattern が添字を決める場合の両方で、式の中の射影・拡大が旧 API と同じ受理になることを確かめる。
- 完了条件: `typeck::scoped_calls_tests::at_value_projected_inside_expression`（構成子の引数・関数の引数・`match` の腕の中で At の値を直接射影・Top へ拡大して受理。旧 `checkPathIn` の同じ形と受理・拒否が一致する表）、統合 `--test scoped_calls` の実行の試験一つ（式の中の射影の結果が解決済みの絶対パス）。R30.14 で `bind` の形へ移した試験の入力を、式の中の形に戻した行も足す。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: 由来の分からない値の射影まで受ける（今までどおり Top だけ）。起点の違う範囲への拡大を受ける。
- 依存: .17a。見込み: 60〜90 分。

### R30.17c 範囲パラメータを結果型の期待から決める（群 B のレビューの所見4。設計者の決定 2026-11-18。O074・D09 の変更）

- 目的: 範囲パラメータを持つ関数の呼び出しで、範囲を引数の型から決められないとき、呼び出しの結果型の期待（注釈・期待型）から一度だけ決める。例: `checkUnder[range R: path](bases:, path:) -> Result[Scope.PathIn[R], ..]` を、結果の注釈 `Result[Scope.PathIn["/a/**"], ..]` で R を決めて呼ぶ。処理系は今、O074・D09（範囲は引数の型から一度だけ決め、結果型から逆算しない）によって断る（`改造/reviews/RV-R30.B.md` の所見4、`r30.14a/results.md` の `witness`）。Lean の表層の `funName` は範囲の具体化を明示で持つので、この呼び出しは、期待型の範囲を明示した呼び出しとして受理される。
- 守ること: 効果（`uses`）や許容の効果から範囲を逆算しない（O074 の残す部分）。引数の型から決まる範囲があれば、それを優先し、期待型と食い違えば既存の診断で断る。期待型も無いときは今までどおり断る（診断の文言が原因を示すよう直すのは R60 でよいが、符号は変えない）。決めた範囲は、明示の具体化と同じ規則（被覆・種類）で検査する。
- 読むもの: `改造/reviews/RV-R30.B.md` の所見4、decisions.md の O074・D09、`src/typeck/scoped_calls.rs`（範囲の具体化の選択、`symbolic_ranges`・`Deferred`）、`src/typeck/scope/`、Lean の表層の `funName` と範囲の具体化。
- 触るファイル: `src/typeck/scoped_calls.rs`、`src/typeck/calls.rs`（期待型の受け渡し。必要な箇所だけ）、試験（`src/typeck/scoped_calls_tests.rs`、`tests/scoped_calls/`）。
- 完了条件: `typeck::scoped_calls_tests::range_parameter_from_expected_result_type`（結果の注釈・`return` の期待型・引数の位置の期待型で R が決まり受理。引数から決まる R と期待型が食い違えば断る。期待型が無ければ断る。効果からは決めない行）、R30.14a の試験に `witness` を外した行を足す。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: 期待型が無いときに Top で埋める。効果の行から範囲を逆算する。期待型の範囲を検査せずに具体化する。
- 依存: .17b。見込み: 90〜150 分。止める条件: 期待型を呼び出しの範囲の選択へ渡す経路が、型推論の段の順（三相の解き方）と合わず、R10b の P3（行き先の層を出どころへ入れない）を破る形が要るときは、実装を進めずに止めて報告する。

### R30.17d 期待型の範囲変数の取り違えと、パイプ・try・ラムダの内側の At の値の射影（群 B の処置の確認の N1・N2。設計者の決定 2026-11-18）

- 目的: (N1) 外側の呼び出し先が範囲パラメータを持つとき、引数の位置の期待型に呼び出し先の宣言の範囲変数 `RangeIndex::var(i)` が残る（期待型が `signature_at_call` の一般の型から作られる）。R30.17c の `range_call_info`・`expected_result_ranges` がそれを呼出し元の範囲変数として写さないようにする。呼び出し先の一般の型から来た期待型の範囲変数は候補にせず、決まらなければ断る。同じ `expected_value_type` を読む `function_value_ranges`（設計者の決定 Q3）も確かめる。(N2) パイプ（`|>`）・`try`・ラムダの内側で At の値を射影・拡大する形を、旧 `checkPathIn` と同じく由来の解析に通す（設計者が R30 で広げると決めた）。
- 読むもの: `改造/reviews/RV-R30.B.md` の末尾の「処置の確認」（N1・N2・N3）、`src/typeck/calls.rs` の `range_call_info`、`src/typeck/scoped_calls.rs` の `expected_result_ranges`・`function_value_ranges`、`src/typeck/scope/lower.rs`・`local.rs`（R30.17b の `ReadAt`・`at_only`）、旧 `checkPathIn` のパイプの形の扱い。
- 触るファイル: `src/typeck/calls.rs`、`src/typeck/scoped_calls.rs`、`src/typeck/scope/` の各ファイル、試験（`src/typeck/scoped_calls_tests.rs`、`tests/scoped_calls/at.rs`）。
- 完了条件: `range_parameter_from_expected_result_type` に、外側の呼び出し先が範囲パラメータを持つ行（呼出し元が範囲パラメータを持つ・持たないの二行。呼び出し先の範囲変数を写さず、決まらなければ断る）と、`function_value_ranges` の同じ形の行を足す。`at_value_projected_inside_expression` に、パイプ・`try`・ラムダの内側の射影・拡大の行（旧 `checkPathIn` と受理・拒否が一致）と、式の各位置で `ReadAt` の節点が `calls_by_node` に届く行（N3）を足す。統合の実行の試験一つ（パイプの形）。lib の全件の失敗0。
- 起こりやすい弱め方（書かない）: 範囲変数を Top に落として受ける。由来の分からない値の射影まで受ける。
- 依存: .17c。見込み: 75〜120 分。

群 B の完了条件: 上の8単位の完了条件。DET-R の Rust の分のうち群 B が受け持つ行（R01〜R09・R11・R13・R17・R20・R23）の試験の完全名を `r30/results.md` の群 B の節に表で書く。群のレビュー。見込み: 群の単位の和 8時間45分〜12時間15分。

## 群 C: IO と保持値

### R30.18 File の範囲付き6本と同じ σ の対象

- 目的: At の成功値を File の6本へ渡し、IO が保持した解決済みの絶対パスを読むこと、起点付きの効果の添字で被覆が成り立つことを確かめる（O096・H29・O082）。
- 読むもの: `src/builtins/funcs/file.rs` の `retained_path`・`start_read_text`・`start_write`、runtime-cases の「IO範囲を拡大前の入力から選ぶ」、L50 の `ScopedIOResponse.*`。
- 触るファイル: `tests/scoped_calls/file_io.rs`、`tests/io_modes.rs`（必要なときだけ）、`src/builtins/funcs/file.rs`（変える必要があれば。原則は変えない）。
- 署名: 変えない。
- 手順: 試験を置く。IO の時点で σ を読み直さない（`working_directory().join(path)` は絶対パスで恒等）ことを試験で固定する。
- 完了条件: `--test scoped_calls` の `at_value_reads_and_writes_same_target`（6本のそれぞれ。root≠cwd の σ で、相対の対象は cwd から解いたパスを読む・書く・追記する）、`based_effect_covers_at_value`（`uses File.Read["data/**"]` の本体で `"data/**"` の At の値を読む受理、`"{cwd}/data/**"` の値は拒否）、`legacy_file_relative_meaning_is_unchanged`（旧 `File.readText("a")` は今と同じく作業ディレクトリから）。
- 起こりやすい弱め方（書かない）: IO の時点で対象を再解決する。期待を実装の出力に合わせて書き換える。
- 依存: .17。見込み: 45〜75 分。途中の検査: `cargo test -p benitoite --test scoped_calls`、`cargo test -p benitoite --test io_modes`。

### R30.19 Http.sendIn と同じ要求

- 目的: checkRequestIn→拡大→射影→sendIn で同じ要求と endpoint が届くことを確かめる（H04・H05・H15・H16、O035・O048・O049 の R30 の分）。要求の At は公開しない（U02 Q1）。
- 読むもの: `src/builtins/funcs/http_client/checked_request.rs`、`src/builtins/funcs/http_client.rs` の `send_in`、runtime-cases R1〜R7、`tests/runtime_builtins.rs` の要求の同一性の試験、`tests/scoped_calls/http_io.rs`。
- 触るファイル: `tests/scoped_calls/http_io.rs`、`tests/runtime_builtins.rs`、`tests/l32_http_client.rs`（実の送受信。取りまとめが sandbox の外で走らせる）。
- 署名: 変えない。
- 手順: 試験を置く。実の送受信の試験は担当の環境で落ちるので、担当は名前と期待だけを書き、取りまとめの実行結果を results.md に写してもらう。
- 完了条件: `--test runtime_builtins` の `request_in_survives_widen_and_projection`（五欄の要求の同じオブジェクト。runtime-cases R5）、`--test scoped_calls` の `request_in_without_request_is_rejected`（H15）、`http_handler_clause_sees_same_request`（R1・R2）、`--test l32_http_client` の `send_in_uses_retained_endpoint`（取りまとめが sandbox の外で実行）。
- 起こりやすい弱め方（書かない）: 実通信の試験を `#[ignore]` にする。sandbox の失敗を成功と記録する。
- 依存: .03。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --test runtime_builtins`、`cargo test -p benitoite --test scoped_calls`。

### R30.20 節・Lazy・閉包・継続・Reference を通る保持値

- 目的: PathIn・RequestIn・PathBases と範囲の値が、節の引数・Lazy・閉包・継続・Reference・GC を通っても同じ値であることを、heap-verify と gc-stress の構成で確かめる（K09・K11）。
- 読むもの: runtime-cases の L1〜L5・C1〜C7、`src/vm/dispatch/handlers.rs`・`lazy.rs`・`cell.rs`、`src/vm/handler.rs`、`tests/vm_handlers.rs`・`vm_lazy.rs`・`vm_reference_cells.rs`。
- 触るファイル: `tests/vm_handlers.rs`・`tests/vm_lazy.rs`・`tests/vm_reference_cells.rs`・`tests/scoped_calls/`（試験だけ）。
- 署名: 変えない。
- 手順: 試験を置き、`--no-default-features --features gc-mark-sweep,heap-verify` と gc-stress の構成でも走らせる。
- 完了条件: `--test vm_handlers` の `at_value_through_handler_clause_is_same`（L1・L2・L4）、`--test vm_lazy` の `path_bases_in_lazy_is_same_env`、`--test vm_reference_cells` の `path_in_in_reference_is_same_path`、`--test scoped_calls` の `range_value_survives_gc_in_closure`（閉包に捕えた範囲の値と PathBases を GC の後に使う）。これらを heap-verify と gc-stress で一度ずつ（第6節）。
- 起こりやすい弱め方（書かない）: gc-stress で落ちる試験を大きさを下げずに除く。
- 依存: .14・.07。見込み: 45〜75 分。途中の検査: 上の各ターゲット（三構成）。

### R30.21 U1 の値の流れの期待の更新

- 目的: R10b が型の側を済ませた U1 の値の流れのうち、IO・節・保持値の行の旧い拒否の期待を、新しい契約へ直す（O113・O141・O074）。未知の注釈・誤った拡大の拒否は保つ。
- 読むもの: [r10b/r10b.37/](../r10b/) の対応表（旧位置制限）、runtime-cases の S1〜S12・I1〜I7・L1〜L5・R1〜R7、`tests/scoped_calls/file_io.rs`・`http_io.rs` の unknownSource の期待、`l50/k/connections.md`、test-audit の SKILL.md。
- 触るファイル: `tests/scoped_calls/*.rs`、`src/typeck/scoped_calls_tests.rs`。
- 署名: 変えない。
- 手順: 各行を Lean の規則で読んで期待を決め（実装の出力に合わせない）、旧と新の期待の表を `r30/r30.21/expectations.md` に置く。期待が受理へ変わる行で処理系が断るなら、止める条件 (2) で報告する。
- 完了条件: `r30/r30.21/expectations.md` の全行に試験の完全名がある。起点付きの添字の行（I1 の `"data/a"` 版、S1 の `{cwd}` 版）を足した。`--test scoped_calls` の失敗0。
- 起こりやすい弱め方（書かない）: 拒否の行を減らす。期待を実装の出力に合わせる。
- 依存: .18・.19・.20。見込み: 60〜90 分。途中の検査: `cargo test -p benitoite --test scoped_calls`。

### R30.22 偽造の拒否と信頼境界

- 目的: PathBases・PathIn・RequestIn を record・JSON・Codec・derive・外部の関数・定数から作れないことを確かめる（DET-R12・R15、H23、K06・K07・K10）。
- 読むもの: detail.md 第2.1節の K06・K07・K10 と第2.3節、`src/builtins/funcs/json.rs`、`src/prelude/stdlib/Json/Codec.bnt`、`tools/derive/derive.py` の `derive.opaque_target`、`src/external/types.rs`、`src/typeck/consts.rs`。
- 触るファイル: 試験（`src/typeck/tests/`、`tests/declarations.rs`、`tools/derive/test_derive.py` の入力）、`src/external/types.rs`（PathBases を外部の型に書く形の拒否が既存の経路に無ければ足す）。
- 署名: 変えない。
- 手順: 各経路の入力を一つずつ置き、拒否の符号を確かめる。AtDetail 等の19型は Codec の対象になってよい（u02/candidates.md S16）ことも試験で固定する。
- 完了条件: `typeck::tests::path_bases_cannot_be_forged`（record の式・定数・`Json` の decode・derive の対象）、`--test declarations` の `external_cannot_return_path_bases_or_path_in`、`tools/derive/test_derive.py` の `opaque_target` の行に PathBases を足して通る、`typeck::tests::at_detail_is_constructible_but_not_checkable`（利用者が AtDetail を作れるが At へ渡す入口が無い）。
- 起こりやすい弱め方（書かない）: 偽造の経路を見つけたときに試験だけ消す。
- 依存: .14。見込み: 45〜60 分。途中の検査: `cargo test -p benitoite --lib typeck::tests`、`cargo test -p benitoite --test declarations`、W-P の derive の自己検査。

群 C の完了条件: 上の5単位の完了条件。取りまとめが sandbox の外で `--test l32_http_client` と golden の `network/` を走らせた結果。群のレビュー。見込み: 群の単位の和 4時間〜6時間。

## 群 D・E

大きさのため [units-de.md](units-de.md) に分けた（R30.23〜.31）。

## 単位の見込みの和

| 群 | 単位 | 見込み（能動時間） |
|---|---|---|
| A | .01〜.10a（13単位。.01〜.04a は済み） | 18時間15分〜26時間45分 |
| B | .11〜.17（8単位） | 8時間45分〜12時間15分 |
| C | .18〜.22 | 4時間〜6時間 |
| D | .23〜.27 | 7時間15分〜10時間15分 |
| E | .28〜.31 | 3時間30分〜4時間45分 |
| 計 | 36単位 | 41時間45分〜60時間（済みの .01〜.04a を除く残りは 36時間45分〜53時間） |
