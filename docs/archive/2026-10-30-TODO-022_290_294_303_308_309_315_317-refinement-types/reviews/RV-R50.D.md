# RV-R50.D の報告（群 D の単位の間のつながりと締めの条件）

レビューアは Claude Opus（サブエージェント）である。対象は作業木 `m014/r50.15` の HEAD `7888acacc` で、基準は群 C の受け入れ `13e4be4ae` である（`git diff 13e4be4ae HEAD` は 113 ファイル）。差分・各単位の results.md・三つの Lean のレビューの報告・設計書の該当節を読んで判断した。Lean・Rust・台本は実行していない（別機の Lean の探りも不要と判断した）。所見の反例のうち実行で確かめていないものは「机上」と明記する。作業木はこの報告のほかに変えていない。

## 判定

**条件付きで可。** 重の所見はない。中の所見は 6 件である。

群 D の各単位の中身は、依頼の行と設計者の決定（2026-11-24）に沿っている。Rust の本番の区間解析と警告の判定は変わっておらず、Lean の主な定理と実入口の四定理の言明も変わっていない。弱め方の形（失敗を真にする、検査を外す、欠落を既定値で補う、件数 0 を成功に数える）も見つからなかった。一方で、次の点が締めの条件として残る。

1. 中-1: R50.15 が実入口で利用者のプログラムの整数の加減算・符号反転を精密な行へ写すように変えた。07-04 の記述と食い違い、群 C の判断（精密な加算を標準の本体に限る）を戻した記録がなく、golden・生成入力の実入口の判定への影響を測っていない。
2. 中-2: D65 の「正常と return を独立に数える非 Top」のうち return の側を数えていない。未対応・停止の本体の返却域は両側とも規則で全値域になるので、その比較は内容のない一致として一致の件数に入る。
3. 中-3: 混在ラムダの処置（`integer_refinement_value`）は、結果型に `v = 整数リテラル` の連言がある形だけを閉じる。同じ形の変種は、処理系が受理して書き出しが終了 101 になる P1 の候補として残る（机上）。
4. 中-4: 群 D の結論の根拠になった台本が改造のディレクトリにない。P1 の 13 鍵の照合と At の照合は `check.sh` と `check-formal.sh` のどちらからも呼ばれない。
5. 中-5: 区間の 10 系統の全比較（`formal_interval.py` の prepare・collect・manifest・verify と、10 の `--rust-dir` を渡す `test_interval_exchange.py`）が群 D で一度も走っていない。依存の除外を戻した `programs` 系統と、変わった負例の集合は未確認である。
6. 中-6: 07-04・07-03・区間の書き出しの README が、除外の理由（`externalType` を含む五つ）と観測の種別について群 D より前の内容のまま残る。

## 確かめた範囲と方法

- README の 2026-11-23・24 の決定、`r50/units.md` の群 D の行と各単位の行、`r50/checks.md` の群 D の行、`r50/signatures.md` の C9・C11・C12、`r50/results.md` の群 C の P1 の表を読んだ。
- 群 D の 10 の results.md と、RV-R50-L.08a・L.08b・L.10 の報告を読んだ。
- `crates/benitoite/src`（3 ファイル）、`tests/desugar_export` の書き手と読者、`scripts/check/{interval_artifacts,formal_interval}.py`、`formal/tests/` の区間の台本、`formal/Benitoite/Exchange/CheckInput.lean`、`Interval/Exchange.lean` の差分を読んだ。
- `git diff 13e4be4ae HEAD -- formal` の `theorem`・`axiom`・`sorry` 等の行を数えた。追加だけで削除はない。
- `check.sh`・`check-formal.sh`・`formal_plan.py` から群 D の試験への呼び出しを調べた。
- 群 D で加わった文書・記録に対して、手元の絶対パス・機械の名前・`private/`・`work/`・docs/todo への参照を `git grep` で探した。

## 特に判定を求められた点への答え

### (1) 非 Top・停止・逆変の試行

| 観点 | 群 D の試行と記録 | 足りない試行 |
|---|---|---|
| 非 Top（正常域） | R50.14 の連結検査で、比較した 341 本体のうち非 Top 263（Bottom 252）、非 Top の独立入力 3,033、利用者向け警告 8。`formal_interval.py::comparison_evidence` で 17 入力を照合した。At の非 Top の起点差は L.10 の固定例と R50.15 の `based-widen` 等 4 件で両側一致 | なし |
| 非 Top（返却域） | 数えていない。Lean の `Interval/Exchange.lean` の `informative`（896 行）も Python の `comparison_evidence` も正常域だけを読む | 中-2 |
| 停止 | 本体の予算の停止（`.many0`）の返却域が全値域であることを Rust の `export_interval_manifest` が固定期待で、Lean は L.08a/b の例 5 で確かめる。全体の予算の未着手（`.many10`〜`.15`）は理由付きで照合した。深さの停止は `test_interval_exchange.py` の既存の固定例（`depth-bodies` など）にある | 停止した独立入力の行（Rust は停止した入力も保存列に残し、親へ停止を伝える）を両側で照合する固定例は見当たらない（軽-5） |
| 逆変 | 実ソースの 13 鍵に `contravariant-paren-head`（拒否）・`contravariant-value`（受理）・補助の `contravariant-value-bad`（拒否）、混在ラムダの 6 件の逆変の照会がある。開いた範囲（`rvar 0`）での逆変は L.10 の Lean の独立例だけにある | スロットを参照する篩を引数の位置に置く変種（中-3）。範囲を逆変の位置に置く実ソースの試行（軽-5。R50.16c の行が受け持つ） |

### (2) 精度への影響（RV-R50-L.08b の軽 3）

群 C の受け入れの版と比べて数えられる記録はない。群 C の書き出しは `returnedWidths` を持たず、Lean も返却域を比較しなかったので、比較の報告に返却域の件数が残っていない。記録から拾える件数は次の 2 つだけである。

- 範囲の実ソース（11 入力）: 独立入力 60 件のうち未対応の 30 件で、Rust の返却域が Bottom から全値域へ変わった（R50.13 の再開前の不一致 30 件）。
- identity の `.skipped`: 返却域が `[3, 3]` から全値域へ変わった（R50.13 の固定期待）。

正常域は、停止した本体の `value` が `null` から全値域の近似へ変わっただけで、解析済みの本体では変わらない（`flow.rs` の差分は `observed` の書き出しに限る）。したがって正常域の非 Top の件数は変わらない見込みである。

影響の見積もりは次のとおりである。

- Rust の利用者向けの警告と本番の判定: 影響なし。返却域（`Approx::returned`）を読むのは観測の書き出しと試験だけである（`git grep` で確認）。R50.13 は観測付きの検査と通常の検査の警告・位置・順序の一致も確かめている。
- Lean の篩の受理: 影響なし。`Report.returned` を読むのは区間の形式化と交換だけで、実入口の検査は区間の返却域を使わない。
- 宣言した結果の検査（D64）: 区間の返却域から宣言結果を検査する処理は両側とも今は無いので、今の影響はない。後でこの検査を足すと、標準の束縛の表にない呼び出しを一つでも含む本体では返却域が常に全値域になり、検査に使えない。
- 比較の検出力: 未対応・停止の本体と独立入力の返却域の比較は Top 同士の一致になり、差を検出できない（中-2）。

取りまとめが数えるための手順:

1. 別機で、基準 `13e4be4ae` と HEAD の二つの関係状態について、`check-formal.sh` の区間の部分と同じ指定で書き出しを作る。対象は `programs`・`identity`・`manifest/manifest-interval`・`range/interval`・VM の 6 系統である。
2. 両版の `interval-observations.json` を、本体は `(入力, definition)`、独立入力は `(入力, definition, start)` で結ぶ。
3. 本体の正常の型と返却の型（Lean の報告の `reportedBodyTypes` と同じ選び方）で、型に対応する成分が全値域でない行を数える。返却域の幅の欄は HEAD にしかないので、基準版とは `returnedInteger` だけを比べ、HEAD 単独でも六幅を含めて数える。
4. 「基準で非 Top・HEAD で全値域」の行を、`unsupported`・停止・腕の読み飛ばしのどれによるかで分ける。正常域についても同じ表を作り、0 件であることを確かめる。
5. 結果を群 D の記録に件数と入力の名前で残す。

### (3) Rust と Lean の返却域の一致

設計者の決定は R50.13 で入っている。`Approx::observed`（`flow.rs`）は、`unsupported` か停止（`Err`）のとき、Integer と六幅の返却域を全値域にして書く。本番の解析の値・予算・公開型と警告の判定は変わっていない（差分は書き出しの関数と `IdentityMap::is_separate` の読み取り専用の補助だけ）。範囲の実ソースの 11 入力は実読者で終了 0 になり、版の差（群 C の引き渡し）は解けた。

「確定できない」を一致に数える箇所は一つある。未対応・停止の本体の返却域は、両側とも規則で全値域を書くので必ず一致し、その一致が本体の比較の成功に入る。設計者の決定どおりの読み出しであり誤りではないが、返却域の非 Top を別に数えない今の報告では、この一致と情報のある一致を区別できない（中-2）。`notAnalyzed` の本体は比較件数から外し停止理由を照合しており、一致には数えていない。

### (4) R50.15 の Lean の変更（`CheckInput.lean`）

- 足した事実の出どころ: `checkedOperators` は、`StandardOperatorPrecision.entries` の加減算・符号反転の元の名前を持つ演算子の行を、精密な内部名へ付け替える。`opPrim` が引く署名は、検査器の表の精密な行（標準の合成表の行で、`StandardModelOperatorRows` などが応答と前提を証明済み）である。δ は元の名前の `integerDelta` と同じであり、あふれの失敗も保つ。閉包の照合に足す行（2976〜2980 行）は、交換が供給した元の行の引数と精密な結果型から作り、標準の署名と照合する。事実はソースと既存の証明済みの署名から導け、健全と判断した。
- 規則の変更か: 01-12 の規則、`Check.Input` の健全性の条件、実入口の四定理と主な定理の言明は変わっていない（`theorem` 行の削除 0）。ただし、実入口が利用者のプログラムの全ての整数の加減算・符号反転に精密な署名を使うようになったので、受理の集合は広がる。これは規則の変更ではなく入口の構成の変更だが、07-04 の記述に反し、測っていない（中-1）。

### (5) R50.15a の脱糖の構造の差（`plain`）

記録は R50.15a の results.md だけにある。今の比較の入力には、消去できる `Refinement.check` を含むプログラムがない。`testdata` に該当がなく、標準の `Range.bnt` の呼び出しは篩付きの型への検査である。このため、全比較でこの差が不一致に数えられることも、黙って外されることも今はない。将来この形の入力が corpus に入ると、`desugarDiff` が不一致として報告する（隠れない）。

一方で、両側の適用結果が同じ `Ok(4)` になることを示した Lean の対照（`bare_erased`・`bare_lambda_result`）は、一時ファイルに置いてハッシュだけを残した。C9 の「消去したケースは `SafeCheckErasure` の条件と結果を比べる」を満たす固定の試験と受け手がない（軽-1）。

### (6) 交換の形の変更（C12 の `kind`、版 2）

揃っている。書き手は `observation::record` が `identity.is_separate()` から `definition`・`separate` を、`finish` が `whole` を書く。`manifest.rs` は書き出しの時点で、末尾の行が `whole` であることと、キーの `%body:` の有無と種別の一致を断言する。Python の `observed_bodies`（`interval_artifacts.py`）と、それを使う `check-manifest.py`・`interval_source_compare.py`・VM の三台本、Lean の `validateSourceObservations` は、欄の欠落・未知の値・種別とキーの不一致を拒否する。拒否は Python の `exercise_observation_inventory` と Lean の `ExchangeExamples` の固定例で確かめている。Lean の読者を実データに通したのは R50.14 の局所の一回だけである（軽-3）。

### (7) P1 の表（群 C の表の続き）

| 区分 | 入力 | 状態 | 受け手 |
|---|---|---|---|
| 群 D で両側受理にした | `argument-bare`・`argument-paren`（精密な減算）、`mixed-lambda-refined`（L.10 から渡した混在ラムダ。書き出しの注釈を整数の等号で閉じる）、補助の `range-f2`（オペランドを芯の型で書く） | 一巡で受理 | 済み。ただし中-1・中-3 |
| 必須 13 鍵 | 両側受理 5（`list-at-bare`・`argument-bare`・`argument-paren`・`contravariant-value`・`mixed-lambda-refined`）、期待どおりの拒否 8、不一致 0。補助の O140 の拒否と f2 の受理は別に照合 | 照合済み。照合の台本は記録外 | R50.17・R50.18 の結合（中-4） |
| 交換の版 | 区間の表層の版（群 C の引き渡し） | R50.13 で解消（範囲の実ソースは終了 0） | 済み。10 系統の全比較は中-5 |
| 群 D で見つかった候補 | 混在ラムダの変種（中-3、机上） | 未確認 | 取りまとめが探りを足して受け手を決める |
| 精密な演算の影響 | golden・生成入力の実入口の判定（中-1） | 未測定。群 C の残る P1 の差が減る方向と、照会の手数が増えて拒否が増える方向がありうる | R50.17 の前に測る |
| 群 C から引き継いだもの | `json-pure` の 3 件、`width-arithmetic` の fn:43、`f04_list_spread`、`json-wasm-same`、golden の全件入口の不一致 20 件（17 入力）、照合の台本の差（`k4`・`g3`・`opaque-wrapper-key`）、manifest の過不足 40 入力、範囲外の集合 | 群 D で変化を確かめていない | R50.17・R50.18a・R50.21（群 C の表のとおり） |

受け手のないものは、中-3 の変種と中-1 の影響の測定の二つである。

### (8) 試験と記録

- Rust の試験（`export_interval_*`・`export_refinement_check_core_call`・`exports_entry_acceptance`・`at_entry_requires_explicit_acceptance`・`export_refined_positions_are_covered`）は `desugar_export` に入り、`check.sh` の `tests_related` から呼ばれる。
- Lean の固定例（`StandardRefinedEntryExamples`・`Interval.ExchangeExamples`・`BudgetAnalysisExamples`・`BudgetIndependentExamples`）は `Benitoite.lean` が import し、既定のビルドに入る。
- `test_interval_exchange.py`（`exercise_returned`・`exercise_observation_inventory` を含む）は `check-formal.sh` だけから呼ばれる。
- `check_at.py`（At の 37 行と P1 の比較）は、どの入口からも呼ばれない（中-4）。
- 改造の文書に、手元の絶対パス・機械の名前・`private/`・`work/`・docs/todo へのリンクは残っていない。測定の記録 `tools/bench/results/2026-11-24-ce441489-r50-groupD-vs-C/manifest.json` には手元の絶対パスがあるが、過去の測定の記録と同じ扱いである（情報-1）。

### (9) 弱め方の点検

見つからなかった。主な確認は次のとおりである。

- `check-manifest.py` で削った断言は、`validate_coverage` と `observed_bodies` が同じかそれより強く検査する（除外した本体も観測の有無を照合するようになった）。
- `formal_interval.py` は検査に失敗した入力も走査し、除外がないことを要求するようになった。`comparison_evidence` は比較した本体の集合を manifest と照合する。
- 除外の理由の許可から `externalType`・`outsideRefinement`・`outsideDependentFunction` を外した（受理を狭める側）。`no_information` が返却域を見なくなったのは、返却域を見ていた理由が `externalType` だけだったためで、残る理由では従来も見ていない。
- At の 20 行に補った `accepted: true` は、従来の欄なしの既定の期待と同じである。
- 範囲を全値域に落とすのは、未対応・停止・腕の読み飛ばしの返却域だけで、決定どおりである。
- `interval_range_vm.py` の具体値の型は、標準の宣言の名前から組み立て、呼び出しの型が篩付きの `Result` であることを断言してから使う。出力から期待を作ってはいない。

## 所見

### 中-1 R50.15 が実入口の演算子の写しを変えたことが、設計書・記録・測定に反映されていない

- 場所: `formal/Benitoite/Exchange/CheckInput.lean` の `checkedOperators` と、`prepareCheckedParts` の 2724 行（`checkOperators`）と 2976〜2980 行（閉包の照合の行）。`docs/design/07-quality/07-04-formal-semantics.md` 70 行。
- 問題:
  - 07-04 の 70 行は「利用者の本体の `+` は演算子表の `%Integer.add` に対応する」と書く。R50.15 の後、正規名の実入口（`surfaceCheck`・`surfaceCheckAll` が使う `prepareCanonical`）では、利用者の本体の整数七幅の加減算と符号付き四幅の符号反転が、精密な内部名へ写る。設計書と実装が食い違う。
  - 群 C の締めの取りまとめの判断（`r50/results.md`「R50-C.close-b: 精密な加算を標準の本体の定義に限った」）を戻したことが、R50.15 の記録にも群の記録にも書かれていない。R50.15 の記録は「01-12 の規則…は基準版と同じ」とだけ書く。
  - 影響を測っていない。群 C の close-b では、精密な加算と上限の変更を同時に試した版で golden の組に追加の拒否が出ており、原因を切り分けていない。精密な署名は前提を増やすので、照会の内容と手数が変わり、golden・生成入力の実入口の判定が受理と拒否のどちらの向きにも変わりうる。群 D の work は `formal_build` だけで、実入口の全件の判定を走らせていない。
- 根拠: 差分と 07-04 の照合。測定がないことは各 results.md の検査の表による。
- 修正案:
  - 07-04 の 70 行と、精密な内部 18 鍵を述べる 963 行の近くに、実入口では利用者の本体の加減算・符号反転も精密な行を使い、交換と照合の行は元の名前を保つことを書く。理由（処理系が同じ関係を使って受理するため）を一文添える。
  - 群 C の判断を改めたことを、R50.15 の記録か群 D の記録に書く。
  - 別機で、基準と HEAD の `surfaceCheckAll`（golden 全件と生成入力）の定義ごとの判定を比べ、受理→拒否と拒否→受理の件数と名前を記録する。受理→拒否が出たら P1 の表へ加える。群 D で測らない場合は、R50.17 の完了条件に「R50.15 の前後の判定の差の表」を明記する。

### 中-2 返却域の非 Top を数えず、規則による全値域の一致を区別しない

- 場所: `formal/Benitoite/Interval/Exchange.lean` の `informative`（896 行）と `analyzeInput` の `nonTop`、`scripts/check/interval_artifacts.py` の `comparison_evidence`（102 行〜）。
- 問題: D65 は「非 Top は候補欄を除いて正常と return を独立に数える」と定め、units.md の R50.14 の行も「正常と返り、非Topの件数を同時に照合」と求める。今の数え方は正常域だけである。未対応・停止の本体と独立入力の返却域は、両側が規則で全値域を書くので常に一致する。返却域の比較が実際に情報のある値で行われた件数が報告から読めない。返却域の書き出しや読み出しが退行して全値域だけになっても、件数の要求に引っかからない。
- 根拠: コードの読解。R50.13 の範囲の実ソースでは、独立入力 60 件のうち 30 件がこの規則による一致だった。
- 修正案: Lean の報告と Python の集計に、返却域の型で数えた非 Top の本体・独立入力と、規則で全値域にした件数（未対応・停止・腕の読み飛ばし）を別の欄で加える。`formal_interval.py` の受け入れに、返却を持つ系統で返却域の非 Top が 1 件以上あることを要求する。群 D で直さない場合は、受け手の単位（R50.18 か R50.21）の完了条件に D65 を引いて明記する。

### 中-3 混在ラムダの処置は狭く、同じ形の変種が P1 の候補として残る（机上）

- 場所: `crates/benitoite/tests/desugar_export/exchange.rs` の `annotation_value`（1651 行）と `integer_refinement_value`（3795 行）、`refined.rs` 517 行。
- 問題: ラムダの宣言の文脈にない呼び出しのスロットを閉じる値は、実引数の結果型の篩が、連言の中に `自己 = 整数リテラル` の等号を持つときだけ得られる。値が得られなければ、従来どおり「a lambda or hole annotation refinement must not be dropped」で書き出しが終了 101 になる。処理系は線形の算術で同じ値を導ける。このため、`mixed-lambda-refined` と同じ形の次の変種は、処理系が受理し、書き出しが止まる可能性が高い。
  - `zeroE` の結果型を `Integer{v | 0 <= v and v <= 0}` にした形。
  - `function use(k: Integer)` の中の `apply(n: k - 1, g: lambda(x) need(n: k, k: x) end lambda)`。スロットの値が定数でない。
  - 整数でない sort のスロット。たとえば `need(xs: makeList(), g: lambda(x) ... end lambda)` で、callback の引数の篩が `List.length(xs)` を読む形（`contravariant-paren-head-counterpart` の値の実引数と関数名を、値でない実引数とラムダに替えた形）。
  安全性の問題ではない。Lean は閉じた注釈を逆変の照会で検査するので、誤った値を書いても受理にはならない。問題は、書き出しの終了 101 が P1 の失敗として残ることと、取りまとめの記憶の規則（スロットを参照する篩を引数の位置に置く探りを必ず入れる）に沿う探りが一件しかないことである。
- 根拠: 書き手のコードの読解。処理系の受理と書き出しの停止は実行で確かめていない（机上）。
- 修正案: 上の三つを `entry-acceptance` の補助の対照に加えて、処理系の判定と書き出しの結果を記録する。終了 101 になる形は P1 の候補として群の表に載せ、受け手（J50-3 の判断、R50.16c か R50.17）を決める。一般的な処置としては、値でない実引数を Lean の照会の前提で表す閉じ方（等号が得られない値もスロットのまま持ち上げる）を J50-3 に諮る。

### 中-4 群 D の結論の根拠になった台本が改造にない。P1 と At の照合が検査の入口にない

- 場所: 次の各 results.md の一時資料の表。いずれも大きさとハッシュだけが残っている。
  - R50.13: `check-range-returns.py`（30 件の一致）、`check-stopped-returns.py`、`diagnose-range.py`。
  - R50.14: `local.py`（除外欄の欠落の拒否、燃料 1 と 56 の対照、所有キーの付け替え）、`return-owned.py`。
  - R50.15: `replay-final.py`（13 鍵の `Q → S → Q` の一巡と、減算の前提の改ざんの負例）。
  - R50.15a: `RefinementCheckExchange.lean`（`plain` の消去の対照）。
- 問題: AGENTS.md の `work/` の行は、結果の根拠になる台本を改造のディレクトリへ写すよう求める。大きさとハッシュだけを残してよいのは大きな生の記録である。これらは 1.8〜8.3 KB の台本である。RV-R50-L.10 の中-2 が L.08 の `local.py` について同じ指摘をし、lfix は固定の試験へ移した。Rust の単位では同じ形が繰り返されている。加えて、`check_at.py` の `prepare_entry_acceptance`・`compare_entry_acceptance` と At の照合は、`check.sh` からも `check-formal.sh` からも呼ばれない。群 D の「P1 の不一致 0」は、記録に残らない一時の台本の一回の実行だけに支えられている。
- 修正案: 台本を各単位のディレクトリへ写して相対リンクで引くか、固定の試験に置き換えて記録に書く。R50.17・R50.18 の完了条件に、`check_at.py` の At の照合と、13 鍵・補助 2 鍵の一巡を `check-formal.sh` から走らせることを明記する。

### 中-5 区間の 10 系統の全比較が群 D で走っていない

- 場所: `scripts/check-formal.sh` の区間の部分（`formal_interval.py prepare`・`collect`・`manifest`・`verify` と、10 の `--rust-dir` を渡す `test_interval_exchange.py`）。
- 問題: 群 D の単位は、それぞれ一部の系統だけを読者に通した。R50.13 は identity と範囲、R50.14 は identity・manifest・VM である。依存する関数型の除外を戻した `programs`（全件）系統は、Lean と比べていない。R50.14 で除外の理由の集合を二つに減らしたので、`formal_interval.py` の負例の要求（`NEGATIVE_EXCLUSION` は理由から作る）も変わった。その要求を全系統の実データで満たすかどうかは未確認である。群 C の締めの記録は、通しの実行が区間の版の差で失敗するとしていたが、その差は R50.13 で解けた。区間の部分は P1 の残りの差（R50.17）や manifest の過不足（R50.18a）と独立に走らせられる。
- 修正案: 群 D の締めとして、別機で `check-formal.sh` の区間の部分だけを走らせ、10 系統の件数・非 Top・負例の集合・manifest の照合の結果を群の記録に残す。走らせない場合は、受け手の単位と、それまで区間の全比較が未実施であることを群の記録に書く。

### 中-6 除外の理由と観測の種別の記述が古い

- 場所:
  - `docs/design/07-quality/07-04-formal-semantics.md` 1045 行・1047 行・1052 行・1054 行・1691 行。
  - `docs/design/07-quality/07-03-compiler-testing.md` 173 行。
  - `crates/benitoite/tests/desugar_export/interval/README.md` 51 行・56 行。
- 問題:
  - 07-04 と 07-03 は、外部型を含む元定義を `externalType` で除外して比べると書き、負例の和集合に `externalType` の 4 種を要求すると書く。実装は、R50.14 の後は `outsideRangeVariable`・`outsideGeneratedTester` だけを除外として受け入れ、負例の要求もこの二つから作る。書き手の `manifest.rs` は群 C の時点で `externalType` を出していなかったので、食い違いの一部は群 D より前からある。群 D で除外の理由の集合を確定させたので、ここで直す。
  - README の 51 行は `kind: whole` の行だけを説明し、56 行は五つの理由を挙げる。R50.14 の記録は「受け入れ時の文書更新へ渡す」としたが、更新されていない。
- 修正案: 三か所を、二つの理由、全行に必須の `kind`、負例の要求の作り方（理由の一覧から作り、該当の形がない系統では免除）に合わせて直す。2026-10-27 の全比較の件数の記述は過去の事実として残すか、外部型の除外を廃した時期と理由を一文で添える。

### 軽-1 `plain` の脱糖の差に受け手と固定の試験がない

- 場所: `r50/r50.15a/results.md`、`signatures.md` の C9。
- 修正案: Lean の固定例（`SafeCheckErasure.erase` を適用した Lean の核が Rust の恒等ラムダと同じ値を返すこと）を既定のビルドの例に置く。`export_refinement_check_core_call` のソースを `desugarDiff` の比較の入力に加え、差を `test_named_exchange.py` の `KNOWN_DESUGAR_DIFFERENCES` と同じ形（形の照合付き）で既知の差として扱う。受け手を R50.17 とするなら、その完了条件に書く。

### 軽-2 RV-R50-L.08b の軽-2 が処置されていない

- 場所: `formal/Benitoite/Release/Refinement/IntervalReport.lean` 117 行の `(_environment : EnvRel concrete cap)`、07-04 の 296 行。
- 問題: 前提は証明で使われないが、07-04 は「環境の対応…を前提とする」と書き、環境の対応が評価と実行を結ぶように読める。L.08b の報告は L.08 の文書の変更と同時に直してよいとしたが、lfix は L.10 の報告だけを処置した。
- 修正案: L.08b の報告の修正案のどれかを選んで処置する。

### 軽-3 Lean の観測・除外の読者は実データの経路にない

- 場所: `formal/Benitoite/Interval/Exchange.lean` の `validateSourceObservations`・`validateSourceExclusions`。
- 問題: 実データを読むのは Python の読者だけで、Lean の二つの読者は固定例と R50.14 の局所の一回でしか実データを読んでいない。
- 修正案: `intervalDiff` に二つの読者を呼ぶ下位の命令を足して `check-formal.sh` から実出力へ通すか、07-04 に固定例の検査だけであることを書く。

### 軽-4 units.md の P1 の固定入力の表が R50.15 の前の状態のまま

- 場所: `r50/units.md` の「R50.15 の P1 固定入力」の `mixed-lambda-refined` の行。
- 修正案: 計画の表は変えずに残すなら、群 D の記録の P1 の表で解消を示し、units.md の行から記録へリンクする。

### 軽-5 停止した独立入力と、範囲を逆変の位置に置く実ソースの試行

- 問題: 処理系は停止した独立入力も保存列に残し、Lean は停止を親へ伝える。この形を両側で照合する固定例は群 D に見当たらない。また、開いた範囲を逆変の位置に置く照会は Lean の独立例だけにあり、処理系の実ソースから通した試行はない。
- 修正案: 前者は本体の予算の小さい入力を `test_interval_exchange.py` に一つ加える。後者は R50.16c の行（開いた範囲・逆変の照会）の完了条件で実ソースの一入力を要求する。

### 情報-1 測定の記録の絶対パス

`tools/bench/results/2026-11-24-ce441489-r50-groupD-vs-C/manifest.json` には手元の絶対パスが 43 か所ある。群 C の記録も同じ数を持ち、測定の記録の既存の扱いに沿う。改造の文書ではないので所見にしない。

### 情報-2 確かめた不変

- `crates/benitoite/src` の差分は、観測の書き出し（`Approx::observed`）、`observation::record` の `kind`、`IdentityMap::is_separate` だけである。解析・予算・警告の処理に変更はない。
- `formal` の差分に、定理・公理の削除はない。`IndependentResult.Sound` の強化は L.08b のレビューが確認済みである。
- `checks.md` の群 D の行は `coverage_export` を挙げるが、群 D のどの work も選んでいない。`coverage_export` は `catalog_identity.rs` だけを共有し、群 D の書き手の変更の影響を受けないので、問題はない。
- 群 short D は退行の信号なしと記録されている。

## 締めの条件のまとめ

| 条件 | 内容 |
|---|---|
| 中-1 | 07-04 の演算子の写しを直し、群 C の判断を改めたことを記録する。R50.15 の前後の実入口の判定の差を測るか、R50.17 の完了条件に入れる |
| 中-2 | 返却域の非 Top と規則による全値域の件数を数えるか、受け手の完了条件に D65 を引いて入れる |
| 中-3 | 混在ラムダの変種の探りを足し、P1 の候補と受け手を決める |
| 中-4 | 根拠の台本を改造へ写すか固定の試験に置き換え、P1 と At の照合を入口へ結ぶ受け手を明記する |
| 中-5 | 区間の 10 系統の全比較を走らせるか、受け手と未実施を記録する |
| 中-6 | 07-04・07-03・区間の README の除外の理由と種別の記述を直す |

## 処置の確認

確認の対象は `git diff 7888acacc HEAD`（HEAD `506d906c5`、43 ファイル）と [R50-D.review-fix の結果](../r50/r50-d.review-fix/results.md)、改造の README の 2026-11-24 の最後の項である。前と同じく読んで判断し、Lean・Rust・台本は走らせていない。

### 判定

**可。** 中-1〜6 と軽-1〜3・軽-5 は処置された。処置が持ち込んだ弱め方は見つからなかった。残る点は軽 1 件（新規）と、取りまとめが後で行うと明示した作業（軽-4）である。

### 所見ごとの処置

| 所見 | 処置 | 確認 |
|---|---|---|
| 中-1 | 07-04 の 70 行と 963 行の近くに、正規名の実入口が利用者の本体の加減算・符号反転にも精密な署名を使うことを書いた。results.md に群 C の判断を改めたことを書いた。R50.15 の前（`74e10ea68`）と後の実入口で、golden の通常 410 件を比べた。完了した判定での受理→拒否は 0 件で、拒否→受理は `c11-spread-bind-run.bnt` の `fn:43` の 1 件だった | 処置済み。JSON パッケージ 4 入力の全件入口と 8 定義は、両版とも時間切れで未確定である。打ち切りは成功に数えていない。この 4 入力は群 C から R50.17 へ渡した `json-pure` 系と重なるので、受け手はある |
| 中-2 | `interval_artifacts.py` の `return_comparison` が、返却域を `nonTop`・`top`・`unsupported`・`stopped`・`otherType` に分ける。規則による二種は全値域であることを断言してから数え、`nonTop` に入れない。`formal_interval.py` は系統ごとの件数の一致と、全系統で返却域の非 Top が 1 件以上あることを要求する。07-04 の 1043 行にも書いた。件数による精度の低下は、設計者の決定（README の 2026-11-24 の最後の項）で今の版のままとした | 処置済み。規則による全値域の行は一致の判定には残るが、件数では別の種別になり、非 Top に混ざらない。分類は Lean の報告の `actual` の `coverage` と返却域から作る。系統ごとの非 Top の下限は置いていないが、標識付きの VM の系統では計装の呼び出しで全体が未対応になり非 Top が 0 なので、全体の下限は妥当である |
| 中-3 | 両端が同じ整数の篩、`値 - 整数リテラル` の実引数、`List.length` の等号の篩を、ラムダの注釈へ写す。三つの変種と、範囲の転送の正例を `test_entry_acceptance.py` で実入口の受理まで確かめる。長さ付きのリストを作る関数の形は Lean が拒否し、P1 の候補として R50.17 へ渡した | 処置済み。写した注釈は Lean が逆変の照会で検査するので、書き手の値を信頼することにはならない。`list_refinement_length` の置換は `listLength` の直下のスロットだけで、ほかの位置にスロットが残れば Lean の形成で断られる。受け手の表への反映は軽-4 とともに取りまとめが行う |
| 中-4 | R50.13 の 3 台本と R50.14 の 2 台本を各単位へ保存し、手元のパスを引数にした。処置の比較台本 6 本も保存した。`check-formal.sh` に、`check_at.py`（At の 37 入力と実行の補助）、`test_entry_acceptance.py`（13 鍵・補助 2 鍵・変種 4 件と、減算の前提の改ざんの負例）、`plain` の固定の照合を足した | 処置済み。`test_entry_acceptance.py` は、`mismatched` が一つでもあれば失敗する。子プロセスの 60 秒の打ち切りは例外になって失敗するので、成功に数えない。13 鍵と補助の件数も断言する。保存した台本に手元の絶対パスはない |
| 中-5 | 区間の 10 系統の全比較を別機で走らせた。収集・比較・manifest の生成・再読込みがすべて終了 0 だった。`programs` は比較した本体 100,036 件、負例 19 種である。範囲の予算の 2 入力の準備の拒否の期待（`EXPECTED_BUDGET_REJECTIONS`）は空にした | 処置済み。期待を空にしたことは、旧コメントが残していた義務（`At` が標準表に揃ったら空にする）どおりである。実際の拒否の集合との完全一致を要求するので、検査は強まっている。打ち切りや件数 0 を成功に数える形はない |
| 中-6 | 07-04・07-03・区間の README を、二つの除外理由、`kind`、負例の作り方に合わせて直した | 処置済み |
| 軽-1 | `exports_refinement_check_core_exchange` が交換を書き出し、`test_named_exchange.py --plain-export` が `desugarDiff` の 5 一致と既知の差 1 件の形を照合する。Lean の例 `RefinementCheckExchangeExamples` を既定のビルドに足した | 処置済み。差が消えても形が変わっても失敗する。構造差を揃えるかの判断は R50.17 に渡した |
| 軽-2 | 07-04 の書き方を、`EnvRel` は言明に置かれ、値の対応は `Runs` から得ると改めた | 処置済み（前提は残した） |
| 軽-3 | `intervalDiff validate-source` を実ソースの比較から全文書に対して呼ぶ | 処置済み |
| 軽-4 | units.md の P1 の表の更新 | 取りまとめがこの確認の後に行う。中-3 の長さ付きリストの候補（R50.17）と範囲の逆変の対照（R50.16c）もこの表へ載せる |
| 軽-5 | `bodyBudget` の `.many0` の停止した独立入力 248 を、Rust の保存列と Lean の報告で照合する固定の確認を足した。範囲の逆変は転送の正例を実入口へ通し、Top への受け渡しの拒否の対照は R50.16c へ渡した | 処置済み。ただし下の軽-6 |

### 軽-6（新規） 停止した独立入力の照合が走ったことを確かめていない

- 場所: `formal/tests/interval_source_compare.py` の 523 行。
- 問題: `check_stopped_independent` は、入力名が `interval-budget:bodyBudget` の場合だけ呼ばれ、呼ばれたことを数えていない。入力名が変わるか manifest の系統から外れると、照合は黙って行われなくなる。
- 修正案: 呼んだ回数を数え、manifest の系統で 1 回であることを要約か終了時に断言する。後の単位でまとめて直してよい。

### 弱め方の点検

- 中-2: 規則による全値域が非 Top や `top`（解析結果の全値域）へ混ざる経路はない。`return_comparison` は全値域でない規則の行を断言で断る。
- 中-4: 台本の 60 秒の打ち切りは、Python の例外で入口全体が失敗する。`compare_entry_acceptance` の分類は固定の表の期待から作り、出力から期待を作っていない。
- 中-5: `check-manifest.py` と `interval_source_compare.py` は一入力ずつの読み出しに改めたが、入力順・重複・余り（`next(...) is None`）・空と全 Top の拒否を保っている。負例は入力をまたいで一つの種ごとに一度だけ試す形に変わったが、種の集合の要求（`formal_interval.py`）は変わっていない。
- 中-1 の比較は、時間切れを未確定として表に分け、成功に数えていない。
