# R40-L.13c: 全値のメソッド・外部呼び出し

2026-11-19。J-R40-22 の案 B に従う。メソッド・外部の全値の呼び出しを実入口まで接続し、既定 build と A-L を終えた。

## 前提と範囲

- B_WORK は `864360fe7ff5007778c2be862dba01f65e48e5eb`、作業場所は `<repo>`、ブランチは `m014/r40-lean` である。開始時の差分は空であった。
- 先に L.13a・L.13b の結果、units-lean.md の共通段落と L.13c、judgments.md の設計者の回答、detail.md、signatures.md の関係する欄を読んだ。私用の AGENTS.md はこの作業木に存在しなかった。
- 改造の既存の勧告照合を引き継ぐ。依存・ツールチェーンは変更しない。
- 依頼の「formal/.lake はまだ無い」と異なり、開始時点で生成物が存在した。最初の既定 build は増分で成功した。依頼の目的・範囲と units-lean.md の L.13c に食い違いはない。
- git の書き込み操作・Rust の変更・交換の入口の変更は行わない。全比較は R50、混在する値／非値の引数は L.13d に残す。

## 規則・脱糖・検査器

`callValues?` は、直接の頭があり全引数の `Expr.valueOf?` が成功する場合に、ソース順の実値列を返す。抽出の成功範囲自体は変更しない。`desugarCall_head_values` は全値の脱糖が、同じ頭と並べ替えた実値の適用に一致することを示す。`.app` に特化した既存の `desugarCall_values` は保つ。抽出の補助 `callValues_eq_some` は、成功時の頭が `.app` であるという旧結論を、一般の直接の頭の存在と値列の抽出の一致へ変更した。これは今回広げる脱糖の補助の言明であり、主な定理の言明ではない。

メソッドの閉じた型保存は `CallHeadTy.glue`、開いた型保存は `glue_core` を束縛数0で使う。`ValsTel` は元の Γ・Φ で検査し、辞書の前置・宣言順の引数配置・結果の部分型・効果の被覆・注釈を保つ。閉じた `RangesFit` と開いた同じ `ks` の全 `Instance` の条件を省略しない。

外部には閉じた／開いた `E_CallExternalValues` と専用の案内を置く。宣言の照合、許容条件、範囲の条件、値数と位置数、`CallOk` を確認し、元の実値で外部の依存列を具体化する。閉じた型保存は既存の `C_External`、開いた型保存は既存の外部の glue へ接続する。両検査器の健全性から専用の規則へ接続する。旧 `E_CallExternal` は `callValues? = none` を要求し、旧案内で全値の構文を別の核のコードとして受理しない。

両推論器は元の文脈で `valTelInfo` を呼び、全値の外部には専用の案内を選ぶ。失敗した値の抽出・含意・外部の許容条件を成功へ置換しない。名前付き引数はソース順に抽出し、`recordFields` の宣言順で具体化する。`DictEv.toValList ds` はその前へ置く。

## 完了条件の記録

コマンド中の `<lake-locked>` と `<locks>` は依頼で指定された包みと共通のロックを表す。Lean の作業場所は `<repo>/formal`、単一ファイルには `-M 12288` を付ける。

| 項目 | コマンド | 結果 |
|---|---|---|
| 開始版の既定 build | `LAKE_LOCK_DIR=<locks> <lake-locked> codex build` | 終了0。`Build completed successfully (2549 jobs).`、`[lake-locked] wait=0s run=1s rc=0`。本単位の変更の検査ではない |
| 脱糖の局所検査 | `LAKE_LOCK_DIR=<locks> <lake-locked> codex env lean -M 12288 Benitoite/Release/Refinement/Surface/Desugar.lean` | 終了0。`[lake-locked] wait=0s run=3s rc=0`。 [記録](desugar-check-02.log) |
| 閉じた型保存 | 同じ包みの `env lean -M 12288 Benitoite/Release/Refinement/Surface/Property1.lean` | 終了0。`[lake-locked] wait=0s run=11s rc=0`。 [記録](closed-values-check.log) |
| 開いた型保存 | 同じ包みの `env lean -M 12288 Benitoite/Release/Refinement/Surface/OpenSurfaceCallExpr.lean` | 終了0。`[lake-locked] wait=752s run=1s rc=0`。 [記録](open-values-check.log) |
| 閉じた検査器の健全性 | 同じ包みの `env lean -M 12288 Benitoite/Release/Refinement/Surface/CheckExprCallSound.lean` | 終了0。`[lake-locked] wait=111s run=2s rc=0`。 [記録](closed-checker-sound.log) |
| 開いた検査器の健全性 | 同じ包みの `env lean -M 12288 Benitoite/Release/Refinement/Surface/CheckOpenExprCallSound.lean` | 終了0。`[lake-locked] wait=0s run=1s rc=0`。 [記録](open-checker-sound.log) |
| 既存の辞書・メソッドの導出の移行 | 同じ包みの `env lean -M 12288 Benitoite/Release/Refinement/Surface/Monad2Examples.lean` | 終了0。`[lake-locked] wait=226s run=2s rc=0`。 [記録](monad-migration-check.log)。`MethodRangeExamples` も既定 build で成功 |
| 代表の実入口24行 | 同じ包みの `env lean -M 12288 Benitoite/Release/Refinement/Surface/ValueCallEntryExamples.lean` | 終了0。`[lake-locked] wait=85s run=1s rc=0`。 [記録](entry-check.log)。24個の `#guard` が成功し、既定の import にも含む |
| 最終の既定 build | `LAKE_LOCK_DIR=<locks> python3 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.13c/measure-build.py <lake-locked> codex build`。台本は `/usr/bin/time -l` で指定の包みを包む | **lake 自身は終了0**。`Build completed successfully (2550 jobs).`、`[lake-locked] wait=0s run=6s rc=0`。計測コマンド全体は後述の sandbox の制約で終了1。 [build](build.log)、[計測出力](build-time.log)、[数値](build-metrics.json) |
| A-L | `LAKE_LOCK_DIR=<locks> <lake-locked> codex env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.13c/axioms.lean` | 終了0。`A-L PASS: 29 modules, 5927 declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]`、`[lake-locked] wait=0s run=2s rc=0`。 [台本](axioms.lean)、[記録](axioms.log) |
| 主な言明・核の規則・既存の導出の言明の照合 | リポジトリの根で `python3 docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.13c/statements.py` | 終了0。7ファイル全体、既存の12の定理の言明が B_WORK と一致。`PASS: main statements, core typing rules, desugar_typed, checkProgramAccepted_sound`。 [台本](statements.py)、[記録](statements.log) |
| 差分・記録の点検 | `git diff --check` と、相対リンク・UTF-8/LF・絶対パス・Rust の危険な形の差分の確認 | 終了0。 [記録](audit-summary.log) |

局所の例は `ValueCallEntryExamples.lean` にまとめ、同じ `CheckAccept.checkProgramAccepted` を呼ぶ。24行の受理・拒否は単一ファイルと既定 build の双方で確認した。各行の規則名はコメントにある。標準の宣言・組込みの行・公開名の参照先は今回変更しないため、群Lの四条件のうち表の参照先・署名・応答の接続は既存のものを使い、既定 build で維持を確認した。実入口の形の変更は、推論の案内から独立した検査・表層の判断・核の型保存まで接続した。

最終の外側の所要は **5.272215秒**、最大常駐量は **2,554,789,888 bytes（2.379 GiB、Darwin）** である。依存先を作り直した後の増分 build であり、全モジュールの再コンパイルの所要・最大常駐量ではない。最大常駐量は [measure-build.py](measure-build.py) が新しい Python プロセスの `getrusage(RUSAGE_CHILDREN).ru_maxrss` から取得した値である。

指定の `/usr/bin/time -l` は real・user・sys の時間を出力した後、`time: sysctl kern.clockrate: Operation not permitted` で終了1になり、最大常駐量を表示できなかった。これは計測の sandbox の制約であり、lake の終了0とは分ける。台本はこの終了1を隠さず、数値の JSON に `time_command_exit: 1` を残す。`/usr/bin/time` 自身の real は5.26秒、ロック待ちは0秒であった。

初回の局所検査は別の作業木の全体 build を待ち、`wait=1201s run=2s rc=1` だった。40分を超えたコマンドは無い。最初の全体 build に生成物が既にあったことと、この共有ロック待ち、time の資源量表示の制約が、依頼時の見込みからの差である。

途中の失敗と処置は次の通りである。全て修正後の局所検査と最終の既定 build で確認した。

| 記録 | 失敗と修正 |
|---|---|
| [脱糖の最初の検査](desugar-check.log)、[接続1](connection-build-01.log) | 恒等写像の表記の違いが残った。定義上の等号を明示して閉じた |
| [接続2](connection-build-02.log) | 0束縛の辞書列と頭の恒等改名の簡約が不足した。`(fun x => x + 0) = id` を明示し、元の値列の証明を渡した |
| [接続3](connection-build-03.log) | 新しい外部の健全性の補助で、効果の被覆の Γ・Φ を推論できなかった。引数を明示した |
| [接続4](connection-build-04.log) | 既存の Monad2 の証明の並べ替え後の書式と補題が一致しなかった。元の値列を `change` で明示した。新しい例の効果の空列は `Eff.empty` と明示した。コンパイラの回復による `sorry` の表示を成功として扱わず、全例を再検査した |

既存の警告（未使用の変数・simp の引数など）は残る。テストの削除・除外・拒否の行の削減・期待の弱化は行っていない。深さや巨大な具体値に依存する試験は追加せず、新しい24行の単一ファイル検査は包みの計測で1秒だった。

## R40.39 と共有する入力

全入力の宣言と Expr は [ValueCallEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ValueCallEntryExamples.lean) にある。以下の期待は規則を読んで定めたものであり、24行の実入口の検査で全て一致した。局所番号は0が最後の引数である。

| 代表 | 同じ入力の識別 | 規則から定める期待 |
|---|---|---|
| 名前付き引数 | `ordered(flag: Boolean, value: Unit)` に対し、ソース順の値は `[Unit, true]`、ラベルは `[value, flag]`、位置は `[1,0]` | 受理。位置 `[0,1]` と重複 `[1,1]` は拒否 |
| メソッドの閉じた範囲 | `methodMaterials [] (.fixed .top) [.fixed .top]`。`Paths[Unit]` の辞書は local 1、path は local 0 | 受理。範囲引数 `[]` は拒否 |
| メソッドの開いた範囲 | `methodMaterials [.path] (.rvar 0) [.rvar 0]` | 受理。呼出し元は `[.host]`、path 引数の型は固定 Top、選ぶ範囲は `.rvar 0` とすると種類違いで拒否 |
| 関数の範囲 | `rangeFunction` の同じ閉じた／開いた入力 | メソッドと同じ受理・拒否 |
| 依存する外部引数 | `same(x: Integer, y: Integer{self = x}) -> Unit`。呼出し元の引数は `[other, x]`。`.call (.externalName ⟨0⟩ []) [some "y",some "x"] [1,0] (.cons (.local 0) (.cons (.local 0) .nil))` | 受理。ソース順の最初の値（y）を local 1 に替えると拒否。呼出し元の範囲列が空でも `[.path]` でも同じ |
| 辞書付き関数 | `identity[T: Marker](value: T) -> T` に対し、`funDicts "identity" [Unit] [] [.local 1] ["value"] [Unit]` を頭にして local 0 を渡す | 受理。辞書を local 0（Unit）に替えると拒否 |
| 辞書付き操作 | 宣言順の `[dictionary: Marker[T], value: T]` を持つ `fetch` に、`opDicts` で辞書 local 1 を前置し、公開引数 local 0 を渡す。Source 効果を宣言 | 受理。辞書を local 0 に替えると拒否 |
| 旧経路の形 | `Unit |> identity`、穴一つの `identity` の部分適用、括弧付きの頭 `(identity)(Unit)`、既存の二重操作節の resume | 現行の規則で受理。間接の頭へ Boolean を渡すと拒否 |

## 試験の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 元の実値によるメソッド・外部の依存列の具体化、名前付き引数の宣言順、辞書の前置、範囲の適格性を実入口で守る。対象の外の部分適用・パイプ・resume・間接呼び出しも現在の判断を確認する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 再束縛した変数による具体化へ戻る、ソース順のまま渡す、辞書の位置を公開引数と混同する、範囲の個数・種類や外部の篩の義務を省く変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存のメソッド・操作の例には頭の検査と定義単位の検査があるが、今回の形を全プログラムの受理まで確認する行が不足していた。既存の材料を共有し、例の準備・実入口を共通化する。核の同じ適用を重ねて試験しない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。通常の宣言の材料と推論・独立した案内の再検査・全プログラムの受理を使う。本番の試験専用 API は追加しない。

## 公理・言明の監査

`statements.py` は主な言明を含む6ファイルと外部の条件の1ファイルの全内容、および表層の型保存・スコープ・健全性・既存の導出を含む12の定理の言明を B_WORK と照合し、一致を確認した。主な定理の前提・結論、核の規則、外部の信頼条件を変更していない。A-L は変更29モジュールの全5,927宣言を検査し、許す公理が `propext`・`Classical.choice`・`Quot.sound` に収まることを確認した。公理・信頼条件を追加せず、`sorryAx` も最終の依存に無い。

Rust の指定の危険な形の差分抽出は0行である。Rust は変更していない。全比較・Rust の検査・`scripts/check.sh` は依頼に従って未実施である。

## 変更したファイル

次の表は B_WORK からの変更である。表外の追随は、依頼の補足に従い、主な言明・公理・信頼条件を変えずに既存の結論を保つものに限る。

| ファイル | 理由 |
|---|---|
| [01-12-core-calculus.md](../../../../../docs/design/01-spec/01-12-core-calculus.md) | 変更した規則・脱糖の写しを同じ変更で反映。 |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | 代表の実入口を既定の import へ含める。 |
| [CheckExprCallSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckExprCallSound.lean) | 閉じた外部の検査の健全性。 |
| [CheckGuide.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckGuide.lean) | 専用の外部の案内。 |
| [CheckInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean) | 閉じた推論で外部の新しい案内を選ぶ。 |
| [CheckNoRangeClauses.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckNoRangeClauses.lean) | 閉じた検査で外部の実値と旧分岐の条件を確認。 |
| [CheckOpen.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpen.lean) | 開いた検査で外部の実値と旧分岐の条件を確認。 |
| [CheckOpenExprCallSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenExprCallSound.lean) | 開いた外部の検査の健全性。 |
| [CheckOpenInfer.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenInfer.lean) | 開いた推論で外部の新しい案内を選ぶ。 |
| [CheckOpenSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenSound.lean) | 開いた健全性の案内の場合分け。 |
| [CheckSound.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSound.lean) | 閉じた健全性の案内の場合分け。 |
| [Desugar.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Desugar.lean) | 頭の全値の判定と脱糖の等式。 |
| [MethodRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean) | 同じメソッドの導出を元の値の規則へ移行。 |
| [Monad2Examples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Monad2Examples.lean) | 上位辞書を読む同じメソッドの導出を元の値の規則へ移行。 |
| [OpenSurface.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean) | 開いた外部の新規則と再構成。 |
| [OpenSurfaceCallExpr.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceCallExpr.lean) | 全値の開いた頭を0束縛の glue_core へ接続。 |
| [OpenSurfaceExternal.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceExternal.lean) | 開いた外部の型保存と旧分岐の条件。 |
| [OpenSurfaceProperty1.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceProperty1.lean) | 新規則の型保存の帰納法。 |
| [OpenSurfaceScoped.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenSurfaceScoped.lean) | 同じ開いたスコープの結論を、新しい頭と外部の場合でも証明。 |
| [PredicateProjectSource.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateProjectSource.lean) | 新規則の不可能な形を既存の結論を保って場合分け。 |
| [PredicateSimulationCongruence.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationCongruence.lean) | 頭の一般化に追随し、脱糖の同じ対応を保つ。 |
| [PredicateSimulationIdentification.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationIdentification.lean) | 一般化した値列の抽出の補題の読み手を更新。 |
| [PredicateSimulationOpenPipeSafety.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationOpenPipeSafety.lean) | 新規則の開いた安全性の帰納法への追随。 |
| [PredicateSimulationPipeSafety.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationPipeSafety.lean) | 新規則の安全性と一般化した値列の抽出への追随。 |
| [PredicateSimulationScalarSource.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationScalarSource.lean) | 一般化した値列の抽出の補題の読み手を更新。 |
| [PredicateSimulationTyping.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationTyping.lean) | 新規則の不可能な形を既存の結論を保って場合分け。 |
| [Property1.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Property1.lean) | メソッドを0束縛の glue、外部を C_External へ接続。 |
| [RangeFunctionExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/RangeFunctionExamples.lean) | 一般化した抽出の補題の読み手への追随。 |
| [Rules.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Rules.lean) | 外部の新規則と旧分岐の排他条件。 |
| [ScopedProof.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ScopedProof.lean) | 同じスコープの結論を、新しい頭と外部の場合でも証明。 |
| [ValueCallEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ValueCallEntryExamples.lean) | 実入口の代表の受理・拒否と旧経路の対象境界。 |

このディレクトリには、結果・A-L・言明の照合の台本と実行の記録を置く。

## 申し送り

- 本単位の実装・局所検査・既定 build・A-L・言明の監査を終えた。独立レビューと取り込みの受け入れは取りまとめへ渡す。
- L.13d は値と非値の混在の計画・評価順・一回性・文脈の証明と両推論器／検査器を接続する。
- Rust R40.39 は、本単位の実入口と同じ入力・引数の位置・辞書・範囲を確認する。全比較は R50 に残る。

控えは指定先の `checkpoints/R40-L.13c-01.patch`〜`R40-L.13c-04.patch` に置いた。新規の例は後半の控えへ `/dev/null` との差分を加えた。検査の根拠はこのディレクトリの台本・入力・記録に置き、外の控えを根拠として引用しない。
