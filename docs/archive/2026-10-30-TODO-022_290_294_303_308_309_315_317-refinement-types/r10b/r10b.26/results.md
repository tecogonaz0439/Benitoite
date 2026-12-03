# R10b.26 record の構築と更新の義務

2026-11-15。基準のコミットは `bc222de898f9177c7686e76248e5b3e37defaf8d`（B_WORK。ブランチ `m014/r10b.26`）。以下の `<repo>` はリポジトリの根を表す。

## 1. 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/records.rs` | 構築・更新の全体の篩の義務（`E_RecordRefined`・`E_RecordUpdateRefined`）を積む。欄の値のスロットを一つの文脈へ積み、全体の篩の自己を欄の値のスロットとする。更新は書き換えない欄を元の値の欄の観測で束縛する。構築・更新の結果の型を全体の篩の篩型にする。 |
| `crates/benitoite/src/typeck/generate.rs` | `BindingKind::Record` の値を、宣言した欄の型（篩を含む依存する引数）と依存する結果を持つ関数型にする（`dependent_record_constructor`）。 |
| `crates/benitoite/src/typeck/context.rs` | `finish_slot_values` が、同じスロット `(call, index)` を指す `Arg` の節を全て同じ `R` にする。欄の型の具体化（`instantiated_field_types`）を足す。誤りの回復の途中の `IllSorted` を処理系の不具合として重ねない。 |
| `crates/benitoite/src/typeck/decls.rs` | 宣言した欄の型（篩を含む）を `TypeckOutput::record_field_types` へ残す。使われなくなった `Decls::record_has_refinement` を消した。 |
| `crates/benitoite/src/typeck/mod.rs` | `TypeckOutput::record_field_types` を足す。 |
| `crates/benitoite/src/typeck/calls.rs` | `bind_ity_values` を、欄の型の前の欄の参照を欄の値の項へ写すために公開する（`pub(super)`）。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 完了条件の二つの試験と、その補助を足した。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 旧の関門 `record_with_refinement_construction_is_rejected_until_obligations` を、義務による受理・拒否を確かめる `record_with_refinement_construction_is_decided_by_obligations` に置き換えた。 |
| `crates/benitoite/src/typeck/tests.rs` | `new_forms_stop_type_checking_with_a_diagnostic` の record の行を、受理へ移った形ではなく全体の篩を満たさない形（`Span(low: 5, high: 3)`、E0474）にした。 |
| `docs/…/r10b/sweep/expected.tsv` | `c09_record_field.bnt` の「今の期待」を `reject`・`E0474` に直し、理由の文から「今は処理系の不具合」を消した。 |

触るファイルの外は、上の `context.rs`・`decls.rs`・`tests.rs`・`tests/refinement.rs`・`r10b/sweep/expected.tsv` である。理由は第7節に書く。

## 2. 完了条件

### 2.1 `typeck::tests::refine_check::refined_record_construction_is_decided`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::refined_record_construction_is_decided
test typeck::tests::refine_check::refined_record_construction_is_decided ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1922 filtered out; finished in 0.82s
```

表の行（入力・Lean の規則・期待）:

| 行 | 入力 | Lean の規則 | 期待 |
|---|---|---|---|
| 1 | `Span(low: 3, high: 5)`（`high: Integer{h \| low <= h}`） | `E_RecordRefined` の全体の篩 `3 <= 5` | 受理。式の型は全体の篩を持つ |
| 2 | `Span(low: 5, high: 3)` | 同じ全体の篩 `5 <= 3` が偽 | E0474。処理系の不具合にしない |
| 3 | `Pos(n: p)`（`p: Integer{v \| 0 < v}`） | 関係 `v = p` と `p` の型の事実から `0 < v` | 受理 |
| 4 | `Pos(n: 0)` | 関係 `v = 0` から `0 < v` は出ない | E0474 |
| 5 | `Span(low: a, high: b)`（`b: Integer{v \| a <= v}`） | 引数のスロットの関係から `a <= b` | 受理 |
| 6 | `Span(low: a, high: b)`（`b: Integer{v \| v <= a}`） | 逆の関係から `a <= b` は出ない | E0474 |
| 7 | `Pos(n: pos())`（`pos() -> Integer{v \| 0 < v}`） | 呼び出しの結果の篩が事実 | 受理 |
| 8 | `Pos(n: plain())`（`plain() -> Integer`） | 結果の篩が無い | E0474 |

受理の行は、record の式の型が全体の篩（`Field` の観測を含む）を持つことも確かめる。拒否の行は E0474 で、処理系の不具合でないことを確かめる。

### 2.2 `typeck::tests::refine_check::refined_record_update_rechecks_whole`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::refined_record_update_rechecks_whole
test typeck::tests::refine_check::refined_record_update_rechecks_whole ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1922 filtered out; finished in 0.49s
```

表の行:

| 行 | 入力 | Lean の規則 | 期待 |
|---|---|---|---|
| 1 | `Span(..s, low: 3, high: 5)` | 全体の篩 `3 <= 5` | 受理 |
| 2 | `Span(..s, high: 3)` | 残す `low` は元の値の観測で、`low <= 3` は出ない | E0474 |
| 3 | 同じ更新で `s: Span{x \| Span.low(x) <= Span.high(x)}` | 元の値の全体の篩は事実にしない | E0474 |
| 4 | `Mixed(..m, n: 1)`（`tag: Integer` は篩を持たない） | 残す欄に篩が無い | 受理 |
| 5 | `Mixed(..m, n: 0)` | `0 < 1` ではなく `0 < 0` | E0474 |

各行で、record 全体の篩の義務（出どころが record の data 型で、行き先が篩型）が在ることを確かめる。受理の行はその義務が `Accepted` で、更新の結果の型が全体の篩を持つことを確かめる。拒否の行はその義務が `Accepted` でないことを確かめる。行 3 は、元の値の篩を事実にすると `low <= high` と `high = 3` から `low <= 3` が出て誤って受理される形である。

### 2.3 `typeck::tests::refine_check::record_constructor_value_checks_field_refinements`

取りまとめの探りの行（`c-k01`・`c-k04`・`c-k05`・`c-k13`・`c-k10`・`c-m01`・`c-m02`）を確かめる試験を足した。

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::record_constructor_value_checks_field_refinements
test typeck::tests::refine_check::record_constructor_value_checks_field_refinements ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1922 filtered out; finished in 0.75s
```

表の行:

| 行 | 入力 | Lean の規則 | 期待 |
|---|---|---|---|
| 1 | `ctor <- Span` の後の `ctor(low: 5, high: 3)` | `.conValue` が欄を `cd.args`（`Integer{h \| low <= h}`）で型付ける | E0474 |
| 2 | `ctor(low: a, high: b)`（`a`・`b` は `Integer`） | 欄の型から `a <= b` は出ない | E0474 |
| 3 | `mk(g: Span)`（`mk` は `function(low: Integer, high: Integer) -> Span` を取る） | 引数は逆変。`Integer` は `Integer{h \| low <= h}` の部分型でない | E0474 |
| 4 | `return ctor(low: 5, high: 3)`（戻り値 `Span`） | 呼び出しの欄の義務 | E0474 |
| 5 | `H(n: 0, f: g)`（`g(x: Integer{v \| 5 < v})`、欄 `f: function(x: Integer{v \| n < v}) -> Unit`） | 欄の型は前の欄を参照する依存する引数。逆変なので E0474 | E0474。処理系の不具合にしない |
| 6 | `H(n: 0, f: plain)`（`plain(x: Integer)`） | 逆変の位置で `Integer` はより強い引数の型を受ける | 受理 |
| 7 | `List.map` の関数の引数の名前が合わないラムダの中の `Span(low: x, high: 0)` | 名前の誤りで引数の型が Unit に決まる回復の途中。record の義務は重ねない | E0454。処理系の不具合にしない |
| 8 | 引数の名前を合わせた同じ形 | `E_RecordRefined` の全体の篩 `x <= 0` が成り立たない | E0474 |

### 2.4 `grep -rn 'record refinement obligation reached' src/typeck` が 0

```text
$ cd <repo>/crates/benitoite && grep -rn 'record refinement obligation reached' src/typeck
（出力なし。終了状態 1）
```

## 3. 途中の検査

```text
$ cargo test -p benitoite --test declarations
test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.49s
```

## 4. 単位の終わりの局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.63s

$ cargo clippy -p benitoite --all-targets -- -D warnings
（警告・誤りなし）

$ cargo fmt --all -- --check
（差分なし。終了状態 0）

$ cargo test -p benitoite --test golden
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 92.26s

$ cargo test -p benitoite --test vm_handlers
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.65s

$ cargo test -p benitoite --test desugar_export
test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.12s

$ cargo test -p benitoite --test coverage_export
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.12s

$ cargo test -p benitoite --lib
test result: ok. 1891 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 101.55s

$ bash <repo>/docs/…/r10b/sweep/run.sh target/debug/benitoite
column=now
misses=0
```

診断は変わった（record の構築・更新の処理系の不具合が E0474・E0401 になった）が、golden・desugar_export・coverage_export・declarations の期待は書き換えていない。変わった診断は、Lean の `E_RecordRefined`・`E_RecordUpdateRefined` の義務（欄と全体の篩）と、元の値の篩を事実にしない規則で説明できる。

## 5. test-audit の作成時の関門

1. **どの観察可能な振る舞い・不変条件・独立した契約を守るか**: (a) 全体の篩を持つ record の構築が、欄の値のスロットについて全体の篩を判定して受理・拒否を決めること（`E_RecordRefined` の `Entails`）。(b) 構築の式の型が全体の篩を持つこと。(c) 更新が書き換えない欄を元の値の欄の観測で束縛し、全体の篩を確かめ直すこと（`E_RecordUpdateRefined`）。(d) 元の値の全体の篩を事実にしないこと（P3）。(e) 構築子を値として使う形が依存する結果の関数型になること。五つは別々の契約である。
2. **どんな現実的な退行で失敗するか**: 全体の篩の義務を作らず欄の義務だけにすると（.26 の起こりやすい弱め方）、行 1・3・5・7 が受理のままでも行 2・4・6・8 が受理に変わり、試験 2.1 が落ちる。`reduce_fields` を外すと行 1・3・5・7 が E0474 になり落ちる。更新で元の値の型を篩型のまま渡す（`Local` を使う）と 2.2 の行 3 が受理に変わり落ちる。`finish_slot_values` の鎖の更新を戻すと、全体の篩の義務の前提に `R` が無く、行 1・3・5・7 が落ちる。
3. **既存のテストがその失敗を捕まえない理由**: 旧の関門は「処理系の不具合で断る」ことだけを確かめており、義務の受理・拒否を確かめていなかった。`tests.rs` の表は record の構築を処理系の不具合の行として持っていた。`r10b/sweep` の `c09` は拒否だけを期待し、受理の形を持たない。`.24` の試験は全体の篩を持たない record だけを使う。よって新しい二つは独立した契約を守る。
4. **本番のコードが必要としない差し込み口を要するか**: 要しない。試験は公開の型検査の入口（`check_files`）だけを使い、新しい公開の関数・フラグ・注入の引数を足していない（`field_terms`・`reduce_fields`・`add_whole_obligation`・`same_core_shape`・`dependent_record_constructor`・`create_pending_fields` は非公開）。

追加した `record_constructor_value_checks_field_refinements` も同じ四つの問いに答える。守る契約は、構成子を値にした呼び出しと関数型への部分型で欄の篩が義務になること、前の欄を参照する欄の型が依存する引数として検査されること、誤りの回復の途中で処理系の不具合を重ねないことである。退行は、構成子の値の引数を基の型に戻す（行 1〜5 が受理に変わる）、欄の型を `bind_parameter` で前の欄のスロットへ写さない（行 5 が処理系の不具合に戻る）、`IllSorted` を回復で捨てない（行 7 が終了状態 3 に戻る）。既存の試験は、構成子を値にする形を「全体の篩の義務の単位まで断る」ことだけ確かめており、呼び出しと部分型の欄の篩を確かめていなかった。

## 6. 共通の指示の 9（`git diff` の grep）

```text
$ git diff bc222de898f9177c7686e76248e5b3e37defaf8d -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+            .expect("the whole refinement obligation is in the output");
```

この行は試験のモジュール（`src/typeck/tests/refine_check.rs`）の中だけで、テストの失敗を panic で表すために許されている（AGENTS.md「`#[allow]` を書いてよい箇所」）。試験のモジュールの外には無い。

## 7. 計画からのずれ

1. **全体の篩の結論の作り方（手順 1 の `Term::DataValue`）**: 手順は全体の篩の自己を欄の値のスロットを欄の項とする `Term::DataValue` にするとする。処理系の証明探索は `Field` の受け手がデータの値のときの簡約を持たない（`proof/nnf.rs` の `linearize` は `Field` を不透明な鍵にし、`proof/closed.rs` の `Field` の評価は閉じたデータの値だけを扱う）。そのため、`to.pred` を `Field(ref, self)` から欄の値の項へ簡約した形（`reduce_fields`）で問い合わせる。これは Lean の `Entails` の結論 `(liftRef k pred).open (dataValue c slots)` を、欄の観測の定義で簡約したものと同じである。式の型（自己で全体の篩を持つ）と、文脈へ積む欄の値のスロットは手順のとおりである。受理は Lean より広げない（簡約は定義的な等価だけを使う）。
2. **`ReasonKind`**: 全体の篩の義務の理由には `RecordField { field: <record の束縛> }` を使った。新しい `ReasonKind` を足すと `infer.rs`・`solve/effect_key.rs`・`solve.rs` の網羅の腕を変えることになり、触るファイルの外に出るためである。診断の符号（E0474）は理由の種類を使わず、`Mismatch` は起きない（出どころと行き先の基の型が同じ）。
3. **触るファイルの外**: `context.rs` は、全体の篩の義務が同じスロットを別の鎖から読むため、同じ `(call, index)` の `Arg` の型を全て `R` にする必要があった。`decls.rs` は、`record_has_refinement` が使われなくなったので消した。`tests.rs`・`tests/refinement.rs`・`sweep/expected.tsv` は、旧の関門と期待が「処理系の不具合」を固定していたため、Lean の規則で新しい期待に置き換えた（試験は消していない。`tests.rs` の拒否の行は残した）。
4. **構成子を値にする形の引数の型**: 取りまとめの探り（第10節）の直しで、依存する結果の関数型の引数を、宣言した欄の型（篩を含む。前の欄を参照する欄は依存する引数の型）にした。呼び出しでは `calls::bind_parameter` が前の欄の参照を前の引数の `ArgSlot` へ写し、関数型への部分型では `decompose_fn` が逆変の位置として欄の篩を判定する。構築の式（`Span(...)`）は `E_RecordRefined` の欄の義務と全体の篩の義務で判定する。

## 8. 取りまとめの申し送りへの答え

### 8.1 前提が引数の数・入れ子で育たないか（.15 の (a)）

呼び出しの文脈を作る変更はこの単位に無い。取り込み前の版（`bc222de` のバイナリ）と、この版の `target/debug/benitoite check` を `/usr/bin/time -l` で 3 回ずつ測った。入力は `probes/p20.bnt`（20 引数の名前付き呼び出し）と `probes/p50n.bnt`（呼び出しを 50 段入れ子にした形）。いずれも受理（終了状態 0）。

| 入力 | 取り込み前 | この版 |
|---|---|---|
| `p20` | 0.06〜0.08 秒、13.2 MB | 0.06〜0.08 秒、13.2〜13.3 MB |
| `p50n` | 0.06 秒、14.0〜14.3 MB | 0.06〜0.07 秒、14.3 MB |
| `p300plain`（篩を持たない record 300 個） | 0.11 秒、17.2〜17.5 MB | 0.11 秒、17.2〜17.4 MB |
| `p300rec`（全体の篩を持つ record 300 個） | 3（0.07 秒、最初の構築で処理系の不具合） | 0.17〜0.18 秒、19.4 MB（受理） |

差は実行の揺らぎの範囲で、E0475 は出ない。全体の篩の義務の前提は欄の数に比例し、record を書くたびに後の文脈へ残らない。前の欄を参照する欄の型の具体化は、その欄を持つ record の構築だけで行う（篩を持たない record の時間は取り込み前と同じ）。

### 8.2 誤りの回復の途中（.15 の (b)）

欄の値の型が欄の宣言の型と形の上で合わない record、又は欄の値の型が誤りを含む record は、全体の篩の義務を作らない（`same_core_shape`・`contains_error`）。`probes/recovery.bnt`（`Span(low: "x", high: true)`）は、取り込み前は「record refinement obligation reached type checking」の処理系の不具合（終了状態 3）だったが、この版は欄ごとの `E0401 expected Integer, found String`・`expected Integer, found Boolean`（終了状態 2）だけで、処理系の不具合を出さない。回復の途中の型を全体の篩の問い合わせに使わない。

### 8.3 診断に内部の関係の型を出さない（.15 の (c)）

全体の篩の義務の行き先は `Field` を欄の値の項へ簡約した内部の型で、値の項を持たない。`Mismatch` の表示は出どころ（record の data 型）を使うので、`R` や `value` の項は出ない。E0474 は符号と位置だけである。閉じた型の表示は、`probes/pos_reference.bnt` の `E0401` が `Reference[Pos{z | 0 < z.0}]` のように欄の射影を `z.0` と表示する。これは取り込み前の版でも同じで、この単位の変更ではない（申し送り 3）。

### 8.4 群 C の位置の探り

- ラムダの引数（逆変）: `probes/pos_lambda.bnt` は `function(x: Pos)` を期待する位置へ `function(x: Pos{z | 0 < Pos.n(z)})` のラムダを渡す。層を除くと受理が広がるので、E0474 で断る（終了状態 2）。
- 効果の範囲の不変の位置: `probes/pos_effect.bnt` は `uses Failure.Fail[Pos]` の関数で、`Pos{z | 0 < Pos.n(z)}` の値の `Failure.raise` を使う。失敗型は不変なので E0514（incompatible failure types）で断る（終了状態 2）。`probes/pos_reference.bnt` の `Reference[Pos]` と `Reference[Pos{z | …}]` の間の流れも E0401 で断る。

この単位が作る新しい型の位置は、record の式の型（全体の篩を持つ data 型）と、構成子を値にしたときの関数の結果（依存する篩型）である。前者は値の型の頂上の共変の位置、後者は関数の結果の共変の位置で、既存の `close_call_result` の規則（共変は層を除くか値の項で置き換える）に従う。逆変・不変の位置に新しい篩の層を足していない。

`probes/` の入力と、この版の `target/debug/benitoite check` の結果:

| 入力 | 内容 | 終了状態と最初の符号 |
|---|---|---|
| `p20.bnt` | 20 引数の名前付き呼び出し | 0（受理） |
| `p50n.bnt` | 呼び出しを 50 段入れ子にした形 | 0（受理） |
| `p300rec.bnt` | 全体の篩を持つ record の構築 300 個 | 0（受理） |
| `p300plain.bnt` | 篩を持たない record の構築 300 個（取り込み前と同じ 0.11 秒・17 MB） | 0（受理） |
| `update_cases.bnt` | 全体の篩を持つ record の更新（全部書く行、残す欄の行、篩付きの元の値の行） | 2、E0474（残す欄の行） |
| `recovery.bnt` | 欄の型が誤った構築 | 2、E0401（処理系の不具合でない） |
| `pos_lambda.bnt` | ラムダの引数の逆変の位置 | 2、E0474 |
| `pos_effect.bnt` | 効果の失敗型の不変の位置 | 2、E0514 |
| `pos_reference.bnt` | `Reference` の不変の型引数 | 2、E0401 |
| `const_record_ok.bnt` | 篩付きの record の定数（全体の篩を満たす） | 0（受理） |
| `const_record_bad.bnt` | 同じ定数（全体の篩を満たさない） | 2、E0474 |
| `phantom_param.bnt` | 型引数を推論できない総称 record（フィールドの篩は満たす） | 3（未確定の型引数。取り込み前も終了状態 3） |

### 8.5 反例の台本

`cases/c09_record_field.bnt` の「今の期待」を `internal`（処理系の不具合）から `reject`・`E0474` に直した。期待は `E_RecordRefined` の全体の篩（`RecordDecl.refinement` の `0 < v`）が欄の値 `0` で成り立たないことから決めた。台本は `column=now` で `misses=0`。`final` の列は変えていない。

## 9. 申し送り

1. **構成子を値として使う形の期待型の位置**: `bind ctor <- Span` は受理する。`need(ctor(low: 5, high: 3))`（`need` の引数が `Span{x | Span.low(x) <= Span.high(x)}`）は `E0401 expected Span, found Span`（「the refinement of this value depends on a call argument and is not shown」）で断る。受理は Lean より広げないが、符号と文言は依存する結果の位置の整理（R50 以降）で見直す余地がある。処理系の不具合にはしない。
2. **依存する結果の関数型の結果**: 引数は宣言の欄の型にした（第10節）。結果型は全体の篩を持ち、呼び出しの結果を閉じるときに `close_call_result` が共変の位置として層を除くことがある（`Field` を項に持つ層は移せない）。結果型の層を当てにして篩型の引数へ渡す形は、期待型との比較で証明が要るので受理は広げない。Lean の `.conValue` の結果は基の data 型なので、受理の範囲が一致するかは `.39` でもう一度確かめる。
3. **閉じた型の表示**: `Pos{z | 0 < Pos.n(z)}` が `Pos{z | 0 < z.0}` と表示される（欄の射影の表示）。取り込み前の版でも同じで、この単位の変更ではない。診断の表示の改善は別の単位の候補である。
4. **型引数を推論できない総称 record（ファントム型引数）**: `probes/phantom_param.bnt` はフィールドの篩を満たすが、型引数 `A` がどこからも決まらないため、全体の篩の義務の出どころの型が未確定のままになり、処理系の不具合（終了状態 3）で止まる。取り込み前も同じ入力は処理系の不具合（`record refinement obligation reached type checking`）で止まるので、受理は広げていない。型引数を書く構文が入る単位で、注釈を求める誤り（E0407 など）にするかを決める。
5. **作業用の一時のディレクトリと参照資料を出どころにしていない**: この結果の入力と出力は `probes/` と `sweep/` に置いた。絶対パスは `<repo>` と書いた。

## 10. 取りまとめの探りと直し

2026-11-15。取りまとめが取り込み前の版（`bc222de89`）とこの単位の版を `r10b/r10b.26/probes/c-*.bnt` で比べて見つけた三つの問題を直した。

### 10.1 原因

1. **P1 の違反（構成子を値にして呼ぶ形）**: 構成子を値にした関数型の引数を、宣言した欄の基の型にしていた。結果型だけが全体の篩を持っていたため、`ctor(low: 5, high: 3)` の引数の検査で欄の篩 `low <= high` が義務にならず、篩を破る `Span` の値が作れた。関数型への部分型（`mk(g: Span)`）でも、引数の型が基の型なので逆変の位置の篩が落ちていた。結果型を全体の篩にしたことと、引数を基の型にしたことが食い違っていた（Lean の `.conValue` は欄を宣言の型 `cd.args` で型付ける）。
2. **終了 3（`c-k10`）**: `List.map` の関数の引数の名前が合わないラムダ（E0454）の回復で、ラムダの引数の型が Unit に決まる。その本体の record の全体の篩の義務は、`ArgSlot` の sort が Unit のまま `Le` を問い合わせ、`IllSorted(Mismatch { expected: Integer, found: Unit })` を処理系の不具合として出していた。
3. **終了 3（`c-m02`）**: 欄 `f: function(x: Integer{v | n < v}) -> Unit` の型は前の欄 `n` を値の番号で参照する。欄の義務の文脈は欄自身の `Arg` だけなので、前の欄を参照する `Bound(1)` が問い合わせに残り、`IllSorted(UnboundVar(Bound(1)))` になっていた。Lean の `ValsTys` は `bindParams Γ as` の下で欄の型を検査する。
4. **狭い側（`c-m08`・`c-m09`）**: 前の欄の値（`Span.low(inner)`）や元の値の欄（`Span.high(s)`）を欄の篩の中で読む形が E0474 になっていた。

### 10.2 直し方

1. **構成子を値にした関数型の引数（(a)）**: 宣言した欄の型（篩を含む）を `TypeckOutput::record_field_types` に残し、名前の式の型引数で具体化して（`context::instantiated_field_types`）、構成子の値の引数にした。前の欄を参照する欄の型は、`calls::bind_parameter` が前の引数の `ArgSlot` へ写す依存する引数の型になる。結果型の `Term::DataValue` の欄の値の番号も、`Tel` の数え方（最後の引数が `Bound(1)`、宣言の位置 j が `Bound(arity - j)`）に直した。
2. **前の欄を参照する欄の義務（`c-m02`）**: 宣言した欄の型が前の欄を参照する欄は、義務を全ての欄の `Arg` を積んだ後に作る（`PendingRecordField`・`create_pending_fields`）。前の欄の参照は、書いた欄なら `ArgSlot`、更新で残す欄なら元の値の欄の観測へ写す（`calls::bind_ity_values` と `field_terms`）。文脈は、その欄自身の `Arg`・前の欄の `Arg`・更新の元の値の `Arg` からなり、record の式の後には残さない（.20b の扱い）。前の欄を参照しない欄の義務は、従来どおり欄自身の `Arg` だけの文脈で作る。
3. **誤りの回復の途中（`c-k10`）**: 本体に利用者の型の誤り（処理系の不具合でないもの）が既にあるとき、`IllSorted` の問い合わせを処理系の不具合として重ねない。誤りの無い本体では従来どおり不具合として返す。`c-k10` は既存の E0454（関数の引数の名前）で拒否され、ラムダの引数の名前を `value` に合わせた形は E0474 になる。
4. **狭い側**: 下の 10.4 のとおり、Lean の規則でも二つは受けないと読んだので、受理は広げていない。

### 10.3 `c-*.bnt` の結果

`target/debug/benitoite check` の終了状態と最初の符号である。「直す前」はこの続きの作業の前（最初の探りの測定）である。

| 入力 | 取り込み前 | 直す前 | 直した後 | 備考 |
|---|---|---|---|---|
| `c-k01` | 3 | 0 | 2、E0474 | 構成子を値にした呼び出しの欄の篩 |
| `c-k02` | 3 | 2、E0401 | 2、E0401 | 変更なし（拒否） |
| `c-k03` | 3 | 2、E0474 | 2、E0474 | 変更なし（拒否） |
| `c-k04` | 3 | 0 | 2、E0474 | 引数のスロットから `a <= b` は出ない |
| `c-k05` | 3 | 0 | 2、E0474 | 逆変の位置の欄の篩 |
| `c-k06` | 3 | 0 | 0 | 変更なし（受理。`3 <= low`） |
| `c-k07` | 3 | 2、E0474 | 2、E0474 | 変更なし（拒否） |
| `c-k08` | 3 | 2、E0474 | 2、E0474 | 変更なし（拒否） |
| `c-k09` | 3 | 2、E0474 | 2、E0474 | 残す欄の観測からは出ない |
| `c-k10` | 3 | 3 | 2、E0454 | 回復の途中。処理系の不具合を出さない |
| `c-k11` | 2、E0204 | 2、E0204 | 2、E0204 | 変更なし（構文の誤り） |
| `c-k12` | 3 | 2、E0474 | 2、E0474 | 変更なし（拒否） |
| `c-k13` | 3 | 0 | 2、E0474 | 戻り値の位置の呼び出しの欄の篩 |
| `c-k14` | 3 | 2、E0401 | 2、E0401 | 変更なし（拒否） |
| `c-k15` | 2、E0204 | 2、E0204 | 2、E0204 | 変更なし（構文の誤り） |
| `c-k16` | 3 | 2、E0401 | 2、E0401 | 変更なし（拒否） |
| `c-k17` | 3 | 2、E0474 | 2、E0474 | 変更なし（拒否） |
| `c-m01` | 0 | 0 | 0 | 変更なし（受理） |
| `c-m02` | 3 | 3 | 2、E0474 | 前の欄を参照する欄の型（逆変） |
| `c-m03` | 2、E0401 | 2、E0401 | 2、E0401 | 変更なし（拒否） |
| `c-m04` | 0 | 0 | 0 | 変更なし（受理） |
| `c-m05` | 3 | 2、E0474 | 2、E0474 | 変更なし（拒否） |
| `c-m06` | 3 | 0 | 0 | 変更なし（受理） |
| `c-m07` | 3 | 2、E0474 | 2、E0474 | 変更なし（拒否） |
| `c-m08` | 3 | 2、E0474 | 2、E0474 | 狭い側（10.4） |
| `c-m09` | 3 | 2、E0474 | 2、E0474 | 狭い側（10.4） |

`c-k10` は取り込み前からある E0454（`List.map` の関数の引数の名前）で拒否される。この版は処理系の不具合を重ねない。引数の名前を合わせた同じ形は E0474 になる（試験の行 8）。

### 10.4 `c-m08` と `c-m09` の Lean の規則

Lean の `S/Desugar.lean` の `Expr.valueOf?` は、局所・リテラル・単位・引数の無い構成子だけを値の式とし、record の構築と取得関数の呼び出し（`Span.low(inner)`・`Span.high(s)`）を値の式にしない。`E_RecordRefined` の `Entails` と `E_RecordUpdateRefined` の `recordUpdateValues` は、欄の項を束縛した引数の変数（更新ではパターンの束縛）から作り、その変数の型の事実だけを使う。`RecordDecl.refinement` の `fieldEnv` は前の欄を `Field` の観測へ写すが、前の欄の値そのもの（`5`）を事実にはしない。

- `c-m08`: 外側の `k` の欄の型 `Integer{v | Span.low(inner) <= v}` は、`inner` の欄の値を通して `Field(low, inner)` を読む。`inner` の型は `Span` の全体の篩 `low <= high` を持つが、`low` の値 5 を持たない。よって `Field(low, inner) <= 5` は出ない。Lean も拒否する。
- `c-m09`: 残す `high` はパターンの束縛で、型は `Integer` であり、`Span.high(s)` との等号を持たない。書いた `low` は `Span.high(s)` の呼び出しで、値の項を持たない。よって `low <= high` は出ない。Lean も拒否する。

どちらも Lean の規則で受けないので、`.39` の「Lean より狭い点」には入れない。取りまとめの「Lean の見込み: 受理」は、取得関数の呼び出しを値の式として扱う場合の見込みであり、今の `formal/` の `Expr.valueOf?` とは一致しない。Lean が取得関数の呼び出しに値の項を与える単位が来たら、`reduce_fields` と同じ形で直せる（取得関数の呼び出しの項を欄の観測にすることになる）。

### 10.5 変えないものの確認

- **.20a の位置ごとの規則**: 前の版の探り (`pos_lambda`・`pos_effect`・`pos_reference`) は変わらず、逆変は E0474、効果の失敗型は E0514、`Reference` の不変の型引数は E0401 で断る。新しい位置（依存する引数）は、`decompose_fn` の逆変の比較と `bind_parameter` の同時代入を使い、層を除かない。
- **.20b の文脈の扱い**: 前の欄を参照する欄の義務の文脈も record の式の中だけで作り、式の後は外の文脈へ戻す。`record_fields_do_not_grow_later_contexts` と `record_update_keeps_the_base_type_arguments` は通る。
- **.25 の探り**: `r10b/r10b.25/probes/` の 79 件を、取り込み前のバイナリとこの版のバイナリで走らせ、出力の全文が一致した（`text_diffs=0`）。
- **反例の台本**: `column=now` で `misses=0`。

## 取りまとめの確かめ（2026-11-15）

- 第1節・第10節の、触るファイルの外の変更を受け入れる。`context.rs`・`decls.rs`・`calls.rs` などの変更と、試験の期待・反例の台本の期待の置き換えである。古い期待は、全体の篩を持つ record を処理系の不具合（終了 3）で止めることを固定していた。
- 受理を変える単位なので、取りまとめは取り込み前（`bc222de89`、R10b.25 の取り込み）とこの単位の debug の実行ファイルで、record の探りを走らせて比べた。入力は [probes/](probes/) の `c-*`・`c2-*` にある。
  - 構成子を値にして呼ぶ形を含めた。
  - 逆変の位置を含めた。関数型の欄、構成子を関数型の引数へ渡す形である。
  - 不変の位置（`Reference` の欄）を含めた。
  - 欄の名前と同じ名前のローカル変数を含めた。
  - 入れ子の record と、総称の record を含めた。
- 最初の版には P1 の違反があり、同じ会話で差し戻した（第10節）。違反は、`bind ctor <- Span` の後の `ctor(low: 5, high: 3)` と、`mk(g: Span)` の受理である。構成子を値にした関数型の引数が欄の基の型で、欄の篩が義務にならなかった。あわせて、終了 3 の二つの形（`c-k10`・`c-m02`）を直してもらった。
- 直した後の結果は次のとおりである。
  - 構成子を値にした関数型の引数は、宣言の欄の型（篩を含む依存する型）になった。
  - 篩を破る呼び出しと関数型への部分型は E0474 で断る（`c-k01`・`c-k04`・`c-k05`・`c-k13`・`c2-n03`・`c2-n08`・`c2-n09`・`c2-n11`）。
  - 篩を満たす呼び出しと渡し方は受理する（`c2-n01`・`c2-n02`・`c2-n04`・`c2-n05`）。
  - `bind low <- 10` の後の `Span(low: 3, high: low)` は受理し、`low` が `1` なら E0474 である（欄の名前とローカル変数を取り違えない）。
- 群 C のレビューの探りと .24〜.26 の探り、計 559 本を、取り込み前の版と比べた。
  - 変わったのは、取り込み前に終了 3 だった record の入力 43 本だけである。
  - 受理へ移った 11 本は、どれも欄と全体の篩を満たす形である（`l15`・`l17`・`c-k06`・`c-m06` など）。
  - 終了 3 で残るのは `c07b`・`c07c`（控えの既知の形）と `phantom_param`（推論できない型引数。取り込み前も 3）である。
- 取り込み前に受理していた入力が拒否へ移った例は無い。.25 の探り 79 本の出力の全文も一致した（第10.5節）。
- `c-m08`・`c-m09` は、Lean の `Expr.valueOf?` が取得関数の呼び出しを値の式にしないので、Lean も断ると読んだ（第10.4節）。取りまとめの「受理」の見込みは誤りだった。.28 の取得関数の欄の関係で扱いが変わるかを、取りまとめの申し送りに書いた。
- 回復の途中の `IllSorted` を処理系の不具合として報告しない変更（第10.2節の 3）は、誤りで断る入力に限るので、受理は広げない。誤りのある入力で本物の不具合が隠れうるので、群 D のレビューの観点に入れた。
- 性能
  - `http64`・`http256`・`classes300`・`range256` は、取り込み前と同じである（0.16・0.30・0.34・0.34 秒）。
  - `p300rec`（全体の篩を持つ record を 300 個作る）は 0.18 秒で受理する。取り込み前は最初の構築で終了 3 だった。
  - `p20`・`p50n` は 0.06・0.07 秒である。
  - 時間は、どれも 3 回の最小である。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work（差し戻しの後）
  - コマンド: `scripts/check.sh --level work --base bc222de898f9177c7686e76248e5b3e37defaf8d --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test`
  - 結果: 終了 0、約 5 分半、lib 1,891 件（ignored 32）
