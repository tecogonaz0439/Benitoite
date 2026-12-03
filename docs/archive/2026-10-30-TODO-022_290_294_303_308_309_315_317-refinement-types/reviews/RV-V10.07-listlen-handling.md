# RV-V10.07-listlen の処置

対象は [RV-V10.07-listlen](RV-V10.07-listlen.md)。処置の開始版は `0b0f038e5`、処置のコミットはこの記録を含むコミットである。Lean の定義・定理・交換の形式は変えていない。期待台帳は証拠の指紋（`bytes`・`sha256`）だけを直し、行は足していない（処置の確認の中-2 を受け、全行の全証拠を照合して直した。下の「処置の確認への処置」）。

| 指摘 | 処置 | 確認 |
|---|---|---|
| 中-1 | 修正案のとおり直した。型検査と応答器が共有する判定器 `proof::decide` に、入力の検査（と整数の射影）の後、閉じた評価・前提の正規化・探索の前に、目標が `listValueLength` の候補そのもの（`List.length(listValue slots) = slots の数`）なら葉一枚の証明書を作る経路を置いた。葉の受理は他の経路と同じく独立の検査器（`builtin::check_raw` を使う既存の実装）が決める。前提への事実の追加と、応答器だけの JSON 生成は戻していない。上限の扱い: 同じ上限での成功は保たない。前の応答器は特別な探索の 16 操作で答え、Rust の検査器を通さなかったが、共有の判定器は葉を必ず独立の検査器に通すので、報告の照会（前提なし、sort `[null]`、`L(listValue [var 0]) = 1`）は 58 操作を要する（処置の確認の中-1 で、引数列への一要素の追加の計上を足した後の数）。上限 20 と 57 では `stopped/comparisonStepsExhausted`、58 で証明する。比較の上限は本番の上限の 10 倍（既定 1,000,000）なので、この差で全比較の照会が止まることは見込まれない（推測。全比較は未実行）。無関係な前提 `i128::MIN ≤ v1` が付く照会は、前提を正規化しないので既定の上限で葉一枚の証明書を返す（72 操作）。使用数の増分は照会の形で決まる。照合まで進んで形が違う照会は形を見る一歩の 1、リストの値の長さの等号で右辺の数が違う照会は長さの比較を加えた 2 だけ増える。照合の前に止まる照会は増えず、形が一致する照会は判定の経路そのものが変わる | 応答器の `collection_literal_length_exchange` に、上限 58 の証明、上限 20・57 の停止、`i128::MIN` の前提付きの証明の行を足した。golden の `refinement-e0481-coefficient-representation.diag.json` の使用数の注記二つが 6202 から 6203 に変わった（増えた 1 は形を見る一歩だけである）。期待台帳のこの行の `sha256` を直した |
| 中-2 | 設計者の決定（2026-12-01）に従い、Rust と Lean の実入口がともに受理する 13 形を golden に足した（`testdata/types/refinement-list-value-length-*.bnt`、`.mode` は `check`、`.exit` は `0`）。拒否の 3 形は足していない。`exchange-manifest.json` の `programs` と `routing-manifest.json` に 13 行を足し、表層のバッチの固定件数 `programReports.surfaceCounts.golden.matched` を 1158 から 1193 にした（13 形の表層の検査の数の和 35 を足した。各形は直した版の `formal-check` で Lean の実入口が受理している）。期待台帳の行は要らない（受理の入力は台帳に載らない。台帳 524 行はすべて `excluded`・`notComparable`・`expectedRejection`）。`test_list_value_length.py` は残し、Lean の照会と応答を経る 10 形では応答が一件以上あることも要求し、負例は Rust の拒否を守る検査であると注記した | 全件の書き出し（`export_desugar_corpus`、`CARGO_PROFILE_TEST_OPT_LEVEL=1`、595 秒）が 1951 入力（golden 951、生成 1000）を書き出し、13 形はすべて Rust の除外なし・定義はすべて `inScope` で出た。足した行はこの書き出しから `check_named.py` と同じ数え方で求めた。既存の 1938 行の定義数・範囲・網羅・実装・表層の検査の数と経路の行は書き出しと一致した。`check_named.py` の `check_routing` は新しい目録で「1951 inputs, identifiers, exclusions, scopes and coverage agree」を返した。Lean を走らせる表層のバッチ（`matched` の確認）は全比較の段であり、走らせていない |
| 軽-1 | 修正案のとおり、02-05 と 07-04 の英日両版を「型検査と応答器が判定の手続きを共有し、応答器が Lean の照会に対して作った証明書を Lean が再検査する」に改め、`listValueLength` を加える条件を「閉じた評価・算術で閉じなかった枝の線形の事実の 0 でない係数に、空でないリストの値の長さが現れる場合」に限った。中-1 の葉一枚の経路も 02-05「Implication decision procedure」と 07-04 に書いた | 訳の元の blob SHA-1 を更新 |

## 検査

mpgz690edgew の作業木 `<home>/src/benitoite-m014/v10bug` に処置の差分を当てて行った。Lean はこの枝の版のビルド（`lake build`、2759 件、`sorry` なし）を使った。

| 検査 | 結果 |
|---|---|
| `scripts/check.sh --level work --base 2d004a7bee5f9bc55952fdffe653cbca2da01c35`（dry-run の後、名指しなしの自動の選択） | 終了 0、845 秒。fmt、clippy、lib 全件 2215 件、全ての統合試験（`--test *`、49 ターゲット・744 件）、ソースの規則、Skill の生成物、仕様の集計、見出しの参照 6034 件、方針の自己検査 44 件、Lean の既定のビルド |
| `CARGO_TARGET_DIR=target/formal-exchange cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 終了 0（20 件） |
| `CARGO_TARGET_DIR=target/formal-exchange cargo clippy -p benitoite --features formal-exchange --all-targets -- -D warnings` | 終了 0 |
| `cargo test -p benitoite --features formal-exchange --test cli_process formal_check::` | 終了 0（4 件） |
| `python3 -B formal/tests/test_certificate_scan.py` | 終了 0 |
| `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 終了 0 |
| `python3 -B formal/tests/test_list_value_length.py target/formal-exchange/debug/benitoite formal/.lake/build/bin/surfaceCheck` | 終了 0（両側の受理 13、Rust の拒否 3） |
| `CARGO_TARGET_DIR=target/opt1-export CARGO_PROFILE_TEST_OPT_LEVEL=1 BENITOITE_DESUGAR_DIFF_DIR=target/v10listlen-export cargo test -p benitoite --test desugar_export export_desugar_corpus -- --ignored --exact --nocapture` | 終了 0、595 秒（1951 入力。既定の最適化の水準 0 ではスタックが溢れたので、全比較の計画と同じ水準 1 で走らせた） |

作業末の一回目は fmt で止まった（応答器の試験の行の折り返し）。`cargo fmt --all` で整えた後に作業末をやり直した。応答器の試験・clippy・`formal_check::`・Python の三つは、この整形の前の同じ内容で走らせた（整形は空白と改行だけである）。全比較（`check-formal.sh`）は走らせていない。

## 処置の確認への処置

対象は [RV-V10.07-listlen](RV-V10.07-listlen.md) の「処置の確認」。開始版は `ffb1d6337`。

| 指摘 | 処置 | 確認 |
|---|---|---|
| 中-1 | 葉一枚の経路で、引数列に一要素を足す直前に `Operation::Element` を一つ数えるようにした（探索が葉を作るときと同じ粒度）。報告の照会は 58 操作、無関係な前提付きは 72 操作になる。応答器の表の境界を、上限 58 で証明、上限 20・57 で停止に直した。使用数の増分の記述を、照合まで進んで形が違う照会は 1、リストの値の長さの等号で右辺の数が違う照会は 2、照合の前に止まる照会は 0、形が一致する照会は経路が変わる、に限った。E0481 の目標は `v = 0` なので、この変更で注記と指紋は変わらない | 応答器の試験（下の表） |
| 中-2 | 前回の照合は、直した二行（o069・e0481）の指紋と、起点の台帳との指紋以外の欄の一致だけを見ており、台帳の全証拠を今のファイルと照合していなかった。目録の二つ（`exchange-manifest.json`・`routing-manifest.json`）を変えたので、それを証拠にする 59 件（exchange 24 件、routing 35 件）の指紋が旧いまま残っていた。台帳の全 524 行・全 1117 件の証拠（1003 ファイル）を今のファイルと照合し、合わない 59 件の `bytes`・`sha256` を直した。照合と修正の台本は [ledger-evidence-check.py](../v10/v10.07/ledger-evidence-check.py) である。全比較の束を作る前の照合（`formal_plan.py` の `_require_independent_surface_expectations`。目録と固定の拒否から独立に作った下書きの判定と証拠を台帳と比べる）も、台帳の全行を表層の部分の期待として呼んで確かめた。直す前の `ffb1d6337` の台帳では、この照合が `('golden', 'testdata/fmt/blank_lines.bnt', 'program', None): approved surface expectation lacks its independent material` で止まることを確かめた | 下の台本の出力 |
| 軽-1 | 02-05 の英日両版で、独立の検査を通す経路を三つ（`listValueLength` の葉・閉じた葉・探索）と明記し、リストのリテラルの決定を「義務が長さを要するときは、含意の判定の手続きの条件の下で葉で長さを与える。葉を使わずに閉じた評価で閉じる義務もある」に改めた。07-04 の英日両版で、探索が葉を加える条件に「0 でない係数」「空でないリストの値」を加え、空のリストの値は長さ 0 の閉じた葉を使うことを 02-05 への参照とともに書いた | 訳の元の blob SHA-1 を更新 |

台帳の台本の出力（`python3 -B <台本> 2d004a7bee5f9bc55952fdffe653cbca2da01c35 --fix` で 59 件を直した後に、`--independent` を付けて走らせた。`--fix` の回の出力は `fixed evidences 59 in files [exchange-manifest.json, routing-manifest.json]` で、ほかの行は下と同じだった）:

```
rows 524 (base 524); evidences 1117, files 1003
fixed evidences 0 in files []
(a) evidences not matching the current files: 0
(b) fields other than bytes/sha256 equal to 2d004a7bee5f9bc55952fdffe653cbca2da01c35 in all rows: True
rows whose fingerprints differ from 2d004a7bee5f9bc55952fdffe653cbca2da01c35: 61
independent surface expectations: the ledger agrees with the drafts from the manifests
```

`rows whose fingerprints differ` の 61 行は、目録の 59 行と、前回直した o069・e0481 の 2 行である。

### 検査

mpgz690edgew の作業木 `<home>/src/benitoite-m014/v10bug` に処置の差分を当てて行った（手元の差分と中身が同じことを確かめた）。

| 検査 | 結果 |
|---|---|
| `scripts/check.sh --level work --base ffb1d6337…`（dry-run の後、名指しなしの自動の選択） | 終了 0、883 秒。fmt、clippy、lib 全件 2215 件、全ての統合試験（49 ターゲット・744 件）、ソースの規則、Skill の生成物、仕様の集計、見出しの参照 6034 件、方針の自己検査 44 件 |
| `CARGO_TARGET_DIR=target/formal-exchange cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 終了 0（20 件） |
| `cargo test -p benitoite --features formal-exchange --test cli_process formal_check::` | 終了 0（4 件） |
| `python3 -B formal/tests/test_list_value_length.py target/formal-exchange/debug/benitoite formal/.lake/build/bin/surfaceCheck` | 終了 0（両側の受理 13、Rust の拒否 3） |
| `python3 -B …/ledger-evidence-check.py 2d004a7bee5f9bc55952fdffe653cbca2da01c35 --independent` | 終了 0（上の出力と同じ） |

全比較の準備の段のうち、台帳に関わる照合は二つある。束を作るときの証拠の現物の照合（`_generation_evidence` が各証拠の大きさと SHA-256 を `_artifact` で確かめる）と、独立の下書きとの照合（`_require_independent_surface_expectations`）である。前者は台本の (a) と同じ照合であり、後者は台本から同じ関数を呼んで通した。`check-formal.sh prepare` 自体は、固定の計画（`--plan`）と全件の書き出しの束を要するので走らせていない。全比較（`check-formal.sh`）も走らせていない。
