# V10.09 交換テストの定数の証明手数上限

## 原因と修正

候補 `a1daf115c75c067dacf516e6d17eaf6e847b60bb` の全比較で、`batch4-independent` の 10 件と `extensible-independent` の 8 件が、目的の診断より先に `missing exchange field: effectiveProofSteps` で失敗した。コミット `eb75fac61` で corpus 21 の定数にもこの欄が必須になったが、Python で追加する手書きの定数に欄がなかった。

| ファイル | テスト | 変更と読み取り順から確認した結果 |
|---|---|---|
| [test_batch4_exchange.py](../../../../../formal/tests/test_batch4_exchange.py) | `test_constants_reject_builders` | 2 種類の定数に `null` を追加した。本体直下の `builderOp` と `ite` の枝の `builderBind` は、定数本体の再帰検査で `source match/binding in constant` となる。4 入口で各 2 件。 |
| 同上 | `test_integer_readers_and_aliases` | corpus 21 の定数に `null` を追加した。値は `-9223372036854775809` と `9223372036854775808` のままで、整数の検査で `integer outside i64` となる。網羅性の 2 形式と型の別名の入力は変更していない。 |
| [test_extensible_exchange.py](../../../../../formal/tests/test_extensible_exchange.py) | `test_constants_cannot_hide_source_matches_or_bindings` | 2 種類の定数に `null` を追加した。`paren` の内側の `matchE` と、`paren` 内のラムダ本体の `lastPat` は、定数本体の再帰検査で同じ診断となる。4 入口で各 2 件。 |
| 同上 | `test_body_and_constant_packages_are_required` | 追加で見つかった欠落。定数の負例に `null` を追加した。`exactFields` は先に `package` の欠落を報告するため、従来も期待どおりだった。意図して欠かす欄を `package` のみにした。関数の負例は変更していない。 |

Python の `None` は JSON の `null` になる。これらの手書き入力では宣言元の上限を選択していないため、独立入力で許される `null` を使った。Rust が型検査した入力では、`typeck::consts` が宣言位置の検査で選択した上限を `selected_constant_proof_steps` に保存する。`formal_check` とテストで共用する書き出し側の `ConstantTable::json` は、版付きの文書にその値を整数で書く。[consts.rs](../../../../../crates/benitoite/src/typeck/consts.rs) [formal_check.rs](../../../../../crates/benitoite/src/cli/formal_check.rs) [exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs)

Lean の `SurfaceDef` と `ConstantEntry` は上限を `Option Nat` で保持する。`Version.lean` の `mapInputSurfaces` と `mapInputConstants` は、corpus 21 では欄の省略を認めない。`readEffectiveSteps` が受理するのは `null` と 1 以上 `u64::MAX` 以下の整数である。表層本体の `header.proofSteps` に明示値がある場合は実効値と一致させる。`Convert.lean` の `SurfaceDef.validateMethodProofSteps` は JSON を経ない実装メソッドでもこの一致を検査する。`Convert.lean` の `expandConstant` は定数を宣言型で包み、`ConstantProofSteps.collect` はその展開位置に宣言元の上限を対応付ける。検査器の `constantProductionSteps` は、選択値がない定数に継承値を用いる。[交換形式の説明](../../../../../formal/README.md#状態) [Syntax.lean](../../../../../formal/Benitoite/Exchange/Syntax.lean) [Version.lean](../../../../../formal/Benitoite/Exchange/Version.lean) [Convert.lean](../../../../../formal/Benitoite/Exchange/Convert.lean) [ConstantProofSteps.lean](../../../../../formal/Benitoite/Exchange/ConstantProofSteps.lean) [検査器の入力](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInput.lean)

4 入口は共通の `StandardDocument.readInputs` から `V19.readCorpus` を呼ぶ。読み取りの順は版と標準表の照合、必須欄を含む構文の検査、整数の範囲の検査、範囲とメタデータの検査、定数本体の検査である。`null` で通過するのは必須欄の検査であり、本体や整数値は変えていない。終了値 2 と期待する診断の検査も変更していない。[StandardCatalog.lean](../../../../../formal/Benitoite/Exchange/StandardCatalog.lean) [Version.lean](../../../../../formal/Benitoite/Exchange/Version.lean)

## 調査範囲と変更しなかった入力

`formal/tests/` 配下の Python 30 本と JSON 50 本を調べた。固定 JSON のうち、現行の corpus は batch2〜batch5・extensible・named の `corpus.json` と try の `corpus20.json` の 7 本である。この 7 本の `constants` はすべて空で、`scope.inScope.surface` の 129 本体には有効な欄があった。版 22 以降の固定 corpus はなかった。

| 調べた入力 | 変更しなかった理由 |
|---|---|
| `try-exchange/corpus.json` | 内容は版 17 で、11 本体に欄はない。Rust の lib が表層と期待コアの照合に使う旧資料であり、Python から Lean へ渡す文書は内容が版 21 の `corpus20.json` である。旧版拒否用に Python が版を書き換える負例も、版の検査が先に断るので変更しなかった。 |
| 名前付きの手書き本体、extensible の上位クラス用の単位、width、range と range の拒否入力 | 本体を追加する箇所にすでに `null` があり、定数は空である。range の拒否入力も `test_range_exchange.py` の本体の組み立てを共用する。 |
| `certificate_scan_inputs.py` と証明書の検査・再検査・レコード射影 | 共通の `fn` が `header.proofSteps` と揃えた値を、未指定なら `null` を書く。`row` の定数は空である。`certificate_scan_inputs.py` の冒頭は「Corpus 20」と記すが、`write_inputs` が書く版は 21 であり、入力に修正は要らない。 |
| `test_result_annotations.py`、`test_entry_acceptance.py`、範囲の実ソースと予算、batch の Rust 出力の照合、`p1_scope.py` | Rust の書き出しをそのまま読むか、照合に必要な行や式を変更する。定数の行や表層本体を新しく組み立てる箇所はない。batch5 が上限の欄を取り除くのは、値を確認した後の Python 内の比較用の写しだけである。 |
| `test_named_final.py` の合成資料 | Python の最終照合で使う資料で、Lean へ渡す完全な corpus ではない。この資料にも上限の欄はあり、定数は空である。 |
| 区間の交換と観測の資料、資源の追跡、標準束の再試行・格納、付属の表・網羅性文書・目録 | corpus 21 の定数や表層本体を定義する形式ではない。区間の交換にこの欄を加えないことは交換形式の説明にも明記されている。 |

追加の欠落は表に挙げた `package` の負例 1 箇所だけであった。固定入力、Lean の読み取りと判定、処理系、計画、期待台帳は変更していない。

## 手元での確認

Python 30 本を `compile` で構文検査し、バイトコードファイルは作らなかった。固定 JSON を解析し、現行の 7 文書の上限欄とヘッダを照合した。width・range・range の拒否入力・証明書照会については、組み立て処理だけで得た本体（順に 40・14・26・26 件）も同じ条件で確認した。修正した 4 箇所から定数 7 例を JSON に変換し、`effectiveProofSteps` が `null` になること、意図して欠かした `package` を除き行の欄が揃うこと、禁止したタグと範囲外の整数が残ることを確かめた。追加した欄を取り除いた構文木は、両 Python ファイルとも HEAD と一致した。`git diff --check` にも指摘はなかった。

Lean の実行ファイルを使った確認は未実施である。上の診断は読み取り順と入力から確認したもので、別機での実行結果ではない。

## mpgz690edgew での実行

以下は [formal_plan.py](../../../../../scripts/check/formal_plan.py) の `_stage_commands` と `_stage_argv` に対応する。掲載した引数列は、名前付き入力の 10 段を含め、計画の 36 段と一致することを確認した。特記のないコマンドはリポジトリの根から起動する。計画と同じように `PYTHONOPTIMIZE` を外し、Python の `assert` を有効にして実行する。

| 変数 | 置き換える値 |
|---|---|
| `$R` | 対象の作業木の根。 |
| `$L` | `$R/formal/.lake/build/bin`。交換の七入口の実行ファイルを置く。 |
| `$O` | 対象段の `data`。計画は束から必要な入力を写し、依存する報告もここに配置した後で起動する。直接実行でも計画と同じ相対配置を使い、再実行で出力先の新規作成を要求する台本には新しい置き場を使う。 |
| `$D`、`$C`、`$I` | それぞれ `$O/desugar`、`$O/coverage`、`$O/interval`。資源追跡の入力は `$D/resource-trace` に置く。 |
| `$CLI`、`$SOLVER` | 計画の `$R/target/debug/benitoite` と `$R/target/debug/examples/answer_proof_queries` の実際の展開先。Cargo の出力先を `$T`（`CARGO_TARGET_DIR`、未設定なら `$R/target`）とすると、それぞれ `$T/formal-cli/debug/benitoite` と `$T/formal-exchange/debug/examples/answer_proof_queries`。 |

資源の段は `formal/` が起動位置なので、`$D` を起動位置によらないパスで与える。まず失敗した 2 段で終了値 0 と拒否の検査を確認する。次に残りの交換テストで終了値 0 を確認する。個別の所要時間は未測定であり、全比較を受け入れる際は実行器が記録した段ごとの結果を使う。

| 全比較の段 | コマンド |
|---|---|
| batch4-independent | `python3 -B formal/tests/test_batch4_exchange.py` |
| extensible-independent | `python3 -I formal/tests/test_extensible_exchange.py` |
| width-independent | `python3 -B scripts/check/formal_plan.py _width "$D/width-independent"` |
| named-independent | `python3 -I formal/tests/test_named_exchange.py` |
| try-independent | `python3 -I formal/tests/test_try_exchange.py` |
| batch2-independent | `python3 -B formal/tests/test_batch2_exchange.py` |
| batch3-independent | `python3 -B formal/tests/test_batch3_exchange.py` |
| range-independent | `python3 -I formal/tests/test_range_exchange.py --output "$D/range-exchange-comparison"` |
| batch5 | `python3 -B formal/tests/test_batch5_exchange.py --rust-dir "$D/batch5"`（独立入力と Rust の書き出しを検査する） |
| certificate-scan | `python3 -B formal/tests/test_certificate_scan.py` |
| proof-recheck | `python3 -B formal/tests/test_proof_recheck.py "$L/surfaceCheck"` |
| record-projection | `python3 -B formal/tests/test_record_projection.py "$L/surfaceCheck" "$SOLVER"` |
| standard-bundle-retry | `python3 -B formal/tests/standard_bundle_retry.py --self-test` |
| resource-compare | `(cd formal && python3 -B tests/test_resource_trace.py --traces "$D/resource-trace" --report "$D/resource-trace/report.json" -- lake env lean -M 12288 --run tests/resource_trace.lean)` |
| p1-scope | `python3 -B formal/tests/p1_scope.py --exports "$D"` |
| result-annotations | `python3 -B formal/tests/test_result_annotations.py "$L/surfaceCheck" "$D"` |
| named-accessor-range | `python3 -I formal/tests/test_named_exchange.py --entry-exports "$D"` |
| entry-acceptance | `python3 -B formal/tests/test_entry_acceptance.py "$D/entry-acceptance" "$D/entry-acceptance-comparison" "$SOLVER"` |
| refinement-plain | `python3 -I formal/tests/test_named_exchange.py --plain-export "$D/refinement-check-core"` |
| range-sources | `python3 -B formal/tests/test_range_sources.py --exports "$D/range-sources" --cli "$CLI" --output "$D/range-source-comparison"`（`test_range_rejections.py` も内部で呼ぶ） |
| range-budget | `python3 -B formal/tests/test_range_budget_sources.py --rust-dir "$D/range-budget" --output-dir "$D/range-budget-comparison"` |
| range-known-differences | `python3 -B formal/tests/test_range_known_differences.py --cli "$CLI" --output-dir "$D/range-known-differences"` |
| named-input-* | `python3 -B scripts/check/formal_plan.py _named-input "$D" "$stem"`（各 `stem` は下記。P1 の補助を呼ぶ） |
| named-final | `python3 -B scripts/check/formal_plan.py _named "$D" "$C" "$O/batch2"`（P1 の補助と batch2 の Rust 出力の照合も呼ぶ） |
| interval-collect | `python3 -B scripts/check/formal_plan.py _interval-files collect "$O"` |
| interval | 下記のコマンド。 `test_interval_exchange.py` と区間の補助を呼ぶ。 |
| interval-manifest | `python3 -B scripts/check/formal_plan.py _interval-files manifest "$O"` |

`named-input-*` の `stem` は `named-types`、`named-declarations`、`named-calls`、`named-static-calls`、`named-positional-holes`、`named-annotation-only`、`independent-program`、`extensible-package`、`generated-record-property`、`checked-index-replay` である。

```sh
python3 -B scripts/check/formal_plan.py _interval -- \
  --output "$I/comparison" --source-dir "$I/identity" \
  --rust-dir "$I/programs" --rust-dir "$I/identity" \
  --rust-dir "$I/manifest/manifest-interval" --rust-dir "$I/range/interval" \
  --rust-dir "$I/vm/original" --rust-dir "$I/vm/instrumented" \
  --rust-dir "$I/vm/range/original" --rust-dir "$I/vm/range/instrumented" \
  --rust-dir "$I/vm/shifts/original" --rust-dir "$I/vm/shifts/instrumented" \
  --vm-dir "$I/vm" --cli "$CLI"
```

全比較の計画に独立した段を持たない交換関連のテストも確認するときは、`python3 -B formal/tests/test_interval_source_validation.py`（既定で `$L/intervalDiff` を使用）と `python3 -B formal/tests/test_named_final.py`（方針の自己検査と同じ起動）を使う。`certificate_scan_inputs.py` と区間の比較用の補助には単独の検査コマンドがない。`pack_standard_bundle_certificates.py` は標準の証明書を格納する道具であり、交換のテストではない。
