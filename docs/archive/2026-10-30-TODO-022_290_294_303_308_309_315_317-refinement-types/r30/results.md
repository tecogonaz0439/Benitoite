# R30 の詳細の下書きの試行と検査の記録

2026-11-17。R30-plan（R30 の詳細の下書き）で行った試行と検査を記す。担当は Claude Opus 5.5 のサブエージェント。作業ディレクトリは `<repo>`（git worktree、ブランチ `m014/r30-plan`）、基準は `git rev-parse HEAD` の出力 `46f3ff1ea104039c1a1cb777f94b91e864ab0f91`。git の書き込み操作・Lean のビルド・処理系のビルドはしていない。書いたのは `r30/` の下だけである。

## 1. 基準と環境

| 確かめたこと | コマンド | 終了状態 | 外側の時間 | 結果 |
|---|---|---|---|---|
| 基準の完全 ID | `git rev-parse HEAD` | 0 | 1 秒未満 | `46f3ff1ea104039c1a1cb777f94b91e864ab0f91` |
| 作業ツリーの状態 | `git status --short` | 0 | 1 秒未満 | 変更なし（`r30/` を書く前） |
| 空き容量 | `df -h /` | 0 | 1 秒未満 | 空き 27 GiB。作業の規則の 30 GB を下回るので、`<tmp>` の写しでの `cargo check` は行わなかった（detail.md 第5.2節） |
| 探りに使う実行ファイル | `ls -la <repo>/target/debug/benitoite`、`git log -1 --format='%ci %h'`、`git diff --stat HEAD~3 HEAD -- crates` | 0 | 1 秒未満 | 実行ファイルは 2026-11-17 12:55 に作られ、基準のコミット（13:07）までの三つのコミットの `crates` の変更は試験のファイル1行だけ。処理系の本体は基準と同じとみなして探りに使った |

## 2. 数え直し

| 対象 | コマンド | 結果 |
|---|---|---|
| plan の義務の対応表で受け持ちに R30 を含む行 | `sed -n '208,389p' plan.md \| grep -c R30` | 15（O073・O074・O081・O082・O092・O093・O094・O096・O097・O113・O141・O164・O165・O166・O168） |
| 範囲位置のある組込み | `src/builtins/table.rs` の `builtin_range_positions` と `FILE_IN_OPERATIONS` を読んだ | 13項目（File 6・Http.sendIn 1・Scope 3・Http 純粋 3）。試作の棚卸しと同じ集合 |
| R30 の新しい名前の有無 | `git grep -n -F <名前> -- src`（PathBases・pathBases・checkPathInAt・AtDetail・AtFailure・Refinement.check） | 全て0件 |
| `.range()` の読者（試験の外） | `git grep -n '\.range()' -- src \| grep -v 'tests\.rs\|_tests\.rs\|/tests/' \| wc -l` | 25 |
| `RunInput` の構造体の式（宣言を除く） | `git grep -n 'RunInput {' -- src \| grep -v 'struct RunInput' \| wc -l`、同じく `-- .` | `src` 45、クレート全体 74 |
| `IoServices` の実装 | `git grep -n 'impl.*IoServices for' -- src` | 6 |
| 開いた範囲で止める箇所 | `git grep -n -i 'open range' -- bytecode vm runtime builtins/iface.rs refinterp ir/core_ir.rs`（`src` の下で） | コード生成5・参照インタプリタ4 |
| R10b の外側の時間 | effort-ledger.md の R10b の行を awk で集計 | 実装の単位の ID 63、新しいセッションの行67件の和 約30.5時間、続き・処置の行55件の和 約17時間、レビューの行のうち時間を記録した18件の和 約4.3時間 |

## 3. 既存の実行ファイルでの探り

入力は [probes/](probes/) に写した（`<tmp>` は消えるので）。`benitoite check` と `benitoite run` の終了状態と最初の診断の行を記す。どれも外側の時間は 1 秒未満だった。

| 入力 | コマンド | 終了状態 | 最初の診断 | 読み取ったこと |
|---|---|---|---|---|
| [p02-eqdirect.bnt](probes/p02-eqdirect.bnt) | check | 2 | E0406「values of type `Scope.PathIn` cannot be compared with `=`」 | PathIn は等号を持たない。保持値の中身は射影と IO でしか観測されない（第5.2節 C1） |
| [p03-relative.bnt](probes/p03-relative.bnt) | check | 2 | E0520「invalid scope arguments for `File.Read` (expected path string literal)」 | 効果の範囲引数の相対形は今は断られる（R30.11 で受ける） |
| [p04-openrange.bnt](probes/p04-openrange.bnt) | check・run | 2・2 | E0519（notCovered）。範囲パラメータの関数の本体の動的な pattern の `checkPathIn` | 動的な pattern の旧 `checkPathIn` の添字は Top で、`PathIn[R]` へ渡せない（J-R30-8） |
| [p06-dynamic-annot.bnt](probes/p06-dynamic-annot.bnt) | check | 2 | E0519（unknownSource）。動的な pattern の `checkPathIn` を `PathIn["/data/**"]` の結果へ | 狭い注釈の期待から添字を決めない今の規則（J-R30-8） |
| [p07-literal-generic.bnt](probes/p07-literal-generic.bnt) | check | 2 | E0401 mismatched types | リテラルの pattern の結果を範囲パラメータの `PathIn[R]` へ渡せない |
| [p08-open-io.bnt](probes/p08-open-io.bnt) | check・run | 0・3 | run: `internal error: internal compiler error`、`the error occurred in the codegen stage`、`open range reached the bytecode generator` | R10a.31 の対応表の「範囲パラメータを持つ関数の本体に開いた範囲の列が残るプログラムを実行する」が終了状態 3 になることを再現した（R30.06 の完了条件の入力） |

`@external` の結果型の篩の E0821 は、探りの入力の `@external` の引数の数を誤ったため（E0809）観測できなかった。E0821 の再確認は R10b.39 の記録（最小入力 `external-result` が終了2、E0821）を引く。

## 4. 書いたファイル

| ファイル | 大きさ（概算） | 内容 |
|---|---|---|
| [detail.md](detail.md) | 約 90 KB | 入口の点検、再棚卸し、範囲の確定、義務と申し送りの対応、保証の対応表、作業単位の共通の指示、方式の確認、ヒープ、検査の割り当て、分岐する判断、見込み |
| [units.md](units.md) | 約 60 KB | 31単位の目的・読むもの・触るファイル・署名・手順・完了条件・弱め方・依存・見込み・途中の検査、群の完了条件 |
| [signatures.md](signatures.md) | 約 30 KB | 完全署名（新規48・変更12） |
| results.md | 本書 | 試行と検査の記録 |
| [probes/](probes/) | 6 ファイル | 第3節の探りの入力 |

## 5. 計画からのずれと申し送り

- 依頼の見込み 1〜3 時間に対し、外側の時間は約 3 時間 20 分だった（読み取り約 1 時間 40 分、書き出し約 1 時間 40 分）。4 時間を超えていない。
- 依頼の「`<tmp>` の写しや `cargo check` で形を確かめてよい」は、空き容量が 30 GB を下回るので行わなかった。確かめていない形は detail.md 第5.2節に「未確定」と書き、R30.06・.07・.23・.26 で確かめる。取りまとめは R30 の起動の前に `clean-build` で空きを戻す必要がある。
- 探りで、動的な pattern の At の静的な添字の決め方が、Lean の `AtCallAdmissible.text` と処理系の旧 `checkPathIn` の局所の規則で違うことが分かった。書ける形の問い J-R30-8 として独立させた。
- `Refinement.check` の宣言と DET-L23 の型付けは、どの段の詳細にも割り当てられていなかった。R30.23 に入れた（取りまとめの判断、設計者の見直しの対象）。

## 6. 再開1（RV-R30-plan の処置。2026-11-17）

作業ディレクトリは `<repo>`（git worktree、ブランチ `m014/r30-plan2`）、基準は `git rev-parse HEAD` の出力 `1f41c4e2c3df018f222acf1baefec6e69e3d4f5c`（R30.01〜.03 の取り込みとレビューの記録の後）。git の書き込み操作・処理系のソースの変更・Lean のビルドはしていない。`cargo check` は行わなかった（方式は読んで決め、確かめていない形は detail.md 第5.2節に「未確定」と書いて単位に割り当てた）。処置の表は [reviews/RV-R30-plan-handling.md](../reviews/RV-R30-plan-handling.md)。

### 6.1 数え直し（`<repo>/crates/benitoite` で、試験のファイルを除く行は `grep -v 'tests\.rs\|_tests\.rs\|/tests/'` で除いた）

| 対象 | コマンド | 結果 |
|---|---|---|
| 篩を消す箇所 | `git grep -n 'erase_refinements\|fn erase_scheme\|fn erase_adts' -- src/ir` | `ir/desugar.rs` の `ty`・`targs` ほか、`desugar/decls.rs` の `erase_scheme`・`erase_adts`、`desugar/exprs.rs` の3箇所 |
| `ExternalSpec` を作る箇所 | `git grep -n 'ExternalSpec {' -- src` から宣言を除く | 本番は `external/check.rs` 1、試験の部品を含め11 |
| 外部の呼び出しの入口 | `external/runtime.rs` を読んだ | `call`（VM と参照インタプリタの唯一の入口と注記）→ `call_with_fuel` → `call_with_usage` → `call_inner` |
| `ValKind::External` の照合（`ValKind::RefineCheck` の読者の目安） | `git grep -n 'ValKind::External' -- src` | 試験の外に14（`codegen/analysis.rs` 1・`emit.rs` 2・`ir/check.rs` 1・`ir/decision.rs` 4・`ir/desugar/decls.rs` 1・`refinterp/eval.rs` 2・`refinterp/index.rs` 3） |
| `ResolveOutput.scopes` | `git grep -n 'pub scopes' -- src/resolve`、`git grep -n 'scopes\.get\|scopes\.insert' -- src` | 型は `NodeMap<scope::Range>`（`resolve/mod.rs`）。書き手は `resolve/scope.rs` の3、読者は `typeck/decls.rs` の3と `typeck/effects/declarations.rs` の1、試験は `resolve/tests.rs` |
| `ScopeDeclaration` | `git grep -n 'enum ScopeDeclaration\|fn standard_declarations' -- src`、`git grep -n ScopeDeclaration -- src` | 定義は `typeck/scope/mod.rs`、登録は `typeck/scope/input.rs` の `standard_declarations`。照合は `scoped_calls.rs` 26・`scope/accept.rs` 7・`scope/local.rs` 7・`scope/input.rs` 3・`scope/mod.rs` 3・`typeck/mod.rs` 1 |
| 生存情報と待つ IO の範囲の読者 | `bytecode/liveness.rs` と `vm/dispatch/tasks/io.rs` を読んだ | 生存情報は `Opcode::Prim`・`Opcode::Io` で `builtin.arity` 個を読む。`call_ranges` は開始（`req.site`）と完了（`site`）の2箇所で `BuiltinRef.ranges` を返す。完了の処理は `args` で同じ枠から引数を読み直す。試験だけの差し替え `builtin_overrides` は `tasks/io.rs` が読む |
| 構造体の初期化 | `git grep -n 'BuiltinRef {\|CompiledProgram {\| Proto {' -- src` から宣言を除く | `BuiltinRef` 9（`asm.rs` 2・`codegen/tables.rs` 1・`liveness.rs` 4・`verify.rs` 2）、`CompiledProgram` 27、`Proto` 7 |
| IR の宣言と型 | `ir/core_ir.rs` の `Program`・`Def` を読んだ | `defs`・`impls`・`consts`・`ops`・`adts`・`schemes`・`range_signatures`・`main`、`Def` は `params`・`ret`・`eff`・`dict_params` |
| Lean の範囲の具体化 | `grep -rn AtCallAdmissibleR formal/Benitoite/Release/Refinement` | `L/RangeTyping.lean` の `AtCallAdmissibleR`・`AtCallAdmissibleR.instR` |

### 6.2 探り（初回の下書きで使った別の作業ディレクトリの `target/debug/benitoite` を実行しただけで、その作業ディレクトリには書いていない）

| 入力 | コマンド | 終了状態 | 読み取ったこと |
|---|---|---|---|
| [p09-nested-data.bnt](probes/p09-nested-data.bnt) | check | 0 | 多相再帰の data（`Nest[T]` の欄が `Nest[List[T]]`）を今の処理系は受理する。具体化ごとに展開する計画は有限にならない（所見4） |

### 6.3 計画からのずれと申し送り

- 外側の時間は約1時間40分（読み取り約50分、書き換え約50分）。
- 処置の途中で、取りまとめから R30.04 の HOME の扱いの追加の依頼を受け、J-R30-9 と .04a を足した。
- 済んだ単位の節（.01〜.03）と、実装中の .04 の節は書き換えていない。signatures.md 第1節・第5節の `PathEnv` と `run_input` の記述には、R30.04a で変える旨の注記を足した。
- detail.md が 100 KB を超えたので、第3.5節・第3.6節を [obligations.md](obligations.md) へ分けた。

## 7. 再開2（処置の確認の再所見の処置。2026-11-17）

基準は `git rev-parse HEAD` の出力 `9b5a4dce41831cd8513a8e2d9c1452eb86b559bb`。git の書き込み操作・処理系のソースの変更・Lean のビルド・`cargo check` はしていない。処置の表は [reviews/RV-R30-plan-handling.md](../reviews/RV-R30-plan-handling.md) の「処置の確認の後の処置（再開2）」。

| 確かめたこと | 読んだもの | 結果 |
|---|---|---|
| data の構成子の欄の宣言型の所在 | `src/typeck/decls.rs` の `check_data`、`src/typeck/mod.rs` の `RecordFieldTypes`・`TypeckOutput` | 宣言型は `record_field_types`（構成子の束縛を鍵。篩が無ければ行が無い）、`CtorDef.fields` と構成子の `decl_types` は `field_base` の基の型 |
| record の欄と全体の篩の所在 | 同じく record の宣言の処理 | `record_field_types`（record の束縛を鍵）と `record_refinements`。`CtorDef.fields` は頂上の篩を除いた型 |
| Lean の record の展開 | `S/Basic.lean` の `fieldBase`・`fieldPreds`・`RecordDecl.refinement`・`RecordDecl.conDecl`、`S/Rules.lean` の `E_ConCall`・`E_Record`・`E_RecordUpdate` の型 | data の `ConDecl.args` は篩を持つ。record の `conDecl` は `fieldBase`。record 全体の篩は構築の式の型だけに付く |
| HOME の試験の所在（.04・.04a） | `src/runtime/run.rs` の試験 | 子のプロセスの `path_env_is_fixed_once_from_entry`（unset・missing-directory・non-utf8・dangling-link）、`missing_home_leaves_home_unbound`、`program_without_home_runs_without_home` |

外側の時間は約50分。

## 8. 再開3（二回目の処置の確認の条件と R30.05 の不足の処置。2026-11-17）

基準は `git rev-parse HEAD` の出力 `48414c054cacf8d062b183dcbfe179cf36a8ec9b`。git の書き込み操作・処理系のソースの変更・Lean のビルド・`cargo check` はしていない。R30.05 の記録と未コミットの差分は、別の作業ディレクトリで読むだけにした。処置の表は [reviews/RV-R30-plan-handling.md](../reviews/RV-R30-plan-handling.md) の「二回目の確認の後の処置（再開3）」。

| 確かめたこと | 読んだもの | 結果 |
|---|---|---|
| Lean の述語が値の内側を読む形 | `L/ScopeSyntax.lean` の `Measure`、`L/TermSyntax.lean` の `Comparison.Allowed`・`Pred.Source`、`L/Context.lean` の `Ty.sort?`・`Term.Shape`・`Pred.Sorted`、`L/Syntax.lean` の `Val.toTerm?` | 要素を取り出す項は無い。list・map・set・data は比べない。型変数は sort を持たない。`toTerm?` は項にできない値を `none` の slot にする |
| 処理系の項の列の表現 | `src/types/refine.rs` の `Term::ListValue`・`SetValue`、`src/proof/closed.rs` の `ListLength` | `Vec<Option<Term>>`、長さは slot の数 |
| 外部の関数の型パラメータ | `src/diag/codes.rs` | E0811「an external {what} cannot have type parameters」 |
| 効果の所属と操作の表 | `src/types/mod.rs` の `EffectDef`、`src/typeck/effects/handle.rs` の `select`、`src/ir/desugar/decls.rs` の操作の書き出し、`tests/desugar_export/exchange.rs` の効果の書き出し、`L/HandlerContracts.lean` の `effOps`・`handled`・`issuesSelected`、07-04 の `HandlerContracts` の段落 | `EffectDef.ops` が所属と操作を兼ねる。Lean は発行を含むラベルを差し引かない |
| R30.05 の lib の失敗 | 別の作業ディレクトリの `r30/r30.05/results.md` と `git diff` | sandbox の6件のほか4件（交換器・組込みの表の契約・標準宣言の契約・変性の表） |

外側の時間は約40分。
- detail.md の第7節を [checks.md](checks.md) へ、units.md の群 D・E を [units-de.md](units-de.md) へ分けた（再開3で 100 KB を超えたため）。

## 9. 再開4（Claude の独立レビューの処置。2026-11-17）

基準は `git rev-parse HEAD` の出力 `90f75c916a5b15e64d289f0bd9a34c05ddaaf41a`。git の書き込み操作・処理系のソースの変更・Lean のビルド・`cargo check` はしていない。処置の表は [reviews/RV-R30-plan-handling.md](../reviews/RV-R30-plan-handling.md) の「Claude の独立レビューの後の処置（再開4）」。

| 確かめたこと | 読んだもの | 結果 |
|---|---|---|
| Lean の Map・Set の大きさ | `L/Observation.lean` の `keyCode?`・`keySetCodes`・`mapKeys`・`Observation.measure` | `mapSize`・`setSize` は `keyCode?` で重複を除いて数え、`none` の slot や Float・対象の鍵で `none` |
| IR の検査器の差し引き | `src/ir/check.rs` の `handle`（`expected handled effects` の誤り） | `self.program.ops` から効果ごとに `handled` を計算し、`handle.handled` と比べる |
| Lean の発行の節 | RV-R30-plan-claude の引用（`L/HandlerTyping.lean` の `pathBases_clause_signature`） | レビューの読みを採った（本担当は再読していない） |

外側の時間は約40分。

## 群 A（R30.01〜.10a）の締め（2026-11-17）

群 A の 13 単位（R30.01・.02・.03・.04・.04a・.05・.05b・.06・.07・.08・.09・.10・.10a）を Codex が実装し、取りまとめが単位ごとに差分を読んで、sandbox の外で work（統合テストの全て）を通した。.06・.07・.10・.10a は release_stack も通した。単位ごとの記録は `r30.NN/results.md`。

- 群のレビュー: [RV-R30.A](../reviews/RV-R30.A.md)（Claude Opus 5.5 のサブエージェント、文脈なし）。条件付き可、重0・中2・軽5・情報4。Lean より多く受理する形、違う判定を返す形、違う対象へ入出力する形、黙って弱める形は見つからなかった。
- 条件の処置:
  - 所見1（`#[cfg(test)]` を外す単位）: units.md の R30.14（`bases.rs`・`at.rs`）、units-de.md の R30.23（`types/mod.rs`・`typeck/mod.rs`）・R30.24（`runtime/mod.rs`）に追記した。
  - 所見2（`uses File.Read[R], File.Read[S]` を E0419 で断る。Lean は受理する）: 設計者が R30 で広げると決めた（2026-11-17）。単位 R30.11a を足した。
  - 所見3（ホストの pattern の解析の全数の照合）: R30.14 の実装の前の照合の試験として追記した。
  - 所見4〜7（確保・共有の準備・防御の確かめ）と情報10（Top の既定の二箇所）: 後の単位と R30.28 の棚卸しで扱う。所見4・5 の確保は、下の性能の課題と合わせて段末のレビューの前に設計者に諮る。
- 方式の確認（detail.md 第5.2節）の判定（レビューの案を取りまとめが確かめた）: 確かめた形は C1〜C10・C13〜C16・C18〜C22 である。C7 の呼び出しの並び（辞書・範囲の値・通常の引数）は signatures.md 第4.2節の配置どおりである。群 A の対象外は C11（R30.26）・C12（R30.23）・C17 の後半（R30.17）である。止めた形は無い。
- `git grep -n 'open range reached' -- crates/benitoite/src` は 0 件。
- 性能 short（before=`46f3ff1ea`、after=`a5782b3c5`。[記録](../../../../tools/bench/results/2026-11-17-a5782b3c-comparison/results.md)）: 終了 0、外側 258 秒。判定不能 78・達成 8・退行の疑い 7。取りまとめが二版の release で計った。
  - 実行そのもの（`fib(30)`）は 0.20 秒で変わらない。空の `main` も変わらない。
  - `import Benitoite.Unofficial.IO.Process` だけで `check` が 14.73→15.87 ms、`import Benitoite.Trait` だけで 22.44→23.71 ms だった。
  - 原因: R30.05 で `Process.bnt` が `Scope` を読み込むようになり、R30.09 で At の公開型 19 個と Show の補助が加わった。標準の宣言の検査の分が起動に足された。
  - 設計者は R30 では直さず docs/todo の TODO-340 に回すと決め、R30 の段末のレビューの前に性能の対策を実施するか改めて問い合わせるよう指示した（2026-11-17）。
- stack_probe: R10b の最後の値と比べ、`refinement-decomposition`（一段あたり 1,743→1,776 バイト）と `list-type`（1,510→1,543 バイト）が測りの刻み一つか二つ増えた。インライン化の判断の変化とみる。設計者は、刻み三つ（約 5%）以内なら記録だけにし、超えたら原因の関数を特定して直す基準に決めた（2026-11-17）。

## 群 B（R30.11〜.17d）の締め（2026-11-18）

群 B の 9 単位（R30.11・.11a・.12・.13・.14・.14a・.15・.16・.17）と、群 B のレビューの処置の 4 単位（R30.17a〜.17d）を Codex が実装し、取りまとめが単位ごとに差分を読んで、sandbox の外で work（統合テストの全て）を通した。単位ごとの記録は `r30.NN/results.md`。

- 群のレビュー: [RV-R30.B](../reviews/RV-R30.B.md)（Claude Opus 5.5 のサブエージェント、文脈なし）。条件付き可、重0。Lean より多く受理する形、違う判定を返す形、違う対象へ入出力する形は見つからなかった。
- 条件の処置:
  - 所見1（R30.17 の後、リテラルの `{work}`・`{secrets}` の At の試験が R0302 で止まる）: 取りまとめが試験を直した（`r30.17/results.md`）。
  - 所見2・6（範囲変数の添字の At の値）: R30.17a。
  - 所見3（式の中の At の値の射影）と所見4（結果型の期待から範囲を決める。O074・D09 の変更）: 設計者が R30 で広げると決めた（2026-11-18）。R30.17b・.17c。
  - 所見5（コンパイルの時間）: docs/todo の TODO-340 に書き足した。
- 処置の確認（同じ担当、RV-R30.B.md の末尾）: 条件付き可。N1（期待型の範囲変数の取り違え）は R30.17d で非再現と確かめ、断ることを試験で固定した。N2（パイプ・`try`・ラムダの内側の At の値の射影）は設計者が R30 で広げると決め、R30.17d で直した。
- DET-R の群 B の行（R01〜R09・R11・R13・R17・R20・R23）と試験の完全名の対応は、RV-R30.B.md の「群 B の完了条件」の表と、「処置の確認」の追加の表（R07・R08・R11・R13・R20）を合わせたものである。R07 の非 UTF-8 は群 B の範囲の外（ソースの文字列リテラルと実行時の文字列の値は UTF-8。CLI の値は R70）。
- 性能 short（before=`46f3ff1ea`、after=`e7b91b406`。[記録](../../../../tools/bench/results/2026-11-18-e7b91b40-comparison/results.md)）: 退行の疑い 24 件。主な原因は群 A と同じ標準の宣言の検査で、`run` の約 0.5 ms は必要な起点の収集の分とみる（TODO-340 に追記）。性能の対策を R30 で行うかは段末のレビューの前に設計者に問い合わせる。

## 群 D（R30.23〜.27）の締め（2026-11-18）

群 D の 5 単位（R30.23〜.27）を Codex が実装し、取りまとめが単位ごとに差分を読んで work を通した。設計者の指示（2026-11-18）で、R30.24 から work は別機（開発機より遅い arm64）で走らせた。別機では `random_programs::random_differential` が 60 秒の予算を超える（反例 0、約 72.7 秒。R30.23 の前も 71.4 秒）ので、反例 0 と前の版との時間の差で判断した。単位ごとの記録は `r30.NN/results.md`。

- 群 D の完了条件: 各単位の完了条件の試験は単位の results.md のとおり成功した。R10b.39 の対応表第3.1節の最小入力 `external-result` は、R30.27 の版の CLI で `check` が終了 0 になった（R10b.39 では終了 2、E0821）。
- 群のレビュー: [RV-R30.D](../reviews/RV-R30.D.md)（Claude Opus 5.5 のサブエージェント、文脈なし）。条件付き可、P1 違反なし。
- 条件の処置:
  - 所見1（引数の位置の `Refinement.check` が実行時に処理系の不具合）・所見2（対象型の許容が Lean より狭い二点。設計者が広げると決めた）・所見3・所見4: R30.27a。
  - 所見5・6（篩の義務の照会と篩の注釈の処理系の不具合。R30 の開始版でもある）: R30.27b。レビューの最小の入力（b4・b5・e2・h0）は、二つの単位の試験に写す（レビューの記録の `<tmp>` は一時の置き場で、保管しない）。
  - 所見4 のうち 02-05 の表の E0821 の行は R30.30 で直す。
- 性能 short（before=`46f3ff1ea`、after=`851987f53`。[記録](../../../../tools/bench/results/2026-11-18-851987f5-comparison/results.md)）: 退行の疑い 22 件（群 C の後は 21 件）。系統は同じ起動の費用（TODO-340）で、入れ替わりの二件は同じ機械で Lean のビルドが並んで走ったことによるばらつきとみる。群 D の `Refinement` の標準モジュールは取り込んだときだけ読み込まれる。

## R30.33 の接続と R50/F-CONN への申し送り（2026-11-18）

静的な37入力のうち、比較できた36入力は35一致・Lean だけが受理する `legacy-relative` の1行で、処理系だけが受理する入力は無かった。At の非 Top の射影・拡大について群 C で見つかった受理差は、Lean L1 とこの照合で解消した。全入力の全比較の成功とは扱わない。範囲と信頼境界ごとの対応は [再棚卸し](r30.28/inventory.md) と [否定の制限](r30.28/denials.md) に記す。

R50/F-CONN の入力には、既定の全体予算を超えた後の内側の本体 `budget-whole-inner` を含める。生成の台本は [r30.33/generate-budget.py](r30.33/generate-budget.py) であり、Rust は `E0519`・`whole operations limit` で拒否した。Lean の実入口は600秒で判定を返さず打ち切られ、比較不能である。小予算の同名の脱糖比較の一致で代用しない。入力と600秒の記録は [R30.33 続き6](r30.33/results.md#続き6d4f-の署名と既定予算の比較2026-11-18) にある。全比較は設計者の決定（2026-11-18）に従って R50 の F-CONN が受け持つ。

## 群 E（R30.28〜.35）と段の検査の締め（2026-11-18）

群 E の単位（R30.28 再棚卸しの表、R30.29 依存の境界、R30.30 設計書への反映）と、段の終わりに足した単位（R30.32 性能の対策、R30.33 Lean L1 の処理系の側の接続、R30.34・.35 群 E のレビューの処置）を、Codex と取りまとめが実装し、取りまとめが単位ごとに差分を読んで work を通した。Lean の作業 L1（段 D1〜D4f）は `r30/lean-l1/`。単位ごとの記録は `r30.NN/results.md`。

- 群のレビュー: [RV-R30.E](../reviews/RV-R30.E.md)（Claude Opus 5.5 のサブエージェント、文脈なし）。条件付き可、P1 の違反なし。処置 R30.34 の後の確認で同じ種類の形（N1〜N3）が残り、設計者の決定（2026-11-18）で処理系を Lean に合わせる R30.35 で直した。二回目の処置の確認は可。R30.32 のレビューは [RV-R30.32](../reviews/RV-R30.32.md)（Codex、条件付き可、処置済み）、Lean L1 のレビューは [RV-R30-L1](../reviews/RV-R30-L1.md)（Opus、処置と D4c の確認は可）。
- 段の検査（[r30.31/results.md](r30.31/results.md)）: 段の最後の work（開発機、終了 0、`formal_build` を含む）、S-V（別機、終了 0）、release_stack（10 件成功）、stack_probe（R30.35 の後に 13 の形が全て基準の内。`list-type` の境目の増えは R30.31 で直した）、short（R30 の開始と比べて退行の疑い 0 件、目標の達成 91 件）。`doc_default` と `check-heap.sh` は R30 の全ての単位が対象外。
- 全比較（`scripts/check-formal.sh`）は設計者の決定（2026-11-18）で R50 の F-CONN に任せる。Lean の実入口が 600 秒で判定を返さない `budget-whole-inner` も R50 の F-CONN の入力に含める（[plan.md](../plan.md) の R50/F-CONN の行）。
- 性能（docs/todo の TODO-340 ほか）は R30.32 で対策した。docs/todo に足した項目: TODO-341（関数の元の引数の文の位置の直接の射影。処理系が Lean より狭い）、TODO-342（閉じたパイプへの報告の試験がまれに失敗）、TODO-343（比較の測定の値の変換の補助がビルドできない）、TODO-344（交換の入口が標準の範囲の行の許容の規則を照合しない）。
