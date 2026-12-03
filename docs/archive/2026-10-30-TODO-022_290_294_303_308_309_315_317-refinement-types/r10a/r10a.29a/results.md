# R10a.29a IR の範囲引数を開いた列にする（やり直し）

## 1. 基準と変えたファイル

- 基準のコミット: `69f721d7948dec15cda95cbe6ffd56788eda6e95`
- git の操作はしていない。

| ファイル | 変更 |
|---|---|
| `src/types/builtin.rs` | `RangeIndex::instantiate_indices` |
| `src/types/mod.rs` | `Ty`・`EffectName`・`EffectSet` の `instantiate_indices` |
| `src/types/signature.rs` | `admits_indices`・`instantiate_indices` |
| `src/ir/core_ir.rs` | `TopFn.ranges` と `Builtin.ranges` を `RangeIndex` の列に |
| `src/ir/desugar/exprs.rs` | 閉じた列も開いた列も IR へ。関数参照の範囲の列 |
| `src/ir/check.rs` | 範囲の個数 `n` による型・効果の検査。参照の列による具体化 |
| `src/ir/decision.rs` | `TopFn.ranges` の引き継ぎ |
| `src/bytecode/codegen/emit.rs` | 開いた列をコード生成で止める |
| `src/refinterp/eval.rs` | 開いた列を参照インタプリタで止める |
| `src/typeck/calls.rs` | 利用者の範囲の呼び出しを範囲が決まるまで待つ |
| `src/typeck/solve.rs` | 最後の巡で待った呼び出しを解く |
| `src/ir/desugar.rs` | 操作の列を `RangeIndex` にする |
| `tests/desugar_export/exchange.rs` | `fnRef` と `prim` の範囲の列を書き出す |

## 2. A の直し方

- `RangeIndex`・`Ty`・`EffectName`・`EffectSet` に、開いた列で範囲変数を置き換える関数を足した。列の外の番号は `None` にした。
- `RangeSignature` に `admits_indices` と `instantiate_indices` を足した。固定は種類、範囲変数は呼出し元の種類、`Covers` は `RangeIndex::covers` で確かめる。
- コア IR の検査は、検査中の定義の範囲の個数 `n` を `valid_contracts`・`accepts`・`effects`・`structural_effects` に渡す。定義の型とスキームの等号、本体の効果と宣言の覆いは常に行う。
- `ValKind::TopFn` と `ValKind::Builtin` の範囲の列を `Range::Top` に消さず、そのまま `instantiate` に渡す。
- 脱糖は閉じた列も開いた列も写し、関数の参照の型を `Ty::instantiate_indices` で列に具体化する。

## 3. B の直し方

- `PendingCall.user_ranges` を足し、範囲パラメータを持つ**利用者の関数**の直接の呼び出しだけを、実引数の範囲が決まるまで `ready` で待たせた。組み込みと Scope の規則の呼び出しは待たない。
- `solve` の最後の巡で、待った呼び出しを `calls::resolve` で解く。決まらなければ今の処理系の不具合か E0519 になる。
- `bind q <- p` の `q` は、`ready` の待ちと最後の巡で `p` の型が決まることを待つ。ただしこのやり直しでは b3 の E0519 は消えていない。

## 4. b1〜b5 の結果

| ファイル | 期待 | 結果 |
|---|---|---|
| b1 | `run` で `1`、終了 0 | `1`、終了 0 |
| b2 | 型検査を通り、コード生成で開いた列の処理系の不具合、終了 3 | `open range reached the bytecode generator`、終了 3 |
| b3 | 型検査を通る | E0519（notCovered）のまま |
| b4 | コード生成で開いた列の処理系の不具合 | `open range reached the bytecode generator`、終了 3 |
| b5 | `run` で `ok`、終了 0 | `ok`、終了 0 |

## 5. 足したテスト

- なし。b1・b2 の CLI の結果は手元で確かめたが、統合テスト・ゴールデンにはまだ入れていない。
- コア IR の反例のテスト（`/etc/**` の効果、`/etc/**` の値、範囲の外の `var`、長さの違う参照の列）は、検査器が正しい開いた形を受けることを確かめられなかったため、足していない。

## 6. W1〜W18 との照合

| 番号 | 状態 |
|---|---|
| W1 | 解消。`valid_contracts` は `n` を受ける |
| W2 | 解消。`equal`・`flow` の前置きを消した |
| W3 | 解消。具体化後の検査は `n` |
| W4 | 解消。定義の型とスキームの等号を常に行う |
| W5 | 解消。本体の効果と宣言の覆いを常に行う |
| W6 | 解消。`TopFn` の列を `TOP` に消さない |
| W7 | 解消。`Builtin` の列を `TOP` に消さない |
| W8 | 解消。`admits_indices` が `Covers` を見る |
| W9 | 残る。`u32::try_from(...).unwrap_or(u32::MAX)` が検査器に残っている |
| W10 | 残る。範囲の外・長さの違う列のテストを足していない |
| W11 | 解消。`open_first_range` は無い |
| W12 | 残る。`direct_name` の呼び出しの頭以外の範囲関数の参照が空の列になる |
| W13 | 解消。脱糖の写しは `Ty::instantiate_indices` を使う |
| W14 | 残る。`close_accepted_ranges_for_test` は恒等のまま |
| W15 | 解消。`lower_unchecked` は使っていない |
| W16 | 解消。`TopFn` の開いた列もコード生成・参照インタプリタで止める |
| W17 | 解消。`fnRef` に空でない範囲の列を書き出す |
| W18 | 解消。`prim` の範囲を `export_index` で書き、名前を空にしない |

## 7. 検査の結果

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了 0 |
| `cargo test -p benitoite --lib` | 1503 passed, 0 failed, 22 ignored（84.60s） |
| `--test golden` | 2 passed（59.60s） |
| `--test spec_examples` | 7 passed（3.66s） |
| `--test desugar_export` | 49 passed、1 ignored（13.06s） |
| `--test coverage_export` | 3 passed、1 ignored（1.09s） |
| `--test verify` | 3 passed（71.94s） |
| `--test declarations` | 33 passed、1 ignored（19.76s） |
| `--test scoped_calls` | 34 passed（2.92s） |
| `--test scope_annotations` | 18 passed（2.78s） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0 |
| `cargo fmt --all -- --check` | 差なし |
| 追加行の禁止形 grep | 一致 0 件 |

## 8. ずれと申し送り

- コア IR の検査が正しい開いた形を受けることを確かめられなかった。正しい `open_range_reference_passes_core_check` は、同じ範囲の効果の覆いで誤りになった。`RangeIndex::covers`・`EffectSet::covers` の範囲変数の扱いを追う必要がある。
- b3 の `bind q <- p` の後の `File.readTextIn(path: q)` は E0519 のままである。組み込みの開いた選択を型が決まるまで待つ経路（B2）は入れていない。
- W9・W10・W12・W14 は残っている。W9 は `u32::try_from` の失敗を `u32::MAX` に広げる形で、W12 は呼び出しの頭以外の範囲関数の参照を空の列で進める形である。
- b1 のゴールデンと b2 のコード生成のテストは、コア IR の検査が正しい開いた形を受けるようになってから足す。

## 9. 続き（残りの四つと B2）

### 9.1 コア IR の効果の検査

- 効果の検査 `effects`・`structural_effects` が `indices_valid(0)` のままだったのを、検査中の定義の範囲の個数 `n` にした。`equal`・`flow`・`instantiate` の `u32::MAX` も、`u32::try_from` の失敗を処理系の不具合にする `range_count` に置き換えた（W9）。
- 正しい開いた形 `rd[range R](p: Scope.PathIn[R])` の本体の `File.readTextIn(path: p)` が、コア IR の検査を通ることを `open_range_reference_passes_core_check` で確かめた。
- 反例を `core_rejects_range_counterexamples` で足した。`File.Read["/etc/**"]` の列、`PathIn["/etc/**"]` の引数、範囲の外の `var(1)` を、コア IR の検査が誤りにする。
- 範囲パラメータを持たない定義の `var(0)` と長さの違う関数参照の列のテストは、閉じた範囲の呼び出しを含む IR がまだコア IR の検査を通らないため、足せていない（W10 の一部）。

### 9.2 B2 と b3

- `bind q <- p` の `q` は、値の型が範囲変数を含むときだけ、パターンの新しい型変数ではなく値の型を局所へ写すようにした。これで b3 の `File.readTextIn(path: q)` は E0519 を出さずに型検査を通る。
- b3 の `uses` を `File.Read["/other/**"]` にした形は E0519 で断られることを確かめた。
- 組み込みの開いた選択を型が決まるまで待つ `symbolic_ranges` の `Unknown` の経路は、まだ入れていない。b3 は束縛の型を早く決める形で通している。

### 9.3 b1〜b5 と否定の形

| ファイル | 結果 |
|---|---|
| b1 | `1`、終了 0 |
| b2 | コード生成で `open range reached the bytecode generator`、終了 3 |
| b3 | 型検査を通る。`run` はコード生成で開いた列の処理系の不具合、終了 3 |
| b3 の `uses File.Read["/other/**"]` | E0519 |
| b4 | コード生成で開いた列の処理系の不具合、終了 3 |
| b5 | `ok`、終了 0 |

b1・b2・b3 の統合テスト・ゴールデンは、b1 の関数参照の型がまだ開いたままでコア IR の検査を通らないため、足せていない。

### 9.4 W1〜W18 の再照合

| 番号 | 状態 |
|---|---|
| W1〜W8 | 解消 |
| W9 | 解消。`range_count` が変換の失敗を処理系の不具合にする |
| W10 | 一部。開いた正しい形・`/etc/**` の効果・`/etc/**` の引数・範囲外の `var` はテストした。範囲を持たない定義の `var` と列の長さのテストは未了 |
| W11 | 解消 |
| W12 | 解消。範囲パラメータを持つ関数の参照で列が無ければ `InternalError` |
| W13 | 解消 |
| W14 | 解消。テスト用の入口と、その恒等の確認を消した |
| W15 | 解消。`lower_unchecked` は使っていない |
| W16 | 解消。`TopFn` と `Builtin` の両方の開いた列を実行の段で止める |
| W17・W18 | 解消。範囲の列を書き出し、名前を空にしない |

### 9.5 続きの検査

```text
cargo test -p benitoite --lib: 1505 passed, 0 failed, 22 ignored（84.52s）
golden: 2 passed（60.26s）
spec_examples: 7 passed（3.67s）
desugar_export: 49 passed, 1 ignored（13.15s）
coverage_export: 3 passed, 1 ignored（1.09s）
verify: 3 passed（73.88s）
declarations: 33 passed, 1 ignored（19.86s）
scoped_calls: 34 passed（2.89s）
scope_annotations: 18 passed（2.80s）
clippy: 終了 0
fmt: 差なし
追加行の禁止形 grep: 0 件
```

### 9.6 申し送り

- W10 の残り（範囲を持たない定義の `var(0)`、関数参照の列の長さ）のテストは、b1 の関数参照の列が IR で空のままになる問題を直した後に足す。
- B2 の `symbolic_ranges` の `Unknown` の経路は未実装である。b3 は束縛の型を早く決める形で通した。
- b1 の関数参照の型は、脱糖の時点で `call_ranges` が引けず開いたままである。`prepare` の時点で `call_ranges` を引く経路を直す必要がある。

## 10. 続き（関数の参照の型）

### 10.1 見立ての確認

- 原因は `direct_name_at` の末尾の `result.ty = self.ty(n.id)?` だった。`BindingKind::Fn` の腕で `call_ranges` の列で具体化した型を、型検査が名の式に記録した範囲変数を含む型で上書きしていた。
- 上書きをやめ、関数の参照と組み込みの参照の型を、参照の列で具体化した型のまま返すようにした。組み込みで列が無い場合は、型検査が記録した型を使う（`Scope.checkPathIn` のように列を持たない組み込みのため）。

### 10.2 空の列で進む形

- 呼び出しでない範囲パラメータの関数の参照は、`call_ranges` が無ければ `InternalError` にした。
- 範囲を持つ署名の組み込みで列が無ければ `InternalError` にした。範囲を持たない署名は空でよい。

### 10.3 b1〜b5 と否定形

| ファイル | 結果 |
|---|---|
| b1 | `1`、終了 0。ゴールデン `range-selection-waits` で run とコア IR の検査を通した |
| b2 | コード生成で `open range reached the bytecode generator`、終了 3。`open_range_from_body_reaches_codegen` で確かめた |
| b3 | 型検査を通る。`bound_range_value_reaches_open_builtin_call` で確かめた |
| b3 の `uses File.Read["/other/**"]` | E0519。`bound_range_value_with_uncovered_effect_is_rejected` で確かめた |
| b4 | コード生成で開いた列の処理系の不具合、終了 3 |
| b5 | `ok`、終了 0 |

### 10.4 W1〜W18 の再照合

| 番号 | 状態 |
|---|---|
| W1〜W9 | 解消 |
| W10 | 解消。開いた正しい形、`/etc/**` の効果、`/etc/**` の引数、範囲外の `var`、範囲を持たない定義の `var`、列の長さの違いをテストした |
| W11 | 解消 |
| W12 | 解消。範囲パラメータを持つ関数の参照で列が無ければ `InternalError` |
| W13 | 解消 |
| W14 | 解消。テスト用の入口と恒等の確認を消した |
| W15 | 解消 |
| W16 | 解消 |
| W17・W18 | 解消 |

### 10.5 b3 を型検査で通す変更

- `bind q <- p` の `q` の型は `p` の型に等しい。注釈の無い単純な束縛で、値の型が範囲変数を含むときだけ、パターンの新しい型変数ではなく値の型を局所へ写す形にした。
- 範囲変数を含まないときは、従来どおりパターンの型変数と値の型を等号で結ぶ。既存のテストの結果は変えていない。
- B2（`symbolic_ranges` の「まだ決まらない」の経路）は作っていない。b3 は束縛の型を早く決める形で通る。`match` の腕の束縛を本体の開いた範囲の組み込みへ渡す形は、構文を整えた検査で型の誤りになり、B2 が要るかどうかを決められなかった。B2 は別の単位で扱う。

### 10.6 続きの検査

```text
cargo test -p benitoite --lib: 1509 passed, 0 failed, 22 ignored（87.92s）
golden: 2 passed（62.91s）
spec_examples: 7 passed（3.68s）
desugar_export: 49 passed, 1 ignored（12.91s）
coverage_export: 3 passed, 1 ignored（1.09s）
verify: 3 passed（73.14s）
declarations: 33 passed, 1 ignored（19.92s）
scoped_calls: 34 passed（2.93s）
scope_annotations: 18 passed（2.83s）
clippy: 終了 0
fmt: 差なし
追加行の禁止形 grep: 0 件
```

### 10.7 申し送り

- B2 は作っていない。`match` の腕の束縛を開いた範囲の組み込みへ渡す形は、B2 が必要かを決められる形で確かめられなかった。
- b1 のゴールデンは run とコア IR の検査を通る。b2 はコード生成のテスト、b3 と否定形は型検査のテストで確かめた。

## 取りまとめの確かめと判断

- やり直しの経緯: 一回目と二回目の差分は、コア IR の検査で範囲を `TOP` に消す、範囲パラメータを持つ定義の型とスキームの比較を飛ばす、検査器の反例のテストを消す、など弱める形を含んだので、取りまとめが作業木を基準 `69f721d79` に戻した（二回分の差分は取りまとめが控えた）。原因の調べを別の調査担当に頼み、その診断（スキームは範囲変数を開いたまま持つ。検査器が `indices_valid(0)` で範囲変数を断っていた。範囲の選択が実引数の型の決まる前に行われていた）に沿ってやり直させた。その後の三回の続きで、取りまとめが `ir/check.rs` の効果の検査の `indices_valid(0)` と、脱糖の名前の式の型の上書き（`result.ty = self.ty(n.id)?`）と、空の列で進む二つの `unwrap_or_default()` を指した。
- 確かめ（`benitoite check`・`run`）: 診断の b1〜b5、群 E の E-1・E-2 の反例（E0501・E0401）、`bind q <- p` の後の `read(q)` とその否定形（E0501）、範囲付きの関数の引数 `f(p)` の呼び出し（受理）は、全て期待どおりだった。
- 残る断る側の誤り（受理は広がらない。R10b の前に直す一覧へ）: 範囲パラメータを持つ関数の本体で、`match` の腕の束縛 `p`（`Option[Scope.PathIn[R]]` を照合したもの）を `File.readTextIn(path: p)` へ直接渡す形が E0519 で断られる。範囲付きの利用者の関数を経由する形は通る。診断の B2（`symbolic_ranges` の「まだ決まらない」の経路）を作れば通る見込みである。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `69f721d79`（R10a.29 の取り込み） |
| コマンド | `scripts/check.sh --level work --base 69f721d79 --test golden --test spec_examples --test desugar_export --test coverage_export --test verify --test declarations --test scoped_calls --test scope_annotations`（macOS の `/usr/bin/time -l` を付けて一度。自動の選択は fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally） |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1509 件成功・22 件 ignored。統合テスト 8 本は全て成功 |
| 外側の時間 | 284.48 秒（最大常駐量 2292137984 バイト） |
