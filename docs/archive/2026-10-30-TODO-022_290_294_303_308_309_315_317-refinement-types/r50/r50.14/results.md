# R50.14 区間の本体の所有と台帳

基準 B_WORK は `bddc985d2ecd0b0b8e853b29ef014ad9aed71e94`（R50.13）。ブランチは `m014/r50.14`。変更したファイルは本記録のみである。

## 停止箇所

本体の在庫に `kind` を必須にするには、区間観測の交換形式を変える必要がある。基準の [`observation::record`](../../../../../crates/benitoite/src/typeck/interval/observation.rs#L95) は元定義と別本体の行に `kind` を書かない。同じファイルの [`observation::finish`](../../../../../crates/benitoite/src/typeck/interval/observation.rs#L126) は検査全体の行に `kind: "whole"` を書く。[`Export::push`](../../../../../crates/benitoite/tests/desugar_export/interval/manifest.rs#L258) はその在庫を `interval-source-observations` 版 2 にそのまま出力する。この区別は [区間の出力の説明](../../../../../crates/benitoite/tests/desugar_export/interval/README.md#L51) にもある。

[`exclusions`](../../../../../scripts/check/interval_artifacts.py#L142) と [`check_source`](../../../../../crates/benitoite/tests/desugar_export/interval/check-manifest.py#L54) は、`kind` が `"whole"` の行以外を本体に数える。実際の版 2 の資料では `"whole"` が 17 行、`kind` のない本体が 346 行だった。別本体 `.formalLazy%body:1:0` にも `kind` がない。現行の正例 `.yes` に `b['kind']` を適用すると `KeyError: 'kind'` になった。

欠落を拒否しながら現在の本体を残すには、書き手で本体にも `kind` を明記し、その値と欠落時の扱いを共有読者で定める必要がある。版 2 の必須欄が変わるため、依頼の停止条件に従って Rust と Python の実装に着手する前に止めた。取りまとめには、本体のタグと版の扱い、および共有観測の書き手・読者の編集範囲の確定を引き渡す。

## 既存の書き出しの全 18 入力

作業開始時からあった局所の書き出しを読み直した。この単位では再生成していないため、資料の版とハッシュを確認した。生成時のコミットは資料自体からは確認できない。「本体」には元定義を含む。「除外」は元定義、理由、所有する本体キーの順で示す。

| 群 | 入力 | 元定義 | 本体 | 除外または診断 |
|---|---|---:|---:|---|
| manifest | `empty` | 0 | 0 | 空 |
| manifest | `top` | 1 | 1 | 空 |
| manifest | `otherTop` | 1 | 1 | 空 |
| manifest | `boolean` | 1 | 1 | 空 |
| manifest | `nonintegerMatch` | 1 | 1 | 空 |
| manifest | `invalid` | 0 | — | 型検査で拒否（`Some(E0401)`） |
| manifest | `modules` | 4 | 4 | 空 |
| random | `random-0.bnt` | 61 | 96 | 空 |
| random | `random-965.bnt` | 68 | 107 | 空 |
| interval-budget | `bodyBudget` | 1 | 1 | 空 |
| interval-budget | `wholeBudget` | 16 | 16 | 空 |
| golden | `testdata/external/resource` | 2 | 2 | 空 |
| golden | `testdata/external/wit-docs-declarations` | 1 | 1 | 空 |
| golden | `testdata/packages/json-wasm-same` | 80 | 88 | 空 |
| golden | `testdata/packages/wasm-regex-same` | 17 | 19 | 空 |
| golden | `testdata/warnings/local-width-intervals.bnt` | 9 | 9 | 空 |
| golden | `testdata/eval/range-selection-waits.bnt` | 2 | 2 | `.size`（`outsideRangeVariable`、`.size`）、`.main`（`outsideRangeVariable`、`.main`） |
| golden | `testdata/eval/tester-outside-refinement.bnt` | 2 | 3 | `.show`（`outsideGeneratedTester`、`.show`）、`.main`（`outsideGeneratedTester`、`.main` と `.main%body:16:0`） |

この資料で除外は 4 定義・5 本体である。依存関数型、外部型、篩だけを理由とする除外は各 0 件だった。開いた範囲変数の 2 定義と生成した判定関数の 2 定義は、元の版外理由と所有する本体を確認した。除外理由や集合の実装上の処置は未実施である。

## 完了条件と局所検査

観測の再読は `/usr/bin/time -p python3 -B -` に下記の処理を渡し、終了 0、`real 2.07` だった。既存の書き出しを読む処理と、既存の読者の起動を一度に実行した。

| 対象 | コマンド内の処理と結果 |
|---|---|
| 18 入力・本体の所有・明示した空と 0 | `runpy.run_path` で `interval/check-manifest.py` を読み、`check_source(<資料>, <tmp>, <intervalDiff>)` を起動した。出力は `inputs 18 readerExit 1 manifestMatched True`。読者は全体の操作上限 0 の入力で本体の列挙を照合した。終了 1 は比較 0 件・非 Top なしを表し、解析の成功には数えない。 |
| 除外件数と未解析 | 同じ読み直しの出力は `inputDefinitions: 267, allBodies: 352, analyzedBodies: 346, notAnalyzedBodies: 6, excludedDefinitions: 4, excludedBodies: 5, informativeBodies: 263, bodyBudgetExceeded: 10, wholeBudgetSkipped: 7`。これは基準資料の集計であり、正常・返却・停止・燃料を一緒に比較した結果は未実施。 |
| 必須の除外欄の対照 | `boolean` に対して `exclusions` を直接呼んだ。正例の `excluded=[]` と両件数の明示 0 を確認した。3 欄を一つずつ消した対照でも、現行読者の出力はそれぞれ `[]` だった。修正後に両読者が拒否することの確認は未実施。[`check_source` の既定値](../../../../../crates/benitoite/tests/desugar_export/interval/check-manifest.py#L103) と [10 系統を集計する読者の既定値](../../../../../scripts/check/formal_interval.py#L188) もソースで確認した。 |
| 在庫の `kind` | 同じ Python 実行で `row kinds: {'whole': 17, '<missing>': 346}`、`example embedded: .formalLazy%body:1:0`、`required kind on valid row: KeyError 'kind' .yes`。新形式の欠落・未知の値の拒否は未実施。 |
| 型付きの `coverage`、正当な未解析の理由 | [`manifest::classify`](../../../../../crates/benitoite/tests/desugar_export/interval/manifest.rs#L478) は `coverage` を読めない場合も `notAnalyzed` にする。欠落した観測と理由付きの未解析の扱いの修正および負例は未実施。 |
| O090・O091 | 早期 return 後の番兵、別本体への付け替え、燃料、停止、正常と返却の六幅、非 Top 件数を同時に検査する局所の `intervalDiff`・VM の対照は未実施。 |

| その他の検査 | 実行結果 |
|---|---|
| `cargo test -p benitoite --test desugar_export export_interval_manifest -- --exact --nocapture` | 未実施。既存資料の再読のみ実施。 |
| `cargo build -p benitoite --all-targets`、`cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` | 未実施。実装着手前に停止。 |
| `cargo test -p benitoite --lib` | 未実施。Rust の変更なし。 |
| `git diff --check` | 終了 0、出力なし。 |

指定の Rust 本体の差分検査は、`git diff` が終了 0、`grep` が終了 1 で、該当行は 0 だった。

```sh
git diff bddc985d2ecd0b0b8e853b29ef014ad9aed71e94 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

試験の追加はない。作業末の work、sandbox の外の試験、別機の実行、全比較、独立レビューと受け入れは未実施である。表層の照会走査の生成元に変更がなく、生成物の確認も未実施である。

## 参照した資料と後続工程

既存の書き出しは大きさと SHA-256 を記録した。読者の確認に作った一時ディレクトリと報告は Python 実行の終了時に削除した。欠落の対照はメモリ上で作った。

| 資料 | バイト | SHA-256 |
|---|---:|---|
| `interval-manifest.json` | 8482448 | `3db76ca167caff13b44279a3830c0aafba2e37846adcdb7cc5b5016e578f32ff` |
| `interval-manifest-corpus.json` | 2719028 | `787f02860d6d616c26f65fb92ca99c54003d69e8d1d2dfa6df1b1e3bab3434d1` |
| `interval-material.json` | 2678701 | `353d5d9132f3388479e3f20e8147c5b87b2331882d9e7c34dc0148d17a689698` |
| `interval-observations.json` | 5167222 | `f9564ce37dce0c7ff5ba71f4374aa86f150a1b5ab2f73edf3afa8d96e1c2caef` |

| 残る工程 | 担当と見込み |
|---|---|
| 本体のタグ・版・共有読者の編集範囲の確定 | 取りまとめと設計者。不明。 |
| 指定範囲での実装、欠落の各対照と明示 0 の正例、局所の区間・VM・Cargo の検査 | 実装担当。編集範囲の確定後に見積もる。 |
| 作業末の work、全比較、群 D の独立レビューと受け入れ | 取りまとめ。不明。 |

## 再開後の変更

取りまとめが承認した C12 に従い、同じ B_WORK から実装した。観測の版は 2 のままとし、観測行に `whole`、`definition`、`separate` を明記した。別本体のタグは区間解析が持つ本体の所有情報から決める。Rust の書き出しは重複、所属外の本体、型付き観測の `coverage` 欠落、同じ台帳に停止理由のない未解析を拒否する。型検査に失敗した入力でも、除外の空列と二つの 0 件を明記する。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/interval/{identity,observation}.rs` | 別本体の識別情報を利用し、観測の行に種別を書く。 |
| `crates/benitoite/tests/desugar_export/interval.rs`、`interval/{manifest,source}.rs` | 本体の在庫と型付き観測の必須欄を検査し、停止で未着手の本体は同じ台帳に照合する。固定 18 入力で除外本体の全キーを確認する。 |
| `scripts/check/interval_artifacts.py`、`scripts/check/formal_interval.py`、`crates/benitoite/tests/desugar_export/interval/check-manifest.py` | 観測と除外を必須欄から読む。全比較の区間集計でも件数と比較した本体の集合を照合する。 |
| `formal/Benitoite/Interval/Exchange{,Examples}.lean` | Rust の観測と manifest の除外を読む二つの入口と固定の正負例を追加する。 |
| `formal/tests/test_interval_exchange.py`、`formal/tests/interval_source_compare.py`、`formal/tests/interval_{vm_compare,range_vm,shift_vm}.py` | 種別と必須欄の負例、通常解析との照合、VM 比較の共有読者を変更する。VM 用の corpus を現行の区間版 2・表層 18 に揃える。 |

観測・除外の生の資料は、Python の各読者と Lean の `validateSourceObservations`・`validateSourceExclusions` が検査する。既存の `intervalDiff analyze|eval INPUT REPORT` は解析・評価用の corpus を取るため、Lean の観測・除外の読者は固定例と Rust の実出力を渡す局所の `lean --run` で確かめた。`signatures.md` の承認追記は再開時に存在した取りまとめの差分である。

## 再開後の完了条件

| 条件 | 実行したコマンドと出力 |
|---|---|
| 18 入力の全所有 | `cargo test -p benitoite --test desugar_export -- --nocapture` の `export_interval_manifest` は `ok`。`python3 -B <tmp>/local.py` が `check_source(<manifest>, <tmp>, <intervalDiff>)` を呼んだ。終了 0、16.41 秒。元定義 267、本体 352。観測は `definition: 261, separate: 85, whole: 17`。18 入力の順序、定義と別本体の所有、除外 4 定義・5 本体は前掲の表と一致した。全体操作上限 0 の読者は `readerExit=1, manifestMatched=True`。解析の成功には数えない。 |
| 除外理由 | `local.py` の固定照合で、開いた範囲の `.size`・`.main` と生成した tester の `.show`・`.main` のみが除外された。後者の `.main` は `.main%body:16:0` も所有する。依存関数型・外部型・篩単独は各 0 件。篩単独の版外理由は現行の書き手に発行箇所がなく、旧タグを区間の許可一覧から外した。依存と外部型の旧タグも除外として受理しない。未知の理由は不完全な列挙として残る。 |
| 必須欄と明示 0 | `python3 -B formal/tests/test_interval_exchange.py --output <tmp>/fixed` は終了 0、`observation inventory: 11 rejections`。実出力を一箇所ずつ壊す `local.py` では `check_source` が `excluded`、両除外件数、除外行の `definition/reasons/bodies`、二箇所の `coverage`、`kind` の欠落・未知・所有と合わない値、全体停止理由の欠落を報告の作成前に各々拒否した。空・0 が明示された資料は通った。 |
| Lean の必須欄 | 既定 `lake build` の `ExchangeExamples` で、観測の種別と `coverage` の欠落、未知の種別、別本体と元定義の混同、除外とその件数・行の必須欄の欠落、他定義の本体への付け替えを拒否した。正例には明示した空・0 を含む。`locked env lean -M 12288 --root=<tmp> --run <tmp>/Sidecar.lean <観測> <manifest>` は終了 0、`source observation and exclusion inventories: accepted`（実出力から選んだ正常・空・除外を含む資料）。 |
| 停止と未解析 | 連結検査の実解析で、341 本体を比較し、深さの除外と深さの段停止は各 0、非 Top 263 本体（Bottom 252、残り 11）。本体操作上限に伴う発見・待ち行列停止は各 10。全体操作上限に伴う全体・別本体段の停止は各 1。`wholeBudget` の `.many10`〜`.many15` は未着手で、全体操作上限の理由を保持した。`formal_interval.py::comparison_evidence` でも 17 入力を照合し、非 Top の独立入力 3,033 と利用者向け警告 8 件を確認した。 |
| O090・O091 の正常と返却 | `python3 -B <tmp>/return-owned.py` は終了 0、17 本体を照合した。既存のソースで Integer と六幅の正常値・返却値を各々固定の一点と照合し、相手の成分が Bottom であることを確認した。親 `.separate` の返却は `[11,11]`、`.separate%body:3:0` は `[23,23]`、未対応の `.skipped` の返却は全値域だった。 |
| 小さい独立の `intervalDiff` | `local.py` の `M.returned` と `M.lazy` で、3 本体・非 Top 2、`M.returned` の正常 Bottom・返却 `[7,7]`、別本体の正常 `[9,9]` が一致。別本体の所有キーを他定義に付け替えると終了 2、期待行を消すと終了 1。燃料 1 は終了 1・比較 0 件・深さによる除外 2。燃料 56 では終了 0・比較 3 件・除外 0。 |
| O091 の VM と番兵 | `python3 -B formal/tests/test_interval_exchange.py --source-dir <identity> --rust-dir <manifest> --vm-dir <vm> --cli <benitoite> --output <tmp>/connected-verified` は終了 0、`"calls": 197`。算術の評価・実 VM は 39 件、範囲は 37 件、シフトは評価・実 VM 46 件と実 VM のみ 62 件。算術の `.returned` は終了 0、`REACH:.returned:3` と `VALUE:9` を出力した。後続の除算の番兵 `REACH:.returned:7` は出なかった。 |

## 再開後の局所検査

Cargo の出力先は指定された共有の領域とし、`CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true` を付けた。以下の時間は外側の経過時間である。最大常駐量は計画上の非採取である。

| コマンド | 終了と出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了 0、`Finished dev profile`。55.74 秒。 |
| `cargo test -p benitoite --test desugar_export -- --nocapture` | 終了 0、`87 passed; 0 failed; 3 ignored`。22.62 秒。 |
| `cargo test -p benitoite --lib` | 終了 101、`2132 passed; 6 failed; 34 ignored`。116.34 秒。6 件は `runtime::io::http::tests` の `Operation not permitted`。sandbox の既知の失敗。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0、`Finished dev profile`。18.11 秒。 |
| `cargo fmt --all -- --check` | 終了 0、差分の出力なし。3.97 秒。 |
| `locked build` | 終了 0、`Build completed successfully (2751 jobs).`、`wait=0s run=8s rc=0`。8.81 秒。`ExchangeExamples` の `#guard` は 60 個、`sorry` の警告は 0 件。 |
| `locked env lean -M 12288 --root=<tmp> <tmp>/Axioms.lean` | 終了 0、0.80 秒。`#print axioms` の対象は `validateSourceObservations`、`validateSourceExclusions`、`readCorpus`、`analyzeCorpus`、`evalCorpus`。全 5 宣言で `[propext, Classical.choice, Quot.sound]`、`sorryAx` 0。 |
| `python3 -B formal/tests/test_interval_exchange.py --output <tmp>/fixed` | 終了 0、実 CLI 145 回。7.77 秒。 |
| `python3 -B formal/tests/test_interval_exchange.py --source-dir <identity> --rust-dir <manifest> --vm-dir <vm> --cli <benitoite> --output <tmp>/connected-verified` | 終了 0、実 CLI 197 回、型付き出現 1,432 件。32.00 秒。 |
| `python3 -B scripts/check/test_policy.py PolicyTests.test_formal_source_evidence_and_negative_requirements` | 終了 0、`Ran 1 test`、`OK`。0.25 秒。 |
| `git diff --check`、上記の Rust 本体の差分検査 | 空白は終了 0。Rust 本体の該当行は 0 行、`git diff` 終了 0、`grep` 終了 1。 |

## 再開後の test-audit

| 試験 | 1. 守る契約 | 2. 捕まえる退行 | 3. 既存試験で届かない箇所 | 4. 差し込み口 |
|---|---|---|---|---|
| Lean の `ExchangeExamples` と Python の `exercise_observation_inventory` | 各読者が空・0 を認め、各必須欄と本体の所属を検査する。 | 欄落ちを空や 0 に補う。未知の種別を別本体へ分類する。除外の本体を他定義に付け替える。 | 従来の corpus 固定例は観測と manifest の生の欄を通らなかった。Python の基準の読者は 3 欄の欠落を実際に受理した。 | 共有する資料の読者に直接渡す。テスト専用の引数やフラグは追加していない。 |
| Rust の既存 `export_interval_manifest`・`export_interval_identity` への固定期待の追加 | 列挙の実出力に除外した本体キー、その件数、別本体の種別、型検査拒否時の明示した空・0 がある。 | 同じ除外件数のまま別本体を落とすか付け替える。拒否行から欄を落とす。別本体を元定義として出す。 | 従来の期待は除外された元定義名と理由までだった。これらの欄は基準の正例にも欠けていた。 | 既存の型検査と書き出しの入口を使う。追加なし。 |

## 再開後の試行差と引き渡し

- Lean の固定例の初稿は `Except` の直接比較で型クラスエラーになった。エラーの照合を分岐に変更し、必須欄の診断を明示して既定ビルドを再実行した。整数と六幅の手元の補助台本は初稿で Integer と符号付き三幅の値を取り違えた。独立の固定期待 `RETURN_CASES` の数値に合わせて再実行した。
- VM 台本は初回に旧版を渡して終了 2 だった。版を揃えると Range の評価で 37 件中 10 件の構造結果に型引数の差が出た。元の呼び出しの型が `Result[篩付きの Checked, RangeError]` であることを照合し、具体値の固定期待は区間の既存の篩消去後の型を標準宣言の識別子から組み立てた。呼び出しの材料は保持した。全 37 件の再実行は終了 0。型付け・解析・評価の規則には差分がない。
- 表層の推論・検査を走査する生成器の入力に差分がなく、`generate_certificate_scan.py --check` は未実施。作業末の work、sandbox 外の lib、別機、10 系統の全比較、独立レビュー・受け入れは取りまとめの範囲であり、本単位では未実施。
- 編集範囲外の `interval/README.md` には従来の五つの除外理由が残る。今回の二つの理由と種別の説明は受け入れ時の文書更新へ渡す。

| 残る工程 | 担当と見込み |
|---|---|
| 作業末の work と sandbox 外の lib、群 D の独立レビューと受け入れ | 取りまとめ。不明。 |
| 10 系統と全比較の接続 | 取りまとめと後続単位。不明。 |

## 再開後の一時資料

この試行で作った局所の書き出し 29 ディレクトリと、作業木外の一時資料を削除した。以下は記録に用いた資料の大きさと SHA-256 である。`local.py` は、書き出しを差し替えた資料ごとに `check_source` を呼び、既存の固定例から選んだ二入力で `intervalDiff` を呼ぶ。`return-owned.py` は identity の `return-widths` 一入力を抽出して通常比較を行い、固定の点区間と所有を照合する。

| 資料 | バイト | SHA-256 |
|---|---:|---|
| `cargo-build.log` | 192 | `27c99476d98f08fcfd2e2db993a3c253a963009383ef8c75c5db0b25c5d886bb` |
| `desugar-export.log` | 16455 | `a7cb99540860931794b1a6880a0192e72758cb443b4c164f357b3343b163dbcd` |
| `lib.log` | 199144 | `1ef8b99fc7945694560932b94039d1d2f3a6659b8a4ba9de8afddcd79daafa83` |
| `clippy.log` | 190 | `2d9240e33b8539539c276030dfb0e0c266034086cce37a1ff76982ae0f87e715` |
| `fmt.log` | 29 | `2dde152ced4c3a146adc3d50e5e45873d2b2e902371d20a28bd7ee4adfd221ca` |
| `lake-build-verified.log` | 388218 | `9f934f85cba7d14bab9c26705cb898b8048ce4b384d534f3938bf6834e0a61b1` |
| `axioms.log` | 596 | `9e3d8b6ba23e86d7ba7f58ab36a906ece7acbc298b8e51009acd712177a2aee1` |
| `python-connected-verified.log` | 1273 | `6d3536a7ca18f0da208ca08df17c5bbfd0a126a374beb95b060dc8d1cada3ec0` |
| `evidence.log` | 265 | `ae06ae392253b4c84fe34cac44614c93a011a343a4664312c2dbf129a42e125f` |
| `retry/local.py` | 8270 | `aaf23f226f96517f034f18b05ae9de18637c816f3696a538af88a7baeaab3450` |
| `local-verified.log` | 1649 | `3b5f3db191e51815331740a138ecae1dccc5f6cd0f59bf7a4e428ab8eab41df1` |
| `retry/return-owned.py` | 2536 | `21939cfc8f474ad07ecc198c626bce6cf299ee2a6550340a268da60e060b359d` |
| `return-owned-verified.log` | 257 | `26ac90e674b87b1004e83bbd64dcb0fdb3b14a8c4dd15e515588aee9d172e9e6` |
| `retry/manifest-summary.json` | 1346 | `bd3f99811f262f48d17d220e4a216b2c7bfb241758d0f3a999ff0fd1a1225b0a` |
| `connected-verified/real-source-0/source-analysis-summary.json` | 7447 | `fe7650ccf3a5f8f2eed85535fe1a9d4fa7e25a8db85509d6ed159dfbb755609d` |
| `connected-verified/vm/returned.stdout` | 26 | `ffcddc1d7dbd621f49e061bfe03066a7422503019fcfdb92b3ee384b8157c1d7` |
| `connected-verified/vm/vm-closed.report.json` | 45910 | `f8166114f6d72a2a9560f274c11b11205c11eda895c3ed103b211f520463047e` |
| `connected-verified/vm/range/range-closed.report.json` | 69375 | `3c3b4d5025448bbe05a232f27a76af8dabc15f5af12843158e4cbb96f40ce8dd` |
| `connected-verified/vm/shifts/shifts-closed.report.json` | 64441 | `67fe1750833d0b75a0d4b4722cc438f8b5ac2791710fa858fb2c5b84c7007327` |
| `retry/few/wrong-body-owner.report.json` | 143 | `3a262c1fd2911ba2f574814b737a533ff2f80c6adb491b64c541a8d32862b268` |

## 作業末の work（取りまとめ）

基準は `bddc985d2ecd0b0b8e853b29ef014ad9aed71e94`（R50.13）。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base bddc985d2ecd0b0b8e853b29ef014ad9aed71e94 --test desugar_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、policy_selftest、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 218 秒、`selected checks passed` |
| lib | `2138 passed; 0 failed; 34 ignored` |
| 統合試験 | `desugar_export` `87 passed; 0 failed; 3 ignored` |
| 記録 | 生のログ 209,304 バイト、SHA-256 `f2f0a6f33f81ee390f33226e2c7a3e2240570544dcf00a0f4d8477f952eadf5b` |

取りまとめの判断で、区間の観測の全ての行に `kind`（`whole`・`definition`・`separate`）を必須にし、交換の版は 2 のままとした（[signatures.md](../signatures.md) の C12 の末尾）。編集範囲に共有の書き手と読者を加えた。

## 群 D のレビュー後の再現先

[局所の照合](local.py)・[別本体と返却域](return-owned.py)。 [レビューの処置](../r50-d.review-fix/results.md)
