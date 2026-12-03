# RV-R30-plan の処置

2026-11-17。[RV-R30-plan](RV-R30-plan.md)（ChatGPT Pro、不可、重2・中7）の全所見を、R30 の詳細の下書きの担当（Claude Opus 5.5 のサブエージェント、同じ担当の続き）が処置した。直したのは [r30/detail.md](../r30/detail.md)・[r30/units.md](../r30/units.md)・[r30/signatures.md](../r30/signatures.md)・[r30/results.md](../r30/results.md) である。作業ディレクトリは `<repo>`（ブランチ `m014/r30-plan2`、基準 `1f41c4e2c`。R30.01〜.03 の取り込みの後）。処置の確認は未実施であり、本書は処置の完了を独立レビュー済みとは扱わない。

済んだ単位（R30.01〜.03）は書き換えていない。直しが要るものは後の単位に割り当てた。同日の設計者の回答（J-R30-2〜8）と、取りまとめが R30.04 の結果から挙げた HOME の扱い（J-R30-9）も同時に反映した。

## 所見ごとの処置

| 所見 | 処置 | 変えた節と単位 | 残る点 |
|---|---|---|---|
| 1【重】検査計画を作る段階で篩が消えている | 篩を消す前に計画を作る方式に決めた。Refinement.check は脱糖（`src/ir/desugar.rs` の `targs` が消す前の `types.type_args`）で作り、IR の新しい構成子 `ValKind::RefineCheck { plan }` に保存する。外部の結果は外部の宣言の照合（`src/external/check.rs` の `check_all`。篩付きの `TypeckOutput` を読む）で作り、共有の `ExternalSpec::result_check` に保存する。構築は一つの関数 `types::check_plan::build`。保存する欄・生成する段階・読む段階・担当単位・完全署名を固定した。完了条件に、外側・型引数・別名・ADT の欄・record 全体・引数に依存する篩が通常のソースから計画まで残る試験を置いた | signatures.md 第8.0節〜第8.3節・第8.5節、detail.md 第1.2節・第2.1節（K10・K12）・第3.7節・第5.0節の3・第5.2節（C13）、units.md の .10・.23・.26 | 宣言の形 `check[T, U]` が今の推論で期待型から決まるか（C12）は .23 で確かめる |
| 2【重】外部検査計画が参照インタプリタに届かない | 計画を VM と参照インタプリタに分かれる前の共有の `ExternalSpec` に置き、検査の位置を両方の経路の唯一の入口 `external::runtime::call` の下の `call_with_usage` の `call_inner` の `Ok` の直後に決めた（typed・dynamic・stateful・adapter の全経路が通る）。完了条件を「篩の情報を失わない」「両方の実行経路へ届く」「受信の全経路で止まる」に分けた。同じ不成立の外部の結果を VM と参照インタプリタの両方が `ExternalRefinement` で止める試験を置いた。Refinement.check の側も、計画を IR に置いて参照インタプリタが同じ計画を読む形にし、.25 で照合する | signatures.md 第8.0節・第8.5節、detail.md 第2.1節（K10・K13）・第3.4節・第3.7節・第5.2節（C14）、units.md の .25・.26 | 経路ごとの試験の部品が無い経路は、.26 で止めて報告する条件にした |
| 3【中】述語の環境が無い | 計画に `env`（自由変数・出どころ・項の形）を持たせ、実行時に代入の列を作って `eval_pred_with` で評価する方式にした。Refinement.check は脱糖が局所の束縛の IR の変数を隠れた値として呼び出しへ渡し（`EnvSource::Hidden`）、関数値はラムダで捕える。外部の結果は引数から読む（`EnvSource::ExternalArgument`）。保持は既存のレジスタと閉包の捕捉を使い、項は Rust の所有値で安全点を越えない。閉じたリテラルだけの述語に限る案は採らないので、書ける形を狭める問いは立てない。完了条件に、同じ呼び出し箇所・同じ検査の値で n を変える試験と、捕えた n を後で使う試験を置いた | signatures.md 第4.1節（`hidden`・`hidden_values`）・第8.0節〜第8.4節、detail.md 第5.2節（C15）・第6節（.10a・.23・.24）・第9.3節、units.md の .10・.10a・.23・.24 | 層ごとの de Bruijn の番号の写し（C15）は .10 で確かめる |
| 4【中】再帰 ADT を木で表せない | 計画を、ADT ごとに一行の宣言の表（構成子の欄は宣言の型パラメータ `Param(i)`）と、それを指す節点の arena にした。実行時は値に沿って辿り、data の値で宣言の行を引き、型パラメータを呼出し元の具体化で解決する（値に沿った宣言の遅延参照）。今の処理系が多相再帰の data を受理することを探り p09 で確かめ、その形でも構築が終わる試験を置いた。外部の ABI は広げない | signatures.md 第8.0節・第8.1節、detail.md 第5.2節（C16）、units.md の .10・.10a・.24 | 解決の鎖の積み重ねの実装は .10a で確かめる |
| 5【中】`required_bases(&CompiledProgram)` に契約が残らない | 収集を、型と宣言の参照が残る IR（`LowerProgram`）で入口から辿る形に改め（`ir::required::required_bases`）、入口の原型ごとの結果をコンパイル結果の新しい欄 `CompiledProgram.entry_bases` に保存し、`run_entry` が読む形にした。試験に、契約にだけ起点がある・入れ子の型・操作・メソッドを経由する・未使用の関数にだけある・動的な pattern にだけ現れる・`{home}` の行を入れた | signatures.md 第9節、detail.md 第5.2節（C17）、units.md の .17 | テストの入口の原型の決め方は .17 で確かめる |
| 6【中】隠れた範囲引数の読者（生存情報・遅延 IO）の漏れ | .06 の触るファイルに `src/bytecode/liveness.rs`（`arity + hidden` を読む）と `src/vm/dispatch/tasks/io.rs`（`call_ranges` が待つタスクの枠から読み直す）を入れ、構造体の初期化の全箇所を数え直して書いた（`BuiltinRef` 9・`CompiledProgram` 27・`Proto` 7）。呼び出しの種類ごとの配置の表（関数・メソッド・操作・組込み・組込みの値の閉包・待つ IO の再開）を固定した。`BuiltinRef.hidden` の欄を足した。生存情報と待つ IO の試験を完了条件に入れた | signatures.md 第4.1節・第4.2節、detail.md 第3.7節・第6節（.06）、units.md の .06・.07 | 実際の消失の有無は .06 の局所の heap/stress で確かめる |
| 7【中】範囲の取り違えを観測できない | 範囲の列を観測する試験を二段にした。.06〜.08 は試験だけの差し替え（`IoRuntime.builtin_overrides`・参照インタプリタの差し替え）で `File.readTextIn` を範囲の列を文字列で返す本体にし、同じ呼び出し箇所を A・B で呼ぶ・複数の範囲引数・逆順の閉包・継続の再開・節・メソッドの各形で、具体化どおりの結果を確かめる。新しい単位 .14a は、ソースの合法な At（動的な pattern に所属し静的添字に外れる入力）で、具体化によって成功と `StaticIndex` が分かれることを VM と参照インタプリタの両方で確かめる。File の試験は保持対象の一致の確認として残し、範囲の受け渡しの証拠に数えない | detail.md 第3.7節、units.md の .06・.07・.08・.14a | — |
| 8【中】起点付きの拡大が旧 API の実行時制限に残る | R30.03 が `widen_path_in` の入口に置いた `RangeExpr::Absolute` の限定（`Stop::Internal(text::ABSOLUTE_RANGE)`）を .12 で外す作業とファイル（`src/builtins/funcs/scope.rs`）を明記した。`widen_request_in` は絶対形のまま。.14 に At で作った値を同じ起点の広い範囲と Top へ拡大して射影する試験を置いた | detail.md 第2.1節（K04）、units.md の .12・.14 | — |
| 9-1【中】`ResolveOutput.scopes` の型 | `NodeMap<scope::Range>` を `NodeMap<RangeExpr>` へ変える作業を .11 に割り当て、書き手（`resolve/scope.rs` の3箇所）と読者（`typeck/decls.rs` の3箇所、`typeck/effects/declarations.rs` の1箇所、`resolve/tests.rs`）を数えて触るファイルに入れた。通常のソースから解決・型検査まで起点付きの添字が残る試験を置いた | signatures.md 第10節、units.md の .11 | — |
| 9-2【中】At の宣言分類の所在と登録表 | `ScopeDeclaration` の所在を `src/typeck/scope/mod.rs` に直し、標準宣言の登録 `src/typeck/scope/input.rs` の `standard_declarations` を .13 の触るファイルに入れた。網羅的な照合の読者（`scoped_calls.rs` 26・`scope/accept.rs` 7・`scope/local.rs` 7・`scope/input.rs` 3・`typeck/mod.rs` 1）を数えた。通常のソースの At が分類として認識される試験を置いた | signatures.md 第10節、units.md の .13 | — |
| J-R30-1〜8 への評価 | 設計者の回答を第9.0節に書いた。J-R30-7 に R50 の比較の対象の境界を足した。J-R30-8 の Lean の根拠に `AtCallAdmissibleR`（`L/RangeTyping.lean`）を併記した。J-R30-2 の E0821 の撤去を所見1・2の受入条件と同じ単位（.26）に結び付けた | detail.md 第9節 | — |
| 第3.7節の保証の置換表 | E0821 の置換に所見1・2、開いた範囲の置換に所見6・7の受入条件の列を足した | detail.md 第3.7節 | — |

## 取りまとめの追加の点（R30.04 の HOME）

| 点 | 処置 | 変えた節と単位 | 残る点 |
|---|---|---|---|
| R30.04 が HOME を必須として読み、`~`・`{home}` を使わないプログラムも HOME の無い環境で実行できない | 独立の判断 J-R30-9 として第9.1節に書いた（推す案 A: home を未束縛にでき、契約が必要とすれば `R0302`、動的な入力だけなら At の `Unbound(Home)`。Lean は変えず、HOME の無い実行を Lean の模型の外として R50 の比較の対象から外す。案 B は R30.04 のまま、案 C は Lean も変える）。済んだ R30.01・.04 の直しを新しい単位 .04a に割り当て、.05・.14・.17 の完了条件に足した。署名の `PathEnv.home`・`PathEnv::new`・`TargetInput::resolve` の変更を件数に入れた | detail.md 第3.3節・第3.4節・第5.2節（C18）・第9.0節・第9.1節（J-R30-9）・第9.3節、signatures.md 第1節・第5節・第6節・第11節、units.md の .04a・.05・.14・.17 | J-R30-9 は設計者の回答待ち |

## 件数の変化

| 項目 | 前 | 再開1 |
|---|---:|---:|
| 単位 | 31 | 35（.04a・.10a・.14a を足し、.23 は超えたら .23b に分ける区切りを置いた） |
| 単位の見込みの和 | 31時間15分〜45時間 | 37時間45分〜55時間（済みの .01〜.03 を除く残りは 34時間45分〜51時間） |
| 計（群と段末の処置を含む） | 39時間15分〜65時間 | 45時間45分〜75時間（中心 約60時間） |
| 新規の Rust の署名 | 48 | 66 |
| 変更の Rust の署名 | 12 | 16 |

## 処置の確認の後の処置（再開2）

2026-11-17。[RV-R30-plan](RV-R30-plan.md) の末尾の「処置の確認の回答（2026-11-17）」（ChatGPT Pro、不可、重1・中1・軽2。前回の9件は直った7・一部2）の再所見と、J-R30-9 の保証の範囲の書き方（回答の第3節）を処置した。作業ディレクトリは `<repo>`（ブランチ `m014/r30-plan2`、基準 `9b5a4dce4`。R30.04・.04a と J-R30-9 の回答の記録の後）。済んだ単位（.01〜.04a）の節は書き換えていない。処置の確認は未実施である。

| 所見 | 処置 | 変えた節と単位 | 残る点 |
|---|---|---|---|
| 再所見1【重】data の構成子の欄の篩が構築へ渡らない | 構築関数 `check_plan::build` の入力を `adts: &AdtTable` から `decls: &dyn DeclaredTypes` に変えた。`DeclaredTypes`（`types` のトレイト、`adt` と `ctor_fields`）は `typeck` が `TypeckOutput` に実装し（新 `src/typeck/check_plan_view.rs`）、脱糖と外部の照合の両方が同じ `&TypeckOutput` を渡す。欄型の選び方を Lean の展開に合わせて書いた: data の構成子は宣言した欄型（`record_field_types` の構成子の行、無ければ `CtorDef.fields`。Lean の `ConDecl.args`）、record の構成子は頂上の篩を除いた型（`CtorDef.fields`。Lean の `RecordDecl.conDecl` の `fieldBase`）。裸の record の型は record 全体の篩の層を持たない（Lean では `E_Record` の構築の式の型だけが `rd.refinement` を持つ）ので、再開1の `DataDecl.record_layer` を除いた。完了条件に、通常のソースで外側に篩が無く data の欄だけに篩がある宣言について、欄の述語が計画に残る試験（`typeck::check_plan_view::tests::data_field_refinement_reaches_plan_from_source`、`external::check::tests::data_field_only_refinement_reaches_spec`）と、その欄の篩を満たさない外部の結果を VM と参照インタプリタの両方が拒否する試験（golden `testdata/external/` の三つ目の入力と `refinterp::tests::external_refinement_matches_vm`）を入れた。手で `AdtTable` を組む試験は証拠に数えないと明記した。record の展開の条件の試験（`record_top_field_refinement_follows_lean_condecl`）も置いた | signatures.md 第8.0節・第8.1節・第8.2節・第8.3節・第8.5節・第11節、detail.md 第3.7節・第5.2節（C19）、units.md の .10・.23・.26 | — |
| 再所見2【中】環境の変換の形を作る型が無い | `EnvBinding` に型を持たせた。局所は `EnvLocal { binding, hidden, ty }`（脱糖の `self.locals` の IR の変数の型）、外部は `ExternalParams(&[Ty])`（`decl_types` の scheme の `params`）。観測する部分だけを写す方式は採らず、Lean の `Val.toTerm?` と同じく全体を写す。data を要素に持つコレクション（`xs: List[Shape]`）を環境から参照する試験と、それを関数値が捕える試験を .10・.10a・.23・.24 に足した | signatures.md 第8.0節・第8.2節・第8.3節、detail.md 第5.2節（C20）、units.md の .10・.10a・.23・.24 | — |
| 再所見3【軽】収集の data と型クラスの枝 | R30.17 の読むものに `Program.adts`・`Program.traits` と Lean の `PreparationNode` を、手順に data 型から全構成子の欄型へ、辞書の型から型クラスの全メソッドの契約と上位の型クラスへ進む枝を入れた。完了条件に「参照された data 型の使わない構成子の欄の `{work}` を集める」「参照された辞書の呼ばないメソッドの契約の `{secrets}` を集める」の二行を足した。固定署名は変えない | units.md の .17 | — |
| 再所見4【軽】待つ IO の lib の試験が gc-stress の対象外 | R30.06 の完了条件と detail.md 第6節の .06 の行に、`cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify,gc-stress -- --exact vm::tests::hidden_ranges_survive_io_wait` を足した | units.md の .06、detail.md 第6節 | — |
| J-R30-9 の保証の範囲（回答の第3節） | Lean と対応する条件を「有効な home が束縛されていること」に直し、home が未束縛の実行に既存の Lean の定理を適用したとは扱わないと明記した。R50 の比較の対象の条件も同じ書き方にした。四つの状態の試験を .04a（済み）・.14・.17 に照らした表を置き、足りない行を足した（.14 は対象 `~/x` と pattern `{home}/x` の両方、.17 は HOME を消した子のプロセスで `run_input` を通す `unset_home_child_process_follows_required_bases`） | detail.md 第3.3節・第3.4節・第5.2節（C18）・第9.0節・第9.1節の J-R30-9、units.md の .14・.17 | 案 C（Lean の模型に home の未束縛を含める）は R30 の必須にしない |

### 件数の変化（再開2）

| 項目 | 再開1 | 再開2 |
|---|---:|---:|
| 単位 | 35 | 35 |
| 単位の見込みの和 | 37時間45分〜55時間 | 38時間45分〜56時間（済みの .01〜.04a を除く残りは 33時間45分〜49時間） |
| 計（群と段末の処置を含む） | 45時間45分〜75時間 | 46時間45分〜76時間（中心 約61時間） |
| 新規の Rust の署名 | 66 | 72（`DeclaredTypes`・`EnvLocal` と、トレイトの二関数とその実装） |
| 変更の Rust の署名 | 16 | 16 |

## 二回目の確認の後の処置（再開3）

2026-11-17。[RV-R30-plan](RV-R30-plan.md) の末尾の「二回目の処置の確認の回答（2026-11-17）」（ChatGPT Pro、条件付き可、中1）の条件と、取りまとめが挙げた R30.05 の実装で見つかった不足を処置した。作業ディレクトリは `<repo>`（ブランチ `m014/r30-plan2`、基準 `48414c054`）。R30.05 の記録は、別の作業ディレクトリに未コミットの差分として残るものを読んだだけである。処置の後の確認は、設計者の指示により Claude が行う。

| 所見 | 処置 | 変えた節と単位 | 残る点 |
|---|---|---|---|
| 今回所見1【中】関数の型パラメータを含む環境の値の変換形が具体化できない | **案 2（観測できる部分だけを写す）**を選んだ。検査する型と環境の型（ADT の宣言の行の外）に現れる `Ty::Param` を `CheckNode::Unobserved` にし、実行時はその位置の項を `None` の slot にする。ADT の宣言の行の中の `Param(i)` は `Data.args` で解決し、`args` に `Unobserved` が入ってよい。一致の条件と根拠を signatures.md 第8.0節に書いた: Lean の述語が値の内側を読む形は `field`（sort を持つ欄）・`measure`（list・map・set は slot の数だけ、string・bytes・character は sort が合う項だけ）・`constructorIs`（sort data）・`compare`（list・map・set・data は比べない）・`member` だけで、要素を取り出す項は無い。関数の型パラメータは sort を持たない（`Ty.sort?` が none）ので、その位置の項は述語に現れない。処理系の `refine_lower` も sort の無い欄を参照させない。構築は、述語の項が `Unobserved` を通る計画を作らない（`PlanError::ObservesUnobserved`、黙って偽にしない）。外部の関数は型パラメータを持てない（E0811）ので、外部の結果に `Unobserved` は現れない。比べた三点: (1) Lean の述語の言語は型パラメータの sort の値の内側を観測しない。(2) 処理系は単相化せず辞書も型引数を持たないので、案 1 は全ての多相の呼び出しに写す形の隠れた値を足し、呼び出しの配置・閉包・メソッド・操作の全経路を変える（R30.06〜.08 の範囲の値と同じ規模の仕事を型にも行う。見込みは確かめていないが 10時間を超えると見る）。(3) 案 2 は .10 の見込みの内に収まる。案 2 は述語の評価の結果を変えないので、書ける形を狭めない。完了条件に、同じ多相関数 `boundedBy[T](xs: List[T], n:)` を `List[Shape]` と `List[Color]`（二つの別の data 型）で、直接の呼び出しと `xs` を捕えた関数値の両方で呼ぶ試験（.24、参照インタプリタとの一致は .25）、写す形が `List(Unobserved)` になる試験（.10・.23）、slot の数が保たれる試験（.10a）を足した | signatures.md 第8.0節〜第8.2節・第11節、detail.md 第5.2節（C21）・第9.3節、units.md の .10・.10a・.23・.24・.25 | `ObservesUnobserved` の検査の実装は .10 で確かめる（C21 の未確定） |
| R30.05 の実装で見つかった不足（効果の所属と操作の表） | `EffectDef` に `issuers`（効果に属するが操作でない組込み）を足し、`ops`（ハンドラが扱える操作。脱糖が `CoreProgram.ops` へ書く）と分けた。効果の所属は `ops` と `issuers` の和（Lean の `B.effects`）。全ての操作を扱うハンドラの差し引きは `issuers` が空のときだけ（Lean の `handled` の `!issuesSelected`、`pathBases_never_handled`）。これで `environment_handler_does_not_remove_path_bases_effect` を Lean の規則で説明した（発行の `.prim pathBases` を扱う節は書けず、発行を含むラベルは差し引かれない）。同じ規則で Environment の4操作の呼び出しの効果も差し引かれなくなり、0.0.13 より書ける形を狭めるので、J-R30-10 を独立の問いとして立てた（推す案 A: Lean のとおり）。R30.05 の続きの単位 .05b に、触るファイル（`types/mod.rs`・`typeck/decls.rs`・`typeck/effects/handle.rs`・`ir/desugar/decls.rs`・`tests/desugar_export/exchange.rs`）と、lib の残りの三つの失敗（`builtins/table.rs` の組込みの表の契約、`resolve/tests.rs` の標準宣言の契約、`typeck/tests/refine_check.rs` の変性の表の `PATH_BASES` の行）を入れた。R50 への申し送り: 交換の版に組込みの効果の所属（`ops` と `issuers`）と差し引きの判定を入れ、Lean の `handled` と比べる | signatures.md 第6節・第11節、detail.md 第5.2節（C22）・第9.0節・第9.1節（J-R30-10）・第9.3節・第10節、units.md の .05b | J-R30-10 は設計者の回答待ち |

### 件数の変化（再開3）

| 項目 | 再開2 | 再開3 |
|---|---:|---:|
| 単位 | 35 | 36（.05b を足した） |
| 単位の見込みの和 | 38時間45分〜56時間 | 40時間〜58時間（済みの .01〜.04a を除く残りは 35時間〜51時間） |
| 計（群と段末の処置を含む） | 46時間45分〜76時間 | 48時間〜78時間（中心 約63時間） |
| 新規の Rust の署名 | 72 | 73（欄 `EffectDef::issuers`） |
| 変更の Rust の署名 | 16 | 17（`EffectDef`） |

## Claude の独立レビューの後の処置（再開4）

2026-11-17。[RV-R30-plan-claude](RV-R30-plan-claude.md)（Claude の独立レビュー、不可、重2・中2・軽5・情報1）の全所見と、同日の設計者の J-R30-10 の回答（案 A）を処置した。作業ディレクトリは `<repo>`（ブランチ `m014/r30-plan2`、基準 `90f75c916`）。処置の確認は同じレビュー担当に一回だけ頼む予定であり、未実施である。

| 所見 | 処置 | 変えた節と単位 | 残る点 |
|---|---|---|---|
| 1【重】Map の鍵・Set の要素の `Unobserved` で `mapSize`・`setSize` が Lean と食い違う | 案 (a) を選んだ。鍵・要素の形が `Unobserved` か `Opaque` を内に含む Map・Set を `KeyView::Counted` に印し、実行時は項目ごとに互いに異なる代わりの項（項目の順の番号の整数）を鍵の位置に置く。根拠: Lean の `mapSize`・`setSize` は全ての鍵が `keyCode?` を持つとき `keyCode?` の異なる鍵の数を返し（`L/Observation.lean` の `Observation.measure`・`mapKeys`・`keySetCodes`）、処理系の Map・Set は鍵の等しさで重複を除いた項目を持つので、(ii) 処理系の鍵の等しさと `keyCode?` の等しさが一致し、(iii) `Key` を満たす型の全ての値が `keyCode?` を持つなら、項目の数は Lean の大きさに等しい。(ii)(iii) は確かめていないので、R30.10a の最初の手順で `keyCode?`（Decimal の `decimalNormal`、入れ子）と処理系の鍵の比較と型検査の鍵の要約（E0423）を照らし、一つでも合わなければ代わりの鍵を実装せずに止める（Lean より多く受理しうるため）。止めた場合の代案 (b)（Key の辞書から写す形）と (c)（型検査で断る独立の問い）は取りまとめが設計者に諮る。`unobserved_slots_keep_counts` は `listLength` だけの試験に直し、`counted_keys_match_lean_size`（.10a）と `refinement_check_polymorphic_set_and_map_environment`（.24。`K` を Integer と data で呼ぶ）を足した | signatures.md 第8.0節・第8.1節（`KeyView`）・第8.2節、detail.md C21、units.md の .10・.10a、units-de.md の .24・.25 | 条件 (ii)(iii) の確かめは .10a |
| 2【重】sort の無い層の判定が Lean の `accepts`・`externalCheck` と違う | 層の `sort` が None なら、値を写さず環境の代入だけで述語を閉じた評価にかける（Lean の `p.closedTrue`）と第8.0節・第8.4節と .10a の手順に書いた。内側が `Opaque` でも根の `Unobserved` でも同じ。根が `Unobserved` の層が実行時に sort を持つ型へ具体化されても、型変数の下で書いた `p` は自分の変数を含まないので判定は同じである根拠も書いた。`Opaque` の注記の「篩の評価は偽」を直した。`none_sort_layer_follows_closed_true`（.10a）と `refinement_check_none_sort_target`（.24。`T := Integer` と関数型、目標型 `(Integer -> Integer){g \| 0 < n}`）を足した | signatures.md 第8.0節・第8.1節・第8.4節、units.md の .10a、units-de.md の .24 | — |
| 3【中】`Ty::Rigid`・`Ty::App`・入れ子の `Opaque` | 規則を「ADT の宣言の行の外に現れる `Ty::Param`・`Ty::Rigid`・`Ty::App` を `Unobserved` にする」に改め、入れ子の `Opaque` は `None` の slot にする（Lean の `Val.toTermSlots`）と書いた。所見1の `KeyView::Counted` も `Rigid`・`App` の鍵に当てる。多相の操作の節の中の `Refinement.check`（`A` が `Rigid`）と `List[F[Integer]]` の試験 `rigid_and_applied_types_are_unobserved` を .10 に足した | signatures.md 第8.0節・第8.1節・第8.2節、units.md の .10 | `Rigid`・`App` が `EnvLocal.ty` に実際に現れるかは .23 で確かめる |
| 4【中】.05b の触るファイルに IR の検査器が無い | IR の `Program<C>` に `issuer_effects`（発行を持つ効果の名前）を足し、脱糖が `EffectDef.issuers` から書き、`src/ir/check.rs` の `handle` がその効果を `handled` に入れない（Lean の `!issuesSelected`）形にした。.05b の触るファイルに `src/ir/core_ir.rs`・`src/ir/desugar/decls.rs`・`src/ir/check.rs` を、完了条件に `ir::check::tests::environment_handler_keeps_issuer_effect` を足し、R50 への申し送りにこの集合を入れた。C22 の読者の一覧に IR の検査器を足した。署名の件数に足した | signatures.md 第6節・第11節、detail.md C22・J-R30-10、units.md の .05b | — |
| 5【軽】J-R30-10 の根拠の文 | 根拠を「`issuesSelected` が真のラベルは節の有無によらず差し引かれない（`pathBases_never_handled`）。Lean の核は `pathBases_clause_signature` で発行の節を型付けうる」に直した。第9.3節に、U02 S13 で処理系が発行の節を断るのは Lean より狭い決定であることを書き添えた | signatures.md 第6節、detail.md J-R30-10・第9.3節 | — |
| 6【軽】J-R30-10 の実用への影響と設計書の反映の範囲 | 実用への影響に権限の表示（`check --report=json` の効果、`run --allow-effects`）への影響を足した。R30.30 の反映先に 01-06「エフェクトの宣言とハンドラの型付け（初回リリース版）」・01-07 の【決定】・02-05 の `handled(H)` を足し、`docs/reference/benitoite.md`「Complete and partial handlers」の更新を公開の準備（D10）へ申し送った | detail.md J-R30-10、units-de.md の .30 | 利用者向けの文書は D10 |
| 7【軽】案 2 の根拠の引用先 | 根拠を `L/Declared.lean` の `FieldRef.Declared`・`Pred.Declared`・`Term.HasData.widen` と、処理系の `src/typeck/decls.rs` の `TermContext::field` に直した。`Term.HasData.widen`（`DataObservationLe`）が型変数の引数を読み替えないことの確かめを C21 の未確定と .10 の手順 (3c) に足した | signatures.md 第8.0節、detail.md C21、units.md の .10 | `widen` の確かめは .10 |
| 8【軽】`ObservesUnobserved` の条件が曖昧 | 「項が表す節点（変数の写す形、`Field` の鎖の行き先、measure の引数）が `Unobserved` そのものなら誤り。内に含むだけならよい（`listLength` の引数が `List(Unobserved)` であるのはよい）。Counted の Map・Set の大きさは誤りにしない」と第8.0節に定義し、.10 の手順と試験に写した | signatures.md 第8.0節・第8.1節、units.md の .10 | — |
| 9【軽】.24 の多相関数の関数値の試験 | `boundedBy[T]` の中で `Refinement.check` を関数値として局所に束縛する変種、高階の関数へ渡す変種、`xs: List[T]` を捕えて検査を行う閉包を返して後で呼ぶ変種の試験 `refinement_check_polymorphic_function_value` を .24 に足し、.25 の照合に含めた | units-de.md の .24・.25 | — |
| 10【情報】 | 確かめて問題の無かった点。処置なし | — | — |
| 設計者の回答 | J-R30-10 は案 A（2026-11-17）。第9.0節と J-R30-10 に記録した。.05b の依存に回答を書いた | detail.md 第1.1節・第9.0節・J-R30-10、units.md の .05b | — |

### 件数の変化（再開4）

| 項目 | 再開3 | 再開4 |
|---|---:|---:|
| 単位 | 36 | 36 |
| 単位の見込みの和 | 40時間〜58時間 | 41時間45分〜60時間（済みの .01〜.04a を除く残りは 36時間45分〜53時間） |
| 計（群と段末の処置を含む） | 48時間〜78時間 | 49時間45分〜80時間（中心 約65時間） |
| 新規の Rust の署名 | 73 | 75（`KeyView`、IR の `Program::issuer_effects`） |
| 変更の Rust の署名 | 17 | 18（IR の `Program`） |

## 処置の確認（再開4）の軽の所見の扱い（取りまとめ、2026-11-17）

Claude の独立レビューの処置の確認（[RV-R30-plan-claude](RV-R30-plan-claude.md) の末尾）は可で、新しい所見は軽3・情報1だった。軽の3件は、計画の文を直さず、該当の単位の依頼文の補足に写して実装の中で直す（レビュー担当の勧めのとおり）。

| 所見 | 扱い |
|---|---|
| 新1 `KeyView::Counted` の条件に `Opaque` を含めている | R30.10・.10a の依頼文の補足で、条件を `Unobserved` だけにし、`Opaque` は `None` の slot のまま（大きさは Lean と同じく評価できない）とするよう指示する |
| 新2 根の `Unobserved` が篩付きの型（`T := Pos`）で具体化される場合の根拠 | R30.10a・.24 の依頼文の補足で、根拠（値が型を持つので内側の述語が真であること、表層の述語の閉じた評価が常に評価できること、Lean の `refineNorm` の確かめ）を results.md に書かせ、.24 に `T := Pos` の行を足させる |
| 新3 .10a の (0) の条件の確かめが読みだけ | R30.10a の依頼文の補足で、尺度だけが違う Decimal の鍵と、それを入れ子に含む鍵の行を `counted_keys_match_lean_size` に足し、実行で確かめさせる |
