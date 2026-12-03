# B6y の交換の書き出しの直し（二回目）

基準は `ee9f566f2`（枝 `m014/r10b-lean`）である。git の書き込み操作は行っていない。`formal/` の Lean のソースと、この Lean の記録の既存ファイルは変更していない。`formal/tests/` の Python の台本と、区間の manifest を作る Rust の試験を変更した。

## 原因

B6x は、交換の版の外を `Surface::outside` で記録するように直した。これにより、宣言の署名の範囲変数、篩型、依存する関数型、生成判定関数を含む定義が、`outside` に理由を持つようになった。

区間の manifest を作る `crates/benitoite/tests/desugar_export/interval/manifest.rs` は、版の外の定義を `excluded` に数える条件を、`outside` がちょうど `["external type"]` である場合に限っていた。`enumerationComplete` は `outside == excluded.len()` であるため、B6x の新しい理由を持つ定義は除外に数えられず、入力は列挙が未完了の扱いになった。取りまとめの実行では、1,826 入力のうち `testdata/eval/range-selection-waits.bnt` と `testdata/eval/tester-outside-refinement.bnt` の 2 件が `checker: succeeded` かつ `enumerationComplete: false` になった。

同じ前提が Python の側にもあった。`scripts/check/interval_artifacts.py` の `exclusions` は、除外の理由を `reason == "externalType"` かつ `outside == ["external type"]` に限り、`formal/tests/interval_source_compare.py` の自己検査 `NEGATIVE_EXTERNAL` と `scripts/check/formal_interval.py` の免除も外部型だけを対象にしていた。

## 直した箇所

### 区間の manifest

`manifest.rs` に `exclusion_reasons` を加えた。版の外の理由を、比較から外してよい除外の名前に変える。理由が一つでも一覧に無ければ `None` を返し、その定義は除外に数えない。`enumerationComplete` は、`outside` の全理由が一覧にあり、除外に数えられたときだけ `true` になる。`outside == excluded.len()` の条件は変えていない。

除外の単位は元定義とそれに属する全別本体のままであり、`bodies` の一覧、`excludedDefinitions`・`excludedBodies` の数え方も変えていない。

除外の理由は、一つの定義が複数持つことができる。`reasons` に、対応する名前を重複なく昇順に並べた配列を書く。既存の `reason` という単数の欄は `reasons` に置き換えた。`externalType` だけの定義も `reasons: ["externalType"]` になる。複数の理由を持つ定義は、例えば `["outsideDependentFunction", "outsideGeneratedTester", "outsideRefinement"]` のようになる。

### 除外の理由の一覧

| `outside` の文字列 | 除外の名前 |
|---|---|
| `external type` | `externalType` |
| `range variable outside the exchange version` | `outsideRangeVariable` |
| `refinement type` | `outsideRefinement` |
| `dependent function type` | `outsideDependentFunction` |
| `generated tester` | `outsideGeneratedTester` |

この五つだけを除外として数える。一覧に無い理由を含む定義は、これまでどおり `enumerationComplete: false` のまま残す。

### 除外を読む Python の台本

- `scripts/check/interval_artifacts.py` に `OUTSIDE_REASONS`・`EXCLUSION_REASONS`・`exclusion_reasons` を加えた。`exclusions` は、除外の `reasons` が定義の `outside` から作った名前の並びと一致すること、一覧に無い理由を含まないことを確かめる。除外した本体の警告候補が空であること、独立入力の警告候補が空であること、発見・待ち行列・観測の本体一覧が揃うことは、五つの理由で共通に要求する。
- 除外した本体の整数区間は、`externalType` では従来どおり通常の区間と返り値の区間の両方に Top または Bottom を要求する。B6x の四つの理由では、通常の区間だけに Top または Bottom を要求する。範囲変数を持つ `size` は本体が `1` を返すため返り値の区間が `1..1` になるが、署名の範囲変数を交換の版が表せないことによる除外であり、本体の通常の区間は Bottom である。
- `formal/tests/interval_source_compare.py` の `negative_cases` を、除外の理由ごとに `candidates`・`integer`・`width`・`independent` の四つの欄を壊して拒否を確かめる形にした。五つの理由のそれぞれについて、`<reason>-candidates` などの負例を作る。一覧に無い理由を除外の欄に足した場合と、定義の `outside` に足した場合の二つも拒否する。
- `scripts/check/formal_interval.py` の `NEGATIVE_EXTERNAL` を、`EXCLUSION_REASONS` から作る `NEGATIVE_EXCLUSION` と `NEGATIVE_UNKNOWN` に広げた。`NEGATIVE_ABSENT` は、除外を持つ入力がある `programs` と `manifest/manifest-interval` では五つの理由と未知の理由の負例を要求し、除外を持たない identity・range/interval・VM の系統では免除する。免除のある系統に除外が現れた場合は失敗する。

### 区間の manifest の試験

`crates/benitoite/tests/desugar_export/interval.rs` の `export_interval_manifest` に、B6x が版の外として記録した二入力を加えた。入力数は 18、除外された定義の数は 16 になる。二入力について、`range-selection-waits.bnt` の `.size`・`.main` が `outsideRangeVariable` で、`tester-outside-refinement.bnt` の `.show`・`.main` が三つの理由で除外され、どちらも `enumerationComplete: true` であることを確かめる。

`crates/benitoite/tests/desugar_export/interval/README.md` の除外の説明を、五つの理由と `reasons` の並びに合わせた。

## 試験

### Rust

| 検査 | 結果 |
|---|---|
| `cargo test -p benitoite --test desugar_export` | 55 件成功、0 件失敗、1 件 ignored、16.03 秒 |
| `cargo test -p benitoite --test coverage_export` | 3 件成功、0 件失敗、1 件 ignored、1.13 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0、1 分 07 秒（`Finished`） |
| `cargo fmt --all -- --check` | 終了 0 |
| `scripts/check/test_policy.py` | 32 件成功、0 件失敗、38.922 秒（負例の集合の自己検査を含む） |

`export_interval_manifest` は、二入力の除外の理由と `enumerationComplete: true` を確かめて成功した。局所の出力 `target/interval-manifest/B6y/manifest-interval` に対して、`check-manifest.py` の `check_source` を実行し、18 入力・除外 16 定義・`readerExit: 1`・`manifestMatched: true` を確かめた。

### 局所の Python の自己検査

`interval_source_compare.exercise` を局所の 17 の成功入力（18 入力のうち型検査失敗の 1 件を除く）に対して実行し、次を確かめた。

- `rustLeanMatched: true`、比較 325 本体、非 Top 249 本体。
- 負例に `externalType-*`、`outsideRangeVariable-*`、`outsideRefinement-*`、`outsideDependentFunction-*`、`outsideGeneratedTester-*` の各四欄と、`unknownExclusionReason`・`unknownOutsideReason` が含まれる。
- 全ての定義が除外される `testdata/eval/tester-outside-refinement.bnt` を、除外の台帳だけを照合する入力として扱い、比較する本体が無いことで止まらない。

## `export_desugar_corpus` の結果

```sh
BENITOITE_DESUGAR_DIFF_DIR=target/desugar-diff/B6y \
  cargo test -p benitoite --test desugar_export export_desugar_corpus \
  -- --exact --ignored --nocapture
```

終了 0、1 件成功、0 件失敗であった。出力は次のとおりである。

```text
desugar export: 1377 exported, 2 out of scope, 447 excluded (check error); 1826 inputs; 1507.826s; <repo>/target/desugar-diff/B6y
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 55 filtered out; finished in 1507.83s
```

入力は 1,826 件、`checker: succeeded` は 1,409 件、`checker: failed` は 417 件である。`succeeded` のうち `enumerationComplete: false` の入力は **0 件** である。B6x の実行で未完了だった二入力は、どちらも `enumerationComplete: true` になり、除外された定義は次のとおりである。

| 入力 | 定義 | `reasons` |
|---|---|---|
| `testdata/eval/range-selection-waits.bnt` | `.size` | `["outsideRangeVariable"]` |
| 同上 | `.main` | `["outsideRangeVariable"]` |
| `testdata/eval/tester-outside-refinement.bnt` | `.show` | `["outsideDependentFunction","outsideGeneratedTester","outsideRefinement"]` |
| 同上 | `.main` | `["outsideDependentFunction","outsideGeneratedTester","outsideRefinement"]` |

### 全件の出力に対する Python の検査

`interval_source_compare.exercise` を `target/desugar-diff/B6y/named-programs-interval` に対して単独で実行した。終了 0、361.472 秒であった。結果は次のとおりである。

- `inputs: 1409`（`checker: failed` の 417 件を除く succeeded の数）、`rustLeanMatched: true`。
- 比較した本体は 99,996、非 Top の本体は 78,981、深さによる除外と段の深さは 0。
- 未完了の発見は 0、未着手の定義は 0、未生成の本体は 0。
- 除外は 16 定義・21 本体（外部型 12 定義・16 本体、範囲変数 2 定義・2 本体、篩型・依存する関数型・生成判定関数 2 定義・3 本体）。
- 負例には五つの理由の各四欄（`candidates`・`integer`・`width`・`independent`）と `unknownExclusionReason`・`unknownOutsideReason` が含まれる。

この実行は Lean のビルドを起動せず、既存の `formal/.lake/build/bin/intervalDiff` を使った。

## 変更していないもの

- 交換の版・欄・読者の契約。
- `formal/` の Lean のソースと、既存の Lean の記録。
- `scripts/check-formal.sh` の全体。取りまとめが別の計算機で実行する。
- Lean のビルド（`lake build`）。

## 取りまとめの確かめ（2026-11-15）

- この直しは、R10a.30 の決まり（交換の版の外の形は記録して比較から外す）を、区間の比較の除外へ広げたものである。取りまとめの推す案であり、設計者の見直しの対象とする。
  - 除外の対象は、決まった五つの理由に限った。
  - 一覧に無い理由は除外として通さない。これを自己検査が確かめる。
  - 交換の版・欄・読者の契約と、`formal/` の Lean のソースは変えていない。
  - 区間の manifest の除外の欄を、`reason`（単数）から `reasons`（昇順の配列）へ改めた。読む側の Python の台本は、同じ変更で直した。
- 確かめた検査は次の四つである。どれも担当の実行の記録で確かめた。
  - 全件の書き出し（1,826 入力）は終了 0、約 25 分。列挙が未完了の入力は 0 件だった。
  - 区間の比較の台本を全件の出力に単独で走らせ、終了 0、約 6 分だった。
  - `desugar_export` 55 件、`coverage_export` 3 件、clippy、fmt はすべて通った。
  - `scripts/check/test_policy.py` 32 件はすべて通った。
- 全比較（`scripts/check-formal.sh` の全体）は、この直しと R10b.20a を取り込んだ版で、別の計算機で走らせ直す。
