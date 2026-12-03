# R40.31 の結果

最新の状態（続き1）: 効果の型引数へ J-R40-23 (d) を及ぼす直しを入れ、`export_batch2_failure` は入力を変えずに通った。既存の行 `r10b.26/probes/pos_effect.bnt` は取りまとめの判断（案 A）で期待を E0514 から受理へ改めた。完了条件は全て通り、lib の全件は2,120件成功・失敗0件だった。末尾の「続き1」を現在の結果とし、それより前は初回の記録として残す。

## 基準と前提

- 担当: 初回は Codex（GPT-6.1-Sol、effort high）。続き1 は Claude Opus 5.5（Codex の続き）。

- B_WORK: `ea1cdbdc377dee88f3763a9669656850c4073a20`。開始時の HEAD と一致した。
- 作業木は `<repo>`、ブランチは依頼文の `m014/r40.f` である。git の書き込み操作は行わない。
- `private/AGENTS.md` はこの作業木に無かった。
- 依頼文の写しと `units.md` の R40.31 の行・共通指示に食い違いは無い。文書では R40.31 は群 F の表の行である。取りまとめの補足を優先し、work は取りまとめに委ねる。
- R40.30 の「続き1」と、R40-L.04x2 の四条件・16入力を読んだ。J-R40-2 は案 A である。新しい受理は同じ16入力のうちの7入力で確かめる。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 標準の5宣言が Lean の実表と同じ引数名・型・結果の篩・空のエフェクトを持ち、実入口で入力と結果の測度の等号を使えることを守る。文字数とバイト数の混同、異なる引数スロットの混同、契約を越える長さの主張を拒否することも守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 宣言から結果の篩が抜ける、測度が入れ替わる、等号の向き又は参照スロットが違う、callback の期待する篩が値の出どころへ混入する変更で失敗する。変更前の失敗は後の検査記録に記す。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の Bytes・String の実行試験は結果の値を確かめるが、入力との関係を型検査が引き継ぐことを確かめない。署名の5行を型検査の公開の出力で照合する試験と、実際のスクリプトを検査する16行の試験を各一件置く。後者は呼び出しのスロットの代入と含意の検査を接続する危険を受け持つ。既存の `check_files` と `run_rows` を使う。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。実際の標準のソースを読み、型検査と pipeline の公開の出力を確かめる。

テストの削除・ignore の追加・既存の期待の変更はしない。深い入れ子・長いリストを追加しない。

## 変更したファイル

| ファイル（リポジトリの根から） | 変更と理由 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Bytes.bnt` | `fromList`・`toList`・`length` の結果に入力との長さの等号を加えた。Lean の `StandardBytesPreciseResponse.predicate` の向きとスロットに揃えた |
| `crates/benitoite/src/prelude/stdlib/String.bnt` | `byteLength`・`characterCount` の結果を、それぞれ入力のバイト数・文字数と等しい整数にした |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 署名5行の表の試験 `bytes_string_length_signatures_match_lean` を加えた |
| `crates/benitoite/tests/refinement_domains.rs` | Lean の実入口と同じ16入力の表の試験 `bytes_string_length_relations_follow_lean_entry` を加えた |
| `crates/benitoite/skill/references/stdlib/Bytes.md`・`String.md` | `gen_skill` による再生成の対象。手では直さない |
| `crates/benitoite/tests/desugar_export/interval.rs`（触るファイルの外の追随） | 精密な `String.byteLength` の参照により増えた4定義を、既存の `outsideDependentFunction` の件数と理由の在庫に加える。交換の判定は変えない |
| 本書（新規） | 完了条件と検査の証拠 |

標準の本体の解き方・Rust の本番の判定・公開の Rust API・既存の試験の期待は変更しない。単位の外の追随は下記の区間 manifest の固定件数と理由の在庫である。文書の例と例の件数は変えない。

## P1 と Lean の実入口との対応

`formal/Benitoite/Release/Refinement/` の次の参照を読んだ。

- `StandardModelSignatures.lean` の `Primitive.name` は p125・p129・p135・p295・p298 を5名へ対応させる。`source7` は `StandardBytesPreciseResponse.table signatureBase` であり、`Primitive.provider` の同じ5行がこの表を読む。`Primitive.signature` は同じ5行で `StandardBytesPreciseResponse.signature` の各 API を読む。
- `StandardBytesPreciseResponse.lean` の `signature` は型引数なし・唯一の引数・結果の篩・空のエフェクトを持つ。`table` は通常の表の δ を共有し、署名を `lookup` に替える。`StandardModelResponse.bytesPrecise_signature` と `bytesPrecise_provider_delta` が合成表の対応を示す。
- 対象5名は組込みの公開名そのものであり、別の本体の行への改名は無い。`BytesLengthEntryExamples.lean` の `*_lookup` が実表の各公開名を直接照合する。`accepts`・`rejects` は `CheckAccept.checkProgramAccepted` を呼び、拒否は `.typing` の `.rejected` に限る。
- [R40-L.04x2 の結果](../r40-l.04x2/results.md)の第2節の四条件は全て済みである。この単位では Lean のビルドを実行していない。

署名の表の期待は次の5行である（`r` は結果、引数はいずれも一つ）。述語の向きも Lean の定義から写した。

| 公開名 | 引数 | 結果 | Lean の `predicate` の API |
|---|---|---|---|
| `String.byteLength` | `s: String` | `Integer{r \| r = String.byteLength(s)}` | `.stringBytes` |
| `String.characterCount` | `s: String` | `Integer{r \| r = String.characterCount(s)}` | `.stringCharacters` |
| `Bytes.length` | `b: Bytes` | `Integer{r \| r = Bytes.length(b)}` | `.bytesLength` |
| `Bytes.fromList` | `bs: List[Byte]` | `Bytes{r \| Bytes.length(r) = List.length(bs)}` | `.bytesFromList` |
| `Bytes.toList` | `b: Bytes` | `List[Byte]{r \| List.length(r) = Bytes.length(b)}` | `.bytesToList` |

次の16行は `BytesLengthEntryExamples.lean` の `#guard` と同じ入力である。共通の完全名は `bytes_string_length_relations_follow_lean_entry`、拒否の期待は全て E0474 である。受理の7行は引数の篩を使い、リテラルは拒否の2行だけに置く。checks.md 第10節に R40.31 固有の行は無いが、引数位置の篩は行6・7・13・14で対照にした。

| # | 入力（表層の字面） | Lean の `#guard` の式（`bytes_entry%` の中） | Rust の期待 |
|---:|---|---|---|
| 1 | `function count(s: String{v \| String.characterCount(v) = 3}) -> Integer{r \| r = 3}、return String.characterCount(s: s)` | `accepts "String.characterCount" (charactersMaterial "String.characterCount")` | 受理 |
| 2 | `function count(s: String{v \| String.characterCount(v) = 3}) -> Integer{r \| r = 3}、return String.byteLength(s: s)` | `rejects "String.byteLength" (charactersMaterial "String.byteLength")` | 拒否（E0474） |
| 3 | `function count(s: String{v \| String.byteLength(v) = 4}) -> Integer{r \| r = 4}、return String.byteLength(s: s)` | `accepts "String.byteLength" (stringBytesMaterial "String.byteLength")` | 受理 |
| 4 | `function count(s: String{v \| String.byteLength(v) = 4}) -> Integer{r \| r = 4}、return String.characterCount(s: s)` | `rejects "String.characterCount" (stringBytesMaterial "String.characterCount")` | 拒否（E0474） |
| 5 | `function count() -> Integer{r \| r = 3}、return String.byteLength(s: "aéc")` | `rejects "String.byteLength" literalStringMaterial` | 拒否（E0474） |
| 6 | `function consume(s: String, f: function(value: Integer{r \| r = String.characterCount(s)}) -> Integer) -> Integer、return f(value: String.characterCount(s: s))` | `accepts "String.characterCount" (countConsumerMaterial "String.characterCount")` | 受理 |
| 7 | `function consume(s: String, f: function(value: Integer{r \| r = String.characterCount(s)}) -> Integer) -> Integer、return f(value: String.byteLength(s: s))` | `rejects "String.byteLength" (countConsumerMaterial "String.byteLength")` | 拒否（E0474） |
| 8 | `function size(b: Bytes{v \| Bytes.length(v) = 2}) -> Integer{r \| r = 2}、return Bytes.length(b: b)` | `accepts "Bytes.length" (bytesLengthMaterial 2)` | 受理 |
| 9 | `function size(b: Bytes{v \| Bytes.length(v) = 2}) -> Integer{r \| r = 3}、return Bytes.length(b: b)` | `rejects "Bytes.length" (bytesLengthMaterial 3)` | 拒否（E0474） |
| 10 | `function make(bs: List[Byte]{v \| List.length(v) = 3}) -> Bytes{r \| Bytes.length(r) = 3}、return Bytes.fromList(bs: bs)` | `accepts "Bytes.fromList" (fromListMaterial 3)` | 受理 |
| 11 | `function make(bs: List[Byte]{v \| List.length(v) = 3}) -> Bytes{r \| Bytes.length(r) = 4}、return Bytes.fromList(bs: bs)` | `rejects "Bytes.fromList" (fromListMaterial 4)` | 拒否（E0474） |
| 12 | `function make() -> Bytes{r \| Bytes.length(r) = 2}、return Bytes.fromList(bs: [1, 2, 3])` | `rejects "Bytes.fromList" literalListMaterial` | 拒否（E0474） |
| 13 | `function consume(bs: List[Byte], cs: List[Byte], f: function(value: Bytes{r \| Bytes.length(r) = List.length(bs)}) -> Integer) -> Integer、return f(value: Bytes.fromList(bs: bs))` | `accepts "Bytes.fromList" (fromListConsumerMaterial false)` | 受理 |
| 14 | `function consume(bs: List[Byte], cs: List[Byte], f: function(value: Bytes{r \| Bytes.length(r) = List.length(cs)}) -> Integer) -> Integer、return f(value: Bytes.fromList(bs: bs))` | `rejects "Bytes.fromList" (fromListConsumerMaterial true)` | 拒否（E0474） |
| 15 | `function bytes(b: Bytes{v \| Bytes.length(v) = 2}) -> List[Byte]{r \| List.length(r) = 2}、return Bytes.toList(b: b)` | `accepts "Bytes.toList" (toListMaterial 2)` | 受理 |
| 16 | `function bytes(b: Bytes{v \| Bytes.length(v) = 2}) -> List[Byte]{r \| List.length(r) = 3}、return Bytes.toList(b: b)` | `rejects "Bytes.toList" (toListMaterial 3)` | 拒否（E0474） |

## 変更前の確認と途中の失敗

変更前の標準の宣言で、次の二件は意図した理由で失敗した。

| コマンド | 出力と理由 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::bytes_string_length_signatures_match_lean` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.12s`。`String.byteLength` の `left` は基の整数型で、期待の `right` にだけ `Eq(Var(Bound(0)), Measure(StringBytes, Var(Bound(1))))` があった |
| `cargo test -p benitoite --test refinement_domains -- --exact bytes_string_length_relations_follow_lean_entry` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 70 filtered out; finished in 0.09s`。最初の文字数の行が `expected acceptance` に対して E0474 となった |

署名の試験の初回コンパイルでは `Ty::Con` の第3引数を落としたため E0061 となった。試験の `base` に `RangeIndex::TOP` を渡して直し、上の変更前の失敗を確認した。このコンパイルの失敗を退行検出の証拠には数えない。

## 既存の交換試験で見つかった問題

`cargo test -p benitoite --test desugar_export` の初回全件は次の行で終了101だった。

```text
test result: FAILED. 68 passed; 2 failed; 1 ignored; 0 measured; 0 filtered out; finished in 17.24s
```

失敗は `export_batch2_failure` と `export_interval_manifest` である。既存の ignored は `export_desugar_corpus`（`formal: scripts/check-formal.sh が走らせる`）である。

### Failure の交換入力

`cargo test -p benitoite --test desugar_export -- --exact export_batch2_failure` は次の行で終了101だった。

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 70 filtered out; finished in 0.58s
```

`failure-handlers` の `translated() -> Integer uses Failure.Fail[Integer]` にある
`case Failure.raise(error) -> Failure.raise(String.characterCount(error))` が E0514 となった。

```text
incompatible failure types `Integer` and `Integer` in one effect set
convert errors explicitly in a failure clause before joining effects
```

これは sandbox の既知の失敗ではない。精密な結果が `Failure.raise` の失敗型の型引数に入り、関数の宣言する基の `Integer` と失敗型の厳しい等しさで衝突する。期待0件に対して実際の誤りは1件である。検査器や既存の期待を変更していない。

処置の候補は次の注釈付き束縛である。文字数の計算と整数を再送する契約を保ち、使わない等号の事実だけを基の整数型で忘れる。試験の期待（受理・診断0件）は保つ。標準本体への注釈追加は依頼文の補足に明示されているが、既存の試験入力にまで適用するかを非同期の質問で取りまとめへ確認中である。まだこの候補を試験入力へ適用していない。

```text
case Failure.raise(error) ->
  bind count: Integer <- String.characterCount(error)
  Failure.raise(count)
```

### 区間 manifest の固定件数

初回の `export_interval_manifest` は `excludedDefinitions` の合計について `left: 30`・`right: 26` で失敗した。次の4定義は全て `String.byteLength` を直接参照する。結果が引数に依存するため、参照の関数型が `exchange.rs` の `Ty::Fn` の既存の `f.is_dependent()` に該当し、`outside("dependent function type")` となる。R40.30 で読んだ境界と同じであり、依存する関数型の交換は R50 の範囲である。

| 定義 | 入力中の箇所（`crates/benitoite/testdata/packages/libraries.files/pure-json/`） | 既存の分類 |
|---|---|---|
| `PureJson.Parser.ident` | `Parser.bnt` の `j = String.byteLength(expected)` | `outsideDependentFunction` |
| `PureJson.Scan.input` | `Scan.bnt` の `Input(..., length: String.byteLength(source))` | 同上 |
| `PureJson.Numbers.written` | `Numbers.bnt` の各種長さの計算 | 同上 |
| `PureJson.Numbers.trimZeros` | `Numbers.bnt` の `String.byteLength(s) - 1` | 同上 |

取りまとめの補足で許可された固定件数の追随として、合計を26から30へ、`json-wasm-same` の理由の在庫を8定義から12定義へ更新した。既存の理由8行は全て保ち、4定義の理由を明記した。入力・型検査の結果・交換の対象を決める判定・公開の API は変えていない。義務や事実を落とす変更は無い。4定義は分類を増やす前から既存の判定で除外されており、判定の緩和で試験を通す変更ではない。

## 完全名の存在と成功の確認

存在は成功と分け、次のコマンドの出力で確認した。

```sh
cargo test -p benitoite --lib -- --list
cargo test -p benitoite --test refinement_domains -- --list
cargo test -p benitoite --test desugar_export -- --list
```

```text
typeck::tests::refinement::bytes_string_length_signatures_match_lean: test
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
resolve::tests::all_stdlib_sources_resolve: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
2153 tests, 0 benchmarks
bytes_string_length_relations_follow_lean_entry: test
71 tests, 0 benchmarks
batch3::export_batch3_builders: test
export_batch2_failure: test
export_interval_manifest: test
71 tests, 0 benchmarks
```

次の各完全名を一件ずつ実行した。署名の試験は5行、領域の試験は16入力の全行を含む。列挙の件数だけを成功の根拠には数えない。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::bytes_string_length_signatures_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.10s` |
| `cargo test -p benitoite --test refinement_domains -- --exact bytes_string_length_relations_follow_lean_entry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 1.07s` |
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.86s` |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.72s` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.07s` |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.15s` |
| `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch3_builders` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 4.56s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_batch2_failure` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 70 filtered out; finished in 0.58s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 21.05s` |

新しい16入力の試験は1.07秒だった。10秒を超える新規の試験や、大きさそのものを確かめる試験は無いので、長い試験には分類しない。既存の区間 manifest の試験は21.05秒だったが、新規の試験ではなく、ignore を追加していない。

## 生成物と検査の記録

`cargo run -p benitoite --example gen_skill` は終了0だった。出力には次の行があり（手元の絶対パスを `<repo>` に置き換えた）、差分のある生成物は2ファイルだけである。

```text
wrote <repo>/crates/benitoite/skill/references/stdlib/Bytes.md
wrote <repo>/crates/benitoite/skill/references/stdlib/String.md
```

区間 manifest の追随前の局所検査では、build・clippy・fmt は全て終了0で、最後の lib 全件は次の行で終了101だった。

```text
test result: FAILED. 2114 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 117.59s
```

失敗6件は全て `Operation not permitted`（コード1）による **sandbox の既知の失敗** だった。他の lib の失敗は無かった。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

区間 manifest の追随後に、交換の全件、build・clippy・fmt、その最後に lib 全件の順で確認し直した。最終版の結果は次の表に記す。

## 共通指示10の grep

B_WORK を固定して次を実行した。

```sh
git diff ea1cdbdc377dee88f3763a9669656850c4073a20 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```rust
+        let binding = resolved.stdlib(&format!("Benitoite.{name}")).unwrap();
```

該当は1行で、`src/typeck/tests/refinement.rs` の試験の中だけである。試験の外は0行である。標準の宣言が無いときに試験を失敗させる行であり、事実も義務も落とさない。本番の再帰する Rust の関数・構造体には変更が無い。

## 最終版の全件と局所検査

| コマンド | 終了 | 出力の行 |
|---|---:|---|
| `cargo test -p benitoite --test refinement_domains` | 0 | `test result: ok. 71 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.23s` |
| `cargo test -p benitoite --test desugar_export` | 101 | `test result: FAILED. 69 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 17.02s` |
| `cargo build -p benitoite --all-targets` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.66s` |
| `cargo fmt --all -- --check` | 0 | 出力なし |
| `cargo test -p benitoite --lib` | 101 | `test result: FAILED. 2114 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 118.96s` |

最後の lib 全件は2,153件（2,114成功・6失敗・33既存の ignored）で、基準から署名の表の試験1件が増えた。失敗は上に列挙した HTTP の6件だけであり、全て **sandbox の既知の失敗** だった。既知以外の lib の失敗は0件である。区間 manifest の試験への追随が入ったため、追随後に局所検査を改めて行い、その最後の lib 全件を最終の証拠とした。

`cargo test -p benitoite --test desugar_export` の最終版は `export_batch2_failure` だけが失敗した。これは既知の sandbox の6件とは別の、未処置の E0514 である。`batch3::export_batch3_builders` と `export_interval_manifest` は最終の全件でも通った。署名の5行・16入力の期待は全て通るが、R40.31 の全ての完了条件を満たしたとは扱わない。

## 計画からのずれと申し送り

- **未完了**: 指定の既存の交換試験 `export_batch2_failure` が E0514 で失敗する。入力への注釈追加を認めるかの回答待ちである。依頼文の「標準の本体」の例外を既存の試験入力へ黙って広げず、検査器・失敗型の等しさ・既存の試験入力・期待を変えずに止める。修正候補の具体的な字面は上に記した。
- 署名の5行、Lean の実入口と同じ16入力、標準の本体の指定4件、`batch3::export_batch3_builders`、領域試験全件、生成 Skill、局所の build・clippy・fmt は確認済みである。`export_batch2_failure` と、それを含む交換全件の成功は未達である。
- 区間 manifest の固定件数・理由の在庫を追随させた。補足が許可する範囲として処置し、判定の境界・入力・公開 API は変更していない。依存する関数型の交換は R50 に残る。
- 新しい試験は lib と統合に各1件である。既存の試験の削除、拒否の行の削除、ignore の追加は無い。標準の宣言は5行の置換、Rust の試験は追加229行・削除4行（差し引き225行増）、生成物は5行の置換である。Rust の本番のコードの差分は無い。
- `scripts/check.sh --level work` は取りまとめが行うので担当では未実施である。長い形式化の検査・Lean のビルド・golden の network 入力・sandbox の外でのHTTP 6件の再確認も担当では未実施である。20分を超えたコマンドは無い。
- git の書き込み操作はしていない。最終差分の検査・相対リンク・絶対パスの確認は下記。

```text
git diff --check ea1cdbdc377dee88f3763a9669656850c4073a20
終了0、出力なし
results links: ok; local absolute paths: 0
```

最終の共通指示10の grep も同じ1行であった。本書の相対リンクは存在を確認し、手元の絶対パスは0件だった。

## 続き1: 効果の型引数に J-R40-23 (d) を及ぼす直し（2026-11-20）

担当は Claude Opus 5.5（Codex の続き）。基準は同じ B_WORK `ea1cdbdc377dee88f3763a9669656850c4073a20` である。git の書き込み操作はしていない。

### 依頼と作業木の確認

取りまとめの判断（2026-11-20）は、前の回の停止（`export_batch2_failure` の E0514）を、J-R40-23 の案 (d) が効果の型引数（`Failure.Fail[E]`）に及んでいない欠けとして直すことである。Lean の入力は R40-L.31g（Lean の作業木のコミット `a4eb6cab7e19a8893a5fe58b785df7b409f8507b` の `formal/Benitoite/Release/Refinement/Surface/FailurePreciseEntryExamples.lean`）である。

開始時の作業木には、前の担当の次の未コミットの変更が残っていた。初回の記録の5宣言・試験・区間 manifest の追随・生成物はそのままであり、続き1 の分は次の三つだった。

- `typeck/solve/layers.rs`: `non_positive_result_arguments` が、型引数を持つ呼び出しの具体化した関数型の効果行の Fail の型を不変（`Polarity::Both`）として辿り、そこに現れる未固定の型引数を基の型への既定化の候補にする。`collect_non_positive_arguments` に始めの極性の引数を足した。部分適用の穴の関数と戻り値は従来どおり正の極性で始める。
- `typeck/tests/refinement.rs`: J-R40-23 の表 `inferred_type_arguments_follow_result_variance` に Fail の行4件と照合の形 `FailureBase`（`Failure.raise` の第2の型引数 E を照合する）。
- `tests/refinement_domains.rs`: `failure_precise_results_follow_lean_entry`（7行）。

前の担当の layers.rs の変更は意図どおりに書けていた。lib の全件で `typeck::tests::refine_check::layers_follow_sources_after_cores` の行「refined failure in function value」が E0514 で落ちたので、次の直しを足して完成させた。

### 足した直し: 宣言の Fail の篩で固定した型引数を既定化しない

失敗した行は `function fail(n:Integer{v|0<v}) -> Unit uses Failure.Fail[Integer{v|0<v}]` の本体の `Failure.raise(n)` である。宣言の Fail の型が篩を持つのに、E を基の `Integer` へ既定化したため、宣言と等しくならなかった。`mark_default_arguments` は流れ（`PairKind::Flow`）の行き先の固定の層だけを「注釈で固定した型引数」と数え、Fail の型の等しさの対（`PairKind::Equal`、`ReasonKind::FailureType`。solve.rs の効果の包含の検査が作る）を見ていなかった。

`mark_default_arguments` に、Fail の型の等しさの対の両側の原子を並べ、一方が固定の層（篩）を持てば他方のセルの類を既定化から外す分岐を足した。固定の層の判定は、流れの分岐の既存の式を補助の関数 `atom_has_fixed_layer` に出して共用した。宣言の Fail の型が基の型なら固定の層が無いので、`translated` の E は従来どおり基の型に既定化される。既定化を外すだけで、値から E への義務（`n` の型が E の部分型であること）と Fail の型の等しさの検査は残る。

### Lean の行との対応（P1）

Lean は `Expr.raise result error` で失敗の型を明示し、Fail の型は `CheckCompare.failSub` の `normTyEq`（篩を外さない等しさ）で比べる。処理系には型引数を明示する構文が無く、E は引数から推論し、この直しで次のように決まる。Lean が受理する E の選び方（基の型、または宣言と等しい篩付きの型）のどちらかを選ぶだけなので、Lean が拒否する E を選んで受理を広げることはない。

| Lean の `#guard` | 処理系の行（完全名・行の名前） | 処理系の期待 |
|---|---|---|
| (a) `accepts raiseIntegerMaterial` | `failure_precise_results_follow_lean_entry`「translated defaults the failure type to Integer」、`inferred_type_arguments_follow_result_variance`「failure effect defaults its inferred type argument」（E が篩を持たないことも照合）、`export_batch2_failure` の `failure-handlers` | 受理 |
| (b) `rejects raisePreciseMaterial` | 書けない。E を精密な型 `Integer{r \| r = String.characterCount(error)}` に明示する構文が無く、推論は (d) で基の型を選ぶ | 飛ばす |
| (c) `accepts returnPreciseMaterial` | `failure_precise_results_follow_lean_entry`「returning the precise count does not raise it」 | 受理 |
| (d) `accepts boundRaiseMaterial` | 同「annotated count keeps the base failure type」 | 受理 |
| (e) `rejects (closedMaterial intTy threeTy)` | 同「an explicitly refined failure does not fit a base failure」（Fail[Integer{r \| r = 3}] を持つ関数の引数で明示の型を作る。同じ入力ではない）、`inferred_type_arguments_follow_result_variance`「failure effect does not forget an explicitly fixed type argument」（不変の `Reference[E]` で E を固定） | 拒否（E0514） |
| (f) `accepts (closedMaterial threeTy threeTy)` | 同「the same explicitly refined failure type is accepted」、`inferred_type_arguments_follow_result_variance`「failure effect preserves an explicitly fixed type argument」「failure effect keeps a type argument fixed by the declared effect」（今回足した行。E が篩を持つことも照合） | 受理 |
| (g) `rejects (closedMaterial threeTy intTy)` | 同「a base failure does not fit a refined failure」「the declared effect does not refine an inferred failure type」、`inferred_type_arguments_follow_result_variance`「failure effect does not infer refinement from the declared effect」「failure effect fixed by the declared effect keeps the argument obligation」（今回足した行） | 拒否（E0514） |

(e)(f)(g) の関数の引数で作る行は、同じ入力の Lean の `#guard` ではなく、比べ方（`failSub`）の対照である。これらは直しの前から同じ判定であり、新しく受理する形ではない。「the declared effect does not refine an inferred failure type」（宣言 `Fail[Integer{r | r = 3}]` の中の `Failure.raise(3)`）は、直しの前後とも CLI の `check` で E0514 だった（一時に効果の行の走査を外して確かめ、戻した）。Lean の (f) は E を `threeTy` と明示して受理するので、処理系は Lean より狭い。

新しく受理する形は (a) の形だけであり、Lean の (a) の `#guard` が同じ入力である。逆変の位置の探りは、初回の記録の行6・7・13・14（引数のスロットを参照する篩を callback の引数に置く形）のままである。Fail の型は不変なので、効果の位置にスロットを参照する篩を置く形は (b) と同じく E を明示できず書けない。

### 直しの範囲（R40.32 への申し送り）

直しは `typeck/solve/layers.rs` の `non_positive_result_arguments`・`collect_non_positive_arguments`・`mark_default_arguments` だけである。範囲は、型引数を推論する全ての呼び出し（`Failure.raise` に限らず、`Failure.fromResult` などの標準と利用者の総称の関数）の、具体化した関数型の効果行の Fail の型に現れる未固定の型引数である。Fail の型の等しさの対の一方が篩を固定していれば既定化しない。Fail 以外の効果は型引数を持たない（`IEffect` が型を持つのは `failures` だけ）。群 F の R40.32 で精密な値を `Failure.raise` へ渡す形が出ても、この直しが同じく扱う。

### 既存の拒否の行が受理に変わった件（取りまとめの判断で案 A）

`typeck::tests::refine_check::layers_follow_sources_after_cores` の行 `r10b.26/probes/pos_effect.bnt`（`CheckCompare.failSub / normTyEq`、期待 E0514）が受理（診断0件）に変わる。

```text
import Benitoite.Unofficial.Failure
record Pos
  n: Integer{v | 0 < v}
end record
function bad() -> Unit uses Failure.Fail[Pos]
  bind p: Pos{z | 0 < Pos.n(z)} <- Pos(n: 1)
  bind u <- Failure.raise(error: p)
  ()
end function
```

これは `translated` と同じ形（頂上に篩のある値を、基の Fail の型を宣言した関数の中で `Failure.raise` へ渡す）である。違いは篩の出どころが局所の注釈か標準の精密な結果かだけであり、(d) を効果の型引数に及ぼせば E は `Pos` に決まって受理になる。Lean の (a) と同じく、E を `Pos` と書き出せば値 `p` は部分型で渡り、Fail の型は宣言と等しい。この行は r10b.26 で「効果の失敗型の不変の位置」の探りとして置いたもので、当時は推論した E が `Pos{z | …}` だったので拒否していた。

既存の試験の期待を変えるので、依頼の止める条件に当たり、一度止めて次の候補を示した。

| 案 | 内容 | 影響 |
|---|---|---|
| A（推す） | この行の期待を受理（`None`）へ改め、行のコメントに (d) を効果へ及ぼした理由と Lean の (a) を書く。Fail の型の不変性は、関数値の行「different failure in function value」（E0514、今も通る）と、今回足した「failure effect fixed by the declared effect keeps the argument obligation」（E0514）が引き続き守る | 拒否の行が一つ減る（不変性の探りは別の行に残る）。設計者の J-R40-23 (d) をそのまま効果へ及ぼす |
| B | 効果の型引数の既定化を、篩が局所（節の `error` など）を参照する場合に限る | (d) と違う規則になる。設計者の判断が要る |
| C | 直しを外し、交換試験の入力に注釈を置く | 交換試験の入力を変えない指示に反する |

一時にこの行の期待を `None` にして（終わってから戻した。`git diff` で戻ったことを確かめた）、他の影響を数えた。lib は `test result: ok. 2120 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 122.38s` で、他に変わる行は無かった。

取りまとめの判断（2026-11-20）は案 A である。`crates/benitoite/src/typeck/tests/refine_check.rs` のこの行を次のように改めた。入力は変えていない。

| | 期待 | 行のコメント |
|---|---|---|
| 改める前 | `Some(C::E0514)` | `出どころ: r10b.26/probes/pos_effect.bnt。Lean: CheckCompare.failSub / normTyEq。` |
| 改めた後 | `None`（受理） | 出どころと `CheckCompare.failSub / normTyEq` に、Lean の `FailurePreciseEntryExamples` の (a)（`accepts raiseIntegerMaterial`）を加えた。理由として、J-R40-23 の案 (d) を効果の行の Fail の型引数へ及ぼしたので E は `Pos` になり篩付きの値 `p` が部分型で渡ること、Fail の型の不変性は「different failure in function value」の行が拒否で守ることを書いた |

拒否の行が一つ減るが、理由は上の判断であり、試験を実装の出力に合わせた書き換えではない。Fail の型の不変性の拒否は「different failure in function value」（E0514）と、続き1 で足した「failure effect fixed by the declared effect keeps the argument obligation」（E0514）が受け持つ。

### 変更前の失敗（test-audit の問い2の確かめ）

効果の行の走査を一時に外し（`for failure in function.effect.failures.iter().take(0)`）、次の三件が落ちることを確かめてから戻した。

| コマンド | 出力 |
|---|---|
| `cargo test -p benitoite --test refinement_domains -- --exact failure_precise_results_follow_lean_entry` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 71 filtered out; finished in 0.12s`（「translated defaults the failure type to Integer: expected acceptance, got [E0514]」） |
| `cargo test -p benitoite --test desugar_export -- --exact export_batch2_failure` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 70 filtered out; finished in 0.78s`（`incompatible failure types \`Integer\` and \`Integer\` in one effect set`） |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::inferred_type_arguments_follow_result_variance` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 3.23s` |

宣言の篩で固定する直しの前は、上の「refined failure in function value」が落ち、直しの後は今回足した「failure effect keeps a type argument fixed by the declared effect」とともに通る。

### test-audit の作成時の関門（続き1 で足した行）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 推論で決める型引数のうち Fail の型に現れるものを、宣言が篩を固定していなければ基の型に、固定していればその型に決め、値の義務と Fail の型の等しさの検査を残すこと。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 効果の行を既定化の候補から外す（上の変更前の失敗）、宣言の篩を見ずに既定化する（「refined failure in function value」の失敗）、既定化で値の義務を落とす（拒否の行が受理になる）変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 型引数の選び方の持ち主は J-R40-23 の表 `inferred_type_arguments_follow_result_variance` であり、新しい試験を作らずに行を足した。受理の行2件に拒否の行2件を対にした。実入口の受理と拒否は Lean の行と同じ入力の表 `failure_precise_results_follow_lean_entry` が受け持つ。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。型検査の公開の出力（`type_args` と診断）を読む。

深い入れ子・長いリストの試験は足していない。新しい行は各試験の中で1秒未満である。

### 変えたファイル（続き1）

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/solve/layers.rs` | 前の担当の効果行の走査（上記）に、Fail の型の等しさの対の固定の層を注釈と数える分岐と補助の関数 `atom_has_fixed_layer` を足した |
| `crates/benitoite/src/typeck/tests/refinement.rs` | J-R40-23 の表に宣言の篩で E を固定する受理と拒否の2行、照合の形 `FailureRefined` を足した（前の担当の4行と `FailureBase` に加えて） |
| `crates/benitoite/tests/refinement_domains.rs` | 前の担当の `failure_precise_results_follow_lean_entry` をそのまま使った |
| `crates/benitoite/src/typeck/tests/refine_check.rs`（触るファイルの外。取りまとめの判断） | `r10b.26/probes/pos_effect.bnt` の行の期待を E0514 から受理へ改め、理由をコメントに書いた |
| 本書 | 続き1 の節 |

交換試験の入力（`tests/desugar_export.rs` の `failure-handlers`）は変えていない（`git diff --stat` で差分なし）。

### 完全名の存在と成功

存在（`-- --list`）:

```text
failure_precise_results_follow_lean_entry: test
72 tests, 0 benchmarks
typeck::tests::refine_check::layers_follow_sources_after_cores: test
typeck::tests::refinement::inferred_type_arguments_follow_result_variance: test
2153 tests, 0 benchmarks
```

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --test refinement_domains -- --exact failure_precise_results_follow_lean_entry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 71 filtered out; finished in 0.51s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_batch2_failure` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 0.79s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::inferred_type_arguments_follow_result_variance` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 3.54s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::layers_follow_sources_after_cores`（案 A で期待を改める前） | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 0.65s`（`r10b.26/probes/pos_effect.bnt: []`） |
| 同（期待を改めた後） | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2152 filtered out; finished in 3.61s` |

### 検査の結果（続き1 の最終のコード）

| コマンド | 終了 | 出力の行 |
|---|---:|---|
| `cargo test -p benitoite --test refinement_domains` | 0 | `test result: ok. 72 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.87s` |
| `cargo test -p benitoite --test desugar_export` | 0 | `test result: ok. 70 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 18.23s` |
| `cargo test -p benitoite --test property_library` | 0 | `test result: ok. 16 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 8.18s` |
| `cargo test -p benitoite --test golden` | 0 | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 70.67s` |
| `cargo test -p benitoite --test spec_examples`・`reference_examples`・`stdlib_doc_examples`・`skill_examples`・`verify`・`vm_handlers`・`io_modes` | 0 | 各 `test result: ok`（7・1・1・4・3・9・13件） |
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 14.50s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 8.85s` |
| `cargo fmt --all -- --check` | 0 | 出力なし |
| `cargo test -p benitoite --lib`（pos_effect の期待を一時に `None` にした状態） | 0 | `test result: ok. 2120 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 122.38s` |
| `cargo fmt --all -- --check`（案 A の後） | 0 | 出力なし |
| `cargo clippy -p benitoite --all-targets -- -D warnings`（案 A の後） | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 4.72s` |
| `cargo test -p benitoite --lib`（案 A の後。最終） | 0 | `test result: ok. 2120 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 118.81s` |

統合試験の表の行は、宣言の篩で固定する直しを入れた後の最終のコードで走らせた。最終の lib の全件は案 A の後の行であり、2,153件（2,120成功・失敗0・既存の ignored 33）である。宣言の篩の直しの前の lib の全件は `test result: FAILED. 2119 passed; 1 failed; 33 ignored; 0 measured; 0 filtered out; finished in 116.15s`（同じ試験の「refined failure in function value」）だった。今回の環境では `runtime::io::http::tests` の6件も通った（sandbox の既知の失敗は出なかった）。標準の本体の四件は lib の全件に含まれて通った。

### 共通指示10の grep

```sh
git diff ea1cdbdc377dee88f3763a9669656850c4073a20 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```rust
+        let binding = resolved.stdlib(&format!("Benitoite.{name}")).unwrap();
```

初回と同じ試験の中の1行だけである。layers.rs の追加に該当の行は無い。`git diff --check` は終了0だった。layers.rs の追加は再帰の関数でなく、`mark_default_arguments`・`non_positive_result_arguments`・`collect_non_positive_arguments` は `#[inline(never)]` のままである。

### 申し送り

- pos_effect の行は取りまとめの判断（案 A）で期待を受理へ改め、`layers_follow_sources_after_cores` と lib の全件を走らせ直した（上の表）。
- 設計書 02-05「篩の層の決定」には J-R40-23 (d) の記述がまだ無い。効果の型引数への適用と、宣言の Fail の篩で固定する扱いを、(d) と合わせて書く必要がある（この単位の触るファイルの外）。
- `scripts/check.sh --level work`、Lean のビルド、長い検査は走らせていない。
- 手元の空きは開始時に 20 GiB だった（30 GiB を切っている）。別の作業木が使っている可能性があるので、片付けはしていない。

## R40.27 の追記: 証明書付きで Lean が受理する形（RV-R40.DF 軽-1）

2026-11-20、R40.27 が追記した。plan.md の 2026-11-20 の (4) に従い、Lean が証明書付きでだけ判定した受理の行を名指しする。Lean の例 `BytesLengthEntryExamples` と `FailurePreciseEntryExamples` は、全ての `#guard` を `certified` を渡した `CheckAccept.checkProgramAccepted` で判定する（`formal/Benitoite/Release/Refinement/BytesLengthEntryExamples.lean` と `Surface/FailurePreciseEntryExamples.lean` の判定の関数）。`certified` は、核の検査を通る証明書が同じ位置の全ての問い合わせにあればそれを `logicCertificates` に載せる入力であり、証明書なしの入力での判定は置いていない。したがって、下の処理系の受理の行は「証明書付きで Lean が受理する形」であり、証明書なしで Lean の実入口が受理するかは確かめていない。処理系の交換の書き出しは今は証明書を載せないので、F-CONN での一致は R50 の義務「解き手の含意の証明書の書き出し」（[obligations.md](../obligations.md) の末尾の表。出どころに本単位を足した）に従う。行の名前は `refinement_domains: bytes_string_length_relations_follow_lean_entry` と `refinement_domains: failure_precise_results_follow_lean_entry` の行のラベルである。

| 処理系の受理の行 | Lean の判定 |
|---|---|
| （bytes_string_length_relations_follow_lean_entry）character count follows its measure | 証明書付きで受理（証明書なしは未確認） |
| byte length follows its measure | 証明書付きで受理（証明書なしは未確認） |
| characterCount at the callback argument | 証明書付きで受理（証明書なしは未確認） |
| bytes length claim 2 | 証明書付きで受理（証明書なしは未確認） |
| fromList length claim 3 | 証明書付きで受理（証明書なしは未確認） |
| fromList callback refers to bs | 証明書付きで受理（証明書なしは未確認） |
| toList length claim 2 | 証明書付きで受理（証明書なしは未確認） |
| （failure_precise_results_follow_lean_entry）translated defaults the failure type to Integer | 証明書付きで受理（証明書なしは未確認） |
| returning the precise count does not raise it | 証明書付きで受理（証明書なしは未確認） |
| annotated count keeps the base failure type | 証明書付きで受理（証明書なしは未確認） |
| the same explicitly refined failure type is accepted | 証明書付きで受理（証明書なしは未確認） |

## R40.27 の追記: pos_effect の根拠と行の名前（RV-R40.DF 軽-3）

2026-11-20、R40.27 が次の二つを直した。受理と拒否の期待は変えていない。

- `src/typeck/tests/refine_check.rs` の `layers_follow_sources_after_cores` の `r10b.26/probes/pos_effect.bnt` の行のコメント: Lean の `FailurePreciseEntryExamples` の (a)（`accepts raiseIntegerMaterial`）は同じ入力ではなく、同じ規則（値の位置の部分型と `failSub` の等しさ）の類例であると書き直した。同じ入力（record `Pos` の局所の注釈を `Fail[Pos]` へ raise する形）の `#guard` は Lean に無い。P1 の確かめは R50 に残す（篩付きの欄を持つ record は交換の版の外）。
- `src/typeck/tests/refinement.rs` の `inferred_type_arguments_follow_result_variance` の行「failure effect fixed by the declared effect keeps the argument obligation」を「the declared refined failure does not refine an inferred base type argument」へ改名した。実際の診断は `incompatible failure types Integer{v | 0 < v} and Integer`（E0514）であり、E が値 `n` の型から基の Integer に決まり、宣言の Fail の型と等しくないための拒否である。行のコメントもこの理由に直した。Lean の根拠は (g)（`rejects (closedMaterial threeTy intTy)`: 失敗の型 Integer は宣言の `Fail[Integer{r | r = 3}]` に含まれない）のままである。本書の上の表の旧の名前は過去の記録として残す。
