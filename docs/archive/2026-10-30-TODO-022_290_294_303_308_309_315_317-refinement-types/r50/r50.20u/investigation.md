# R50.20u 比較の道具の JSON の入れ子の上限の調査

2026-11-26。基準は `51d57833c94b569f881bcf1bc38f9716534a0970` である。実行は mpgz690edgew（Linux x86_64）と m1macmini（macOS arm64）で行い、全比較の担当の作業木とその `target/` は変えていない（F-CONN 5 の結果は読むだけにし、Lean の実行ファイル `surfaceCheck` は両機の作業木のビルド済みのものを読み取りだけで起動した）。処理系のコードは変えていない。調べるための一時の差分は、作業木の外の写しにだけ当て、コミットしていない（[evidence/temp-b2-with-dump.diff](evidence/temp-b2-with-dump.diff)、[evidence/temp-depth-4096.diff](evidence/temp-depth-4096.diff)）。

## 結論

R50.20r の調査で見つかった「交換の JSON の入れ子の上限 256」は、Lean の読み込みの上限ではない。Rust の比較の道具の中の応答器（Lean が出した証明の照会に答える部分）が corpus を読み直すときの、自作の読者の上限である。Lean の標準の `Json.parse` には深さの上限が無く、深さ 3,977 の corpus も読んで受理した。Rust の書き出しにも上限は無い。

上限に当たるのは、深い corpus を持ち、しかも Lean が証明の照会を出す入力だけである。照会が無い入力は、応答器が corpus を読まないので、深さ 2,000 でも比較できる。交換の JSON は、構文の 1 段（ブロックの文の一つ、左結合の演算の一つ、`else if` の一つ）ごとに 2〜4 段深くなる。処理系の構文の上限（1,000 段、E0208）までの入力は深さ約 4,000 まで達するので、応答器の 256 は処理系が受理する範囲より狭い。

F-CONN 5 の入力は、どの文書も深さ 191 以下で、上限に当たったものは無い。比較不能 24 件・除外 418 件の理由はすべて入れ子と無関係であり、黙って比較から外れた行も無い。一方、性能の比較の節 16.5 の入力では、Rust が受理する 148 の本文のうち 24（比較の点で 50）が、この上限で道具の失敗になる。

別に、Lean が返す判定の報告・照会・証明書を Rust が読む箇所は serde_json の既定の上限 128 を使っており、篩の述語の連言が 60 項ほどを超える入力で道具の失敗になる。

推す案は、比較の道具の読者の上限を、処理系の構文の上限に見合う値へ上げ、Lean の出力を読む箇所も同じ読者に揃える案（案 A）である。

## 上限の出どころ

### Rust の応答器の corpus の読者（上限 256）

失敗の文 `corpus: JSON nesting exceeds 256 containers at byte 5913` は、`crates/benitoite/tests/desugar_export/proof_query_corpus.rs` が作る。同ファイルは、容器の入れ子を明示の積み重ね（`Vec`）で読む自作の JSON 読者で、5 行目に `const MAX_DEPTH: usize = 256;`、80〜84 行目に、積み重ねが 256 に達した状態で次の容器を開こうとしたときの失敗がある。この読者を使うのは、`proof_queries.rs` の `Bundle::read` が corpus を読む箇所（303〜304 行目）だけである。`proof_queries.rs` は、比較の CLI `benitoite formal-check`（`crates/benitoite/src/cli/formal_check/cycle.rs` の 12〜13 行目が `#[path]` で取り込む）と、全比較が使う example `answer_proof_queries` の両方に入る。

formal-check の周回（`cycle.rs` の `compare`）は、Lean の `surfaceCheck` を起動し、Lean が照会を書いた周回では、同じ Rust のプロセスの中で `proof_queries::answer` を呼ぶ（430 行目）。`answer` は三文書を読み直して照会に答えるので、ここで corpus の深さが 256 を超えると、`Failure::tool` になり、出力の `lean.status` が `toolFailure` になる。名前は Lean の段だが、失敗したのは Rust の応答器である。

この読者と上限は R50.17 が入れた（[R50.17 の結果](../r50.17/results.md)の変更の表の `proof_queries.rs`・`proof_query_corpus.rs` の行）。それ以前は corpus も serde_json の既定の読者で読んでおり、純粋 JSON の入力で `corpus: recursion limit exceeded at line 1 column 13309` になった（同じ結果の `json-pure-*` の行）。R50.17 は、深さを数える積み重ねの読者に替えて上限を 256 にし、255 層で証明し 257 層で理由つきで失敗する試験（`proof_queries.rs` の `corpus_nesting_limit_reaches_proof_solver`、843 行目から）を置いた。256 の根拠は記録に無い。

### serde_json の既定の上限（128）

比較の道具は、ほかの JSON を serde_json の `from_slice` で読む。serde_json 1.0.151（`Cargo.lock` の固定版）の `Deserializer::new` は `remaining_depth: 128` で始まる（`src/de.rs` の 63 行目）。上限を外す `disable_recursion_limit` は機能 `unbounded_depth` のときだけあり、その説明は、外すとスタックの溢れを別に防ぐ必要があり、`Drop` などの再帰の処理にも注意が要ると述べる（同 170〜180 行目）。処理系は `unbounded_depth` を有効にしていない（`crates/benitoite/Cargo.toml` の 34 行目は `float_roundtrip` だけ、機能 `formal-exchange` は `arbitrary_precision` を足すだけ）。

この上限で読む箇所は次のとおりである。

| 読む文書 | 書き手 | 箇所 |
|---|---|---|
| 判定の報告 `report-N.json` | Lean | `cycle.rs` の `read_json`（188〜191 行目）、250 行目 |
| 照会の索引 `index.json` | Lean | 同 `read_json`、482 行目 |
| 照会 `queries.json` | Lean | `cycle.rs` の `Artifact::json`（147〜150 行目）、398 行目。`proof_queries.rs` の `parse`（67〜68 行目）、35 行目 |
| 証明書 `certificates.json` | Lean | `cycle.rs` の 348 行目 |
| builtins・stdlib | Rust | `proof_queries.rs` の `parse` |

### Lean の読み込み（上限なし）

Lean 4 v4.34.1（`formal/lean-toolchain`）の `src/lean/Lean/Data/Json/Parser.lean` の `anyCore`・`arrayCore`・`objectCore`（202〜274 行目）は、相互再帰の `partial def` であり、深さを数えない。`Json.parse`（286〜287 行目）はこれを呼ぶだけである。`formal/SurfaceCheck/Main.lean` は三文書を `Json.parse` で読む（44〜45 行目、243〜245 行目）。`formal/` の中に深さの上限を持つ読者は無い。

実行でも、深さ 3,977 の corpus（後の `elif-990`）を `surfaceCheck` に直接渡すと、2 分 19.5 秒・最大常駐 483 MB で終了 0、`result` は `{"ok": true}` だった。深さに上限は無いが、Lean の処理時間が深さとともに増え、formal-check の一周回 60 秒の打ち切り（`cycle.rs` の `INPUT_TIMEOUT`）が先に効く。

### Rust の書き出しと処理系の上限

Rust の書き出し（`crates/benitoite/tests/desugar_export/exchange.rs`）は、文の並びを `statements` の再帰で入れ子のオブジェクトにし（4573〜4594 行目）、serde_json の `Value` を `to_vec` で書く。書き出しには深さの上限が無く、深さ 3,977 も書けた。

処理系の構文解析器は AST の深さを 1,000 に制限する（[02-03「入れ子の深さ」](../../../../design/02-impl/02-03-frontend.md#入れ子の深さ)、`syntax/parser/mod.rs` の `MAX_DEPTH`）。同節は、ブロックの中の `i` 番目の文を深さ `i + 1`、左結合の演算子と `else if` の各 `if` をそれぞれ 1 段と数える。このため、一つのブロックの文と束縛は約 995 まで、演算や `else if` の連なりも約 1,000 まで受理する（実行では、`bind` の連なりが 996 番目の束縛で E0208 になった）。

まとめると、上限は三つの層にある。

| 層 | 上限 | 当たる入力 |
|---|---|---|
| 処理系の構文解析器（E0208） | AST の深さ 1,000 | 文の並び・演算・`else if` が約 1,000 を超える入力 |
| 比較の道具の応答器の corpus の読者 | JSON の深さ 256 | corpus の深さが 256 を超え、かつ Lean が照会を出す入力 |
| 比較の道具の serde_json の読者 | JSON の深さ 128 | Lean の報告・照会・証明書の深さが 128 を超える入力 |

Lean の `Json.parse` は上限を持たず、処理時間の打ち切り（60 秒）が実際の限界になる。

## 深い JSON になるプログラムの形

### 測り方

入力ごとに formal-check を走らせ、Lean の実行ファイルの代わりに包みの台本（[evidence/wrap.sh](evidence/wrap.sh)、[evidence/wrap2.sh](evidence/wrap2.sh)）を `--lean-bin` に渡して、交換の三文書と Lean の出力を写した。深さは、文字列の中の括弧を除いて容器の入れ子を数える小さな道具（[evidence/jdepth.c](evidence/jdepth.c)）で測り、最も深い位置の鍵の道を [evidence/depth.py](evidence/depth.py) で出した。入力は [evidence/gen_shapes.py](evidence/gen_shapes.py) が作る。CLI は二つ使った。

- 上限 256 の CLI: m1macmini の、R50.20r の案 B2 の差分を入れた release の CLI（機能 `formal-exchange`）。
- 上限 4096 の CLI: mpgz690edgew で、基準の写しに案 B2 の差分と応答器の上限を 4096 にする差分を当て、別の `CARGO_TARGET_DIR` で `cargo build --release --locked -p benitoite --features formal-exchange --bin benitoite` したもの（1 分 51 秒）。

### 束縛と文の連なり

交換の形式では、表層のブロックは連結リストである。Lean の `Block`（`formal/Benitoite/Exchange/Syntax.lean` の 305〜313 行目）は `bind … (rest : Block)`・`seq (expr) (rest : Block)` などの帰納型で、符号化は `{"bind":{…,"rest":…}}` の形になる（同 388〜390 行目）。コア計算の本体も `letIn (bound body : Comp)`（645 行目）で、`{"letIn":{"bound":…,"body":…}}` になる（688 行目）。どちらも、文一つごとに容器が 2 段増える。

比較の入力（`List.concatenate` の束縛の連なりと別名とリストのリテラル）の corpus の深さは次のとおりである。`n` は束縛の数で、`n ≧ 8` では深さが `2n + 22` になる（`n ≦ 4` は別の定義の深さ 30 が最大）。

| n | corpus の深さ | 照会の周回 | 上限 256 の CLI | 上限 4096 の CLI |
|---|---|---|---|---|
| 1・2・4 | 30 | 1 | 受理 | 受理 |
| 8 | 38 | 1 | 受理 | — |
| 16 | 54 | 1 | 受理 | — |
| 64 | 150 | 1 | 受理 | — |
| 112 | 246 | 1 | 受理 | 受理 |
| 120 | 262 | 1 | 道具の失敗 | 受理 |
| 128 | 278 | 1 | 道具の失敗 | 受理（3.4 秒） |
| 256 | 534 | 1 | 道具の失敗 | 受理（7.2 秒） |
| 500 | 1,022 | 1 | 道具の失敗 | 受理（21.0 秒） |
| 990 | 2,002 | 1 | 道具の失敗 | 受理（77.3 秒） |

`2n + 22 > 256` から、上限 256 の CLI で失敗し始めるのは `n = 118` である。最も深い位置は表層の `surface.body` の `bind.rest` の連なりの先で、失敗の位置（5,913 バイト目）はコア計算の `letIn.body` の連なりの中である（オブジェクトの欄が名前の順に並び、`core` が `surface` より前に来る）。

最も深い位置を調べると、F-CONN 5 で最も深い入力（後の節）も同じ機構だった。`testdata/stdlib/width-u64-convert.bnt` の corpus（深さ 145）は表層の `seq.rest` の連なり、生成入力 `random-515.bnt`（深さ 138）はコア計算の `letIn.body` の連なりが最も深い。

### 形ごとの深さの増え方

上限 4096 の CLI で測った。深さの式は測った点から求めた。

| 形 | 1 段あたりの深さ | 測った点 | 照会 | 結果 |
|---|---|---|---|---|
| 整数の束縛の連なり `bind x_i <- x_{i-1} + 1` | 2（`2n + 20`） | 64→148、128→276、500→1,020、990→2,000 | なし | すべて受理 |
| 文の並び `Console.writeLine(…)` | 2（`2n + 15`） | 128→271、500→1,015、990→1,995 | なし | すべて受理 |
| 篩付きの結果の連なり、別名なし | 2（`2n + 20`） | 128→276 | なし | 受理（上限 256 の CLI でも受理） |
| 左結合の演算 `a + 1 + 1 …` | 2（`2n + 16`） | 128→272、500→1,016、990→1,996 | なし | 990 だけ Lean が 60 秒で打ち切り |
| `else if` の連なり | 4（`4n + 17`） | 64→273、256→1,041、500→2,017、990→3,977 | なし | 990 だけ Lean が 60 秒で打ち切り（直接なら 139.5 秒で受理） |
| 篩の述語の連言 `{x \| 0 < x + 1 and …}` | 2（corpus `2n + 16`、Lean の報告 `2n + 9`） | 48→報告 105、64→報告 137 | なし | 64 から Rust が報告を読めず道具の失敗 |

`else if` は、`if` の `no` の欄がブロックであり、`{"ite":{"no":{"last":{"expr":{"ite":…}}}}}` と 1 段ごとに容器が 4 段増える。処理系の上限の近くの `else if` の連なりは、深さ約 4,000 に達する。

篩の述語の連言では、corpus は深さ 272 まで（`n = 128`）書けたが、Lean の判定の報告（型を含む）が `2n + 9` の深さになり、Rust の `read_json` が serde_json の上限 128 で読めなかった（`report-0.json: recursion limit exceeded at line 153 column 128`）。照会の有無にかかわらず起きる。`n = 48` は受理、`n = 64` は失敗で、式から失敗し始めるのは `n = 60` と見込む（59・60 は走らせていない）。応答器の上限 256 と別の上限であり、上限 4096 の CLI でも起きる。

### 照会の有無

上限 256 に当たるのは、Lean が照会を出した入力だけである。整数の束縛・文の並び・演算・`else if` の形は、深さ 2,000 でも照会を出さず、応答器が corpus を読まないので、上限 256 の CLI でも比較できる。比較の入力は、Lean が `List.concatenate` の結果の篩の義務について照会を出す（周回 1）ので、当たる。

## F-CONN の入力への当たり

### 結果の行の分類

F-CONN 5 の統合の結果（mpgz690edgew の作業木の `target/fconn5/merged-full/`）は、基準 `51d57833c` で 166 の部分がすべて成功し、`failed` と `notReached` は空である。行の集計は受理の一致 53,252、期待どおりの拒否 1、`notComparable` 24、`excluded` 418、`preparationFailed` 0 である。全部分の行を読んで理由を数えた。

| 分類 | 理由 | 件数 | 中身 |
|---|---|---|---|
| `excluded` | `rustDiagnostic` | 415 | Lean 側は `notRun`（Rust exchange rejected input） |
| `excluded` | `noMainFile` | 3 | 同上 |
| `notComparable` | `outOfScope` | 24 | `Task`・`TaskGroup`・`Benitoite.Network.Http.serve` を使う入力（Rust は受理） |

入れ子の上限による失敗は一件も無い。道具の失敗は、比較の規則（[signatures.md](../signatures.md) の受け入れの条件 2）では承認で成功に変えられず部分の失敗になるので、起きていれば `failed` に出る。黙って比較から外れた行も無い。

### 交換の文書の深さ

F-CONN 5 の準備（`target/fconn5/prep/`）と全部分の実行の置き場（`target/fconn5f/results/`）の JSON 43,176 本の深さを測った（集計は [evidence/fconn5-depth-summary.tsv](evidence/fconn5-depth-summary.tsv)。生の一覧は 4,020,939 バイト、SHA-256 は `47fa8fe689278489b66108da1c1184872fb59da531a3ae1e344f8cdb03d733a2` で、写していない）。

| 種類 | 件数 | 最大の深さ | 128 超 | 256 超 |
|---|---|---|---|---|
| corpus（入力ごと） | 671 | 145 | 487 | 0 |
| builtins・stdlib（入力ごと） | 各 671 | 15・8 | 0 | 0 |
| 照会 | 671 | 14 | 0 | 0 |
| 判定の報告 | 5,449 | 24 | 0 | 0 |
| 証明書 | 26,137 | 108 | 0 | 0 |
| 全 JSON | 43,176 | 191 | 532 | 0 |

応答器が読む入力ごとの corpus は最大 145 で、上限 256 との差は 111 である。Rust が serde_json で読む Lean の出力は最大 108 で、上限 128 との差は 20 である。どちらも、今の F-CONN の入力では当たらない。ただし、上限を超える入力を足せば、F-CONN でも同じ道具の失敗になる（`answer_proof_queries` は同じ読者を使う）。

### 性能の比較の節 16.5 の入力

R50.20r と同じ節 16.5 の全入力（本文の重複を除いて 205）を、上限 4096 の CLI で formal-check した（[evidence/bench16.tsv](evidence/bench16.tsv)、1 本あたり最大 4.1 秒）。Rust が受理する 148 本は、すべて Lean も受理した。そのうち 52 本は corpus の深さが 256 を超え、その 24 本は照会を出す。52 本を上限 256 の CLI で formal-check すると、照会を出す 24 本だけが `corpus: JSON nesting exceeds 256` の道具の失敗になり、28 本は受理した（[evidence/bench-256.tsv](evidence/bench-256.tsv)）。

道具の失敗になる 24 本は、比較の点で 50 である。どれも `n = 128` の族で、`build-list-repeat`（12 点）、`build-string-repeat`（12）、`build-bytes-repeat`（10）、`build-list-copy-only`・`build-string-copy-only`（各 4）、`build-list-prepared`・`build-list-single-all`・`build-string-prepared`・`build-string-single-all`（各 2）である。

## 直し方の案

### 案 A 比較の道具の読者の上限を上げ、読む箇所を揃える（推す案）

応答器の corpus の読者の上限を、処理系の構文の上限に見合う値に上げる。あわせて、Lean の出力（報告・索引・照会・証明書）と builtins・stdlib を読む serde_json の箇所を、同じ積み重ねの読者に替える。交換の形式は変えない。

- 例: 上限 4096 で、比較の入力は `n = 990`（深さ 2,002）まで Lean の実入口の受理を確かめられた。照会のない形も含め、処理系が受理する範囲は、`else if` の連なりの深さ約 4,000 を除いて 4096 に収まる。値は、1 段あたり最大 4 の増え方を処理系の上限 1,000 に掛けた約 4,000 に余裕を足して決めるか、構文の上限の定数から導く。
- P1 への影響: 主張の定義（Rust の受理 ⊆ Lean の実入口の受理）は変えず、確かめられる入力の範囲を処理系が受理する範囲に近づける。読者が返す値は、上限内の入力では今と同じなので、F-CONN の既存の行の判定は変わらない（F-CONN の文書は最大 191）。
- 交換の形式の版: 変えない（`config.exchangeVersions` の corpus 19 などはそのまま）。
- 作業量: Rust の比較の道具の中だけで、`proof_query_corpus.rs` の上限、`proof_queries.rs` の `parse`、`cycle.rs` の `read_json` と `Artifact::json` の差し替え、R50.17 の深さの試験の境界の付け替え、深い入力の formal-check の試験の追加。処理系の本番の検査・Lean・交換の形式は変えない。見込みは 1〜2 時間で、検査は formal-check の試験と応答器の example の試験を要する。全比較は、読者だけの変更なので、計画の割り当てで要否を決める。
- 残る限界: Lean の処理時間である。上限の近くの演算と `else if` の連なりは、一周回 60 秒の打ち切りで `stopped` になる（道具の失敗ではなく打ち切りとして出る）。深い `Value` の解放は serde_json の `Drop` の再帰であり、上限の値で既定のスレッドのスタックに収まることを試験で確かめる必要がある（深さ 2,002 の受理は確かめた）。

### 案 B 交換の形式で長い連なりを配列にする

Rust の書き出しで、ブロックの文の連なりとコア計算の `letIn` の連なりを配列にし、Lean の読み込みで連結リストへ戻す。

- 例: `{"bind":{…,"rest":{"bind":{…,"rest":…}}}}` を `{"stmts":[{"bind":{…}},{"bind":{…}}],"last":…}` にすると、束縛の数によらず深さが一定になる。
- P1 への影響: Lean の型（`Block`・`Comp`）は変えないが、読み込みの関数が変わるので、交換と Lean の対応のレビューと全比較のやり直しを要する。演算・`else if`・篩の述語の入れ子は残るので、上限の問題は一部しか解けない（`else if` の 990 は深さ約 4,000 のまま）。
- 交換の形式の版: corpus を 19 から上げ、`config.exchangeVersions` と全ての固定例・Python の検査（`check_batch3.py` などの `rest` を辿る道具）を直す。
- 作業量: Rust の書き出し、Lean の符号化と読み込み、固定例、道具、全比較。数日の規模と見込む。

### 案 C 上限を超える入力を理由つきの比較不能として数える

道具の失敗を、`notComparable` の新しい理由（たとえば `exchangeNesting`）で数え、承認済みの期待の行で管理する。

- 例: 節 16.5 の 50 点や `n = 128` の比較の入力は、「Rust は受理、Lean は未比較」として記録に残る。
- P1 への影響: 主張の範囲を、交換の深さが上限以下の入力に明示的に狭める。比較の規則は `notComparable` を既決の観測境界の個々の行に限っており（signatures.md の受け入れの条件 4）、新しい境界の承認と規則の改訂を要する。
- 交換の形式の版: 変えない。
- 作業量: 比較の道具の出力の分類と、期待の行の起草・承認。今の F-CONN の入力には該当の行が無いので、規則を足しても当面は使われない。

### 案 D 処理系の側で同じ上限を設ける

処理系が、交換の深さが上限を超えるプログラムを拒否する。

- 例: 応答器の 256 に合わせると、一つのブロックの文を約 117 まで、`else if` の連なりを約 60 までに制限することになる。節 16.5 の 52 本（0.0.13 も受理していた `n = 128` の族）と、F-CONN の `width-u64-convert.bnt` のような数十の文を持つ利用者のプログラムが、拒否に近づくか拒否になる。
- P1 への影響: 比較できない入力を処理系が受理しなくなるので、主張の範囲と受理の範囲が一致する。代わりに、受理の範囲を比較の道具の都合で狭める。
- 交換の形式の版: 変えない。
- 作業量: 構文の上限の変更、診断、設計書 02-03、既存の試験と golden の見直し。利用者の書ける形を狭める決定なので、採るなら独立の問いとして判断を要する。

### 推す案と理由

案 A を推す。上限 256 と 128 は、どちらも比較の道具の中の読者の値であり、Lean・交換の形式・処理系の本番の検査はより深い入力を扱える。読者を揃えて上限を上げれば、交換の形式も P1 の主張の定義も変えずに、確かめられる範囲を処理系の受理の範囲に近づけられる。案 B は作業が大きく、演算や `else if` の入れ子が残るので上限の問題を解き切らない。案 C は主張の範囲を狭め、案 D は利用者の書ける形を狭める。

## 調べる途中で見つけたこと

### 篩付きの束縛の連なりで応答器がメモリを使い尽くす

各束縛に `Integer{v | 0 < v}` の注釈を付けた連なり（`refined-bind-64`、corpus の深さ約 148）を formal-check すると、Lean の周回 0 は 4 秒で終わり 384 件・8.9 MB の照会を書いた。続く Rust の応答器（`proof_queries::answer`）が常駐メモリを増やし続け、mpgz690edgew で約 121 GB に達したので、14:39〜14:41 の約 2 分で止めた。その後は 16 GB の仮想メモリの上限（`ulimit -v`）を付けて走らせ、同じ入力が 10 秒で上限に当たって確保の失敗で終わることを確かめた。`n = 16` では応答器は終わるが、Lean の周回 1 が 60 秒で打ち切られた。

入れ子の上限とは別の問題であり、深さ 256 以下で起きるので、今の上限のままでも起きる。全比較の入力に同じ形が入ると、全比較の機械のメモリを使い尽くすおそれがある。原因は続きの調査（[応答器の常駐メモリの調査](answerer-memory.md)）で調べた。

### 包みの台本の打ち切りで Lean のプロセスが残る

formal-check が 60 秒で包みの台本を止めると、台本が `exec` しない形（[evidence/wrap2.sh](evidence/wrap2.sh)）では、子の `surfaceCheck` が残った。残った 2 本は手で止めた。formal-check 自身の打ち切りは直接の子だけを止めるので、`--lean-bin` に台本を渡すときは `exec` で替わる形にする必要がある（[evidence/wrap.sh](evidence/wrap.sh) はそうしている）。

## 設計者に問う点

1. 案 A・B・C・D のどれを採るか（推す案は A）。
2. 案 A を採るなら、上限の値（4096 のような固定の値か、構文の上限の定数から導く値か）と、serde_json の 128 で読む Lean の出力の箇所も同じ作業で揃えるか（推すのは、同じ作業で揃える）。
3. 案 A を採るなら、作業の時期（この改造の中か、別の作業か）と、節 16.5 の 50 点と比較の入力（`n = 128`）を formal-check でもう一度確かめるか。
4. 篩付きの束縛の連なりで応答器がメモリを使い尽くす件を、どう扱うか（原因の調べを今行うか、後の課題にするか）。全比較の機械を守るため、formal-check と応答器に常駐メモリの上限を設けるかもあわせて問う。
5. 上限の近くの深い入力で Lean の一周回が 60 秒を超える件を、打ち切りのまま扱うか。

## 作ったもの

両機の、ホームの下の `src/benitoite-m014/r50u-nest/` に次を作った。消していない。

| 機械 | 中身 | 大きさ |
|---|---|---|
| mpgz690edgew | 基準の写し（`src/`、案 B2 と上限 4096 の一時の差分を当てたもの）、その `target/`（上限 4096 の CLI）、入力（`in/`・`bench16/`）、写した三文書と Lean の出力（`keep/`）、台本と深さの道具、F-CONN 5 の深さの一覧（`survey-all.tsv`） | 約 1.9 GB |
| m1macmini | R50.20r の案 B2 の CLI の写し 2 本、入力（`in/`・`bench/`）、写した三文書（`keep/`）、台本 | 約 0.1 GB |

作業の後の空きは、mpgz690edgew が約 410 GB、m1macmini が約 110 GB だった（m1macmini は別の担当の作業も使っている）。記録に写したものは [evidence/](evidence/) にある（台本、深さの道具、入力の生成器、一時の差分、節 16.5 の結果、F-CONN 5 の深さの集計）。
