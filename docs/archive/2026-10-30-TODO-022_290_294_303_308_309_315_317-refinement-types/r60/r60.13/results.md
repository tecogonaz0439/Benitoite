# R60.13 の結果

基準 B_WORK は `eeda3e9844c4d1c6022853a705baf017248da3a3`（R60 の統合の枝 `m014/r60-int` の先頭。群 A と R60.09・R60.10 を取り込み済み）、作業ブランチは `m014/r60.13` である。単位の定義は [units.md](../units.md) の R60.13 の行、欄の形は [signatures.md](../signatures.md) 第2.1節、版の扱いは [detail.md](../detail.md) の J-R60-1（案 A）、欠けの読みは同書の第3.2節に従った。ビルドと試験は intelmacmini の作業木 `~/src/benitoite-m014/r613` で行い、手元（m4macmini）では走らせていない。

## 1. 再現（変更の前）

`uses File.Read["data/**"]`（起点 `{root}`）と `uses File.Read["{secrets}"]` を宣言上限に持つ `main` と `@test`、それを `benitoite test` の例と `benitoite` の実行の例（`output` の塊が空）に入れた doc のファイルを作り、基準の版の CLI に掛けた。入力の形は第4節の試験と同じである（試験の `based-root`・`secrets` の行と `based_and_secret_contracts_match_allowed_effects_by_name` の入力）。

| 経路 | 呼び方 | 基準の版 | 変更の後 |
|---|---|---|---|
| check の報告 | `check --report=json`、`test --check --report=json` | 終了 3（`status: internalError`、注記 `uninstantiated scope in checked entry contract`） | 終了 0。`bounds` は `[{"name":"File.Read","scope":{"kind":"all"}}]` |
| `run --allow-effects` | `run --allow-effects=File.Read` | 終了 3（同じ注記） | `{root}` は終了 0、`{secrets}` は終了 1（R0302。第2節） |
| `test --allow-effects` | `test --allow-effects=File.Read` | 終了 3 | `{root}` は終了 0、`{secrets}` は終了 1（R0302） |
| doc の例の準備 | `test --doc --allow-effects=File.Read`（test の例と run の例）、`test --doc --check --report=json` | 終了 3 | 実行は `{root}` が 0・`{secrets}` が 1（R0302）、報告は終了 0 |
| 不足の照合 | `run --allow-effects=Console.Write` | 終了 3（E0512 に届かない） | 終了 2、E0512 |

起点ごと 9 通り、計 18 通りの呼び出しのうち、基準の版では 18 通りが終了 3 だった。変更の後に終了 3 はない。

## 2. 原因と直し方

原因は detail.md 第3.2節の読みのとおりである。四経路が共有する `cli/inspection.rs::function_contract` が、宣言上限の各原子の範囲を `RangeIndex::absolute_range` で取り出し、`None` を `uninstantiated scope in checked entry contract` の `InternalError` にしていた。`absolute_range` は `RangeExpr::Based` と `RangeExpr::Secrets` にも `None` を返すので、検査を通った起点付きと secrets の原子が、開いた範囲変数と同じ扱いで内部エラーになっていた。経路ごとの違いは無く、check の報告（`inspect_main`・`inspect_tests`）、`run --allow-effects`（`cli/mod.rs` の `main_contract`）、`test --allow-effects`（`test_runner/mod.rs` の `compile_selected`）、doc の例の準備（`docs/prepare.rs` の `main_contract`・`inspect_tests`）が同じ関数から同じ誤りを受けていた。

直し方（共有の `function_contract` と `EffectSummary` だけを変え、経路ごとの回避は足していない）:

- `function_contract` は `RangeIndex::range` で範囲の式（`RangeExpr`）を取り出す。`None` になるのは範囲変数と節の範囲変数だけであり、その場合の内部エラーは残した。`indices_valid(0)` の検査も残した。
- `EffectSummary` の中身を `BTreeSet<(String, Range)>` から `BTreeSet<(String, RangeExpr)>` に変え、起点付きと secrets の原子を書いた形のまま持つ（非公開の欄。型の名前と公開の関数の形は変えていない）。
- `EffectSummary::value` は、新しい非公開の補助 `reported_scope` で `Based`・`Secrets` を `Range::Top` に写してから `scope_value` に渡す。写した後に同じになった原子（たとえば `File.Read` の Top と `File.Read["data/**"]`）は一つにまとめる。絶対の原子は今までどおり残す。J-R60-1 の案 A と signatures.md 第2.1節のとおり、`expanded`・報告の `schemaVersion`・`--version=json` の `formats` は変えていない。
- `--allow-effects` の照合（`effect_limit::check`）は `FunctionContract.effects`（名前）だけを読むので変えていない。起点付きの原子は名前で照合される。

### 2.1 変えた関数と行数（`git diff --numstat eeda3e98`）

| ファイル | 追加 | 削除 | 関数・項目 |
|---|---:|---:|---|
| `crates/benitoite/src/cli/inspection.rs` | 23 | 3 | `EffectSummary`（中身の型）、`EffectSummary::value`、`reported_scope`（追加、非公開）、`function_contract`（範囲の取り出し） |
| `crates/benitoite/tests/cli_process/scoped_reports.rs` | 221 | 5 | 第4節 |

## 3. 受け持ちの確かめ

signatures.md 第3節の `cli/inspection.rs` の行は .13・.14 にまたがる。units.md の R60.14 の行が `ContractAtom`・`contracts_value`・`CheckObservation` を受け持つので、この単位は `bounds` の `all` と内部エラーの解消までとし、`contracts` の欄・`ContractAtom`・`FunctionContract.atoms` は足していない。`EffectSummary` が書いた形の `RangeExpr` を保つので、.14 が原子の範囲を取り直す必要はない。

## 4. 足した試験と、四経路・起点ごとの対応

試験は全て `tests/cli_process/scoped_reports.rs` に置いた。test-audit の作成時の関門に従い、check・test・doc の報告と run・test の許可は、既存の表の試験 `declared_bounds_preserve_normal_forms_in_all_report_readers` に行を足して確かめる。表の試験に無い経路（doc の二つの入口の許可、四つの入口の E0512、依存）だけを新しい試験にした。

| 試験 | 入力 | 確かめること |
|---|---|---|
| `declared_bounds_preserve_normal_forms_in_all_report_readers`（行の追加 7 件） | `based-root`（`data/**`）・`based-root-explicit`（`{root}/data/a`）・`based-cwd`（`{cwd}/data/**`）・`based-home`（`~/notes.txt`）・`based-work`（`{work}/out/**`）・`secrets`（`{secrets}`）・`based-mixed`（`data/**`・`{secrets}`・`/data/a`） | check の報告・`test --check` の報告・doc の test 例の報告で、`targets[..].effects` と `aggregateEffects` が `bounds: [all]`（`based-mixed` は `all` と `pathExact /data/a` の二つ）になること。`run --allow-effects=File.Read`・`test --allow-effects=File.Read` が、`{root}`・`{cwd}`・`~` は終了 0、`{work}`・`{secrets}` は R0302 の終了 1 になること（E0512 と内部エラーにならない） |
| `based_and_secret_contracts_match_allowed_effects_by_name`（追加） | `{root}` と `{secrets}` の main・`@test`、その doc の test 例と run 例 | doc の二つの入口で `--allow-effects=File.Read` が許可されること（`{root}` は 0、`{secrets}` は R0302 の 1）。run・test・doc の test 例・doc の run 例の四つで、`--allow-effects=Console.Write` が終了 2・E0512・注記 `effects not allowed: File.Read` になること |
| `dependency_based_contracts_report_from_the_entry_root`（追加） | 依存のパッケージ `Tk`（`deps/kit`）の `load` が `uses File.Read["data/**"]`、入口の main が同じ宣言で `Helper.load()` を呼ぶ | check の報告が入口の契約だけを `bounds: [all]` で示すこと、`run --allow-effects=File.Read` が終了 0、`--allow-effects=Console.Write` が E0512（O095 の「依存の報告の試験」） |

表の行の結末を書くため、試験の中に `Ran`（`Returned`・`Unregistered`）と補助 `assert_allowed_run` を足した。表の実行には `HOME` を一時ディレクトリに固定する `env("HOME", …)` を足し、`~` の行が試験の環境の `HOME` の有無に依らないようにした。既存の行の結末は全て `Returned` で、既存の期待は変えていない。

退行の確かめ: 作業木の `inspection.rs` だけを基準の版に戻して `cargo test -p benitoite --test cli_process scoped_reports` を走らせ、足した・変えた 3 件が失敗し（表の試験と依存の試験は `report` の終了 0 の確かめ、E0512 の試験は終了 2 の確かめで、いずれも終了 3 を受けた）、既存の 3 件が通ることを確かめた。戻した後は 6 件とも通った。

## 5. 受理と E0512 の判定が変わらないことの確かめ方

- 型検査（受理・拒否）は変えていない。変えたのは CLI の `cli/inspection.rs` だけであり、`typeck`・`types` は触れていない。
- E0512 の判定は `effect_limit::check` が `FunctionContract.effects` の名前だけを読む。`effects` の作り方（`effect_name` による名前と、`BuiltinEffectId` での重複の除去）は変えていない。第4節の E0512 の試験が四つの入口で名前だけの照合を確かめ、表の試験の既存の行（絶対の範囲・endpoint など 11 件）が許可の結果の不変を確かめる。
- 既存の報告の期待（`scoped_reports.rs` の既存の行、`cli_process`・`test_command`・`desugar_export` の報告の試験）は変えずに通った（第7節）。`tests/desugar_export/range-sources/report-expected.json` は絶対の範囲だけを持ち、読み手は `formal/tests/test_range_sources.py` と `scripts/check/formal_interval.py` である。この単位の変更は絶対の範囲の表示を変えないので、その期待も変わらない。

## 6. ゴールデンと報告の期待

書き直した・足したゴールデンと報告の期待のファイルはない（`testdata/`・`tests/**/expected*.json`・`report-expected.json`・生成 Skill の `crates/benitoite/skill/references/` の差分は 0 件）。R60.23 に渡す新旧の大きさと SHA-256 の行はない。`BENITOITE_BLESS=1` の作り直しと `gen_skill` の作り直しは要らなかったので行っていない（work の `skill_generated` が生成物の不変を確かめた）。

## 7. 検査

| コマンド | 終了 | 外側の時間 |
|---|---|---|
| `bash scripts/check.sh --level work --base eeda3e9844c4d1c6022853a705baf017248da3a3 --test cli_process --test test_command --test desugar_export --dry-run` | 0。選択は fmt・lint_default・lib_default・tests_related（cli_process・test_command・desugar_export）・source_rules・skill_generated・spec_tally | — |
| `bash scripts/check.sh --level work --base eeda3e9844c4d1c6022853a705baf017248da3a3 --test cli_process --test test_command --test desugar_export` | 0（`selected checks passed`。lib 2165 passed・34 ignored、cli_process 50・desugar_export 100（4 ignored）・test_command 52 passed。検査した木は `4acf2f58e3ddf1fadd7817e1af7c4a7826649873`（コード変更のコミット `6e577f835` の木と同じ）） | 820 秒（最大常駐 6.2 GB） |

golden を変えていないので `--test golden` は足していない。

作業の外側の時間は約 30 分（04:30〜05:00 JST。intelmacmini のビルド・試験の待ちを含む）。

## 8. 計画からのずれと推す案で進めた点

- `bounds` で all に写した後に同じになった原子を一つにまとめた。06-01 は「`bounds` には構造上異なる原子をそれぞれ残す」と定めるが、写した後の同じ `{"name":"File.Read","scope":{"kind":"all"}}` を並べても受け手に新しい情報が無く、精密な原子は .14 の `contracts` が示すためである。まとめずに並べる案に戻すなら `EffectSummary::value` の一行で済む。
- `{secrets}`・`{work}` を宣言した入口の実行は、この版の実行がそれらの起点を登録しないので、照合を通った後に R0302（終了 1）で止まる（02-09「パスの起点の固定と実行の準備」）。units.md の完了の条件「終了 3 にならない」は満たすが、終了 0 ではないので、試験は R0302 の終了 1 を期待した。
- 試験は units.md の「起点ごとに一件の check の報告の試験」を、既存の表の試験の行として足した（test-audit の作成時の関門の「表の形の試験に行を足す」）。新しい試験関数は 2 件である。

## 9. 申し送り

- .14: `EffectSummary` が書いた形の `RangeExpr` を持つようになった。`contracts` の `scope.kind` の七種と `observed` は、`function_contract` で `ContractAtom` を作るときに同じ `RangeIndex::range` から取れる。
- .22: 06-01「main の非実行の検査報告」の `bounds` の節に、起点付きと secrets の原子を `all` で示すこと（signatures.md 第2.1節）と、写した後に同じになった原子をまとめること（第8節の一つ目）を書く。
- `RangeIndex::absolute_range` は `examples/derive_inventory/ranges.rs` が使い続けているので残した。
