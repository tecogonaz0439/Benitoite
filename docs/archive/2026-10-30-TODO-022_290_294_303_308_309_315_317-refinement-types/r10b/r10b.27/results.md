# R10b.27 data の構成子の欄の篩と、implement の対象の篩 — 結果

2026-11-15。基準のコミット（B_WORK）は `ffbb72e988b2426e129c373e1f87048d081ae199`（ブランチ `m014/r10b.27`）。以下の `<repo>` はリポジトリの根を表す。

## 1. 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/decls.rs` | data の構成子の欄の型を、欄自身の値だけを置いた空の値の文脈（`ValueContext::default()`）で変換し、篩を落とさずに読む。宣言した欄の型（篩を含む）は `TypeckOutput::record_field_types`（構成子の束縛を鍵にする）に残し、構成子の宣言の型（`decl_types`）と `CtorDef::fields` は従来どおり基の型のままにした。`Decls::ty` と値の文脈の無い `refined_type` を空の文脈で読み、`refined type reached type checking` の内部の断りを除いた。implement の対象を、宣言の型の変換（別名の展開を含む）の後で `Ty::Refined` について調べ、E0479 で断る（`check_impl_targets`・`ty_contains_refinement`）。 |
| `crates/benitoite/src/typeck/generate.rs` | **単位の「触るファイル」の外。** `generate::name` の構成子の腕で、宣言した欄の型（`record_field_types` を `context::instantiated_field_types` で具体化したもの）を引数に持つ関数型を、値として使う形の型にした（`constructor_value_type`）。`.26` の record の構成子の値と同じ直し方である。呼び出しの引数は `calls::bind_parameter` が位置ごとの型にする。 |
| `crates/benitoite/src/diag/codes.rs` | E0479「an implementation target cannot have a refinement type」を足した（E0476〜E0478 は .20a が部分適用に使ったので、空いている次の番号。取りまとめの指示）。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | 完了条件の三つの試験と補助（`constructor_params`）を足した。 |
| `crates/benitoite/src/typeck/tests.rs` | **単位の「触るファイル」の外。** `new_forms_stop_type_checking_with_a_diagnostic` の「refined constructor field」の行を、受理を確かめる新しい試験への案内に置き換え、「refined implementation target」の行の期待を E0479 にした。 |
| `crates/benitoite/skill/references/diagnostics.md` | **生成物。** 取りまとめの指示で `cargo run -p benitoite --example gen_skill` を実行し、E0479 の項目を作り直した。 |

`crates/benitoite/src` の他のファイルと `formal/` は変えていない。触るファイルの外の変更の理由は第 10 節に書く。

## 2. 実装の概要

### 2.1 data の構成子の欄の型

`check_data` は欄ごとに空の `ValueContext` を渡して型を変換する。Lean の `ConDecl.Scoped` は欄の型を `a.SourceScoped 0 cd.ntys 0 0` で読み、`Ty.WF` の `nv = 0` は欄の値の番号を持たない（篩は自己の分だけ深さを 1 増やす）。処理系の空の文脈はこれに対応し、欄の篩が参照できるのはその欄自身の束縛だけになる。data の欄は record と違って前の欄の名前を値にしないので、他の欄への参照は名前解決で見つからない（`src/resolve/walk.rs` の data の腕。E0301）。

計算した欄の型は二つの形で残す。

1. 宣言した欄の型（篩を含む）は `TypeckOutput::record_field_types` に、構成子の束縛を鍵にして残す。`context::instantiated_field_types` が名前の式の型引数で具体化し、`generate::name` の構成子の腕がその型を引数に持つ関数型を作る。名前の式の型がこの関数型になるので、`Box.Box(3)` の呼び出しは Lean の `E_ConCall` の `ValsTel` と同じく欄ごとの部分型を作る（`calls::bind_parameter` が前の引数の `ArgSlot` へ写す）。構成子を値として使う形（`bind c <- Box.Box`、関数型の引数へ渡す形、パイプ、部分適用）も同じ型を持つので、欄の篩が義務になる（P1）。`Reference` の型引数のような不変の位置は層を除かずに E0401、関数型の引数のような逆変の位置は E0474 で断る（.20a の位置ごとの規則。第 7 節）。
2. `decl_types` の構成子の型の引数と `CtorDef::fields`（`AdtDef` の構成子の欄）は従来どおり基の型（`field_base`）。照合で束縛する欄の値の型は .31 まで今の扱いを保ち、受理を広げない。IR の `AdtTable::field_types`、等値の要約、変性の推論、交換の書き出しも従来の型を読む。

### 2.2 照合の束縛の型

`ctor_pattern` は `decl_types` の引数（基の型）をそのまま束縛に使う。`decl_types` を基の型のままにしたので、`case Box.Box(x)` の `x` は `Integer` のままで、`needs(x)` のような形は受理しない（.31 の `HasArmsQ` の `fieldFacts` まで今の扱いを保つ）。宣言した欄の型は値として使う形の関数型（`generate::name`）にだけ現れる。

### 2.3 implement の対象の篩

辞書の対象は不変であり（Lean の `VarianceValidation.lean` の `Ty.VarianceOK` の `dict` は `both`）、`L/Le.lean` の `Ty.LeQ` に `.dict` の規則は無い。したがって `Dict[Show, Integer]` は `Dict[Show, Integer{v | 0 < v}]` の部分型ではなく、`implement Show[Integer]` は篩型の値の制約の辞書として選ばれない（処理系も E0705 で断る。第 7.4 節）。J-R10b-7 の案 A に従い、`implement` の対象に篩型を書く形は E0479 で断る。

判定は宣言の型の変換の後（`traits::collect` の後）に行う。別名が指す篩型（`type Pos = Integer{v | 0 < v}` を対象にする形）も同じ形で断るためである。断った実装はメソッドを無効にし、対象を誤った別名と同じ仮の型（`TyHead::Param(u32::MAX)`）に置き換えて、実装の表の鍵を作らせない（02-05「誤りの報告と検査の継続」と同じ扱い）。直接の `refined_type` の内部の断りは、implement の対象も空の値の文脈で読むようになったので除いた。

## 3. 完了条件

### 3.1 `typeck::tests::refine_check::constructor_field_refinement_is_decided`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::constructor_field_refinement_is_decided
test typeck::tests::refine_check::constructor_field_refinement_is_decided ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1925 filtered out; finished in 1.48s
```

表の行（入力・Lean の規則・期待）:

| 行 | 入力 | Lean の規則 | 期待 |
|---|---|---|---|
| 1 | `Box.Box(3)`（欄 `Integer{v \| 0 < v}`） | `E_ConCall` の `ValsTel` が `R(Integer, 3)` を欄の型へ渡す | 受理 |
| 2 | `Box.Box(0)` | `R(Integer, 0)` は `0 < 0` を満たさない | E0474 |
| 3 | 篩型の局所 `p` を `Box.Box(p)` へ | 局所の型の事実が欄の篩を満たす | 受理 |
| 4 | 基の型の局所 `p` を `Box.Box(p)` へ | 欄の篩を満たさない | E0474 |
| 5 | 篩型を返す `pos()` の結果 | 結果の型の事実が欄の篩を満たす | 受理 |
| 6 | 基の型を返す `plainValue()` の結果 | 欄の篩を満たさない | E0474 |
| 7 | `bind c <- Box.Box` の後の `c(3)` | 構成子の値の引数も宣言の欄の型 | 受理 |
| 8 | 同じ `c(0)` | 同じ引数の型で `0 < 0` を満たさない | E0474 |
| 9 | `3 \|> Box.Box` | パイプの左辺の値の引数 | 受理 |
| 10 | `0 \|> Box.Box` | 同じ引数の型で `0 < 0` を満たさない | E0474 |
| 11 | 欄 `List[Integer{v \| 0 < v}]` に `[1, 2]` | 要素の関係 `R(Integer, 1)`・`R(Integer, 2)` | 受理 |
| 12 | 同じ欄に `[0, 1]` | `R(Integer, 0)` は欄の要素型を満たさない | E0474 |
| 13 | 欄 `function(x: Integer{v \| 0 < v}) -> Unit` に `g`・`plainFn` | 逆変の欄の型（`g` は同じ、`plainFn` はより広い引数） | 受理 |
| 14 | 同じ欄に `strong(x: Integer{v \| 5 < v})` | 逆変の位置で `{0 < v} ≤ {5 < v}` は出ない | E0474 |
| 15 | 照合 `case Box.Box(x) -> needs(x)` | 欄の束縛の型は基の型（.31 まで今の扱い） | E0474 |
| 16 | 欄 `Reference[Integer{v \| 0 < v}]` に `Reference[Integer]` | 不変の型引数は層を除かない | E0401 |
| 17 | 同じ欄に `Reference[Integer{v \| 0 < v}]` | 同じ型 | 受理 |

受理の行は、誤りが無いことを確かめる。行 1 は `RefineVerdict::Accepted` と、義務の行き先が欄の型 `0 < v`、出どころが `R(Integer, 3) = (v = 3)` であることを確かめる。構成子の宣言した欄の型（`record_field_types`）が `Ty::Refined` であることも確かめる。拒否の行は E0474（行 16 は E0401）で、`ReportKind::Internal` が無いことを確かめる。

### 3.2 `typeck::tests::refine_check::constructor_field_cannot_refer_to_other_fields`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::constructor_field_cannot_refer_to_other_fields
test typeck::tests::refine_check::constructor_field_cannot_refer_to_other_fields ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1925 filtered out; finished in 0.18s
```

表の行:

| 行 | 入力 | Lean の規則 | 期待 |
|---|---|---|---|
| 1 | `Bad(Integer{v \| 0 < v}, Integer{w \| v < w})`（二番目の欄が一つ前の欄の束縛 `v` を読む） | `ConDecl.Scoped` の `nv = 0`。前の欄の値は欄の型の文脈に無い | E0301（名前解決）。処理系の不具合にしない |
| 2 | `Good(Integer{v \| 0 < v}, Integer{w \| 0 < w})` に `Good.Good(1, 2)` | 各欄の篩は自分の束縛だけを読む | 受理 |
| 3 | 同じ型に `Good.Good(1, 0)` | 二番目の欄は `0 < 0` | E0474 |
| 4 | `Fn(function(x: Integer) -> Integer{v \| v < x})` | 入れ子の関数型の引数はその型自身の束縛で、他の欄の参照ではない | 受理 |

### 3.3 `typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7
test typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7 ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1925 filtered out; finished in 0.36s
```

表の行:

| 行 | 入力 | Lean の規則 | 期待 |
|---|---|---|---|
| 1 | `implement C[Integer{v \| 0 < v}]` | `ImplDecl.Scoped` の対象と辞書の選択 | E0479（誤りはこの符号だけ） |
| 2 | `implement C[List[Integer{v \| 0 < v}]]` | 入れ子の型引数の篩も同じ | E0479 |
| 3 | `type Pos = Integer{v \| 0 < v}` を対象にする | 別名の展開の後の型で読む | E0479 |
| 4 | `describe(1)`（`T = Integer`） | 基の型の実装が選ばれる | 受理 |
| 5 | `describe(v)`（`v: Integer{x \| 0 < x}`） | 辞書の対象は不変で、`Integer` の実装は選ばれない | E0705 |

### 3.4 `grep -rn 'refined type reached type checking' src/typeck` が 0

```text
$ cd <repo>/crates/benitoite && grep -rn 'refined type reached type checking' src/typeck
（出力なし。終了状態 1）
```

## 4. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**: data の構成子の欄の篩を型として読み、構築の欄ごとの義務で判定すること（`S/Rules.lean` の `E_ConCall`）、欄の篩が自己だけを参照すること（`L/ProgramWellFormed.lean` の `ConDecl.Scoped`）、implement の対象の篩を E0479 で断ること（J-R10b-7 の案 A）、基の型の実装が篩型の制約の辞書にならないこと（`L/Le.lean` の `Ty.LeQ` と辞書の不変）。三つの試験がそれぞれ独立の契約を確かめる。
2. **失敗する現実的な退行**: 欄の型の変換を値の文脈なしに戻す（内部の不具合に戻る）、欄の型を `record_field_types` に残さない（`Box.Box(0)` を受理し、値として使う形で欄の篩が義務にならない）、`generate::name` の構成子の腕で宣言した欄の型を使わない（値として使う形で欄の篩が義務にならない）、照合の束縛を宣言した欄の型にする（`needs(x)` を受理する）、E0479 の判定を構文だけにする（別名の対象を見落とす）。どの退行でもいずれかの試験が落ちる。
3. **既存の試験が捕まえない理由**: data の欄の篩はどの単位でも受理していなかった（`new_forms_stop_type_checking_with_a_diagnostic` が内部の断りとして固定していた）。implement の対象の篩も同じだった。既存の record の試験は record の全体の篩を扱い、data の欄ごとの義務や `implement` の符号を確かめない。似た形の行を足すのではなく、`refine_check` の持ち主の境界（`check_files` と `TypeckOutput`）に置いた。
4. **本番のコードがテストのためだけに要する差し込み口**: 無い。`check_files`・`TypeckOutput`・`decl_types` の既存の公開の範囲だけを使う。試験のためのフラグ・公開の拡大・注入の引数を足していない。

## 5. 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.90s

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.03s
（警告・誤りなし）

$ cargo fmt --all -- --check
（差分なし。終了状態 0）

$ cargo test -p benitoite --test declarations
test result: ok. 33 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 21.71s

$ cargo test -p benitoite --test golden
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 67.38s

$ cargo test -p benitoite --test vm_handlers
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.70s

$ cargo test -p benitoite --test desugar_export
test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.93s

$ cargo test -p benitoite --test coverage_export
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.14s
```

参考として `cargo test -p benitoite --lib typeck::` を実行し、`test result: ok. 475 passed; 0 failed; 1 ignored; 1450 filtered out; finished in 49.90s` を確かめた（refine_check だけでは 110 件）。

## 6. 探り

入力は [`probes/`](probes/) に置いた。`<repo>` の外に作った基準版（`git archive ffbb72e98` を展開した作業ディレクトリ。リポジトリのファイルは変えていない）の debug の `benitoite` と、この版の debug の `benitoite` を比べた。

### 6.1 data の構成子の欄

| 入力 | 取り込み前（B_WORK） | この版 | 備考 |
|---|---|---|---|
| `probes/field_accept.bnt`（`Box.Box(3)` と `Box.Box(0)`） | 終了 3（`refined type reached type checking`） | 終了 2、E0474 | `3` は受理、`0` は E0474 |
| `probes/field_constructor_value.bnt`（`bind c <- Box.Box` の後の `c(0)`） | 終了 3 | 終了 2、E0474 | 構成子の値の呼び出し |
| `probes/field_match.bnt`（`case Box.Box(x) -> needs(x)`） | 終了 3 | 終了 2、E0474 | 束縛の型は基の型のまま（受理を広げない） |
| `probes/field_other.bnt`（他の欄の束縛 `v` を読む） | 終了 2、E0301 | 終了 2、E0301 | 変わらない |
| `probes/field_function.bnt`（関数型の欄。`g`・`plain` と `strong`） | 終了 2、E0474 | 終了 2、E0474 | 関数型の欄は取り込み前も読めた（`function_type` が値の文脈を作る）。`g`・`plain` は受理、`strong` は E0474 |
| `probes/field_lambda_contravariant.bnt`（ラムダの引数が逆変の欄） | 終了 2、E0474 | 終了 2、E0474 | `{0 < v}` のラムダは受理、`{5 < v}` のラムダは E0474 |
| `probes/field_reference.bnt`（`Reference` の欄） | 終了 3 | 終了 2、E0401 | 不変の型引数。`Reference[Integer{v \| 0 < v}]` は受理、`Reference[Integer]` は E0401 |
| `probes/field_effect_invariant.bnt`（関数型の欄の効果の範囲） | 終了 2、E0519 | 終了 2、E0519 | `File.Read["/data/**"]` の欄へ `File.Read["/other/**"]` を渡すと E0519 |
| `probes/ctor20.bnt`（20 欄の構成子） | 終了 3 | 終了 0（受理） | 欄ごとの義務を 20 個作る |
| `probes/run_refined_field.bnt`（構築・照合・run） | 終了 3 | 終了 0、`7` を出力 | `run` で契約を破らない |

値が欄の篩を満たす構築は取り込み前に終了 3 だったので、受理へ移る形は「欄の篩を満たす data の構成子の呼び出し」だけである。取り込み前に受理していた形が拒否へ移るのは、欄の篩を落として受理していた形（例: `type Pos = Integer{v | 0 < v}` を欄の型にした `Box(Pos)` への `Box.Box(0)`）だけであり、これは単位の「起こりやすい弱め方（欄の篩を消して受ける）」そのものである。

### 6.2 implement の対象

| 入力 | 取り込み前 | この版 | 備考 |
|---|---|---|---|
| `probes/impl_target.bnt`（`implement C[Integer{v \| 0 < v}]`） | 終了 3 | 終了 2、E0479（この符号だけ） | 内部の断りを出さない |
| `probes/impl_select.bnt`（`implement Show[Integer]` と篩型の `describe(v)`） | 終了 2、E0705 | 終了 2、E0705 | 基の型の実装は選ばれない（第 7.4 節） |
| `type Pos = Integer{v \| 0 < v}` + `implement C[Pos]`（第 3.3 節の行 3） | 終了 3 | 終了 2、E0479 | 別名の展開の後で断る |

### 6.3 先の単位の探りの不変

- `r10b/r10b.25/probes/` の 79 本と `r10b/r10b.26/probes/` の 49 本を、基準版とこの版の debug の `benitoite` で走らせ、出力の全文（終了状態を含む）を比べた。差は 0 本である。`r10b.26/probes/phantom_param.bnt` は取り込み前も終了 3 であり、変わらない。
- 反例の台本 `r10b/sweep/run.sh` をこの版で走らせ、`column=now`・`misses=0` を確かめた。`expected.tsv` は変えていない（implement の対象の篩と data の欄の篩の入力を台本は持たない）。

## 7. 申し送りの点検

### 7.1 (a) 前提が引数の数・入れ子の深さで育たないこと

第 8 節のとおり、20 引数の呼び出しと 50 段の入れ子の時間・メモリは基準版と同じである。この単位は呼び出しの文脈（`call_contexts`）の作り方を変えず、欄の型を宣言の型に足しただけなので、引数の数と入れ子の深さに対する育ち方は変わらない。20 欄の構成子（`ctor20.bnt`）は 20 個の欄の義務を作るが、0.06〜0.07 秒・約 35.5〜35.9 MB で、40 欄でも 0.07 秒・約 37.1 MB だった（欄の数に対してほぼ線形。二乗の育ちは見えない）。

### 7.2 (b) 誤りの回復の途中の型と義務

- `Box.Box("x")` は E0401、`Box.Box(true)` は E0401、`Box.Box(0, 1)`・`Box.Box()` は E0402。いずれも `ReportKind::Internal` を出さない。
- `List.map` の関数の引数の名前が合わないラムダの中の `Box.Box(x)` は E0454（既存の誤り）だけで、処理系の不具合を重ねない。名前を合わせた同じ形は E0474（`0 < value` は出ない）。回復の途中に新しい関係や閉じた型を足していない。

### 7.3 (c) 診断の表示

- `Box.Box("x")` の E0401 は、行き先を利用者が書いた型 `Integer{v | 0 < v}` として表示する（内部の関係の型や `ArgSlot` は出さない）。`Implement` の E0479 の主な位置は利用者が書いた対象の型である。`relation_type_is_not_shown_in_diagnostics` と `record_field_literals_are_related` は変わらず通る。
- 閉じた結果型（.16）を含むデータの構築は、結果型を `Box`（data の型）として表示し、欄の値の項を表示しない。

### 7.4 基の型の実装が篩型の制約の辞書として選ばれるか（J-R10b-7）

**選ばれない。** 処理系は `describe(v)`（`v: Integer{x | 0 < x}`）を E0705「`Integer{x | 0 < x}` does not implement `Show`」で断る。Lean も同じと読んだ。

- `ModelConstraints.sat` は `carrier a` を読むので、組込みの制約（`key`・`equality`）の検査は篩を落とす。しかし利用者の型クラスの辞書の選択は、`DictEv.HasType` が作る `Dict[Show, Integer]` と、使う位置が要求する `Dict[Show, Integer{v | 0 < v}]` の部分型である。
- `L/Le.lean` の `Ty.LeQ` に `.dict` の規則は無く、`.refl`（構文の等号）と `.convert`（`Ty.norm` の等号。`Ty.norm` は篩を保つ）だけが同じ `Dict` の形を比べられる。`Dict[Show, Integer]` と `Dict[Show, Integer{v | 0 < v}]` は等しくないので、選ばれない。
- `VarianceValidation.lean` の `Ty.VarianceOK` も `.dict _ a` を `both`（不変）にする。

実用への影響: 篩型の値を汎用の型クラスの制約へ渡せず（`Show.show(v)` も同じ）、篩型ごとの実装は E0479 で断るので、篩型の値に型クラスの操作を使う道が無い。J-R10b-7 の案 A の実用への影響として **.39** に記す（この結果では解決しない）。

### 7.5 位置の探り（ラムダの引数・効果の範囲の不変の位置）

- ラムダの引数（逆変）: 欄 `function(x: Integer{v | 0 < v}) -> Unit` へ `lambda(x: Integer{v | 0 < v})` は受理、`lambda(x: Integer{v | 5 < v})` は E0474。層を除いて受理していない。
- 効果の範囲（不変）: 欄 `function(x: Integer) -> Unit uses File.Read["/data/**"]` へ `File.Read["/other/**"]` の関数を渡すと E0519（`notCovered`）。層を除いて受理していない。
- `Reference` の型引数（不変）: 第 3.1 節の行 16・17。
- 共変の位置（`List` の要素）: `[1, 2]` は要素の関係から受理、`[0, 1]` は E0474。

## 8. 性能の測定

基準版とこの版の debug の `benitoite check` を、同じ機械で 5 回ずつ走らせた（1 回目は起動の分を含む。`/usr/bin/time -l` の `real` と `maximum resident set size`）。入力は [`probes/`](probes/) の `wide20.bnt`・`nested50.bnt`・`ctor20.bnt`。

| 入力 | 版 | 時間（5 回） | 最大 RSS（5 回の範囲） | 終了状態 |
|---|---|---|---|---|
| `wide20.bnt`（20 引数の呼び出し） | 基準 | 0.13・0.07・0.07・0.07・0.07 秒（最小 0.07） | 36.1〜36.6 MB | 0 |
| `wide20.bnt` | この版 | 1.22 秒（ビルド直後の 1 回目）・0.06・0.06・0.06・0.07 秒（最小 0.06） | 35.8〜36.0 MB | 0 |
| `nested50.bnt`（50 段の入れ子） | 基準 | 0.07・0.08・0.07・0.07・0.07 秒（最小 0.07） | 36.6〜36.8 MB | 0 |
| `nested50.bnt` | この版 | 0.07 秒 × 5（最小 0.07） | 36.4〜36.6 MB | 0 |
| `ctor20.bnt`（20 欄の構成子） | 基準 | 0.03 秒 × 5（終了 3） | 28.8〜29.0 MB | 3 |
| `ctor20.bnt` | この版 | 0.07・0.07・0.07・0.07・0.06 秒（最小 0.06） | 35.6〜35.9 MB | 0 |

`ctor20.bnt` は基準版では処理系の不具合で止まるので、（時間ではなく）この版で初めて受理する。40 欄の構成子は 0.07 秒・37.3 MB で受理した（リポジトリの外の一時の入力。`probes/` には 20 欄を置いた）。時間・メモリとも、呼び出しの数と入れ子の深さに対して基準版と同じで、二乗の育ちは見えない。

## 9. 共通の指示の 9 の grep

```text
$ cd <repo> && git diff ffbb72e988b2426e129c373e1f87048d081ae199 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
（出力なし。終了状態 1）
```

試験のモジュールの外に、`unwrap`・`expect`・`as` の数値の変換・`equal(` を足していない。

## 10. 計画からのずれと申し送り

1. **`src/typeck/generate.rs` を触った（触るファイルの外）**。構成子を値として使う形（`bind c <- Box.Box`、関数型の引数へ渡す形、パイプ、部分適用）の関数型の引数を、宣言した欄の型（篩を含む）にするためである（`generate::name` の構成子の腕の `constructor_value_type`）。`.26` の record の構成子の値（`dependent_record_constructor`）と同じ直し方で、`record_field_types`・`instantiated_field_types`・`bind_parameter` を使う。`decl_types` と照合の束縛は基の型のままなので、照合の束縛の型（.31 まで今の扱い）は広がらない。
2. **`src/typeck/tests.rs` を触った（同じく外）**。`new_forms_stop_type_checking_with_a_diagnostic` の「refined constructor field」の行は、欄の型が読めるようになったので、受理を確かめる新しい試験への案内に置き換えた。「refined implementation target」の行は内部の断りではなく E0479 を期待する。.23・.26 と同じく、この表の行を受理・新しい符号の検査へ置き換える扱いである。
3. **E0479 にした**。単位の節の E0476 は .20a が部分適用に使い、E0476〜E0478 が埋まっているため、取りまとめの指示どおり空いている次の番号 E0479 にした。`gen_skill` で同梱の Skill の診断の文書を作り直した。
4. **`crates/benitoite/skill/references/diagnostics.md` は生成物**。取りまとめの指示で `cargo run -p benitoite --example gen_skill` を実行した。差分は E0479 の項目の追加だけである。
5. **`.26` の直し方を使った**。data の構成子の宣言の型（`decl_types`）と照合の束縛は基の型のままにし、宣言した欄の型（篩を含む）を `TypeckOutput::record_field_types`（構成子の束縛を鍵にする）に残した。値として使う形は `context::instantiated_field_types` で具体化し、`generate::name` の構成子の腕で引数の型にした（`.26` の record の構成子の値と同じ形）。呼び出しの引数は `calls::bind_parameter` が前の引数の `ArgSlot` へ写す。data の欄は前の欄を参照できない（`ConDecl.Scoped` の `nv = 0`）ので、`record_field_types` の `dependent` は空になるが、同じ表と同じ関数を使う。
6. **`.15L` の書き出しの経路**。この単位は `TypeckOutput::record_field_types` に構成子の欄の型（利用者が書いた篩型）を足すが、交換の書き出し（`tests/desugar_export/` と本番の書き出し）が読む型は `CtorDef::fields` と `AdtDef` のまま（基の型）である。`decl_types` の構成子の型も基の型のまま。`desugar_export`・`coverage_export` は通り、書き出しに R・閉じた型・ArgSlot を出していない。
7. **先の単位の探りの不変**。`r10b.25` の 79 本と `r10b.26` の全入力の出力の全文が一致した（第 6.3 節）。`.25` の `wide20_try`・`nested50_try` と同種の性能の入力で、この単位の版と基準版の時間・メモリが同じだった（第 8 節）。
8. **狭くなる形**。取り込み前に受理していた `Box(Pos)`（`type Pos = Integer{v | 0 < v}`）への `Box.Box(0)` は、E0474 で断るようになる。取り込み前は欄の型を `field_base` で基の型にして受理していた（欄の篩を消して受ける形）ので、これは単位の目的どおりの変更である。第 6.1 節に書いた。
9. **型パラメータの上の篩**。`data Boxed[T]\n Boxed(T{v | v = v})` は E0469（その式を篩型に使えない）で断る。取り込み前は処理系の不具合（終了 3）だった。Lean の `ConDecl.Scoped` は `Ty.HasKind ... .value` を要求するが型パラメータに sort が無く、`v = v` の `Pred.Sorted` を作れないので、Lean も断ると読んだ（確かめてはいない）。sort を持つ型の上の篩（`Integer{v | ...}` など）は受理する。
10. **共変の型引数の中の篩（観察）**。`data Wrap\n Wrap(Option[Integer{v | 0 < v}])` への `Wrap.Wrap(Option.Some(1))` は E0474 で断る。同じ形を record の欄にしても基準版から E0474 で、この単位が導入した差ではない（`Option.Some` の結果の型引数に値の項の関係が入らない。.15・.16 の範囲）。.39 の一覧へ送るかは取りまとめが決める。
11. **`run` の契約**。`probes/run_refined_field.bnt`（構築・照合・`Console.writeLine`）は `7` を出力して終了 0。構築の義務を満たす値だけが実行時へ進む。

## 取りまとめの確かめ（2026-11-15）

- 第1節の、触るファイルの外の変更を受け入れる。`generate.rs` は、構成子を値にしたときの型を宣言の欄の型にする変更で、.26 と同じ直し方である。`tests.rs` は試験の期待の置き換え、`skill/references/diagnostics.md` は生成物の作り直しである。新しい符号を E0479 にしたのは、取りまとめの指示による。
- 受理を変える単位なので、取りまとめは取り込み前（`ffbb72e98`、R10b.26 の取り込み）とこの単位の debug の実行ファイルで、群 C のレビューの探りと .24〜.27 の探り、計 590 本を比べた。取りまとめの探りは [probes/](probes/) の `c-*` にある。
  - 変わったのは、取り込み前に終了 3 だった data の構成子と implement の対象の入力 12 本だけである。
  - 受理へ移った 2 本は、欄の篩を満たす形である（`ctor20`・`run_refined_field`。後者は `run` で `7` を出力する）。
  - 取り込み前に受理していた入力が拒否へ移った例は、探りの中には無い。
- 取り込み前は、data の欄の型に篩型の別名を書く形（`type Pos = Integer{v | 0 < v}` の `PB(Pos)`）で欄の篩が落ちていた。`PB.PB(0)` を受理していたのは P1 の違反で、この版は E0474 で断る（`c-q06`。第6.1節の末尾）。
- 構成子を値にする形を確かめた。
  - 束縛して呼ぶ形、別名の束縛、パイプは、欄の篩を満たさなければ E0474 で断る（`c-q04`・`c-q05`）。
  - 名前付きの引数の関数型や `List.map` へ渡す形は、data の欄に名前が無いため E0454 で断る（`c-q01`〜`c-q03`）。
- 総称の data `Wrap[T]` は、`Wrap.Wrap(1)` を `Wrap[Integer{v | 0 < v}]` で受けると E0474 になる（`c-q08`）。型引数をリテラルの芯 `Integer` に決めるためで、取り込み前と同じ Lean より狭い側の形として、取りまとめの申し送りへ回した。
- J-R10b-7（第7.4節）: 基の型の実装 `implement Show[Integer]` は、篩型の値の制約の辞書として選ばれない（E0705）。
  - Lean も選ばないと読んだ。辞書の対象は不変で、`Ty.LeQ` に `.dict` の規則が無いためである。
  - 断りは群 C の前（.20b の版）から同じで、この単位の変更ではない。
  - 実用への影響は、篩型の値を利用者の型クラスの制約を持つ総称の関数へ直接渡せないことである。回避の形は、注釈で基の型へ移してから渡すことである（`bind w: Integer <- v` の後に `describe(w)`。`c-s08` で受理を確かめた）。
  - 文字列の埋め込み `"${v}"` と `Integer.toString(v)` は受理する（`c-s02`・`c-s03`・`c-s06`）。
  - この影響を .39 と D10 に記すよう、取りまとめの申し送りに書いた。
- 性能: `http64`・`http256`・`classes300`・`range256` は、取り込み前と同じである（0.16・0.30・0.34・0.34 秒。3 回の最小）。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work
  - コマンド: `scripts/check.sh --level work --base ffbb72e988b2426e129c373e1f87048d081ae199 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test`
  - 結果: 終了 0、約 5 分半、lib 1,894 件（ignored 32）
