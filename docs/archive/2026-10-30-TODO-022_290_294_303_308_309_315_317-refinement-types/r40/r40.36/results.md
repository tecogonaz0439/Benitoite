# R40.36 の結果

**現在の結果（続き1）: 実装と指定検査を完了した。残る失敗は sandbox の既知の HTTP 6件と golden の network 10入力だけである。**

2026-11-20。初回の状態は**停止・未完了**であった。現在の結果は末尾の「続き1」に記す。起動時の補足で最初に確認するよう指定された、標準の射影の引数名の不一致を確認した。「食い違えば results.md に書いて取りまとめへ返す」に従って返す。実装・試験の追加・標準の宣言の変更は行っていない。

## 基準と変更したファイル

- 作業木: `<repo>`、指定ブランチ `m014/r40.b2`。
- B_WORK: `db5edc9d049678873fa657d3a91a7187c1a873d2`。
- `git log -1 --format='%H %s'` の出力:

  ```text
  db5edc9d049678873fa657d3a91a7187c1a873d2 R40.B-fix: handle the group B review findings in the tests and the records
  ```

- 着手時の `git diff --stat` は出力なし。
- 変更は本書（新規）だけである。本番のコードと試験の行数の増減は、ともに0行である。git の書き込み操作は行っていない。
- `private/AGENTS.md` はこの作業木に存在しなかった。

## 停止の根拠

同じ `Range.minimum` の引数名が、処理系では `value`、Lean では `checked` である。型の述語の差とは独立して、標準 header の依存列を `rawTelEq` で照合する条件に一致しない。

| 箇所 | 確認した内容 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Range.bnt:103` | `public function minimum(value: CheckedInteger) -> Integer{r \| r = CheckedInteger.minimum(value)}` |
| `r40/signatures.md` 第2.3節 | Rust の固定署名も `minimum(value: CheckedInteger)` である。引数名の変更は固定署名の変更になる |
| `formal/Benitoite/Release/Refinement/StandardSafeContracts.lean:167` | `checkedIntegerProjection` は `.param "checked" (checkedIntegerType n)` から始まる |
| `formal/Benitoite/Exchange/CheckedDataEntryExamples.lean:123` | `standardHeaderJson` の `fn:92` の header は `"names":["checked"]` である |
| 同ファイル:578 | 準備した `fn:92` と合成表の `%Range.minimum.refined` の依存列を `CheckCompare.rawTelEq` で比較する `#guard` がある |
| `crates/benitoite/tests/desugar_export/exchange.rs:1400` | `header["names"] = json!(s.param_names);` によって処理系の引数名を保存する |
| `formal/Benitoite/Exchange/CheckInput.lean:47` | `FunEntry.convert` は `names := f.header.names` として交換した名前を保存する |
| `formal/Benitoite/Release/Refinement/Surface/CheckCompare.lean:46` | `rawTelEq` は `telCompareWith s t u = .eq` を要求する |
| `formal/Benitoite/Release/Refinement/FiniteCompare.lean:154` | `.param n a t, .param m b u` の比較は `(stringCompare n m).then ...` から始まる |

引数名の相違はソースを読めば確定する。交換した実際の header を Lean に渡して失敗させる検査は未実施であり、`CheckInput.prepare` 自体がこの相違だけで失敗するとは主張しない。確認したのは、R40-L.11d の標準 header と実際の合成表を照合する guard の条件との不一致である。Lean のビルドも実行していない。

補助の読み取り用コマンドとして `rtk proxy python3 - <<'PY' ... PY` を実行した。処理内容は `Path.read_text()` と正規表現で、Range.bnt の `minimum` の最初の引数名、`checkedIntegerProjection` の最初の `.param`、`standardHeaderJson` の `fn:92` の `header.names` を抽出するものとした。`assert rust_name != lean_name == fixture` を満たし、終了0、出力は次のとおりであった。

```text
Range.minimum Rust parameter: value
InternalContracts.checkedIntegerProjection Lean parameter: checked
CheckedDataEntryExamples.standardHeaderJson fn:92 header.names: [checked]
parameter names equal: False
confirmed: source-level parameter-name mismatch (Lean execution not performed)
```

依頼文の写しと文書の不一致として、この停止原因以外に実装判断を要するものは確認していない。計画の Checked* の型の書き出しに関する前提は、起動時の補足にある R40.12a 後の状態を優先する。ただし、今回は型の出力を検査する前に停止した。

## 完了条件と局所の検査

停止指示に従って実装を進めていないため、以下を成功扱いにしない。完全名の存在の確認と `--exact` による成功の確認は、ともに未実施である。新しい二つの試験は未作成である。

| 完了条件 | 指定コマンド | 結果・出力の行 |
|---|---|---|
| Checked* の四つの型の位置 | `cargo test -p benitoite --test desugar_export -- --exact export_checked_records_match_lean_types` | 未実施・試験未作成。出力なし |
| corpus の部分の確認 | `cargo test -p benitoite --test desugar_export -- --exact export_corpus_sample_with_refined_stdlib` | 未実施・試験未作成。出力なし |
| CheckedList の既存の交換試験 | `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch4_checked_lists` | 未実施。出力なし |
| Range の既存の交換試験 | `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch3_range` | 未実施。出力なし |
| 区間の識別 | `cargo test -p benitoite --test desugar_export -- --exact export_interval_identity` | 未実施。出力なし |
| 区間の manifest | `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest` | 未実施。出力なし |
| desugar_export 全件・途中の検査 | `cargo test -p benitoite --test desugar_export` | 未実施。出力なし |
| 統合試験の完全名の存在 | `cargo test -p benitoite --test desugar_export -- --list` | 未実施。出力なし |
| lib の完全名の存在 | `cargo test -p benitoite --lib -- --list` | 未実施。出力なし |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 未実施。出力なし |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 未実施。出力なし |
| fmt | `cargo fmt --all -- --check` | 未実施。出力なし |
| 局所の検査の最後の lib 全件 | `cargo test -p benitoite --lib` | 未実施。件数は未計測。出力なし |

`runtime::io::http::tests` の6件は依頼文で指定された sandbox の既知の失敗であるが、今回は実行していないため、実測した失敗件数には数えない。golden の `network/` の10入力も実行していない。標準のソースを変えていないため、`gen_skill`、標準の本体の四件の名指し、`stdlib_doc_examples` は未実施である。

P1: 受理の規則・診断・公開の API を変えていない。新しく受理する形はない。R40-L.11d の `#guard` の字面を読み、実行は既存の `r40-l.11d/results.md` の記録と区別した。

## test-audit の作成時の関門

試験を加える前の検討として記す。今回は試験を追加・変更・削除していない。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   計画の二試験は、Checked* の篩を全使用位置で Lean と同じ型として出す契約と、精密な標準の宣言を参照する corpus の部分で標準の宣言の `outside` が空である契約を守る予定である。今回、その検査に先行する標準 header の引数名の不一致を見つけた。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   使用位置の篩の消失、標準と利用者の header の出力の不一致、欄の位置・述語の向きの変更、標準の精密化に伴う版の外への脱落が対象となる。引数名まで照合する場合には、今回の既存の相違も先に解消する必要がある。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   R40-L.11d は読み手へ渡した独立の JSON を検査する。実際の Rust の標準ソースから書き出した header が同じであることは、その JSON の guard だけでは確かめられない。この書き手と読み手の間の相違を交換の境界で検査するのが R40.36 の役割である。Rust 側の既存試験の実行結果は今回は確認していない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。既存の交換の書き出しを使う計画であり、今回も公開の範囲や本番のコードを変えていない。

## 共通の指示10の grep

次のコマンドを実行した（`rtk proxy` は git の出力をそのまま渡す）。

```sh
rtk proxy git diff db5edc9d049678873fa657d3a91a7187c1a873d2 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

該当する diff の行は0行、grep は終了1（該当なし）。`src` と `examples` は変えていない。事実または義務を落とす追加行はない。rtk 自身の hook 未設定の案内は diff の行ではない。

## 計画からのずれと申し送り

起動時に指定された「別の要確認」を読んで実在する不一致を確定したため、試験を追加せず停止した。`value` を `checked` に変更することは公開の名前付き引数と signatures.md の固定署名に関わる。書き出しだけで名前を置き換える変更や、比較から名前を除く変更も行っていない。

取りまとめには、Rust の公開の引数名を保ったまま Lean の実際の標準表と交換入力をどう整合させるか、先行する処置の決定を依頼する。

| 残りの手順 | 見込み時間 |
|---|---|
| 引数名の整合の判断・処置と、そのレビュー | 不明 |
| 本単位の二つの新規試験、四つの既存交換試験、desugar_export 全件、完全名の存在確認、局所の build・clippy・fmt と最後の lib 全件、結果の記録 | 当初の60〜90分を目安とする。ビルドの待ちで変わる |
| 取りまとめによる work・レビュー・受け入れ | 不明 |

本単位に測定の割り当てはない。

取りまとめの work は起動時の補足に従って未実施である。取りまとめが `r40/results.md` の該当する群の締めへ記録する。

## 続き1: Range の引数名の統一と交換の確認

2026-11-20。設計者の決定と再開の依頼により、初回に停止した引数名の不一致を処理系の側で直した。起動時の固定署名にある `value` は、この決定によって `checked` へ変更することが認められた。基準は引き続き `db5edc9d049678873fa657d3a91a7187c1a873d2` である。以下は初回の「未実施」を置き換える続きの実測記録である。

### Range の宣言と Lean の引数名

`formal/Benitoite/Release/Refinement/StandardSafeContracts.lean` の `InternalContracts` と、`StandardSafeAccess.lean` の `frontSig` を読んだ。手書きの Range の関数を全て照合した結果は次のとおりである。自動の record の欄の取り出しの名前と、`checkInteger` の値の引数 `value` は変更しない。

| Rust の関数 | Lean の定義 | 変更前の引数名 | 変更後・Lean の引数名 | 処置 |
|---|---|---|---|---|
| `checkInteger` | `InternalContracts.checkInteger` | minimum, maximum, value | minimum, maximum, value | 一致・変更なし |
| `minimum` | `InternalContracts.checkedIntegerProjection n 0` | value | checked | 変更 |
| `maximum` | `InternalContracts.checkedIntegerProjection n 1` | value | checked | 変更 |
| `value` | `InternalContracts.checkedIntegerProjection n 2` | value | checked | 変更 |
| `checkLength` | `InternalContracts.checkLength` | minimum, maximum, values | minimum, maximum, values | 一致・変更なし |
| `lengthMinimum` | `InternalContracts.checkedLengthProjection n a 0` | value | checked | 変更 |
| `lengthMaximum` | `InternalContracts.checkedLengthProjection n a 1` | value | checked | 変更 |
| `checkedLength` | `InternalContracts.checkedLength` | value | checked | 変更 |
| `lengthValues` | `InternalContracts.checkedLengthValues` | value | checked | 変更 |
| `checkIndex` | `InternalContracts.checkIndex` | index, values | index, values | 一致・変更なし |
| `indexValue` | `InternalContracts.checkedIndexProjection n a` | value | checked | 変更 |
| `indexValues` | `InternalContracts.checkedIndexValues` | value | checked | 変更 |
| `get` | `InternalContracts.checkedGet` | value | checked | 変更 |
| 非公開の `getFront` | `StandardSafe.frontSig`（`Primitive.signature .p377`） | xs, index | xs, index | 一致・変更なし |
| `getFrom` | `InternalContracts.sameLengthGet` | checked, ys | checked, ys | 一致・変更なし |

変更した10関数では、宣言の引数の束縛と本体・契約の中のその束縛への参照だけを変更した。欄の名前・述語・失敗値・標準の本体の解き方は変えていない。

### 変更したファイルと理由

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/prelude/stdlib/Range.bnt` | 上記10関数を変更。文書の例の `Range.minimum` を `checked: value` の名前付き呼び出しにして、文書例の検査でも新しい名前を使う |
| `crates/benitoite/skill/references/stdlib/Range.md` | `cargo run -p benitoite --example gen_skill` による生成物。手では編集していない |
| `crates/benitoite/tests/desugar_export.rs` | 二つの新規試験と、その中だけで使う非公開の準備・照合の補助。Lean の独立した JSON と実際の書き出しを比較する |
| `crates/benitoite/tests/desugar_export/interval/range.bnt` | 名前付きの42呼び出しを変更。旧引数名の文字数が変わるため元のソースのバイト位置も変わるが、位置と期待の交換材料は通常の入口で再生成する |
| `crates/benitoite/tests/desugar_export/interval/rangeAllArms.bnt` | `Range.value(value: c)` を `checked: c` に変更 |
| `crates/benitoite/tests/desugar_export/interval/rangeDynamic.bnt` | 同上 |
| `crates/benitoite/tests/desugar_export/interval/rangeIncrement.bnt` | 同上 |
| `crates/benitoite/tests/desugar_export/interval/rangeSaved.bnt` | 同上 |
| `crates/benitoite/tests/desugar_export/interval/rangeValue.bnt` | `Range.value(value: checked)` を `checked: checked` に変更 |
| `crates/benitoite/tests/desugar_export/interval/vm-range.bnt` | 通常名の `Range.value` と import 別名の `R.value` の二呼び出しを変更 |
| `crates/benitoite/src/typeck/interval/flow/range.rs` | `Range.value` の標準引数を取り出す一か所の名前を `"value"` から `"checked"` へ追随。区間の判定・回数・停止位置・診断の既存の期待は変更しない |
| `crates/benitoite/src/typeck/interval/tests/range_calls.rs` | import 別名の `R.value(value: c)` の一行を `checked: c` に変更。区間と警告の期待は変更しない |
| `crates/benitoite/tests/refinement_domains.rs` | `Range.get(value: checked)` を `checked: checked` に変更 |
| `docs/reference/benitoite.md` | Range の例の `minimum` を `checked: checked` の名前付き呼び出しに変更 |
| `CHANGELOG.md` | 未公開の節がなかったため `Unreleased` と `Incompatible changes and migration` を設け、10関数の引数名の変更と `Range.minimum(value: c)` → `Range.minimum(checked: c)` の移行例を一行追加 |
| `r40/r40.36/results.md` | 続き1の記録を追加 |

`git grep` で Range の呼び出し、名前付きの `value:`、import 別名を探した。golden の `.bnt` には対象10関数の旧名を明示した呼び出しがなく、位置引数の呼び出しを保った。標準のほかの本体にも、変更が必要な旧名の名前付き呼び出しはなかった。既存の交換の JSON に対する静的な期待の書き換えは不要だった。追加試験の期待は Lean の JSON をそのまま読み、局所の data/構成子の識別子だけを対応させる。過去の `docs/archive/` と初回停止の記録、移行のために旧名を記す CHANGELOG は検索の修正対象にしない。

追跡対象の `crates`・`docs/reference`・`docs/design`・`tools` を、改行と文字列中の `\\n` も許す正規表現で再検査した結果は次のとおりであった。

```text
old named Range/R calls in active sources/docs/tools: 0
```

### 二つの試験の独立した期待と P1

`export_checked_records_match_lean_types` は `formal/Benitoite/Exchange/CheckedDataEntryExamples.lean` の `private def ... : String := r#"..."#` を既存の `lean_example_json` で読む。期待の型・述語・引数名を処理系の出力から組み立てない。書き出した JSON の局所の data と構成子の識別子を、解決済みの標準の三型の公開名へ対応させる。型の層、述語、欄の位置、sort、束縛番号を変える投影は行わない。

| 型の位置 | Rust で書き出す入力 | Lean の期待と guard |
|---|---|---|
| 標準 header の引数 | `probe(c: Range.CheckedInteger)` から三つの整数の射影を使う | `standardHeaderJson`、`checkedIntegerType` / `checkedIntegerProjection` の guard。`Range.minimum` の header 全体を名前・引数・返却型・効果を含めて比較する |
| 利用者 header の引数 | 実際の `batch4/checked-lists.bnt` の `lengthSummary` | `userHeaderJson`、`checkedLengthType` の guard の引数の型 |
| Ok の let の注釈 | `checkInteger(minimum: 0, maximum: 9, value: v)` の成功腕の `bind kept: Range.CheckedInteger <- c` | `okBindingJson`、`InternalContracts.checkInteger` / `checkedIntegerType` の guard の let の型 |
| 式の型引数 | `Option.Some(value)`、`value: Range.CheckedIndex[Integer]` | `typeArgumentJson`、`checkedIndexType` / `Expr.conCall` の guard の型引数 |

四つの使用位置では、その入力の使う構成子の `name`・`ntys`・`typeName`・`isRecord`・`extensible`・`package`・`builtin`・`ctors` も Lean の JSON と比較する。`ctors` の欄の型は篩を含まず、使用位置の型は篩を保つ。三型を全て含む。10関数の標準 header の `names` が全て `["checked"]` であることも、実ソースから書き出した宣言表で確認する。

同じ試験の拒否二行は、`userBeyondJson` の `length < 0` と、`okBeyondJson` の `value < minimum` に対応する。Rust のソースでは同じ欄の観測を公開の射影で書く。両方でプログラムが得られないことと E0474 を要求する。拒否の行や既存試験の期待は減らしていない。

`export_corpus_sample_with_refined_stdlib` は、棚卸し（`r40/results.md` 第8.1節）の corpus 列が1以上の関数を使う、既存の golden の三入力を選んだ。

| 入力 | 必ず宣言表に現れることを要求する関数 |
|---|---|
| `testdata/stdlib/range.bnt` | `Range.minimum` |
| `testdata/stdlib/l40-collections.bnt` | `Map.map` |
| `testdata/eval/list_hof_order.bnt` | `List.filter` |

通常の `named::Export::push` と `write` を通し、入力の `excluded` が空、全定義が `inScope`、要求した標準関数が宣言表に存在、標準 header に篩が少なくとも一つあることを要求する。`named_stdlib_declarations` が標準の全 header を書き出した後の `outside.is_empty()` も通る。三入力の交換は `target/refined-corpus-sample/export-<pid>/` 以下へ出す。全 corpus の ignored の書き出しや Lean の実行は行っていない。

P1について、篩の受理・含意・診断の規則は変更していない。名前付き引数の受理だけは設計者の決定に従って `checked` へ変更した。この名前は `InternalContracts` の実署名と、R40-L.11d の `standardHeaderJson` の受理 guard で使う名前に一致する。R40-L.11d の guard の実行は既存の `r40-l.11d/results.md` の記録であり、今回の実行とはしない。

### test-audit の作成時の関門（続き1）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   使用位置の Checked* の篩を Lean と同じ型として書き出すこと、構成子の欄は通常の型を保つこと、標準 header の引数名まで契約と一致すること、精密な標準の関数を参照する corpus の部分が通常の交換経路に残ることを守る。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   篩の欠落、連言・等号の向き・欄の順・sort の誤り、標準と利用者の型の不一致、型引数・let の注釈での脱落、構成子の宣言に篩を誤って追加する変更、引数名の後戻り、標準の参照や宣言が版の外へ落ちる変更で失敗する。名前を直す前に新規試験が header の名前の差で失敗し、修正後に通ることを実行で確かめた。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   Lean の guard は独立の JSON の読み手を検査するが、Rust の実ソースからの出力は検査しない。既存の通常の交換試験は Checked* の四使用位置の型を、この独立の期待と照合しない。全 corpus の経路は ignored である。二つの試験を交換の境界へ置き、全 corpus と共通の Export と既存の Lean の JSON 読み出しを使う。四位置の準備・名前の対応・構成子の比較は非公開の補助にまとめた。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。公開の pipeline と既存の交換の書き出しを使い、本番の API・フラグ・注入の引数を増やしていない。

新規二試験はそれぞれ数秒以内であり、深い入れ子や長いリストを使わない。10秒を超える新規試験はなく、長い試験の指定や gc-stress 専用の縮小を要しない。試験の削除・ignore の追加・golden の期待の変更はない。

### 初回の失敗と処置

引数名を直す前に、追加した `export_checked_records_match_lean_types` を名指しで実行した。`Range.minimum` の標準 header の全体比較が `names: ["value"]` と `["checked"]` の差で失敗した。

```sh
cargo test -p benitoite --test desugar_export -- --exact export_checked_records_match_lean_types
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 70 filtered out; finished in 0.50s
```

引数名の修正後に成功した。完了条件の二試験は既存の出力へ期待を合わせたものではない。

最初の `desugar_export` 全件は69件成功・1件失敗・1件ignoredで、`interval::vm::export_interval_vm` が失敗した。`vm-range.bnt` の別名の `R.value(value: checked)` が残っていたためである。E0451 と同時に出た関数値の E0401 は、引数名を直すと共に消えた。名指しの再実行は次のとおりである。

```sh
cargo test -p benitoite --test desugar_export -- --exact interval::vm::export_interval_vm
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 6.79s
```

最初の clippy は追加した試験の JSON 走査の `_ => {}` に対する `clippy::wildcard_enum_match_arm` で失敗した。`Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_)` と種類を明示して直した。失敗の検出や期待は変えていない。

区間解析の取得名の追随後、fmt は変更した `standard_argument` の行が長くなったため終了1となった。`cargo fmt --all` でその一行を折り返し、`cargo fmt --all -- --check` を再実行して終了0・出力なしを確認した。最後の表の fmt はこの再確認の結果である。直前に実行した build・clippy・各試験からの追加差分は、この空白と改行だけである。

最初の lib 全件は次の結果であった。

```text
test result: FAILED. 2109 passed; 9 failed; 33 ignored; 0 measured; 0 filtered out; finished in 131.83s
```

HTTP の既知の6件とは別に、以下の三件が失敗した。先頭の一件には import 別名の旧名 `R.value(value: c)` が残っていた。後の二件は、区間解析の本体が `standard_argument(call, 0, "value")` で旧引数名を要求し、変更した名前付き呼び出しから正常区間を得られなくなっていたためである。型検査の後の区間解析の取得名を `"checked"` へ追随させた。再帰の枠に局所や欄は加えていない。

- `typeck::interval::tests::range_calls::range_projection_matches_lean_bounds_and_following_arithmetic`
- `typeck::interval::tests::budget_reference::body_budget_matches_lean_at_every_small_boundary`
- `typeck::interval::tests::budget_reference::whole_budget_matches_lean_through_discovery_queue_and_embedded_bodies`

予算の独立期待の具体例では `rangeSaved` の `stop` が期待1に対して実測3となり、whole の集計も `[2, 0, 1, 0, 0]` に対して `[2, 0, 0, 0, 1]` となっていた。取得名の追随後は、TSV・独立の期待・Lean を変えず三件とも成功した。このため、最後の統合試験と局所の検査・lib 全件を、最終の本体で再実行した。以下の表を最終結果とする。

### 完全名の存在の確認

```sh
cargo test -p benitoite --test desugar_export -- --list
```

```text
export_checked_records_match_lean_types: test
export_corpus_sample_with_refined_stdlib: test
batch3::export_batch4_checked_lists: test
batch3::export_batch3_range: test
export_interval_identity: test
export_interval_manifest: test
71 tests, 0 benchmarks
```

```sh
cargo test -p benitoite --lib -- --list
```

```text
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
resolve::tests::all_stdlib_sources_resolve: test
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
typeck::interval::tests::range_calls::range_projection_matches_lean_bounds_and_following_arithmetic: test
typeck::interval::tests::budget_reference::body_budget_matches_lean_at_every_small_boundary: test
typeck::interval::tests::budget_reference::whole_budget_matches_lean_through_discovery_queue_and_embedded_bodies: test
2151 tests, 0 benchmarks
```

### 完全名の成功の確認

| コマンド | 出力の行 | 終了 |
|---|---|---|
| `cargo test -p benitoite --test desugar_export -- --exact export_checked_records_match_lean_types` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 2.02s` | 0 |
| `cargo test -p benitoite --test desugar_export -- --exact export_corpus_sample_with_refined_stdlib` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 1.57s` | 0 |
| `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch4_checked_lists` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 1.08s` | 0 |
| `cargo test -p benitoite --test desugar_export -- --exact batch3::export_batch3_range` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 0.52s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.35s` | 0 |
| `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.38s` | 0 |
| `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.06s` | 0 |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.11s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::interval::tests::range_calls::range_projection_matches_lean_bounds_and_following_arithmetic` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 4.33s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::interval::tests::budget_reference::body_budget_matches_lean_at_every_small_boundary` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 22.62s` | 0 |
| `cargo test -p benitoite --lib -- --exact typeck::interval::tests::budget_reference::whole_budget_matches_lean_through_discovery_queue_and_embedded_bodies` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 2.70s` | 0 |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_identity` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 15.18s` | 0 |
| `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 70 filtered out; finished in 51.95s` | 0 |

### 最終の全件と局所の検査

| コマンド | 出力の行 | 外側の秒数 | 終了 |
|---|---|---:|---:|
| `cargo test -p benitoite --test refinement_domains` | ``test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.63s`` | 16.98 | 0 |
| `cargo test -p benitoite --test desugar_export` | ``test result: ok. 70 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 18.94s`` | 20.95 | 0 |
| `cargo test -p benitoite --test stdlib_doc_examples` | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.51s`` | 3.08 | 0 |
| `cargo test -p benitoite --test reference_examples` | ``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.25s`` | 3.76 | 0 |
| `cargo test -p benitoite --test golden` | ``test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 123.04s`` | 124.73 | 101 |
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.82s`` | 15.99 | 0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.95s`` | 14.12 | 0 |
| `cargo fmt --all -- --check` | `出力なし` | 未計測 | 0 |
| `cargo test -p benitoite --lib` | ``test result: FAILED. 2112 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 117.44s`` | 117.78 | 101 |

lib は成功2112件・失敗6件・ignored 33件であり、合計2151件である。比較対象の `r40.15b/results.md` の2112件成功・6件失敗・33件ignoredと一致し、lib の試験数は減っていない。失敗は全て次の `runtime::io::http::tests` の6件で、ソケット操作の `PermissionDenied` / `Operation not permitted` による **sandbox の既知の失敗**である。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

golden は845入力を実行した。Rust の試験としては `testdata_components_match_their_text` が成功し、`golden_suite` が失敗した。期待と異なった入力のパスを、Direct/Request の出力の差から重複を除いて数えた結果は10で、全て次の `network/` の既知の入力であった。これも **sandbox の既知の失敗**として扱い、他の失敗と混ぜない。

- `address-in-use.bnt`
- `redirect.bnt`
- `respond-twice.bnt`
- `routes-and-post.bnt`
- `status-above-range.bnt`
- `status-below-range.bnt`
- `status-informational.bnt`
- `todo194-json-parse-server.bnt`
- `todo198-cancelled-accept-reregisters.bnt`
- `unanswered-exchange.bnt`

`desugar_export` は基準の通常の成功68件に新規二件を加えた70件である。既存の ignored の全 corpus の試験1件は保持した。`stdlib_doc_examples` は例の数を変えていないため、件数の固定表を変更していない。

`cargo run -p benitoite --example gen_skill` は終了0で、生成物の差分は `skill/references/stdlib/Range.md` だけであった。`cargo fmt --all` を実行し、その後の最終の `cargo fmt --all -- --check` が終了0である。`git diff --check` も終了0・出力なしであった。

### 共通の指示10の grep（続き1）

```sh
rtk proxy git diff db5edc9d049678873fa657d3a91a7187c1a873d2 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

該当0行、grep の終了1（該当なし）である。追加した事実や義務を落とす行はない。rtk の hook 未設定の案内は diff の行に含めない。

### 完了の判断と取りまとめへの申し送り

R40.36 の新規二試験、四つの既存交換試験、`desugar_export` 全件の完了条件を満たした。標準の変更に伴う四つの本体検査、指定の統合試験と build・clippy・fmt・lib 全件も実行した。sandbox の既知の失敗があるため、golden と lib 全件を成功とは記さない。

元の単位の範囲からの追加は、設計者の決定による10関数の引数名の変更、その呼び出し・文書・CHANGELOG・生成物への追随、および区間解析の標準引数を取り出す名前と試験入力の追随である。区間解析の判定・操作回数・予算・停止位置・独立の期待を変更していない。Lean、signatures.md、型検査の篩の受理と診断の規則は変更していない。引数名という公開 API の変更は今回の設計者の決定に基づく。再帰の枠に局所・欄を加えていない。

本番の Rust は2行追加・1行削除、標準の Range.bnt は21行追加・21行削除、Rust の試験は272行追加・2行削除、交換用の .bnt 入力は37行追加・37行削除である。試験を削除したり、独立の期待を実装へ合わせたりする処置はない。

一つのコマンドが20分を超えたものはない。Lean のビルド、`scripts/check-formal.sh`、ignored の全 corpus の書き出し、性能の測定、git の書き込み操作は実施していない。

| 取りまとめに残す手順 | 見込み時間 |
|---|---|
| sandbox の外で HTTP 6件と golden の network 10入力を含む work の確認 | 不明。担当の既知の失敗を成功の証拠へ数えない |
| 変更と移行案内のレビュー、受け入れ、コミットと取り込み | 不明 |

取りまとめの work は当初の補足に従って担当では実行していない。記録の置き場は `r40/results.md` の該当する群の締めである。
