# R50-C.close-c の結果

基準 B_WORK は `fc35de10c43294e1d8ada00153274cfd78d3fcec`、ブランチは `m014/r50-c.close-c` である。変更ファイルは本記録である。Rust の受理を期待とする 6 入力のうち、`k4`、`g3`、`opaque-wrapper-key` は、照会・応答・再検査の一巡で Lean が受理した。残る JSON 3 入力では、`PureJson.Strings.readFrom` の必須の照会と、プログラム全体の走査の所要を調べた。manifest と batch3 の受理期待は既存のまま用いた。

## 照会と再検査

batch3 は `cargo test -p benitoite --test desugar_export batch3::export_batch -- --nocapture` で採取した。終了 0、`8 passed; 0 failed`。manifest の 4 入力は、作業木の外に置いた `export_desugar_corpus` の写しで入力発見を指定の 4 件に絞り、元の `pipeline::check_path` と `CorpusStream` を使った。終了 0、`4 exported, 0 out of scope, 0 excluded (check error); 4 inputs`。交換の三文書を入力の鍵で分割し、各文書に同じ鍵が一度ずつ現れることを確認した。6 入力の関数に明示の `proofSteps` はなく、Rust の継承値は `DEFAULT_PROOF_STEPS = 100_000` である。これを C17 の引数で明示し、比較の倍率は 10 とした。 [継承値](../../../../../crates/benitoite/src/proof/query.rs) [C17](../signatures.md#c17-lean-のバッチ入口)

`T` は作業木の外の一時ディレクトリである。`S` は当該版の `formal/.lake/build/bin/surfaceCheck`、`R` は `cargo build -p benitoite --features formal-exchange --example answer_proof_queries` で作った実行ファイルである。表の三文書は同一の実バイトを全段で使った。索引は C3 v1 の `runs[].rounds[]` に、照会の `basis`、回、各文書の相対名・バイト数・SHA-256 を記した。応答の鍵集合は `(path,index,candidate)` で照合した。

```sh
"$S" "$C" "$B" "$L" golden "$INPUT" "$T/initial.json" \
  --write-queries "$T/first" --proof-multiplier 10 --proof-steps 100000
"$R" "$C" "$B" "$L" "$T/first/queries.json" "$T/responses.json"
"$S" "$C" "$B" "$L" golden "$INPUT" "$T/recheck.json" \
  --read-answers "$T/answer-index.json" --write-queries "$T/next" \
  --write-certificates "$T/certificates" --proof-multiplier 10 --proof-steps 100000
```

| 入力 | 初回の判定と照会 | Rust の応答 | Lean の再検査 |
|---|---|---|---|
| batch3 `k4`（`range`） | 終了 0、`stage=collected`、`result.ok=false`、`[0,5,1]`。48 件 | 終了 0、`proved` 48 件、最大 7,697 操作 | 終了 0、`result.ok=true`、`stage=rechecked`、`nextRound=null`。採用 8 件、利用者 7 定義を受理 |
| batch3 `g3`（`checked-lists`） | 終了 0、`stage=collected`、`result.ok=false`、`[0,1,1]`。108 件 | 終了 0、`proved` 108 件、最大 20,643 操作 | 終了 0、`result.ok=true`、`stage=rechecked`、`nextRound=null`。採用 18 件。利用者の検査対象は manifest の 8 行 |
| `opaque-wrapper-key` | 終了 0、`stage=collected`、`result.ok=false`、`[0,0,1]`。108 件 | 終了 0、`proved` 108 件、最大 138,932 操作。100,000 超は 20 件 | 終了 0、`result.ok=true`、`stage=rechecked`、`nextRound=null`。採用 18 件、そのうち 100,000 超は 5 件。再検査 201.57 秒 |

3 入力とも `rejectedCertificates=[]`、`comparisonLimitExceeded=[]` である。`k4` の `fn:48`・`fn:49`、`g3` の `fn:44`・`fn:46`・`fn:50`、`opaque-wrapper-key` の `fn:43` を含むプログラム全体が通った。Lean の継承値を省略した初回の試行では `k4` と `g3` は通り、`opaque-wrapper-key` は前提 21〜28 件を持つ 10 鍵の各 6 候補が 40,960 操作で止まった。再検査は終了 1、`reason=comparisonStepsExhausted` であった。継承値を明示した上表の試行では基準版の解き手を使い、倍率と標準本体の固定上限は変えていない。

| 応答文書 | バイト数 | SHA-256 |
|---|---:|---|
| `k4` | 9,041,004 | `b66de4e8171ce57ca082647d248af11a43c6f97549830ab36f8e398b3b7becf4` |
| `g3` | 38,383,338 | `d0dd1523fffeb79795258beff09c1a40f3cf5c319c0b5a15d45e5d6e10686465` |
| `opaque-wrapper-key` | 307,126,207 | `c76c4e34ba7fcb5a134e1d892331ad19bddf10a766b606c414aece6b15f28bfc` |

## JSON 3 入力で残る問題

3 入力とも定義を指定した `surfaceCheck CORPUS BUILTINS STDLIB golden INPUT REPORT fn:734` は終了 1、位置 `[0,25,1]` に `type or certificate check failed` を返した。プログラム全体の `--write-queries` は、Lean の継承値を省略した試行と Rust の継承値を明示した試行の両方で、各入力とも 1,135 秒で `TimeoutExpired`、照会文書・報告なしであった。3 入力の全プログラムを対象とした応答と再検査は未実施。定義ごとの時刻を採った診断では、同じ宣言表で位置 0〜9 の走査を終え、位置 10 の `JsonChecks.Check.compare (fn:584)` の走査中に所要が増えた。

`cd formal && lake env lean -M 12288 --run T/ReadFrom.lean CORPUS BUILTINS STDLIB fn:734` の診断では、`prepareCanonical` でプログラム全体を準備し、`CertificateScan.collect` に渡す定義の列だけを絞った。継承値は 100,000、倍率は 10 とした。終了 0、各入力で `rows=7 observations=7 errors=0`。出力した診断用照会を実位置 `[0,25,…]` に戻し、元の三文書の SHA-256 を持つ C2 の形式で `answer_proof_queries` に渡した。この診断の応答は全プログラムの再検査の証拠に使っていない。

| 鍵 | 候補 | 原因と確認した出力 |
|---|---|---|
| `[0,25,1,1,1,0,1,0,0,0,0,2,1] / 0` | 各入力 6 | `Pair` の第 2 型実引数に書かれた等式 `v0 = v4 + 1`。8 前提は 4 整数の幅の上下限だけである。例えば全てを 0 にすると前提を満たし、等式は偽である。array・object の応答は全候補 `unproved / counterexample`、各 2,539 操作 |
| `[0,25,1,1,1,1,0] / 1` | 各入力 1 | 後続の条件の枝の事実。array・object は `proved`、6,198 操作 |
| 同じ 2 鍵 | `json-pure-same` | 照会は同じ形で 7 件。Rust の応答入口は照会を解く前に終了 1、`corpus: recursion limit exceeded at line 1 column 13204`。交換文書の最深箇所は `main (fn:43)` の core の本体で、根から 183 要素のパスがある |

読込みの失敗と論理の失敗を分けるため、作業木の外の Rust の写しで、固定した corpus の読込みだけに serde_json の `unbounded_depth` を使う試行を行った。同じ `answer_proof_queries` の引数で終了 0、必須 6 件は `unproved / counterexample`、枝の 1 件は `proved` であり、array・object と操作数も一致した。変更は原因の確認に限り、作業木へ適用していない。

元ソースの成功側は `Result.Ok(Pair(…, i + 1))` を返す。外の構成子と関数宣言の型は `Pair[String, Integer]` を求める。内側の `Pair` が推論済みの篩付き型を交換に載せるため、Lean は整数加算の結果の関係を求める。一時資料で外の構成子が要求する `Pair[String, Integer]` を内側の構成子の型実引数へ写すと、3 入力の `fn:734` の単独検査は終了 0 になった。

同じ array の三文書で `desugarDiff CORPUS BUILTINS STDLIB REPORT` を実行すると、原本は終了 0、`matched=57`、`mismatched=0` である。対照は終了 1、`matched=56`、`mismatched=1`。差は Rust の核に残る `fn:734` の `ret.value.con.tys[1]` の篩である。表層の注釈だけを差し替える処置は脱糖の一致を失う。利用者側の加算は既決の基の署名を使い、その結果に精密な等式を供給する根拠は現行の宣言表にない。 [元ソース](../../../../../crates/benitoite/testdata/packages/libraries.files/pure-json/Strings.bnt) [型実引数の書き出し](../../../../../crates/benitoite/tests/desugar_export/exchange.rs)

## 検査

| 対象 | コマンドと出力 |
|---|---|
| 既定の Lean ビルド | `cd formal && lake build`。終了 0、`Build completed successfully (2749 jobs).`。 `declaration uses 'sorry'` と `sorryAx` は 0 行 |
| A-L | `cd formal && lake env lean -M 12288 tests/CertificateScan.lean`。終了 0、`2477 declarations audited, no unexpected axioms or sorryAx` |
| 変更した定義の公理 | 未実施。変更した定義は 0 |
| 束 1〜8 | `exchange::export_standard_bodies --exact --ignored --nocapture` は終了 0、`accessor: 108, inScope: 442, outside: 2`。採取した三文書で `cd formal && lake env lean -M 12288 --run tests/StandardBundleCertificates.lean check N INPUT BUILTINS OPERATORS`。全束終了 0、`deferred=0 agrees=true`。実現・受理は束の番号順に各 64、72、68、75、54、70、76、71。計 550・550。束 3 は `fixed certificates: another body's proof and a shifted position rejected` |
| 照会と再検査 | `python3 -B formal/tests/test_certificate_scan.py`、`python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck`、`python3 -B formal/tests/test_record_projection.py formal/.lake/build/bin/surfaceCheck`。各終了 0。 `all expected C2 and strict-entry outcomes reached`。 `strict-positive`・`record-strict` は受理、`strict-negative`・`missing-field-strict` は拒否 |
| 照会の走査の写し | `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check`。終了 0、出力なし |
| manifest | `runpy.run_path("crates/benitoite/tests/desugar_export/check_named.py")` の manifest の読込みと比較関数で 4 入力を局所照合した。各 JSON は 57 定義、表層 51 行。 `opaque-wrapper-key` は表層 1 行で、再検査は受理期待と一致。JSON 3 入力の `fn:734` は受理期待との不一致、局所照合は終了 1。JSON array の全プログラムを既存の `run_surface` に渡す試行は 60 秒で時間切れ。 `check_named.py` 全件入口は未実施 |
| batch3 | 8 組に `python3 -B crates/benitoite/tests/desugar_export/check_batch3.py --rust-dir DIR --report REPORT`。 `k3`・`t3`・`m1`・`g2`・`b3`・`blocks` は終了 0、`six entries checked`。 `k4` と `g3` は終了 1、`surfaceCheck: expected 0, got 1`、上表と同じ拒否位置。この台本の単独入口は証明書を渡さない従来の呼出しである |
| Rust の局所検査 | `cargo build -p benitoite --all-targets`、`cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` は各終了 0。順に `Finished dev profile`（1 分 51 秒）、`Finished dev profile`（39.01 秒）、出力なし |
| Rust の lib 全件と通常の統合試験 | 未実施。Rust の変更は 0。batch3 の局所実行は上表のとおり |
| 作業末の work、別機、全比較 | 未実施。取りまとめの担当 |

指定の差分検査を実行した。 `grep` は終了 1、該当行 0。試験の恒久追加・変更は 0 件であり、test-audit の作成時の関門の対象はない。

```sh
git diff fc35de10c43294e1d8ada00153274cfd78d3fcec -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### golden の Lean の前後比較

`export_desugar_corpus` の一時の写しで golden 832 件を書き出した。終了 0、`414 exported, 0 out of scope, 418 excluded (check error); 832 inputs`。corpus・builtins・stdlib の鍵と並びを照合し、入力の注釈から組ごとの集計を作った。基準と現行の同一 SHA-256（`85cab855b2e2b3408d0cd58821fa9364ca7d935f60ed3898faa7aec15e054bfc`）の `surfaceCheckAll` に `CORPUS BUILTINS STDLIB REPORT` を渡した。最大 24 入力の 34 組と、カタログにない組込みを含む 23 入力の単独組で、計 828 入力の終了状態と実行時間を除いた報告が前後で一致した。両側とも全定義を受理した入力は 369 件、Rust の判定による除外は 418 件、準備の拒否は 1 件、読込みの拒否は 23 件である。検査した定義と実装の集計は `matched=850`、`mismatched=20` である。

別の単独組に分けた JSON パッケージ 4 入力は、基準・現行の `surfaceCheck` の定義指定でも比較した。純粋版の各 `fn:734` は `[0,25,1]`、Wasm 版の `fn:866` は `[0,28,1]` で、いずれも前後で終了 1、`type or certificate check failed`。基準の `surfaceCheckAll` は純粋版の 3 入力で各 1,135 秒に達し、終了 124、報告なしであった。Wasm 版は一括コマンドの 20 分の上限に達する前に中断した。現行の `surfaceCheckAll` による 4 入力の再実行は未実施。既存の受理が減った入力は全件入口の比較を終えた 828 件で 0 である。

## 計画との差と申し送り

単位の行に「編集」のファイル指定がないため、本記録以外の変更には編集範囲の指定が要る。JSON の処置は、現在の書き出しに由来する型実引数を、同じ構成子の位置でどう表現するかの判断を要する。精密な整数加算を利用者の本体に一般化する処置は既決の範囲を越える。 `json-pure-same` の Rust 読者の深さと、プログラム全体の照会の長時間化も独立して残る。

従来の `surfaceCheckAll` の引数は三文書と報告先だけであり、C3 の答えと C17 の比較上限で再検査する入口は R50-L.11 の割り当てである。今回の P1 の受理は `surfaceCheck` の未変換の全プログラムを再検査して確かめた。batch3 と manifest の全件入口の受け入れは未完了である。 [C17](../signatures.md#c17-lean-のバッチ入口)
