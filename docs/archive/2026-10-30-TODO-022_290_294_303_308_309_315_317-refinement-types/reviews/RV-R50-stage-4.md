# RV-R50-stage 観点 4 の報告（P1 の範囲、比較の台本と manifest、`formal-check`、段の締めの条件）

対象はブランチ `review/r50-stage` の先頭 `7cd3942b37daab05c61f99364009187c5711ac9c`。比較の基準は R40 の受け入れ `9c2c2e3a1`。読んだ版はすべて `git show 7cd3942b3:<パス>` である。`cargo`・`lake`・`lean`・台本は走らせていない。件数は対象版の `exchange-manifest.json` などを Python で集計して得た。以下、「改造」は `<repo>/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を指す。

## 判定

**条件付きで可。** 台本（`scripts/check/formal_plan.py`）・二つの manifest・`formal-check` について、失敗・打切り・件数 0 を成功に数える経路は見つからなかった。P1 違反の行と `mismatched`・`notReached` の行は、承認があっても成功にならない。ただし次の四点は F-CONN の前に処置が要る。

1. 重-1。生成入力 1,000 件を範囲外としたため、表層の定義単位の比較の約 98% が P1 の照合から外れている。生成器を直すか、失う件数を添えて設計者の明示の了承を得る。
2. 中-1。範囲外の入力と Rust が拒否した入力の非一致行 1,442 件について、期待を書き出しと独立に作る手順を F-CONN の計画に固定する。C16-3 の Rust の符号と位置を行に入れる。
3. 中-2。J50-10 が承認した 600 秒の打切りを `notComparable` として扱う経路を、台本に実装する。実装しない場合は、承認しても F-CONN を閉じられないことを計画に明記する。
4. 中-3。`formal-check` の退行試験を、定期の検査のどこかで走らせる。

軽い所見は R50.20 の作業に足せば足りる。

## 確かめて問題がなかった点

- 子プロセスの timeout・signal・終了値 0 以外は、どれも成功に数えない。`_execute`、`_exit`（L.408-420）、`_proof_cycle` の `except` から `failure` への流れ、`read_surface_exchange` の `reason is None` の要求で確かめた。
- 件数 0 を成功に数えない検査が、次の各所にある。
  - `_rows` の「part has zero rows」
  - `_part` と `_comparison_exit` の `matched + expectedRejection > 0`
  - `_surface_exports` の `not scopes["checked"]`
  - `read_surface_exchange` の `programs` が空でないことの要求
  - `_root_manifests` の full の `matched > 0`
  - `draft_full_plan.py` の各部分に対象内の入力があることの要求
  - `formal_axioms.awk` の「no axiom reports」
- `_rows`（L.436-486）は、`program` の行の `(accepted, rejected)` を P1 違反として拒否する。`mismatched` と `notReached` は承認できない（L.454）。承認された差は分類・`batch`・理由・両側の status/code/location が期待と一致しなければならない。期待した差が現れないことも拒否する。
- `_verify_proof_run` は、比較用上限を超えた応答を常に拒否する（L.1771-1777）。比較用上限で止まった応答も、発行時の観測の義務が `branchFact|andSubtype|andFalse|join` だけのときに限って通す。照会に `required` が一つでも付けば失敗になる。不正な証明書は `rejectedCertificates == 0` で拒否する。応答の採否の決定は Lean の再検査の報告に委ねており、台本は応答器の `status` を信頼していない。
- `check_named.py::check_programs` は範囲外の名前を manifest の固定値（`p1_scope.py` の `ScopeReport`）と照合する（`unplanned P1 exclusion`）。`check_batch3.py` は準備の拒否を manifest の `preparationRejected` に固定する。対象版ではこの固定値はどの profile でも空なので、準備の拒否が一件でもあれば失敗になる。
- `formal-check` は既定の構成を変えない。`src/main.rs` は機能なしでは `benitoite::cli::main()` を呼ぶ。`cli::main` は `main_with(invoke)` に分けただけで、既定の振り分けは同じである。`formal-check` の判定は次の三つだけである。
  - Lean の実入口が受理したときだけ `accepted` を返す。初回で照会が 0 件なら `result=={"ok":true}` を、応答の後なら `stage=="rechecked"` かつ `result=={"ok":true}` を要求する（`cycle.rs` L.367-376・L.409-416）。
  - それ以外の結果はすべて `EXIT_FAILURE` か `EXIT_INTERNAL` で終わる。
  - Rust が範囲外と判定した入力では Lean を起動しない。

## 所見

### 重-1 生成入力 1,000 件の全件が範囲外になり、表層の比較の約 98% が P1 の照合から外れた

- 箇所:
  - `crates/benitoite/tests/random_programs/generator.rs` の `generate_formal`。`formalWith` の `groups` で `TaskGroup.open` を使う。
  - `crates/benitoite/tests/desugar_export/exchange-manifest.json` の `p1OutsideByGroup.random`（4 行）。
  - `scripts/check/formal_plan.py` の `_surface_part`（L.1625-1634）と `read_surface_exchange`（L.1906-1911）。範囲外の入力では `surfaceCheck` と `surfaceCheckAll` をどちらも起動しない。
  - 改造の `r50/r50.17/draft_full_plan.py` の L.97。`("random","outside"): 1000` を断言している。
  - 改造の `r50/results.md` の群 E の P1 の表の「範囲外」の行（状態「済み」）。
- 問題: 生成器の出力のうち、対象外の名前を使うのは固定の補助関数 `formalWith` 一つだけである。それでも入力単位の範囲外の規則によって、乱数で作る宣言・ハンドラ・辞書・record・定数・パターン・展開・プレースホルダもすべて P1 の照合から外れる。対象版の manifest の入力ごとの `surfaceChecks` を足すと、次のようになる。
  - 生成入力（範囲外）は 50,778 件である。
  - golden の対象内は 1,084 件、golden の範囲外は 42 件である。
  - 表層の定義単位の比較 51,904 件のうち 50,820 件（97.9%）が外れる。

  R40 の受け入れの版の `programReports.surfaceCounts` は `matched 51,533`・`mismatched 0` だった。R40 は生成入力の定義を `surfaceCheckAll` で比べており、R50 はこれを失う。RV-R50.C-b の表の 17 行目のとおり、今の Lean の読み手はカタログに無い `TaskGroup.open` で読込みを止めるので、定義単位で比べる道も閉じている。群 E の表は「カタログの対象外として数える／済み」とだけ書き、失う件数と R40 との差を記録していない。RV-R50.E は情報-1 で「P1 の比較に寄与する生成入力は 0 件」と書いた。しかし、それが表層の比較の大半であることは示していない。
- 根拠: 読んで集計した結果である（manifest の入力ごとの値の和）。P1 の違反の例ではない。P1 を確かめる母集団が狭まったという指摘である。2026-11-23 の決定（README の P1 の範囲外の集合）は入力単位の除外を定めた。一方、群 C の引き渡し（units.md の R50.17 の行）は「範囲内の入力を作る形を用意するか、範囲外として数えることを記録する」の二案を示していた。後者を選んだときの量が、判断の材料に入っていない。
- 修正案（いずれか）:
  - (a) `generate_formal` の P1 用の変種を作る。`formalWith` の `with` を、カタログの対象内の資源に替えるか取り除く。今の出力は脱糖と網羅性の比較のために残し、P1 用の corpus を別に書き出す。manifest の `p1Outside` と件数は、生成規則から独立に作る。
  - (b) 種の半分以上で `TaskGroup` を使わない分岐を `control` に足す。
  - (c) どちらも採らない場合は、R40 との差（50,778 件）と、外れる機能の一覧を添えて設計者の明示の了承を得る。そのうえで results.md の群 E の表に件数を書く。

  あわせて、R50.20 が照合する予定の `programReports.surfaceCounts` を新しい範囲の規則で作り直す（軽-6）。

### 中-1 F-CONN の非一致行の期待を書き出しと独立に作る手順がなく、C16-3 の Rust の符号と位置も行に入らない

- 箇所:
  - 改造の `r50/r50.17/draft_full_plan.py` の L.142（全部分で `expected=[]`）。
  - `scripts/check/formal_plan.py` の `_surface_rows` の L.2040-2056。Rust が拒否した入力の行と範囲外の行を作る箇所である。
  - 同じファイルの `_rows`（L.459-479）。
  - 改造の `r50/signatures.md` の C14（「入力カタログと期待の固定値は書き出しと独立に用意する」）と C16 の受け入れの条件 3。
- 問題: full の計画の案では、`surface-all` の 29 部分が次の非一致行を持つ。
  - 範囲外の 1,024 入力（golden 24・生成 1,000）の `notComparable` の行。
  - Rust が拒否した 418 入力の `excluded` の行。

  `_rows` は、一致以外の行がすべて承認済みの `expected` に載ることを要求する。この 1,442 行の期待（両側の判定・理由・証拠・承認）を誰がどの資料から作るかは、計画・checks.md・R50.20 の行のどこにも定めていない。F-CONN の後に実行の出力を写して作ると、C14 の禁じる「出力から作った期待」になる。

  また `_surface_rows` は、Rust の拒否の行の `rust.code` と `rust.location` を常に `None` にする。`detail` には `Some(E0xxx): …` の文字列を持っているのに、符号を欄に入れない。そのため期待の `code` も `None` でしか一致せず、C16 の受け入れの条件 3 の「候補の F-CONN は両方を実際に実行し符号・位置…を比較し `expectedRejection` とする」を満たせない。R50.20 の行の「C16 の `rust.code`・`rust.location` を全件で照合する」は、この台本の変更と期待の作り方が F-CONN の前に要ることまでは書いていない。
- 根拠: 読んで推した結果である。
- 修正案:
  - 範囲外の行の期待を、manifest の `p1Outside`・`p1OutsideByGroup` とカタログから生成する小さな台本を `prepare` の前段に置く。Rust の拒否の行の期待は、`routing-manifest.json` の除外と診断の符号から作る。どちらも計画の `artifacts` に入れ、`expected-diff.json` の `draft` として固定する。
  - `_surface_rows` で `detail` から符号と一次位置を取り出す。`excluded` と `expectedRejection` のどちらで扱うかは、F-CONN の前に C16-3 に合わせて決める。
  - 自己検査に負例を一つ足す。期待の `code` が実際と違う Rust の拒否の行を、拒否することを確かめる。

### 中-2 J50-10 が承認した 600 秒の打切りを `notComparable` にする経路が無い

- 箇所: `scripts/check/formal_plan.py` の次の三か所。
  - `_budget_whole_part`（L.2679-2682）。timeout のときも `comparison="mismatched"` に固定する。
  - `_rows`（L.454）。`mismatched` は承認の照合より前に拒否する。
  - `_part`（L.530-536）。`budget-whole-inner` の子について `inventory["surface.json"]` を読み、終了 1 を要求する。timeout では `surface.json` が無いので `KeyError` になり、`_exit` は timeout で `_ComparisonFailure` を投げる。
- 問題: C16 の条件 4・checks.md 第3節の 7・detail.md の J50-10 は、承認があれば 600 秒の打切りを `notComparable` とし、ほかの失敗が 0 なら F-CONN を終了 0 にすると定める。今の台本は承認の有無を見ずに失敗にする。失敗を成功に数えない向きなので安全側ではある。しかし R30.33 の記録どおり候補でも 600 秒の打切りが再現すると、F-CONN を閉じるために実行の後で台本を変える必要がある。そうすると関係状態が変わり、引用の条件（07-03）も満たしにくくなる。
- 根拠: 読んで推した結果である。
- 修正案: `expected` に鍵 `budget-whole-inner`・`comparison=notComparable`・`reason=budgetWholeInnerTimeout`・`lean.status=unknown` の承認行があるときだけ、timeout の行を `notComparable` にする。`_part` では、承認があるときに限って timedOut の子と `surface.json` の欠けを許す。承認ありと承認なしの対を `_test_merge` か `_test_surface_verdicts` に足す。実装しない場合は、J50-10 の承認だけでは F-CONN を閉じられないことを計画に書く。

### 中-3 `formal-check` の退行試験がどの定期の検査でも走らない

- 箇所:
  - `crates/benitoite/tests/cli_process.rs` の L.12-14。`#[cfg(all(unix, feature = "formal-exchange"))] mod formal_check;` である。
  - `scripts/check.sh` は `formal-exchange` を指定しない。
  - `scripts/check/formal_plan.py` の `_stage_commands` の L.45-50。機能付きの `proof-rust-test` は `--example answer_proof_queries` だけを走らせる。`proof-rust-clippy` はコンパイルするだけである。
- 問題: `cli_process::formal_check::formal_check_reports_scope_host_and_reader_failures` は次のことを確かめる。
  - 範囲外で Lean を起動しない。
  - ホストの失敗・読み手の失敗・報告の欠けを、受理と区別する。

  ところがこの試験を走らせたのは R50.21 の手作業の一度（`47 passed`）だけである。R50.20 の行にある R50.21 の引き渡し（`sha256sum` の不在を模した偽の子の例を足すこと）も、足した後に走らせる入口が無い。
- 根拠: 読んで推した結果である。
- 修正案: `_stage_commands` に `cargo test -p benitoite --features formal-exchange --test cli_process formal_check` の段を加える。`_check_gate` では `test result: ok. [1-9]` を要求する。または check.sh の formal に分類する集合へ入れる。

### 軽-1 計画の `config.cargoFeatures` が書き出しの構成に効かない

- 箇所:
  - `formal_plan.py` の `_plan`（L.346）。欄の存在だけを確かめる。
  - `draft_full_plan.py` は `cargoFeatures=["formal-exchange"]` と書く。
  - `_stage_commands` の書き出しの段（`desugar-export`・`desugar-export-programs`・`coverage-export`・`standard-capture`・`budget-rust-export`・`interval-export-*`）は機能なしで起動する。
  - R50.21 の全件の書き出しの照合（改造の `r50/r50.21/results.md`「全件の書き出しの照合」）は `--features formal-exchange` で行った。
- 問題: 計画の記録と、実際の書き出しの構成が食い違う。R50.20 の行の中-4（全件の書き出しのビルドの構成を計画に固定する）の受け手になる具体の箇所である。
- 修正案: `cargoFeatures` を cargo の書き出しの段に適用するか、空でなければ拒否する。`_check_gate` か `_part` で、実行した argv と計画の値が一致することを照合する。

### 軽-2 merge・verify での不一致の終了値が C13 と違う

- 箇所: `formal_plan.py` の `_main` の L.3771-3776。`_rows` と `_part` の `_require` は `ValueError` を投げる。
- 問題: C13 と checks.md 第3節の 5 は、不一致・未承認の差を終了 1、形式の誤りを終了 2 と定める。`run` は `_comparison_exit` で 1 に写す。一方 `merge` と `verify` で見つかった P1 違反・未承認の差は終了 2 になる。成功に数えることはない。
- 修正案: 比較の失敗を表す `_require` を `_ComparisonFailure` に分ける。

### 軽-3 一巡が空でないことを機械で確かめていない

- 箇所: `formal_plan.py` の `_verify` と `named-final`。改造の `r50/units.md` の R50.20 の行（「未変換とバッチの両入口に照会を持つ実入力があることを確かめる」）。
- 問題: 全入力で照会が 0 件になっても、F-CONN は成功する。外部の照会が 0 件になった件（RV-R50.E-check、`k4`・`g3`・`opaque-wrapper-key`）があり、一巡の照合が空になる退行は起こりうる。
- 修正案: 合成で、`round>0` の proofRun が未変換の入口とバッチの入口に各 1 件以上あることを要求する。照会を持つと F-LOCAL で確かめた入力の鍵を固定する。

### 軽-4 任意の停止の使用数の下限がまだ台本に無い

- 箇所: `formal_plan.py` の `_verify_proof_run`（L.1771-1777）。上限を超えないこと（`not over`）だけを確かめる。
- 問題: R50.20 に引き渡した「比較用上限 − 1 以上」の条件は、対象版ではまだ実装されていない。F-CONN をこの変更の前に走らせると、変更後の verify との関係状態がずれる。
- 修正案: F-CONN の実行の前に実装し、境界の正負の固定例を自己検査に入れる。

### 軽-5 `formal-check` が交換の失敗の一部を「拒否」と表示する

- 箇所: `crates/benitoite/src/cli/formal_check/cycle.rs` の L.296-317。
- 問題: `stage=="failed"` かつ `!accepted` で、理由が `incomplete certificate query collection` のときは `rejected` と表示する。理由が `no progress…` のときも同じである。前者は照会の収集が完了しなかったことを表す。R50.17 の `generated-record-property` は、固定の証明書を拒否して収集が未完了になった例である。これを実入口の拒否として示すと、利用者が P1 の違反と取り違えうる。signatures.md 第5節は、実入口での拒否と、打切り・交換の失敗を区別することを求めている。終了値は 1 なので、受理には数えない。
- 修正案: 収集の未完了は `exchangeFailed` か `stopped` に分ける。`rejected` は、実入口の判定（`cover` か、照会なしの厳密な失敗）があるときに限る。

### 軽-6 manifest の旧い集計の欄が新しい範囲の規則と合わない

- 箇所: `exchange-manifest.json` の `programReports`（L.26549 付近の `surfaceCounts`、`desugarKnownDifferences`、`surfaceOutcomes`）と、同じ形の `named` の各行の `desugarKnownDifferences`。
- 問題: どの読み手もこれらの欄を読まない。値は R50 の前の数え方のまま残っている。`surfaceCounts` は生成入力を含み、`q11 1`・`mismatched 1`・`preparationFailure 10` である。`desugarKnownDifferences` は生成入力 7,000 件である。R50.20 が「独立期待で照合」するとき、出力に合わせて書き換えることになりかねない。
- 修正案: 範囲の規則から期待を作り直すか、履歴の欄として名前を変えて読み手が無いことを明記する。

### 軽-7 群ごとの P1 の状態の表に閉じ方の記載が欠ける

- 箇所: 改造の `r50/results.md` の群 B〜E の節。
- 問題: 次の四つの閉じ方が表から辿れない。
  - 群 B には P1 の状態の表が無い。R50.06 の二つの形は R50-L.03b で解いたと本文にあり、TODO-360 は終了 3 で P1 ではない。表から辿れることが望ましい。
  - 群 C の「範囲外 golden 24 件（受け手 R50.17・R50.21・F-CONN）」は、群 E の表で生成入力 1,000 件だけになり、golden 24 件の状態が消えた。
  - 群 C の「manifest の過不足（40 入力、受け手 R50.18a）」は、群 E の表に閉じた記録が無い。R50.18a の results.md の `added=40` で閉じている。
  - 群 D の「逆変の対照（受け手 R50.16c）」は、群 E の表に閉じた記録が無い。R50.16c の results.md の「枝・逆変の C2/C3」に、`open-range-top-callback` の拒否の記録がある。

  受け手の無いものは無かった。
- 修正案: 群 E の表に「前の群から閉じた行」として各行と根拠のリンクを足す。群 B に短い表を置く。

### 軽-8 範囲外の名前の判定が二か所にあり、相互の照合が無い

- 箇所:
  - `crates/benitoite/src/cli/formal_check.rs` の `outside_names`（L.351-391）と `exchange_material` の `outside_definitions`。
  - `formal/tests/p1_scope.py` の `outside_names` と `references`。
- 問題: 同じ規則を Rust と Python で別々に書いている。`formal-check` は、定義単位の `outOfScope` があるだけでも範囲外とする。P1 の規則（入力単位のカタログの名前）より広い。対象版の golden の対象内 390 件に、該当する入力は無い（集計で確かめた）ので、今は実害が無い。
- 修正案: 範囲外の 1,024 件と対象内の数件で、両実装の名前の列が一致することを `cli_process` の試験に足す。定義単位の範囲外は、別の表示の種別にする。

### 情報-1 `formal-exchange` の `serde_json/arbitrary_precision`

`formal-check` の二進は、既定の `benitoite` と serde_json の数の表現が違う構成でビルドする。型検査器の中の serde_json の使用（`typeck/decls.rs`・`typeck/mod.rs`・`typeck/interval/*`・`typeck/scope/measure.rs`）は観測の書き出しだけであり、受理と拒否の判定には関わらないことを読んで確かめた。Rust 側の判定は既定の `check` と同じと見てよい。

## R50.20（F-CONN）への申し送り

- F-CONN の前に要るもの: 重-1 の処置か設計者の了承、中-1 の期待の作り方と符号の欄、中-2 の承認経路（または「承認しても閉じない」の明記）、中-3 の段の追加、軽-1 と軽-4 の台本の変更。台本を F-CONN の後に変えると、全件の結果を新しい関係状態で引用し直すことになる。
- 第6節の各入口の判定は、上の処置を前提に、台本で確かめられる形になっている。`desugarDiff`・`builtinCheck`・`coverage`・`surfaceCheck`/`surfaceCheckAll`・区間・台本と manifest のそれぞれについて、`_check_gate`、`check_program_desugar`、`_rows`、`_verify_interval_data`、`_verify` が対応する。ただし「R50.09b の新規受理の全件」と「C16 の符号と位置の全件」は、今は台本に機械の検査が無い。どちらも R50.20 の確認の項目である。
