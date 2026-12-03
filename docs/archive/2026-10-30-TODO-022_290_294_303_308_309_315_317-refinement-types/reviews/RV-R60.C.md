# RV-R60.C R60 の群 C（検査報告）の独立レビュー

2026-11-27。対象は統合の枝 `m014/r60-int` の `71a6fec24183f41fa9c1667b340251ab49698f15` のうち、群 C の四つの取り込み（R60.13 `fde951da6`、R60.14 `a0ea3c98b`、R60.15 `29bf173b9`、R60.16 `2455ec4dc`）の差分 `git diff <merge>^1 <merge>` である。計画の正は [r60/detail.md](../r60/detail.md)（第3.2節、第4節、J-R60-1・J-R60-4、第6節、第10節）・[units.md](../r60/units.md)（R60.13〜.16 の行）・[signatures.md](../r60/signatures.md)（第2.2〜2.5節、第3節）・[checks.md](../r60/checks.md)・[obligations.md](../r60/obligations.md)、各単位と集約の記録は [r60.13](../r60/r60.13/results.md)・[r60.14](../r60/r60.14/results.md)・[r60.15](../r60/r60.15/results.md)・[r60.16](../r60/r60.16/results.md)・[r60/results.md](../r60/results.md) である。レビューアは Claude（群のレビュー、J-R60-8）。リポジトリのコードは変えていない。

所見は重 0・中 1・軽 6・情報 7。

## 結論

- 受理と拒否: 変化を見つけていない。R60.15 の篩の判定の経路の変更（`check_outcome_recorded`・`chosen_route`・`combine_routes`・`finish_refine_obligations`）は、判定の値を変えず、葉の会計を判定と並べて返すだけであることをコードで確かめた（「確かめたこと」の 1）。R60.15 の前後の処理系に同じ `.bnt` 1,216 本（篩の入力 91 本を含む）を通し、終了状態と（符号・重さ・主位置）の列の差は 0 本だった（「確かめたこと」の 2）。
- 報告の形: J-R60-1・J-R60-4 の決定と signatures.md 第2.2〜2.5節に合う。`schemaVersion`（check 1、test 1・2）、`--version=json` の `formats`、絶対の範囲の `bounds`・`expanded`・`aggregateEffects` の値、`--allow-effects` の名前だけの照合（E0512）は変わっていない。計画からのずれ四件のうち、`proof_steps_value` の署名と `test --check` の `limits` の既定値は妥当である（情報 3・4）。`bounds` のまとめは 06-01 の文の改めが要る（軽-4）。`written` の解読した値は、ずれの理由に挙げた「署名を変える必要」が当たらないので、元の字句にするか 06-01 に書くかを決め直す（軽-5）。
- 観測: `CheckObservation` は `run` と同じ `run::run_input` を、check の入口ごとに一度だけ呼ぶ。観測できない起点は `notRegistered`・`unavailable` で示し、cwd で代用していない。`proofSteps` は打ち切った葉を `proved` に数えない。ただし、型検査まで進まなかった検査にも件数 0 の集計を示す（中-1）。`usage.limit` と `limit.value` の一致は `Proved` の葉でしか確かめていない（軽-2）。
- 四経路の終了 3: 共有の `function_contract` を直して全て解消し、経路ごとの回避は無い。HEAD 相当の処理系で 1,216 本の `check --report=json` と `test --check --report=json` に `internalError` は 0 件だった。ただし R60.14 が報告だけが読む原子の組み立てを共有の関数に入れたので、四経路に新しい内部エラーの経路ができた（軽-3。再現はしていない）。
- 実装の規約: 群 C の非試験の行に `unwrap`・`expect`・`panic!`・`#[allow]`・数値の `as` は無い。コメントに作業の ID と義務の番号は無い。コメントが引く設計書の節は全て見出しとして存在する。新しい英語の文は内部エラーの説明だけで、文言の表の対象外である。新しい公開の関数と型は `///` を持つ。
- 義務: 群 C の行は R60 の部分をおおむね満たす。O025 の量の欄と O161 の分類は、報告の試験が値を固定していない（軽-1）。O122 の群 C の short が未記録である（軽-6）。

## 所見

### 中

**中-1 型検査まで進まなかった検査でも、`proofSteps` が件数 0 の集計を示す（再現した）**

- 場所: `crates/benitoite/src/pipeline.rs` 186・199・350 行（`CheckResult.proof_steps` の既定値）と 382 行（型検査の後だけ `summarize` で上書き）、`crates/benitoite/src/cli/check_report.rs` 472 行（`value` が既定値のまま描く）、`crates/benitoite/src/cli/tools/test_runner/check_report.rs` 304 行（着手した入口は既定値のまま描く）。
- 問題: 構文や名前解決の誤りで型検査に進まなかった検査、入口の準備に失敗した検査でも、報告は `conditions` が全て 0、`maxUsed: 0`、`measures` が全て 0 の `proofSteps` を示す。受け手は「篩の条件が無かった」と「数えていない」を区別できない。R60.16 は着手しなかった test の入口を同じ理由（「件数 0 の集計で補うと『条件が無い』と読める」）で null にしたが、着手して型検査の前で止まった入口と main の報告は件数 0 のままで、同じ報告の中で扱いが分かれる。区間解析の欄は同じ場合に `coverage: "none"` で未解析を示すが、`proofSteps` にはそれに当たる印が無い。
- 再現（mpgz690edgew、R60.16 の処理系 `be39d6eb` の `check --report=json`）: 入力 `function main() -> Unit\n  bind x <- \nend function\n`（構文の誤り）で、`status: checkError`、`proofSteps.conditions` は `{"total": 0, "proved": 0, …}`、同じ Target の `intervalAnalysis.coverage` は `"none"` だった。
- 修正案: `CheckResult.proof_steps` を `Option<ProofStepsSummary>` にして型検査の後だけ `Some` にし、`None` は null で描く（R60.16 の未着手の入口と同じ表し方）。区間解析に揃えるなら、`proofSteps` に `coverage`（型検査を最後まで行ったか）を足す。どちらでも、06-01 に「型検査まで進まなかった検査の `proofSteps`」の表し方を書く（.22）。試験は `limit_reports` に構文の誤りの行を足す。

### 軽

**軽-1 報告の試験が、量の 5 欄の値と、`refuted`・`unproved` の分類と、捨てた試行・採らなかった経路の除外を捕まえない**

- 場所: `crates/benitoite/tests/cli_process/limit_reports.rs` 32 行（`conditions` が `refuted`・`unproved` を常に 0 で組み立てる）と 41 行（`assert_measures` は単位と `maxPerQuery <= total` だけを見る）、`crates/benitoite/src/pipeline/proof_steps.rs` 268 行（`leaf_records_follow_the_verdict_and_carry_the_limit_their_meter_used`）。
- 問題: (1) 量の 5 欄の取り違え（`certificate_nodes` を `appendedFacts` に描くなど）や、`MeasureSummary::add` の累計と最大の取り違えは、全ての試験を通る（O025 の証拠が値を固定していない）。(2) 試験の入力に `Refuted`・`Unproved` の葉が無く、`Decision::Refuted` を `Unproved` に写す誤りを捕まえない。(3) lib の試験の関門は「捨てた試行やもう一方の経路の葉を数える退行」を守るとするが、入力の義務は最初の試行と最初の経路で受理されるので、試行のやり直しも型の経路も通らない。拒否した義務の中の `Proved` の葉（R60.15 第1節が `usage` から作れない理由に挙げた件数）も試験に無い。
- 根拠: 読めば確定する。振る舞いそのものは探りで確かめた（「確かめたこと」の 4。`refinement-e0474-known-facts-limit` は `proved: 2, refuted: 1`、`-unproved-*` は `unproved: 1`、`-literal-display` は `refuted: 1, unproved: 5`）。
- 修正案: `check_report.rs` に、欄ごとに違う値を入れた `ProofStepsSummary` を `proof_steps_value` に通して各欄を照らす lib の試験を足す。`proof_steps.rs` の lib の試験で、`summarize` の `measures.total`・`max_per_query`・`max_used` が `refine_leaves` の和・最大と一致することを確かめる。`limit_reports` の表に `refinement-e0474-counterexample-show`・`-unproved-goal`・`-known-facts-limit` と同じ入力の行を足す。試行のやり直しを通る入力（絞った文脈で決まらず全節で受理される義務）を lib の試験に足し、葉の件数が受理の `usage` の長さと一致することを確かめる。

**軽-2 `usage.limit` と `limit.value` の一致を、`Proved` の葉でしか確かめていない**

- 場所: `crates/benitoite/src/pipeline/proof_steps.rs` 268 行の試験。
- 問題: R20-a-fix の所見 9 の食い違いが起きうるのは、計上器が上限まで使った打ち切りの葉である。試験の入力（`shift`・`annotated`）は全て `Proved` で、打ち切りの葉の会計を通らない。
- 修正案: 同じ lib の試験に `limit_reports.rs` の `STEPS`（関数の 1000 と既定の 100000 で打ち切る入力）を足し、`StepsExceeded` の葉でも `usage.limit == limit.value` と `usage.used == usage.limit` を確かめる。

**軽-3 報告だけが読む原子の組み立てを共有の `function_contract` に入れ、四経路に新しい内部エラーの経路を足した**

- 場所: `crates/benitoite/src/cli/inspection.rs` 246 行（`function_contract` が `contract_atom` を呼ぶ）と 326 行（出どころの無い原子を `declared atom without origin in checked entry contract` の内部エラーにする）。
- 問題: R60.14 の記録のとおり `FunctionContract.atoms` を読むのは check の報告だけだが、`run --allow-effects`・`test --allow-effects`・doc の例の準備も同じ関数で原子と字面を組み立てる。型表と `effective_effects.origins` が食い違う入力があれば、R60.13 が直した四経路がまた終了 3 になる。今の型検査では、トップレベルの関数は必ず `signature_with_file` を通り、型表の原子は出どころの和である（`typeck/decls.rs` 2795〜2826 行）ので、起きる入力は見つけていない。
- 根拠: 読めば確定する経路の追加。再現はしていない（1,216 本の check と test の報告で内部エラー 0 件）。
- 修正案: 原子の組み立てを `contract_atoms(checked, binding)` のような別の関数に分け、`contracts_value` を作る報告の経路だけが呼ぶ。`FunctionContract` は名前と `bounds` だけを持つ形に戻す。分けない場合は、照合の経路が原子の誤りで止まらないことを試験に入れる。

**軽-4 `bounds` で `all` に写した後の原子をまとめるのは、06-01 の今の文に反する（再現した）**

- 場所: `crates/benitoite/src/cli/inspection.rs` 75〜91 行（`EffectSummary::value` と `reported_scope`）。06-01 の 334 行（「`bounds` には構造上異なる原子をそれぞれ残す。ある原子が別の原子を覆っていても省かない」）と 390 行。
- 問題: ファイル単位の `uses File.Read` と、関数の `File.Read["data/**"]`・`File.Read["{cwd}/data/**"]`・`File.Read["data/x"]` を持つ main の `bounds` は `[{"name":"File.Read","scope":{"kind":"all"}}]` の一つになり、`contracts.atoms` は四つになる（mpgz690edgew で確かめた）。宣言の Top と起点付きの原子は R60.13 の前なら別の原子だったので、06-01 の「覆っていても省かない」の例に当たる。情報は `contracts` に残るので、受け手が誤った上限を読むことはない。
- 修正案: まとめる形を保つ（同じ `{"name","scope"}` の行を並べても受け手に新しい情報が無い）。.22 で 06-01 の 334 行と 390 行に「原子の異同は報告の形へ写した後で判定し、起点付きと secrets は Top と同じ原子になる。`bounds` の行の数は `contracts.atoms` の数より少なくなりうる」を足す。群 C の締めで決めると集約の results.md に書いてあるので、その判断として記録する。

**軽-5 `written` を解読した値で作った理由が当たらない（再現した）**

- 場所: `crates/benitoite/src/cli/inspection.rs` 374 行（`written_scope`）、[r60.14](../r60/r60.14/results.md) 第3節の一つ目。
- 問題: units.md と signatures.md 第2.2節は `written` を「ソースに書いた範囲引数の字面」とする。R60.14 は解読した値から作り、元の字句を切り出すには `function_contract` などの 6 か所の呼び手の引数を変える必要があるとした。しかし AST の各要素は元の位置 `ScopeArg.span` を持ち（`syntax/ast.rs` 455〜471 行）、`contracts_value` は既にソースの表 `SourceTable` を受け取っている。`ContractAtom` に要素の位置を持たせれば、呼び手の引数を変えずに `contracts_value` で切り出せる。入力 `File.Read["\u{64}ata/x"]` の `written` は `"data/x"` になり、`scope` と同じ情報を重ねて示す一方で、利用者がソースで探す字句と一致しない。
- 修正案: 要素の位置の区間を `ContractAtom` に持たせ、`contracts_value` でソースから切り出す（引用符の内側か、引用符を含む字句かを 06-01 に書く）。解読した値のままにするなら、signatures.md 第2.2節と 06-01 の欄の定めを「解読した要素の値」に改め、名前も含めて設計者の了承を得る。

**軽-6 群 C の取り込みの後の short（O122）が未記録**

- 場所: [r60/results.md](../r60/results.md)（群 C の各取り込みの節）、[checks.md](../r60/checks.md) 第1節、[obligations.md](../r60/obligations.md) の O122 の行。
- 問題: R60.15 は型検査の判定の経路に葉の会計の `Vec` を足し、全てのコマンドの検査（`run`・`test` を含む）の後に `summarize` を走らせる。製品の変更なので、checks.md の「群 A〜D の後」の short が要る。群 A の short は記録されたが、群 C の分は無い。
- 修正案: 群 C の締めに、`3c0d927c6`（または群 A の short の後版 `826a10bf1`）と群 C の最後の取り込みの版で、群 A と同じ機械・手順の short を走らせて results.md に置く。

### 情報

1. **受理と拒否**: 「確かめたこと」の 1・2 のとおり、変化は無い。R60.15 の work は `--test golden` を含まないが、R60.17 の work（基準 `682875516`。R60.13〜.15 を含む）が `--test golden` を通している。R60.16 は型検査に触れない。
2. **問い合わせを持たない E0474 は `conditions` に数えない**: `refinement-e0474-slot-inner` は E0474 で拒否されるが `conditions.total` は 0、`refinement-e0474-absent-local` と `-slot-contravariant` は E0474 が二件で `refuted` が一件だった。スロットの関係と見えない局所による拒否は問い合わせを作らないので、「葉の問い合わせ一つを一件」の定めどおりである。06-01 に「E0474 の件数と `refuted`・`unproved` の和は一致しない」と書く（.22）。
3. **`proof_steps_value` の署名と集計の置き場所**: 関数の位置を描くための `SourceTable` と `Result` の追加、誤りのある検査でも残すための `CheckResult.proof_steps` は妥当である。signatures.md 第3節の二行（`proof_steps_value`、`CheckedProgram.proof_steps`）は実装に合わせて改めるか、ずれとして results.md に残す。
4. **`test --check` の `limits` を既定値にした件**: `cli/tools/args.rs` 286〜296 行が `test --check` での `--max-call-stack` と wasm のオプションを使い方の誤りにすること、test の実行の既定値（`test_runner/mod.rs` 176 行）が check と同じ `DEFAULT_MAX_CALL_STACK` であることを確かめた。妥当である。test の報告は `proofSteps`・`limits` を Target だけに置き、報告全体には置かない。06-01 の 388 行は区間解析を報告全体と各 Target に置くので、違いを .22 で書く。
5. **O110 の報告の側**: 入口のディレクトリで check したとき、`{root}/data/**` と `{cwd}/data/**` は同じ観測値を持つが、`contracts` では起点の違う二つの原子に残る（探りで確かめた）。`bounds` では一つの `all` になる（軽-4）。試験は無いが、範囲の式を構造のまま持つので崩れにくい。
6. **.22 への申し送りの補い**: R60.15 が足したコメント（`typeck/context.rs` 3726 行付近、`typeck/refine_check.rs` の `LeafRecord`・`check_outcome_recorded`）は 02-05「判定の上限と steps の計上」を引くが、その節はまだ葉の会計を書いていない。units.md の R60.22 の行は 02-05 を E0519 の記述にしか挙げていないので、R60.15 の申し送りの「02-05 に葉の会計を書く」を .22 の起動のときに依頼文へ写す。R60.14 の `unavailable` と、R60.16 の「着手しなかった入口は null」も同じく写す。
7. **群 C を合わせた work と読者**: 群 C の四単位を合わせた版の作業末の検査は、集約の results.md にまだ無い（R60.13 までの合わせた検査だけがある）。`desugar_export` は R60.14 以降に走っていないが、検査報告を読む統合テストは `cli_process` と `test_command` だけで（`git grep "report=json" crates/benitoite/tests`）、`formal/tests/test_range_sources.py` は `effects` の欄と `complete`・`diagnostics` だけを読む。足した任意の欄で結果は変わらない。

## 確かめたこと

1. **篩の判定の経路のコードの読み**: `typeck/refine_check.rs` の `check_outcome_inner` は、値の項の経路が受理なら型の経路を走らせずに返す点も含め、以前と同じ順で同じ関数を呼ぶ。`recorded` は判定の結果を変えずに返す。`chosen_route`（968 行）の表は旧の `combine_routes` の腕と同じ順・同じ条件で、新しい `combine_routes`（989 行）は `Route::Value` のときだけ値の項の経路の判定を返す（`Route::Value` は値の項の経路が `Some` の腕だけが返す）。`finish_refine_obligations`（`typeck/context.rs` 3726〜3800 行）は、判定を置き換える三か所（絞った文脈、全節、篩の事実を除いた文脈の受理）で葉の会計を同時に置き換え、判定の置き換えの条件は変えていない。自明な流れの判定と `debug_assert_eq!` は以前のままである。
2. **受理と拒否の比較**: mpgz690edgew の `~/src/benitoite-m014/rvc/` に、R60.12 の作業木の処理系（`9dae25e71` に R60.12 を足した版。R60.15 を含まない）、R60.15 の作業木の処理系（`9dae25e71` に R60.15 を足した版）、R60.16 の作業木の処理系（`be39d6eb`）を写した。R60.12 は E0519 の文言だけを変え、符号・主位置・終了状態を変えない単位である。R60.15 の版の `crates/benitoite/{testdata,tests,examples}` と `docs/reference` の全ての `.bnt` 1,216 本（篩の入力 91 本）を、前の二つの `check --diagnostics=json` に通し、終了状態と（符号・重さ・主位置の開始と終了の offset）の列を比べた。差は 0 本で、終了 0 が 434 本、終了 2 が 782 本だった。
3. **四経路と新しい内部エラーの経路**: 同じ 1,216 本を R60.16 の処理系の `check --report=json` と `test --check --report=json` に通した。`status` は check が `ok` 434・`checkError` 782、test が `ok` 627・`checkError` 589 で、`internalError` と終了 3 は 0 件だった。R60.13 の試験が四経路の起点ごとの行を持つことも読んで確かめた。
4. **探り**: R60.16 の処理系で、(a) ファイル単位の `uses File.Read` と起点付きの三原子（`data/**`、`{cwd}/data/**`、エスケープを含む `"\u{64}ata/x"`）を持つ main（軽-4・軽-5・情報 5）、(b) 構文の誤りの main（中-1）、(c) `testdata/types/` の `refinement-e0474-*`・`-e0475-*`・`-e0481-*` の 19 本の `proofSteps.conditions` と `maxUsed`（軽-1・情報 2）を確かめた。(c) で `stepsExceeded` の 2 件の入力は `proved` が 0 で `maxUsed` が 100000、表現外の 2 件は `representation` に入った。
5. **観測**: `CheckObservation::observe`（`cli/check_report.rs` 47 行）は `run::run_input` を呼ぶだけで、`run`（`cli/mod.rs` 974 行）と `test` の実行（`test_runner/mod.rs` 1014 行）も同じ関数を呼ぶ。check の報告では `prepare_value` で検査の前に一度、test の報告では入口ごとに検査の前に一度呼び、報告の組み立ては参照だけを受け取る。`observed_value`（92 行）は登録の無い work・tmp・secrets を `notRegistered`、解けなかった起点を `unavailable` とし、別の起点を引かない。
6. **報告の形**: `contracts` は check の `targets[0].main` と test の版 1 の `tests[]` にあり、`aggregateEffects` と版 2 には無い。`proofSteps`・`limits` は check の報告全体と Target、test の版 1 の Target にあり、使い方の誤りの報告と版 2 には無い。`scope.kind` は七種、`origins[].kind` は三種、`LimitSource` の五値は全て名前を持つ。`build_info` と版の欄は群 C の差分に含まれない。
7. **実装の規約**: 群 C の差分の追加の行を、作業の ID・義務の番号・`unwrap`・`expect`・`as`・`#[allow]` で検索し、非試験の行には無かった。試験の中の `as`（`proof_steps.rs` の試験の 2 か所）は試験のビルドだけである。`target_value["proofSteps"] = …` の JSON の添字の代入は、同じファイルの既存の `docExamples` と同じ形である。

## 義務の対応表（群 C の行）

| 義務 | R60 の部分（群 C） | 満たした試験 | 欠け・残り |
|---|---|---|---|
| O025 | `ProofMeasures` の 5 欄を単位・累計・最大で出す | `limit_reports::proof_steps_report_function_limits_and_leaf_outcomes` と `dependency_packages_…` の `assert_measures`、`test_reports::test_check_reports_carry_contracts_and_limits_only_in_version_one` | 欄の値と欄の対応を試験が固定していない（軽-1） |
| O083 | check の観測値と run の固定値を分けて示す（run の表示は R70） | `scoped_reports::entry_contracts_report_declared_atoms_with_origins_and_check_observations`（`observed.at: "check"`、リンクを解いた値）、`test_reports` の入口ごとの観測 | run の値を保証しないことの説明は .22（R60.14 第5節の案） |
| O095 | 依存の範囲の起点は入口のルートディレクトリ、照合は名前だけ | `scoped_reports::dependency_based_contracts_report_from_the_entry_root`（R60.13 で追加、R60.14 で照合を足した）、`based_and_secret_contracts_match_allowed_effects_by_name`（四入口の E0512） | 「名前だけで照合する」ことは報告の欄に現れないので、.22 の 06-01 の文で示す |
| O115 | 宣言の効果・契約の詳細・steps・σ の出どころを、通常・集約・test・doc で分ける | 上の三つの試験と `cli_process.rs` の旧受け手の形の照合（任意の欄を除くと必須欄が同じ）、`test_command.rs` の `check_report_keeps_completed_and_unstarted_targets_on_interrupt` | 型検査まで進まなかった検査の `proofSteps`（中-1） |
| O141 | (1) `contracts` が入口の契約と同じ保持対象・σ の起点を示し、`bounds` が範囲を落とさない | `scoped_reports::declared_bounds_preserve_normal_forms_in_all_report_readers` の 7 行と `entry_contracts_…` の 5 行（期待は欄の定めと入力の字面から独立に組み立てた） | `bounds` のまとめの 06-01 の文（軽-4）。(2) の E0519・W0406 の部分は群 B |
| O146 | 関数ごとの `@proofSteps` を、同じ入力の指定あり・なしで示す | `limit_reports` の `plain`・`annotated` の行 | — |
| O151 | 依存の上限の出どころの値の集合を用意する | `limit_reports::dependency_packages_report_their_conditions_and_function_limits`（`packages[].limit` が入口の写しの `default`）、`step_limit_value` の五値 | `dependencyPackage`・`entryPackage` を作るのは R70 |
| O152 | 報告で steps の使用数・上限・出どころ・版、問い合わせ一つあたり | `limit_reports` の `steps` の行（`maxUsed` が 100000）、`counting: "proof-steps-v1"`、lib の `leaf_records_…`（`usage.limit == limit.value`） | 打ち切りの葉の一致（軽-2） |
| O153 | max-call-stack・wasm の値と出どころ、check の `commandLine` | `limit_reports::limits_report_command_line_values_and_defaults`（3 行）、`test_reports` の既定値 | `entryPackage` は R70 |
| O161 | 表現外と steps の超過を報告の理由で分ける | `limit_reports` の `steps`・`representation` の行 | `refuted`・`unproved` の分類は試験に無い（軽-1） |
| O122 | 群 C の取り込みの後の short | — | 記録なし（軽-6） |
| detail 3.1 #12〜15 | 四経路の内部エラー、契約の詳細、上限の報告、test と doc の追随 | 上の各行 | 中-1・軽-3〜5 |

## 計画からのずれの判断

| 単位 | ずれ | 判断 |
|---|---|---|
| R60.13 | `bounds` で写した後の原子をまとめる | 受け入れてよい。06-01 の 334・390 行を .22 で改める（軽-4） |
| R60.13 | `{secrets}`・`{work}` の入口の実行は R0302 の終了 1 | 受け入れてよい（02-09「パスの起点の固定と実行の準備」どおり。終了 3 ではない） |
| R60.14 | `written` を解読した値で作る | 理由が当たらない。元の字句にするか、欄の定めを改めるかを決める（軽-5） |
| R60.14 | 未確定の理由に `unavailable` を足す | 受け入れてよい（cwd で代用しないことを区別して示す）。signatures.md 第2.2節と 06-01 に足す |
| R60.15 | 集計を `CheckResult` に置き、`proof_steps_value` の署名を変える | 受け入れてよい（情報 3）。型検査の前で止まった検査の表し方は中-1 |
| R60.15 | 合流の含意とスロットの関係の問い合わせを数えない | 受け入れてよい（情報 2）。06-01 に書く |
| R60.16 | `test --check` の `limits` を既定値にし、報告全体に置かない | 受け入れてよい（情報 4） |
| R60.16 | 着手しなかった入口の `proofSteps` を null にする | 方針は妥当。同じ方針を型検査の前で止まった検査にも当てる（中-1） |

## 別機に残したもの

mpgz690edgew の `~/src/benitoite-m014/rvc/` に、台本 `rvc_compare.py`、処理系の写し `bin/b612`・`bin/b615`・`bin/b616`（各約 640 MB）、入力の写し `src/`（R60.15 の版の `git archive`）、結果 `cmp.json`・`cmp.log`、探りの入力 `probes/p/`。ほかのディレクトリは変えていない（`r612`・`r615`・`r616` は処理系を写しただけ）。回収の後に消してよい。
