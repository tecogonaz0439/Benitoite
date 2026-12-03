# R60.11a の結果（E0519 の人向けの文と機械向けの欄）

2026-11-27。ブランチ `m014/r60.11a`、基準 `27db19c36acfe72242b978c6a6fd1a3bf6bb77a6`（`m014/r60-int` の先頭）。実装のコミットは `26b59ef196550dea25392d04f59aed59b870ceff`。ビルドと試験は mpgz690edgew の作業木 `~/src/benitoite-m014/r611a`（`CARGO_TARGET_DIR` なし、`MemoryMax=24G`）で行った。

## 1. 検査

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 基準の版の CLI のビルド（開始版の注記の採取用） | `cargo build -p benitoite --bin benitoite` | 0 | 187 秒 |
| 局所の lib | `cargo test -p benitoite --lib typeck::scoped_calls_tests` | 0（27 件成功） | 177 秒（ビルドを含む） |
| 関係する統合試験（作業の途中） | `cargo test -p benitoite --lib typeck::scoped_calls_tests::scope_data_matches` と `cargo test -p benitoite --test scoped_calls --test scope_annotations --test cli_process --test desugar_export --test golden` | 0 | 338 秒 |
| 作業末の検査の 1 回目 | 下の行と同じ | 1（lint_default。lib の試験の補助の添字 3 か所が `clippy::indexing_slicing`） | 66 秒 |
| 作業末の検査の 2 回目 | 下の行と同じ | 1（lib_default。`typeck::pattern_ext::tests::deep_list_patterns_stay_within_the_normal_stack` がスタックの溢れ） | 115 秒 |
| 深いパターンの試験（直した後） | `cargo test -p benitoite --lib typeck::pattern_ext` | 0（17 件） | — |
| 作業末の検査（3 回目。同じ指定の `--dry-run` で fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally が選ばれることを確かめた） | `bash scripts/check.sh --level work --base 27db19c36acfe72242b978c6a6fd1a3bf6bb77a6 --test golden --test scoped_calls --test cli_process --test scope_annotations --test desugar_export --test skill_docs` | 0 | 471 秒 |
| 段のスタックの測った大きさ（`Diagnostic` の大きさを変えたので足した。07-03 の深い再帰の形の変更、checks.md 第7節） | `cargo test -p benitoite --lib stages_fit_the_measured_stack_ -- --include-ignored` | 0（10 件） | 166 秒 |

ゴールデンは `BENITOITE_BLESS=1` で作り直していない。`testdata/` に E0519 を含む `.diag.json` は開始版で 0 件であり、`data` の欄は E0519 にだけ付くので、作り直しの要る `.diag.json` は無い。作り直さない `cargo test --test golden` が成功したことで、書き直した・足した `.diag.json` が 0 件であることを確かめた（R60.23 へ渡す一覧は空）。

## 2. 公開の診断の JSON の `data`

E0519 の全ての診断に、任意の欄 `data` を置く（JSON Lines と検査報告・テストの報告の `diagnostics`。どちらも `diag::render::render_json_line` を通る）。文章の形式には出さない。ほかの符号の診断には欄が無い。

```json
"data":{"scope":{"role":"widen","reason":"notCovered","definition":"sample","surfacePreorder":6,
  "required":["[\"/data/**\"]","[\"/data/a\"]"],"known":["[\"/data/**\"]"],"uncoveredAtom":null,
  "source":"successfulCheck","budget":null}}
```

| 欄 | 値 |
|---|---|
| `role` | `check`・`projection`・`widen`（Scope の必須の判定）、`effect`（効果の被覆）、`admission`（範囲付きの呼び出しの範囲の許容） |
| `reason` | `notCovered`・`atomicCoverOnly`・`unknownSource`・`budgetExceeded` |
| `definition` | 拒否した呼び出しを囲む定義の名前。主モジュールの定義は先頭の点を除く（`.sample` → `sample`）。実装のメソッドは鍵の形（`%impl:1:0:project`）のまま。Scope の規則の判定のほかは null |
| `surfacePreorder` | 表層の先行順の番号。番号付けが止まった定義と、規則の判定のほかは null |
| `required` | 範囲の並び。各要素は人向けの注記と同じ範囲の表示（`["/data/**"]`・`[R]`・`["{root}/a"]`）、全ての対象（Top）は null。拡大は元・行き先の順。効果の被覆は周囲の同じ名前の原子の範囲。分からなければ並び全体が null |
| `known` | 局所の規則が選んだ範囲の並び（効果の被覆は流入する原子の範囲）。形は `required` と同じ |
| `uncoveredAtom` | 覆われなかった効果の原子の表示（`File.Write["/data/**"]`）。効果の被覆のほかは null |
| `source` | `literalConditions`・`unknownConditions`・`noProvenance`・`numberingStopped`・`analysisBudget`・`effectFlow`・`successfulCheck` |
| `budget` | 超えた予算の配列（超えていなければ null）。各要素は `{"analysis": "legacy"｜"at"｜"numbering", "resource": "operations"｜"items"｜"events", "scope": "body"｜"whole", "limit": 整数}` |

Rust の型は `diag/data.rs` の `DiagData::Scope(Box<ScopeData>)` で、`Diagnostic.data: Option<DiagData>` が持つ（signatures.md 第3節）。描画は `diag/render.rs` の `append_json_data` だけが読む。判定の手続き（`proof`）にも型検査にも依存しない。

## 3. 注記の鍵ごとの新旧の文と `data`

E0519 の表（`diag/codes.rs`）と `typeck/text.rs` の変更。逆引用符は表の字面のとおり。

| 鍵 | 開始版 | 新しい文 | `data` |
|---|---|---|---|
| 主位置のラベル（規則の判定・範囲の許容） | `` `{effect}` is not covered by `the annotated scope contract (requiredUpperBound)` `` | 新しい鍵 `scope_label`: `the annotated scope does not cover the checked scope` | — |
| ラベル（効果の被覆） | `` `{effect}` is not covered by `{expected}` `` | 変えない | — |
| 主文 `scope_check` | ``the scope arguments of the annotated contract for check `{effect}` (requiredUpperBound) do not cover the scope selected by the local Scope rule (knownUpperBound) ({reason})`` | ``the annotated scope for check `{effect}` does not cover the scope selected for this call ({reason})`` | `role`・`reason` |
| 主文 `scope_projection` | 同上の projection | ``the annotated scope for projection `{effect}` does not cover the scope selected for this call ({reason})`` | 同上 |
| 主文 `scope_widen` | ``…for widening `{effect}` (requiredUpperBound) do not satisfy scope coverage for the locally selected source (knownUpperBound) and the destination ({reason})`` | ``the annotated scopes for widening `{effect}` do not satisfy scope coverage for the scope selected for the source and the destination ({reason})`` | 同上 |
| `scope_rule` | `the scope arguments of the annotated contract (requiredUpperBound) must cover … (knownUpperBound); …` | `the annotated scope arguments must cover the scope that the local Scope rule selects for this call; for widening, the destination must also cover the source contract` | — |
| `scope_numbering`・`scope_budget_legacy`・`scope_budget_at` | 内部の語なし | 変えない（`whole operations limit` などの字面を保つ） | `budget` |
| `atomic` | `…atoms (requiredUpperBound) have the same name, but no one atom covers the incoming scope (knownUpperBound); …` | `two or more closed surrounding atoms have the same name, but no one atom covers the incoming scope; coverage by their union is not checked` | `reason` |
| `uncovered` | `no one surrounding atom of the same name (requiredUpperBound) covers the incoming scope (knownUpperBound)` | `no one surrounding atom of the same name covers the incoming scope` | `reason` |
| `unknown` | `the incoming scope (knownUpperBound) is Top (all targets); only a surrounding Top atom of the same name in requiredUpperBound covers it` | `the incoming scope is Top (all targets); only a surrounding Top atom of the same name covers it` | `reason` |
| 欄名付きの `reason: {reason}`（規則の判定） | `reason: notCovered` など | 新しい鍵 `reason_not_covered`: `the annotated scope does not cover the scope selected for this call`／`reason_unknown_source`: `the scope of this value is not known here, so this call selects Top (all targets)`／`reason_budget`: `the scope of this value is not known here because the local Scope analysis exceeded its limit, so this call selects Top (all targets)`／`reason_numbering`（番号付けの停止）: `the scope of this value is not known here because Scope numbering stopped, so this call selects Top (all targets)` | `reason` |
| `requiredUpperBound: …`（規則の判定） | `requiredUpperBound: ["/data/**"]`、拡大は `requiredUpperBound: source […]; destination […]` | `required`: `the annotated scope is {required}`／`required_widen`: `the annotated scope is {source} for the source and {destination} for the destination`。範囲は逆引用符で囲み、Top は `Top (all targets)` の語 | `required` |
| `knownUpperBound: …`（規則の判定） | `knownUpperBound: Top (all targets)` など | `known`: `the scope selected for this call is {known}` | `known` |
| `source: …`（規則の判定） | `source: literal check conditions`・`source: no local provenance …` など | 欄名を除いた文。リテラルは `the selected scope comes from literal check conditions`（`text::SCOPE_LITERAL_SOURCE`）。ほかの四つの文は変えない | `source` |
| `source: successful check in {definition} at surface preorder {n}` | `source: successful check in .sample at surface preorder 0` | `success_source`: ``the checked value comes from a successful check in `sample` ``（検査の位置は既存の補助の位置が示す） | `source: successfulCheck` |
| `scope call: {definition} at surface preorder {n}`・`…; budget exceeded; surface preorder unavailable` | `scope call: .sample at surface preorder 16` | `call_definition`: ``this call is in `sample` ``。実装のメソッドは `impl_method`: ``the method `project` of an implement block`` | `definition`・`surfacePreorder` |
| 効果の被覆の `reason`・`requiredUpperBound`・`knownUpperBound`・`uncoveredAtom`・`source` の五つの注記 | `reason: notCovered`、`requiredUpperBound: File.Read["/data/**"]`、`knownUpperBound: File.Read["/**"]`、`uncoveredAtom: File.Read["/**"]`、`source: the effect flowing from this call or expression` | 一つにまとめる。`uncovered_atom`: ``the effect `{atom}` flowing from this call or expression is not covered``。理由は直前の `atomic`・`uncovered`・`unknown` の文、上限はラベルが示す | `reason`・`required`・`known`・`uncoveredAtom`・`source: effectFlow` |
| 関数型の効果の行の位置（新しい鍵 `effect_row`） | なし | ``required by the effects of the function type, which must cover `{atom}` ``。関数型の比較から生じた効果の制約（`solve.rs` の型の組を持つ制約）のときだけ付ける。R60.05 の `RefinePosition::EffectRow` の文と同じ語（RV-R60.A の処置の申し送り） | — |
| `declared`・`scopes`・`top`・`top_write`・`top_endpoint`・`scope_unknown`・`scope_check_unknown`・`scope_coverage`・`scope_numbering_help`・`scope_budget_help` | 内部の語なし（一件ずつ確かめた） | 変えない | — |
| 範囲の許容の誤り（`text::scope_admission_diagnostic`） | ラベルに `(requiredUpperBound)`、注記は `scope_rule` だけ | ラベルを `scope_label` に替え、`scope_rule` の新しい文 | `role: admission`・`reason: notCovered`、ほかは null |

主文の末尾の `({reason})`（理由の名前）は残した（第6節の 1）。人向けの文（主文・ラベル・注記・修正案）に `requiredUpperBound`・`knownUpperBound`・`uncoveredAtom`・`surface preorder` と、主モジュールの空の名前による先頭の点（`` `.`` に英字が続く形）は 0 件である（lib の `assert_plain_scope_text` と第4節の比較で確かめた）。

## 4. 開始版との一致の確かめ

二つの方法で確かめた。

1. lib の試験 `typeck::scoped_calls_tests::scope_data_matches_the_start_version_fields`。27 の入力（`tests/desugar_export/` の E0519 の入力 11 本と、効果の被覆・検査・射影・拡大・範囲の許容・番号付けの停止・予算の超過・実装のメソッド・関数型の効果の行の入力 16 本）について、開始版の CLI が出した補足欄の字面（`reason: …`・`requiredUpperBound: …`・`knownUpperBound: …`・`uncoveredAtom: …`・`scope call: …`）を期待にそのまま置き、`data` から同じ字面を組み立て直して全件一致を確かめる。主文の `({reason})` も比べる。
2. 開始版と新しい版の CLI を同じ入力に掛けて比べる台本 [compare.py](compare.py)。入力は `crates/benitoite/{tests,testdata,examples}` の全ての `.bnt`（1,212 本）のうち開始版で E0519 を出す 11 本と、[probes/](probes/) の 17 本と大きな生成入力 3 本（下の表）である。E0519 は開始版・新しい版とも 29 件で、全件で理由・上限・既知の範囲・覆われない原子・出どころ・定義名・番号・予算が一致し、符号の並び・終了状態・主位置・補助の位置も同じだった（不一致 0 件）。結果は [compare.json](compare.json)（`Box` に替える前と整形の前のビルドで採った。どちらも出力を変えない。72,463 バイト、SHA-256 `ec37ea2f853295302c2ba1649a48afdcb5973d6d6e6c66397ec40cc0147634f9`）。

| 置かなかった大きな入力 | 大きさ | SHA-256 | 作り方 |
|---|---:|---|---|
| `at-budget.bnt` | 361,681 | `0ece0c28a003d0108c4f6d144376a3da11ede8dd154bb97060f6ebed5a4d91be` | lib の `top_required_conflicts_are_reported_as_scope_rejections` の予算の入力と同じ生成（末尾に空の `main`） |
| `local-budget.bnt` | 34,999 | `f7d942f1227f233c3a67afa4731f309441955e5fb3695641c85907c5a280aeb0` | `tests/cli_process/scoped_diagnostics.rs` の `local-budget` と同じ生成 |
| `retained-budget.bnt` | 34,984 | `49fb9673e87d1d525cfb5b79808232b2e21591ee6e7bd26e6c282e31c9692436` | `tests/scoped_calls.rs` の `retained` と同じ生成 |

## 5. 読者の直しと R60.11b への申し送り

この単位で直した Rust の読者: `typeck/scoped_calls_tests.rs`（理由の照合 5 か所と 2178・2287 行の二つの試験）、`tests/cli_process/scoped_diagnostics.rs`（166・197・214・229・235・242 行）、`tests/scope_annotations.rs`（849〜880 行）、`tests/desugar_export/named.rs`（2111・2192 行）、`tests/scoped_calls.rs`（226・371・441・452 行）。範囲の書き出しの診断（`tests/desugar_export/range_sources.rs` の `rust-observed.json`、`tests/desugar_export/at_entry.rs` の観測）に、公開の JSON と同じ `data` の欄を足した（`notes` は残す）。

台本の読者は変えていない。次の値は注記から消えたので、R60.11b が `data` から読むように直す。

| 読者 | 開始版で読む値 | `data` で同じ値を読む方法 |
|---|---|---|
| `formal/tests/test_range_rejections.py` 275 行 | `rust-observed.json` の診断の `notes` の `reason: {reason}` | `diagnostic['data']['scope']['reason']` |
| 同 276 行 | `knownUpperBound: Top (all targets)` | `diagnostic['data']['scope']['known'] == [None]` |
| 同 333 行 | `reason: {reason}` | `data.scope.reason` |
| 同 338 行 | 正規表現 `scope call: \.sample at surface preorder ([0-9]+)` | `data.scope.definition == 'sample'` と `data.scope.surfacePreorder` |
| 同 341〜352 行 | `knownUpperBound: ` の注記が一つで、`Top (all targets)` か JSON の文字列の配列 | `data.scope.known` の長さが 1。要素が null なら Top、そうでなければ `json.loads(要素)` が開始版の `json.loads(注記の値)` と同じ配列になる（要素は開始版の注記の値と同じ範囲の表示） |
| `formal/tests/test_range_sources.py` 217 行 | 公開の CLI の報告の `diagnostics[].notes` の `reason: {reason}` | 同じ報告の `diagnostics[].data.scope.reason`（入力源は変えない） |
| `scripts/check/formal_plan.py::_whole_budget_diagnostic` | 主文か注記の `whole operations limit` | 注記の文を保ったので今も読める。`data` に移すなら `data.scope.budget` に `scope == "whole"` かつ `resource == "operations"` の要素がある（`analysis` は `legacy` か `at`） |

`formal_plan.py` の自己検査の固定の観測（5354・5358・5628 行）は文字列の注記を作るだけなので、読み方を `data` に移すときに同時に直す。

承認済みの期待と比較の表のうち、E0519 の注記の文を証拠に固定するもの（R60.23・K10 へ）:

| 対象 | 件数 | 内容 |
|---|---:|---|
| R50.20c の `expected.json` | 1 行 | `golden/budget-whole-inner`（`reason: budgetExceeded`）。証拠 `r50/r50.20p/evidence/fconn-4-part.redacted.json`（4,497 バイト）が開始版の注記（`requiredUpperBound`・`knownUpperBound`・`surface preorder`・`reason: `・`scope call`・`whole operations limit`）を含む。証拠の再採取では新しい文と `data` になる |
| `tests/desugar_export/` の表（`at-entry/cases.json`・`range-sources/expected.json`・`range-budget/expected.json`・`refinement-cases.json`・`entry-acceptance/cases.json`） | 0 行 | 理由は欄 `reason` と主文の `({reason})` で照合しており、注記の文を固定しない |
| ゴールデンの `.diag.json` | 0 件 | E0519 を含むものが無い |

## 6. 計画からのずれと推す案で進めた点

1. 主文の末尾の `({reason})`（`notCovered` などの理由の名前）は残した。signatures.md 第1.5節の表は主文の理由を挙げておらず、02-10 の【決定】が主文に理由を示すと定め、`tests/desugar_export/at_entry.rs` と lib の試験が主文の理由を読むためである。人向けの文で理由の名前を見せるかは .22 か設計者に回す。
2. 主文の型板の案（``…(`{required}`) does not cover … (`{known}`)``）は採らず、範囲は注記 `required`・`known` に置いた。範囲は組み立ての後の解析で求めるので、主文に埋めると組み立ての順を変える必要があるためである。
3. `data` の範囲の要素は、注記と同じ範囲の表示（`["/data/in/**"]`）とした。signatures.md 第4節の例は要素を `"/data/in/**"` と書くが、端点の範囲（ホストとポートの二要素）・範囲変数（`[R]`）・起点付きの範囲を一つの規則で失わずに表せるのは表示の字面だけであり、開始版の読者（`json.loads(注記の値)`）と同じ読み方で値を得られる。
4. `budget` は配列とした（第4節の例は一つのオブジェクト）。旧の由来の解析と At の解析が同時に超えることがあり、番号付けの停止も同じ欄に置くためである（`analysis: "numbering"`、`resource: "events"`、`scope: "whole"` を足した）。
5. `role` に `effect` と `admission` を、`source` に七つの値を決めた（第4節の例は `role: "check"`・`source: "…"` だけ）。
6. 実装のメソッドの `definition` は内部の鍵の形（`%impl:…`）を残し、人向けの文はメソッドの名前で示す。同じ名前のメソッドを区別するためである。
7. 効果の被覆の欄名付きの五つの注記は一つの文にまとめた。理由は直前の説明の文が、周囲の上限はラベルが既に示すためである。注記の数は変わるが、符号・件数・主位置は変えていない。
8. 番号付けの停止に、予算の超過と別の理由の文（`reason_numbering`）を足した。番号付けは局所の解析の予算でないためである。
9. 関数型の効果の行の位置の注記 `effect_row` を足した（R60.05 の申し送り）。
10. 新しい型と描画のため、単位の編集の欄の外の `diag/render/tests.rs`・`external/check.rs`・`modules/mod.rs`・`resolve/collect.rs`・`runtime/report.rs` の `Diagnostic` の構造体のリテラルに `data: None` を足した。組み立ての後の注記の文を `diag::codes` の表から作る補助 `diag::extra_text` を `diag/mod.rs` に足した。
11. `gen_skill` の出力で、生成 Skill の `diagnostics.md` の W0406 の節の前の空行が一つ増えた。基準の版の `diagnostics.md` が生成の出力と一行違っていたためで、R60.10 の追加（W0406）と取り込むときに衝突しうる。

## 6.1 失敗と修正

- 1 回目の work: lib の試験の補助 `assert_plain_scope_text` の `w[0]` などの添字が `clippy::indexing_slicing` に当たった。スライスのパターンに替えた。
- 2 回目の work: `DiagData::Scope` が `ScopeData` を値で持っていたので `Diagnostic` が大きくなり、診断を値で返す再帰（パターンの検査）の枠が増えて、深いリストのパターンの試験（`deep_list_patterns_stay_within_the_normal_stack`）がスタックを溢れた。`DiagData::Scope(Box<ScopeData>)` とし、`Option<DiagData>` を一語の大きさに戻した（型と欄の名前は signatures.md 第3節のまま）。スタックの大きさを変えて通すことはしていない。

## 7. 申し送り

- .22（設計書）: 02-10 の E0519 の補足欄の【決定】（欄名付きの注記、`notes` に同じ内容を残すこと、欄の表と順序、「主文と規則の説明でも … requiredUpperBound … と区別する」）を、第3節の文と第2節の `data` の形に改める。02-10「JSON の形式」に任意の欄 `data` と「文章の形式と JSON の形式は同じ内容」の例外を書く。02-05 の 126 行の E0519 の注記の記述も照らす。第6節の 1 の主文の理由の名前の扱い。
- R60.11b: 第5節の読者の表。範囲の書き出しは `data` を既に含む。
- R60.23・K10: 第5節の承認済みの期待の 1 行。書き直した・足した `.diag.json` は 0 件。
- R60.12: E0519 の残りの文言（範囲が決まらないこと・At への案内）は、第3節の鍵と `data` の形に合わせて足す。

## 8. mpgz690edgew に残したもの

`~/src/benitoite-m014/` の `r611a`（作業木、ブランチ `m014/r60.11a`）、`r611a-base.bundle`・`r611a-c1.bundle`、`r611a-probes/`（開始版と新しい版の CLI、入力、比較の結果、差分）、`r611a-build0.*`・`r611a-t1.*`・`r611a-work.*`（台本と記録）。ほかのディレクトリは変えていない。
