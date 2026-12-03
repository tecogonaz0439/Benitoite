# R10a 段末レビューの処置その1

## 1. 基準

- 基準のコミット: `d45496400db21773da4f023bef74f74e64711f4b`
- git の操作はしていない。

## 2. 所見 1: 演算の結果型・パイプ・`resume`

- `unary` の負号の結果を、被演算子の基の型へ流す形にした。`OneOf` の検査は残した。
- `binary_constraints` の `+`・`-`・`*`・`/`・`div`・`mod` の結果を、被演算子の基の型へ流す `base_result` にした。比較・等値・論理は Boolean のままで、篩を引き継がない。
- パイプの `apply` の引数に、行き先が解決した時点で篩型なら義務になる遅延の `RefineObligation` を足した。行き先が篩を持たなければ `finish_refine_obligations` で捨てる。
- `resume_expr` の `value` から `clause.op_ret` への流れにも同じ義務を足した。標準ライブラリの定義では義務を足さず、利用者の定義だけで足す。
- これで `(-x) |> need` と `(x - x) |> need` は E0473、`resume(-x)` も E0473。`(x) |> plain` と `resume(1)` の結果型が篩を持たない操作は受理される。

### 2.1 洗い出した経路

| 経路 | 処置 |
|---|---|
| `apply` の引数の `Flow` | 遅延の篩の義務を追加 |
| `resume_expr` の `Constraint::Flow` | 遅延の篩の義務を追加 |
| `unary` の負号の結果 | 基の型へ `flow` |
| `binary_constraints` の算術の結果 | 基の型へ `flow` |
| `pipe` の名前だけの右辺 | `apply` の経路で義務 |
| 直接の `call` の引数 | 既存の `flow_with_refinement` のまま |

## 3. 所見 4: 範囲パラメータを持つ入口

- `check_entry` で `main` の `range_signatures.range_count() == 0` を求めた。違反は型パラメータと同じ E0415。
- `@test` の入口も同じく範囲パラメータを断る（E0806）。
- コア IR の `check_program` でも、`program.main` の範囲署名の個数が 0 でなければ `entry function has range parameters` の誤りにする。

## 4. 反例の結果

| 形 | 処置の前 | 処置の後 |
|---|---|---|
| `(-x) |> need` | 受理 | E0473 |
| `(x - x) |> need` | 受理 | E0473 |
| `resume(-x)` | 受理 | E0473 |
| `(x) |> plain` | 受理 | 受理 |
| `resume(1)`（結果型が篩を持たない） | 受理 | 受理 |
| `main[range R: path]` | 受理 | E0415 |
| `@test` の範囲パラメータ | 受理 | E0806 |

## 5. 足したテスト

- `typeck::tests::refinement::arithmetic_pipe_and_resume_make_refine_obligations`
- `typeck::tests::refinement::entry_functions_reject_range_parameters`

### test-audit の関門

1. **守る契約**: 演算の結果が篩を引き継がず、パイプ・`resume` の篩の位置への流れが E0473 になり、範囲パラメータを持つ入口が断られること。
2. **現実的な退行**: 演算結果が篩を残す、パイプ・`resume` が義務を作らない、入口の範囲を許す、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: パイプ・`resume` の篩の義務と入口の範囲のテストが無かった。
4. **差し込み口**: なし。`check_files` の診断を使う。

## 6. 検査の結果

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了 0 |
| 足したテストの `--exact` | 各 ok. 1 passed |
| `cargo test -p benitoite --lib` | 1520 passed, 0 failed, 22 ignored（88.55s） |
| `--test golden` | 2 passed（62.47s） |
| `--test spec_examples` | 7 passed（3.72s） |
| `--test desugar_export` | 53 passed、1 ignored（13.63s） |
| `--test coverage_export` | 3 passed、1 ignored（1.11s） |
| `--test verify` | 3 passed（73.27s） |
| `--test declarations` | 33 passed、1 ignored（20.30s） |
| `--test scoped_calls` | 34 passed（3.08s） |
| `--test scope_annotations` | 18 passed（2.87s） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0 |
| `cargo fmt --all -- --check` | 差なし |
| 追加行の禁止形 grep | 一致 0 件 |

## 7. 申し送り

- 遅延の篩の義務は、標準ライブラリの定義では足さない。利用者の定義のパイプ・`resume` だけを対象にした。標準ライブラリにも義務が必要かは別に確かめる。
- `Constraint::Flow` の他の経路（`solve.rs` の 856〜869 行・2190〜2209 行）は、既存の `flow_with_refinement` か義務を作らない型の等号のままで、今回の反例の範囲では新しい義務の欠落を見つけていない。全ての `Flow` を遅延義務にすると、篩を持たない流れまで義務になり得るので、経路ごとに確かめる必要がある。
- コア IR の入口の範囲の検査はコードに足したが、脱糖が型検査で断るため、実際のプログラムでコア IR の検査へ届けるテストは足していない。
- `ready` の `u32::try_from(...).unwrap_or(u32::MAX)` と L-4 の残りは未了である。

## 8. その2（重 2・3）

### 8.1 所見 3: sort を持たない型

- `sort_of_ty` は型パラメータ・関数型・型の適用・剛な型・外部の型に `None` を返すようにした。`sort_of_builtin` のデータ型だけが `Some(Sort::Data)` を返す。
- `ValueBinding` に元の型を持たせ、`ValueContext` の sort を `Option<Sort>` にした。sort が無い束縛も位置は保つ。
- sort を要する位置（比較・構成子判定）では、sort が引けないときに利用者向けの E0469 にした。`T{v | true}` のように観測しない述語は通る。
- 反例 `T{v | Shape.isCircle(v)}` と `f: function() -> Unit` を後の引数の篩で判定する形は E0469。対照の `T{v | true}` は受理。

### 8.2 所見 2: 篩の中の射影・構成子判定

- `TermNames` に `nominal`・`constructor_data`・`field_receiver_ok`・`constructor_receiver_ok` を足した。
- 値の文脈の束縛の型から名目型と型引数を引き、射影の受け手が欄の record と一致するか、構成子判定の受け手の data が構成子の data と一致するかを検査する。
- 射影の結果の sort は、受け手の型引数で欄の型を具体化した結果から取る。
- 反例 `B{v | 0 < A.n(v)}` と `Color{v | Shape.isCircle(v)}` は E0469。対照の `A{v | 0 < A.n(v)}`・`Shape{v | Shape.isCircle(v)}` と、型引数を持つ record の射影は受理。

### 8.3 反例の結果

| 形 | 処置の前 | 処置の後 |
|---|---|---|
| `T{v | Shape.isCircle(v)}` | 受理 | E0469 |
| `f` を `Shape.isCircle(f)` | 受理 | E0469 |
| `T{v | true}` | 受理 | 受理 |
| `B{v | 0 < A.n(v)}` | 受理 | E0469 |
| `Color{v | Shape.isCircle(v)}` | 受理 | E0469 |
| `A{v | 0 < A.n(v)}` | 受理 | 受理 |
| `Shape{v | Shape.isCircle(v)}` | 受理 | 受理 |

### 8.4 足したテスト

- `typeck::tests::refinement::refinement_predicates_reject_missing_sort_and_wrong_nominal_receiver`

#### test-audit の関門

1. **守る契約**: sort の無い型を述語で観測せず、射影・構成子判定の受け手の名目型を確かめること。
2. **現実的な退行**: sort の無い型を `Data` で埋める、名目型の一致を飛ばす、観測しない述語まで断る、のいずれか。
3. **既存のテストがその失敗を捕まえない理由**: sort の無い型と別名目型の反例が無かった。
4. **差し込み口**: なし。`check_files` の E0469 を使う。

### 8.5 検査

```text
cargo test -p benitoite --lib: 1521 passed, 0 failed, 22 ignored（94.11s）
golden: 2 passed（66.08s）
spec_examples: 7 passed（3.75s）
desugar_export: 53 passed, 1 ignored（13.71s）
coverage_export: 3 passed, 1 ignored（1.11s）
verify: 3 passed（75.19s）
declarations: 33 passed, 1 ignored（21.73s）
scoped_calls: 34 passed（3.13s）
scope_annotations: 18 passed（2.90s）
clippy: 終了 0
fmt: 差なし
追加行の禁止形 grep: 0 件
```

### 8.6 申し送り

- `sort_of_builtin` のデータ型以外の未分類の組み込みは `Sort::Data` のままである。Lean の sort と一対一にできるかは別に確かめる。
- テスト用の `TestNames` は、名目型の情報を持たない合成の文脈なので、受け手の一致を確かめるメソッドを常に真にしている。本番の `TermContext` は型から名目型を引いて検査する。
- 型引数を持つ record の射影の受理はコードで扱ったが、個別のテストはまだ足していない。

## 9. その1の追加（D1〜D4）

> 取りまとめの注記: この節は一回目の担当の記録で、未完のまま終わった（D1 の二項・D3 の大半・e02・desugar_export・clippy が残った）。点検では、依頼していない推論の変更（`flow_inner` で篩型の値を型変数へ流すと型変数を基の型に決める）と、遅延の義務を解く段の最後の巡で捨てる形も見つかった。続きの一回目はその変更を戻しただけで止まったので、取りまとめは新しい担当へ依頼し直した。その結果が第10節で、この節の処置と状態は第10節が置き換える。

### 9.1 処置

- D1: `Constraint::Base` を足し、単項負号と算術の結果を基の型へ流すようにした。二項の被演算子の `Equal` は残した。`-x` の結果は Base で基になり、パイプの義務が E0473 になる。`x + 1` の狭める側は、二項の被演算子を Base にすると既存の数値のテストが E0407 になるため、被演算子は Equal のままにした。
- D2: `finish_refine_obligations` の条件を `!to.has_refinement()` にした。入れ子の篩を持つ行き先の義務を捨てない。
- D3: `Constraint::FlowRefine` を足し、パイプの適用と `resume` に遅延の義務を付けた。リストの要素・構成子・generic・lambda・`lazy`・合流の全ての Flow には広げていない。`FlowRefine` は行き先が確定して `has_refinement()` のとき `refine_obligations` に義務を積む。
- D4: `@external` の結果型に篩があれば、宣言の検査で E0821 を出すようにした。`external/types.rs` と `external/convert.rs` の扱いは変えていない。

### 9.2 反例

- `(-x) |> need`・`(x - x) |> need`・`resume(-x)` は E0473。
- `@external` の結果型の篩は E0821。
- `T{v | Shape.isCircle(v)}`・`B{v | A.n(v)}` は E0469。
- 29 件の `run.sh` は実行していない。D3 を全ての Flow に広げていないため、0 件にはなっていない見込みである。

### 9.3 足したテスト

- `typeck::tests::refinement::arithmetic_results_are_base_types_and_flow_to_base`
- `typeck::tests::refinement::external_result_refinement_is_rejected`

### 9.4 検査

```text
cargo test -p benitoite --lib: 1522 passed, 0 failed, 22 ignored（85.54s）
golden: 2 passed（59.88s）
spec_examples: 7 passed（3.66s）
coverage_export: 3 passed, 1 ignored（1.09s）
verify: 3 passed（72.78s）
declarations: 33 passed, 1 ignored（19.73s）
scoped_calls: 34 passed（3.35s 前回）
scope_annotations: 18 passed
clippy: 終了 0
fmt: 差なし
追加行の禁止形 grep: 0 件
desugar_export: 失敗（E0407 が 2 件の既存の書き出しテストで出る）
```

### 9.5 申し送り

- D3 はパイプ・`resume` だけで、リスト・構成子・generic・lambda・`lazy`・合流の Flow に広げていない。29 件の反例の多くは未処置である。
- D1 の二項の被演算子を `Base` にすると、既存の数値の診断テストが E0407 になる。`Base` の保留の解き方を直す必要がある。
- `desugar_export` の二つの既存テストが E0407 で失敗する。`has_refinement` の条件か `FlowRefine` の遅延が原因と見られるが、原因を特定していない。

## 10. その1 の追加（D1〜D4）

基準は `70de89ce5` とその1の未コミット差分である。git の操作はしていない。

方針は、義務を積むかどうかを生成の時点の zonk で決めないこと、利用者のモジュール（`Entry`・`User`・`Package`）の値の流れには必ず義務を記録すること、`finish_refine_obligations` が行き先を finalize した後に `has_refinement()` で選ぶことである。行き先が篩を持てば E0473 で断り、持たなければ義務を残さない。型の流れの検査そのものは、篩を消した形で行う。

### 10.1 原因ごとの処置

- D1: 二項演算の被演算子どうしを結ぶ `Equal` を、被演算子ごとの `Constraint::Base` に替えた。単項の `not` も被演算子を `Base` で基の型にした。算術・比較・論理・文字列の連結・`div`・`mod`・幅のある整数・Float・Decimal は、すべて `binary_constraints` と `unary` の同じ経路を通る。演算の結果は `base_result` が被演算子の基の型へ流すため、篩を引き継がない。
- D2: `finish_refine_obligations` の選別を `!to.has_refinement()` にした（その1のまま）。さらに、篩を持たないことが確定した行き先を、未確定の型を理由に内部の誤りにしないよう、選別を未確定の検査より先に移した。入れ子の篩を持つ行き先の義務は残る。
- D3: `Constraint::FlowRefine` を除き、利用者のモジュールの全ての値の流れが `Constraint::Flow` と `RefineObligation` の両方を作る形にした。`apply` は呼ばれる側の型が決まっていなくても、引数ごとに新しい行き先の型を持つ義務を積む。`resume`・ハンドラ・レコードの更新・定数の値も同じ形にした。義務の数は流れの数に比例し、流れごとに局所を走査しない。引数の文脈は、評価済みの引数の節を親に持つ一続きの鎖として積み、引数ごとに先頭から作り直さない。
- D4: `@external` の結果型（入れ子を含む）に篩があれば E0821 で断る（その1のまま）。引数の篩は呼び出し側の義務で E0473 になる。

### 10.2 D1 の E0407 の原因と保留の順

最初の作業木（被演算子は `Equal`、`FlowRefine` あり）では、`--test desugar_export` の 4 件（`export_accepts_generated_guard_local_handler`・`export_accepts_generated_placeholder_escapes`・`export_batch2_op`・`export_interval_manifest`）が E0407 で失敗した。E0407 の位置は、いずれもパイプの呼び出し先の名前（`FormalIdentity.echo`・`formalBoth`・`formalRender` など）だった。二項演算の被演算子の位置ではなかった。

原因は `Base` の保留順ではなく、`Constraint::FlowRefine` が解く段の最後の巡の `=> {}` の腕で捨てられていたことである。`apply` は新しい引数の型 `p` を行き先にして `FlowRefine` を作るが、`p` が型変数の間は保留され、最後の巡でも捨てられるため `p` が実引数の型と等しくならない。呼び出し先の型パラメータ（`p` と等しい）が未確定のまま残り、型クラスの辞書の制約が `Failure::Unknown` になって E0407 になった。

`FlowRefine` を除いて `Flow` に一本化すると、`Flow` の最後の巡は `equal(to, from)` で `p` を実引数の型に結ぶため、辞書の制約も決まる。被演算子を `Base` に替えたまま、4 件とも通った。したがって `Base` を保留する順は変えていない。前の担当が見込んだ「`Base` の行き先 `t` が `OneOf` やリテラルの既定の型より後まで決まらない」という原因は、E0407 の実際の位置（パイプの呼び出し先）と一致しない。`Base` は `from` が型変数の間は保留し、最後の巡で `equal(to, from の基)` を行う既存の形で足りている。

### 10.3 D3 の箇所の表

表は 18 行である（義務を積む 13、積まない 5）。

| 場所 | 義務 | 理由 |
|---|---|---|
| `generate::flow_with_reason`（`flow` の全経路） | 積む | 注釈・束縛・戻り値・リスト要素・`if`/`match` の合流・レコード欄などを一箇所に集め、生成時の zonk で要否を決めない |
| `generate::apply`（パイプ・部分適用） | 積む（引数ごと） | 呼ばれる側が未確定でも、新しい引数の型を行き先にする |
| `calls::prepare`（一引数の位置の仮の接続） | 積む | 契約が決まる前の流れも取りこぼさない |
| `calls::resolve_arguments`（全ての引数） | 積む | 位置・名前付き・挿入引数を同じ形にする |
| `generate::if_expr`（枝→結果） | 積む | 合流の型変数が後で篩型になっても義務にする |
| `generate::match_expr`（腕→結果） | 積む | 同上 |
| `generate::list`（要素・展開→要素型） | 積む | 入れ子の篩の要素型 |
| `generate::return_expr`・`bind_stmt`（注釈・戻り値） | 積む | 既存の注釈の流れ（D2 の形を保つ） |
| `effects::resume_expr`（値→操作の結果） | 積む | `resume` の入力 |
| `effects::handle::finish`（保護本体→結果） | 積む | ハンドラの結果の合流 |
| `effects/handle`（節本体→結果） | 積む | 同上 |
| `records::expr`（更新の元→レコード型の `Equal`） | 積む | 値の位置どうしを `Equal` で結ぶ箇所 |
| `consts::check`（定数の値→宣言型の `Equal`） | 積む | 定数も利用者の値 |
| `effects::try_expr` の `die` のメッセージ→String | 積む（`flow` 経由） | 行き先 String は篩を持たないため確定後に落ちる |
| パターン（`generate::pattern`・`ctor_pattern`・`records::pattern`） | 積まない | 値を分解して束縛する位置で、新しい値の流れではない。scrutinee との `Equal` で型が決まる |
| `calls::prepare`・`resolve_arguments` の関数型の `Equal` | 積まない | 値ではなく関数の形の比較。引数の位置は別に義務にする |
| `try` の成功値→結果（`effects::special` の `unify`） | 積まない | 対象から取り出した値で、結果を使う側の `Flow` が義務になる |
| `scoped_calls` の範囲結果の `Equal` | 積まない | 型の対応で、値の位置ではない |

### 10.4 値の文脈が無い位置の扱い

義務の生成には値の文脈が要る。調べたところ、値の文脈が無い本番の位置は定数の本体だけだった（`consts.rs` の `Body::new` は根の節を置いていなかった）。ここは既存の根の節（`ValueCtxEntry::Fact(Pred::True)`）を使うことにした。関数の本体と同じ根から始めれば、定数の値の流れも同じ規則で扱える。あわせて `Body::refine_owner` を足し、定数の義務を断る定義を `owner` と別に持った。`owner` は区間解析の本体の持ち主の判定に使われており、定数で `Some` にすると区間の入力が `WrongBody` になるためである。

テストが手で作る `Body`（`interval/identity/tests.rs`・`scoped_calls_tests.rs`）にも同じ根の節を置いた。`traits/solve.rs` の `Body` は境界の制約だけを解き、値の流れを作らない。値の文脈が無いまま義務を作ろうとした場合は、`require_value_context` の内部の誤り（終了 3）で止める。黙って飛ばさない。

### 10.5 e02 の原因と処置

`e02_dependent_nested.bnt` は、前の引数 `n` に依存する篩 `List[Integer{v | v < n}]` の引数へ `[1]` を渡す。終了 3 の原因は、呼び出しの関数型の `Equal` が、依存する篩の述語どうし（`v < n` の `n` が自由な値）を構造の等号で比べようとして E0401 になり、`pair_failure` の「依存する篩の比較が型検査に届いた」という内部の誤りになっていたことである。

処置は、呼び出しの関数型の比較を引数の形（篩を消した型）だけで行い、引数の位置の篩は引数ごとの義務に回すことである。`[1]` の流れは `List[Integer]` として形が合い、行き先 `List[Integer{v | v < n}]` の義務が残るため E0473 になる。範囲を広げすぎる変更ではない。呼び出しの結果の型の篩は残すので、結果を使う側の義務は失われない。

### 10.6 desugar_export の失敗の原因

上の 10.2 のとおりである。失敗したのは 4 件で、E0407 の数は生成された 2 例で各 13、`export_batch2_op` で 1、`export_interval_manifest` で 13 だった。`FlowRefine` を `Flow` に一本化した後、4 件とも通った。試験の期待は変えていない。

### 10.7 反例の結果

`run.sh <作業ディレクトリ>/target/debug/benitoite` は外れ 0 件（`misses=0`）。出力は `sweep/after-fix1b.txt` に保存した。`expected.tsv` は変えていない。

`before-fix1b.txt` から終了状態または最初の符号が変わった反例は 63 件である（`c09_record_field.bnt` は終了 3 のままで、内部の誤りの文だけが変わったため除いた）。`either` で終了 0 になったのは `e09_mixed_ref.bnt` だけで、演算の結果は基の `Integer`、戻り値の型 `Integer` は篩を持たないため義務が残らない（正しい受理）。`accept` の `b15`・`e08`・`t02` も受理になった。

| 反例 | 旧 | 新 | 理由 |
|---|---|---|---|
| `a01_neg_list.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D1: `-x` の結果を基の型にし、リスト要素の義務が残る |
| `a02_sub_list.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D1: `x - x` の結果を基の型にし、リスト要素の義務が残る |
| `a03_neg_some.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D1/D2: `-x` を基にし、`Option` の入れ子の義務が残る |
| `a04_plain_list.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D2: 篩型の値 `x` をリスト要素へ流す義務が残る（旧は義務なしで受理） |
| `a05_lit_list.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D1: リテラル `-1` が篩の位置へ届き、義務が残る |
| `a06_neg_bind_list.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D2: 注釈 `List[P]` の入れ子の義務が残る |
| `a07_neg_return_list.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D2: 戻り値 `List[P]` の入れ子の義務が残る |
| `a08_ref_set.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D1/D3: `Reference.set(value: -x)` の引数の義務が残る |
| `a09_ref_set_lit.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D3: リテラル `0` を篩の引数へ流す義務が残る |
| `a10_ref_set_ok.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: 正しい出どころ `x` も決定 (b) により義務で断る |
| `b01_trait_zero.bnt` | 終了 2 `error[E0705]` | 終了 2 `error[E0473]` | 義務の E0473 が型クラス辞書の E0705 より先に立つ（拒否は同じ） |
| `b03_trait_neg.bnt` | 終了 2 `error[E0705]` | 終了 2 `error[E0473]` | 義務の E0473 が E0705 より先に立つ（拒否は同じ） |
| `b04_trait_neg_ref.bnt` | 終了 2 `error[E0705]` | 終了 2 `error[E0473]` | 義務の E0473 が E0705 より先に立つ（拒否は同じ） |
| `b05_semigroup.bnt` | 終了 2 `error[E0705]` | 終了 2 `error[E0473]` | 義務の E0473 が E0705 より先に立つ（拒否は同じ） |
| `b06_monoid.bnt` | 終了 2 `error[E0705]` | 終了 2 `error[E0473]` | 義務の E0473 が E0705 より先に立つ（拒否は同じ） |
| `b07_float_neg.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D1: Float の `-x` の結果を基の型にする |
| `b08_mul.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D1: 乗算の結果を基の型にする |
| `b09_add.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D1: 加算の結果を基の型にする |
| `b10_mod.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D1: `div` の被演算子を基の型で検査し、義務を先に報告する |
| `b11_div.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D1: `div` の被演算子を基の型で検査し、義務を先に報告する |
| `b12_div_float.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D1: Float の `x / x` の結果を基の型にする |
| `b13_string_plus.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D1: String の `x + x` の結果を基の型にする |
| `b14_width.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D1: Integer8 の `-x` の結果を基の型にする |
| `b15_bool_and.bnt` | 終了 2 `error[E0401]` | 受理（終了 0） | D1: `and` の被演算子を基の型で検査し、結果 Boolean を受理する |
| `b16_not.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D1: `not` の被演算子を基の型で検査する |
| `b17_cmp.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D1: 比較の被演算子を基の型で検査する |
| `b18_if_merge.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: `if` の合流の型変数へ義務を積む |
| `b20_integer_abs.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D3: 組み込みの篩の引数へ流す義務が残る |
| `c01_unwrapor.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: `Option.unwrapOr` の `fallback` の流れに義務を積む |
| `c04b_op_pipe.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D3: パイプ（`apply`）の引数に義務を積む |
| `c08_record_update.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D3: レコード更新の欄の流れに義務を積む |
| `c08b_record_update_ref.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D3: レコード更新の欄の流れに義務を積む |
| `c10_spread.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D3: リストの展開の要素型への流れに義務を積む |
| `c12_try.bnt` | 終了 2 `error[E0442]` | 終了 2 `error[E0473]` | D3: `try` のエラー型の流れに義務を積む |
| `c13_handle_merge.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D3: ハンドラの合流に義務を積む |
| `c16_lambda_ret_unannot.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: 注釈の無いラムダの戻り値に義務を積む |
| `c16b_lambda_ret_lit.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D3: ラムダの戻り値の流れに義務を積む |
| `c17_record_ctor_generic.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: generic な record の欄の流れに義務を積む |
| `e01_nested_justified.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D2: `List[P]` の注釈の入れ子の義務が残る |
| `e02_dependent_nested.bnt` | 終了 3 `internal` | 終了 2 `error[E0473]` | 依存する篩の比較をやめ、行き先の義務で E0473 にする |
| `e03_fn_value_nested.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D2: 関数型の引数の入れ子の義務が残る |
| `e04_decimal_neg.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D1: Decimal の `-x` の結果を基の型にする |
| `e05_ref_update.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: `Reference.update` のラムダの流れに義務を積む |
| `e06_map_set.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: `Map.set` の引数の流れに義務を積む |
| `e07_lambda_annot_list.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: 注釈付きラムダの戻り値の `List[P]` に義務を積む |
| `e08_x_plus_1.bnt` | 終了 2 `error[E0401]` | 受理（終了 0） | D1: `x + 1` の結果を基の Integer にして受理する |
| `e09_mixed_ref.bnt` | 終了 2 `error[E0401]` | 受理（終了 0） | D1: 結果は基の Integer、戻り値の Integer は篩を持たず義務が残らない |
| `f03_builder_appendall.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D3: 構築器の引数の流れに義務を積む（E0401 より E0473 が先） |
| `f04_handler_clause_param.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: ハンドラの節の引数の流れに義務を積む |
| `f06_lazy.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D2: `Lazy[P]` の入れ子の義務が残る |
| `f07_match_merge.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: `match` の合流の型変数へ義務を積む |
| `f08_neg_top_return_lambda_unannot.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: 注釈の無いラムダの流れに義務を積む |
| `g01_pipe_nested.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: パイプの引数の流れに義務を積む |
| `g02_resume_nested.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: `resume` の値の流れに義務を積む |
| `g03_op_arg_nested.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: 操作の引数の流れに義務を積む |
| `g04_neg_top_generic_pick.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: generic な関数の結果の流れに義務を積む |
| `h02_range_call_nested_neg.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D3: 範囲パラメータの関数の引数の流れに義務を積む |
| `h03_range_call_nested_lit.bnt` | 終了 2 `error[E0401]` | 終了 2 `error[E0473]` | D3: 範囲パラメータの関数の引数の流れに義務を積む |
| `i03_impl_ret_same.bnt` | 受理（終了 0） | 終了 2 `error[E0473]` | D2: 実装の戻り値 `List[P]` の入れ子の義務が残る |
| `j01_external_refined_ret.bnt` | 受理（終了 0） | 終了 2 `error[E0821]` | D4: `@external` の結果型の篩を E0821 で断る |
| `j02_external_refined_ret_top.bnt` | 終了 2 `error[E0473]` | 終了 2 `error[E0821]` | D4: `@external` の結果型の篩を E0821 で断る（旧 E0473） |
| `j04_neg_runtime_generic.bnt` | 受理（終了 0） | 終了 2 `error[E0821]` | D4: `@external` の結果型の篩を E0821 で断る |
| `t02_add1.bnt` | 終了 2 `error[E0401]` | 受理（終了 0） | D1: `x + 1` の結果を基の Integer にして受理する |

`ext/j01_external_refined_ret.bnt`・`ext/j04_neg_runtime_generic.bnt` は `ext/` の中で `run` も行い、どちらも E0821 と E0473 で終了 2 になり、`-5` は出力されなかった。

### 10.8 足したテスト

- `typeck::tests::refinement::operator_results_use_base_types`
- `typeck::tests::refinement::operator_results_flow_into_unrefined_returns`
- `typeck::tests::refinement::sweep_counterexamples_are_rejected`
- `typeck::tests::refinement::external_refinements_are_rejected_by_declaration_and_caller`

#### 作成時の関門

1. **守る契約**: 演算の結果型が基の型になること、基の型の結果が篩の無い戻り値へ流れること、29 件の受理の広がりの原因が義務または型の誤りで断られること、`@external` の結果の篩が E0821・引数の篩が E0473 になること。
2. **現実的な退行**: 演算結果に篩が残る、`x + 1` や `b and b` を誤って断る、D1〜D4 のいずれかの経路が義務を作らずに受理する、外部の結果・引数の扱いを逆にすること。
3. **既存のテストが失敗を捕まえない理由**: 結果型を式のノードから直接見るテストと、原因ごとの反例の表が無かった。パイプ・`resume` の既存テストはあったが、入れ子・合流・generic・lambda・`lazy`・操作の引数・外部の引数は無かった。
4. **差し込み口**: なし。`check_files` の診断と `out.expr_types` を使う。

### 10.9 変わった既存の期待

| 試験 | 旧 | 新 | 理由 |
|---|---|---|---|
| `typeck::tests::refinement::flow_to_unrefined_type_adds_no_obligation` | 生成の時点の義務の列が空 | `flow_to_unrefined_type_keeps_no_outcome` に改名し、義務の記録が 1 件で、行き先が篩を持たないため確定後の結果に残らないことを確かめる | D3 (b) では生成の時点で全ての流れに義務を記録する。選別は `finish_refine_obligations` が行う |
| `typeck::tests::refinement::dependent_refinement_comparison_is_not_structural` の関数値の場合 | 内部の注記「dependent refinement comparison reached type checking」 | E0473 | 関数型の流れは引数の形で比べ、行き先に残る篩を義務にする。依存する述語の構造の等号には進まない |

`typeck::tests::diagnostics_batch4::declaration_provenance_preserves_causes_and_independent_errors` は期待を変えずに通した。`Base` の成功時に `record_provenance` を呼び、宣言に由来する食い違いを派生した別の誤りとして重ねないようにしたためである。

既存のゴールデン・仕様の例・統合テストの期待は変えていない。

### 10.10 途中の検査

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了 0 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::operator_results_use_base_types` | ok. 1 passed |
| 同 `operator_results_flow_into_unrefined_returns` | ok. 1 passed |
| 同 `sweep_counterexamples_are_rejected` | ok. 1 passed |
| 同 `external_refinements_are_rejected_by_declaration_and_caller` | ok. 1 passed |
| `cargo test -p benitoite --lib` | 1526 passed, 0 failed, 22 ignored（85.80s） |
| `cargo test -p benitoite --test golden` | 2 passed（59.81s） |
| `--test spec_examples` | 7 passed（3.66s） |
| `--test desugar_export` | 53 passed, 1 ignored（13.09s） |
| `--test coverage_export` | 3 passed, 1 ignored（1.11s） |
| `--test verify` | 3 passed（72.82s） |
| `--test declarations` | 33 passed, 1 ignored（19.89s） |
| `--test scoped_calls` | 34 passed（2.97s） |
| `--test scope_annotations` | 18 passed（2.79s） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0 |
| `cargo fmt --all -- --check` | 差なし |
| 追加行の禁止形 grep | 一致 0 |
| `sweep/run.sh` | misses=0 |
| `ext/j01`・`ext/j04` の `run` | 終了 2、`-5` の出力なし |

### 10.11 申し送り

- D4: `@external` の結果型の篩は R10a では宣言で E0821 にする。R10b では、外部の結果を変換する段（`external/convert.rs`）で述語を確かめるか、結果の篩を認めないままにするかを決める必要がある。今の `external/types.rs` は篩を基の型で検証するだけで、述語は確かめていない。
- D3 (b) により、出どころの正しい流れ（`a10`・`e01`・`e03`・`i03` など）も R10a では E0473 で断る。R10b で含意を確かめる手続きが入ると、これらは受理できるようになる。`e09` は行き先が篩を持たないため今も受理する。
- `c09_record_field.bnt` は終了 3 のままである（`record refinement obligation reached type checking`）。篩の付いた欄を持つレコードの構築は、その1の前から内部の誤りで止まる。R10b で欄の義務を扱う必要がある。
- `try` の成功値→結果の `unify` は義務にしていない。対象から取り出した値であり、結果を使う側の `Flow` が義務になるためである。標準ライブラリの本体の流れも義務にしない（断る対象は利用者の定義だけ）。
- 型注釈の無い被演算子（`function f(x) return x + 1`）は、演算の型を決められず従来どおり E0407 になる。`Base` の保留順を変えてもこの場合は決まらないため、注釈を求める挙動を保っている。

## 11. その3（中 5〜11 と性能の退行）

### 11.1 基準と範囲

- 基準はコミット `70de89ce5` と、その1・その2・その1の追加の未コミット差分である。git の操作はしていない。
- 触ったのは `src/typeck/`、`src/ir/check.rs`・`src/ir/desugar/`、`src/bytecode/codegen/emit.rs`、`src/refinterp/eval.rs`、試験とこの記録だけである。診断の符号・文言は足していないので、生成物の作り直しは不要だった。

### 11.2 所見 5: 部分適用での呼出し元の範囲変数の捕獲

- `src/typeck/calls.rs` に `RangeCallInfo` を足し、範囲パラメータを持つ利用者の関数の呼び出しでは、宣言のスキーム・範囲の署名・呼出し元の範囲の種類を生成の時点で保持する。
- `resolve_arguments` は、型引数を入れた関数型へ範囲を当てるのをやめた。`user_instantiated_function` が `RangeSignature::instantiate_indices_user` で宣言のスキームの範囲を先に具体化し、その後に `context::substitute` / `substitute_effect` で型引数と行引数を入れる。Lean の `instantiatedTel (openRangeTel xs fd.tel) ts es` と同じ順である。
- 範囲の候補は、型引数が入った引数の型ではなく、宣言のスキームの引数の型（`context::lift`）から集める。呼出し元の型引数 `T := Scope.PathIn[R]` の中の `R` を、呼出し先の `Q` の候補にしない。
- `src/typeck/` で「呼出し元の型が入った型に呼出し先の番号で置換を掛ける」箇所を探した。該当したのは `calls.rs` の `instantiate_function_ranges`・`instantiate_ity_ranges`・`instantiate_effect_ranges` だけで、これらは消した。`scoped_calls::instantiate_open` と `RangeSignature::instantiate`（`scoped_calls`・`effects/handle.rs`）はどちらも `decl_types` の宣言のスキームに先に当てており、順序は正しい。`signature_at_top` も宣言のスキームを対象にしている。

### 11.3 所見 6: 関数型の潜在エフェクトからの範囲の決定

- `collect_range_indices` の関数型の腕で、引数型・結果型に加えて潜在エフェクトも照合する。`collect_effect_ranges` が、同じ名前（組み込み・利用者の別）のエフェクトの範囲の添字を、宣言の範囲変数の位置へ対応させる。
- 同じ範囲パラメータに二つの異なる候補が届いた場合は `CandidateConflict`、候補の種類が宣言の種類と合わない場合は `KindMismatch` とし、`scope_admission_diagnostic`（E0519）で断る。`TOP` や最初の候補で進まない。候補が全く無い場合は従来どおり内部の誤りで止める。
- 範囲の候補は宣言のスキームの引数の型から集めるので、型引数の側の範囲変数を候補にしない（所見 5 と同じ原則）。

### 11.4 所見 7: ラムダの中の開いた組み込みの効果

- `Body` に `lambda_stack` と `pending_lambda_opens` を足した。`generate::lambda` が本体を検査する間、最も内側のラムダのノードを積む。
- `scoped_calls::signature_at_call` の開いた範囲の検査は、ラムダの中では即時に外側の `scheme.effects` と比べず、ラムダのノード・呼出し先の効果・位置を積む。`generate::lambda_result` がそのラムダの潜在エフェクト（`uses` を宣言したならその集合、無ければ未確定の変数）を決めた時点で比べる。宣言が無いラムダでは未確定の変数のままなので断る。検査そのものは外していない。
- これで `defer` が `uses File.Read[R]` を宣言したラムダを返す反例は受理され、宣言の無いラムダと別の範囲を宣言したラムダは E0519 で断られる。

### 11.5 所見 8: `TopFn` の開いた範囲の列

- `src/bytecode/codegen/emit.rs` の `ValKind::TopFn` と `src/refinterp/eval.rs` の同じ腕で、`ranges` を読み、範囲変数を含む列なら処理系の不具合（コード生成は `internal`、参照インタプリタは `fault`）で止める。閉じた列は今までどおり実行する。
- `r10a.29a/results.md` の W16 は「`TopFn` と `Builtin` の両方の開いた列を実行の段で止める」として解消済みとしていたが、基準の実装は `Builtin` の腕だけを止めており、`TopFn` の腕は `ranges` を読んでいなかった。今回、`TopFn` の腕を実装に合わせた。`r10a.29a/results.md` は書き換えていない。

### 11.6 所見 9: コア IR の範囲引数の検査

- `src/ir/check.rs` の `instantiate` で、範囲の署名が無い宣言は要求の個数を 0 として、渡された列が空であることを確かめる。署名がある場合も、列の長さ・各添字の呼出し元の範囲の文脈（`vars_in`）・固定の範囲の種類を、組み込みと利用者の関数の両方で確かめる。
- `id` の参照の列を `[var(0)]` にした変異入力は、誤りになる。

### 11.7 所見 10: IR の篩の消去

- `src/ir/desugar/decls.rs` で ADT の表の欄の型も篩を消す（`erase_adts`）。通常の定義・射影の関数・定数は `erase_scheme` を掛けたスキームで本体と結果・効果を作る。`src/ir/desugar/exprs.rs` の構成子の値と参照、`src/ir/desugar.rs` の組み込みの値でも、宣言のスキームを消してから型引数を入れる。実装の対象の型も消す。
- `src/ir/desugar/tests.rs` の `compile` に、脱糖の出力の全ての型（スキーム・定義の引数と結果と効果・式・局所・ラムダ・分岐の変数・ADT の欄）を走査して `Ty::Refined` が残っていないことを確かめる `assert_erased` を足した。既存の脱糖の試験はすべてこの走査を通る。
- 篩付きの失敗型の定義と、`List[Integer{v | 0 < v}]` の欄を持つ record は、脱糖の出力がコア IR の検査で誤り 0 件になる。コアの検査器の比較は緩めていない。

### 11.8 所見 11: record の射影を使う篩の処理順

- `src/typeck/decls.rs` で、別名の宣言を頭部の収集より先に集める。record の宣言では、欄の型と篩を変換する前に、欄の名前・並び・型パラメータ・欄の型の sort の手掛かり（`projection_ctors`・`projection_hint`）だけを ADT の表に置く。別名の変換はこの手掛かりで射影の sort と名目型を引き、record の欄の型はその後で本物に上書きされる。
- `projection_hint` は別名の本文を辿り、別名と record・data の型が互いを要する循環を検出する。`check_declaration_cycles` は型の参照（別名の本文、data・record の欄の型、篩の述語が読む record と構成子の data）のグラフを作り、別名を含む循環を E0431 で断る。data と record だけの相互再帰は許す。
- 反例の `type PositiveA = A{x | 0 < A.n(x)}` は `A` を前に書いても後に書いても終了 0。record の欄の篩が後の record の射影を読む形、record の欄の型が篩の別名を使う形も終了 0。循環は E0431。

### 11.9 性能の退行（classes-300）

#### 案 1: 値の文脈を読まない注釈では局所を集めない

- `src/typeck/context.rs` の `Body::annotation` で、型式が値の文脈を読む構文を含むかを `type_expr_reads_values` で調べる。`TypeExpr::Refined`、`Named` の `value_args`・`scope`、`Fn` の `uses` を含み、`Paren`・`Named` の型引数・`Fn` の引数と結果へ下りる。ループと `Vec` の積み重ねで書いた。
- 含まない注釈では局所を集めず、空の `ValueContext` を `Some` で渡す。`None` は篩の型を作る関数が断るので `Some` を保つ。

#### 案 2: 文脈が要る場合の二乗の費用

- `itu_sort_width` は型の頭だけを見るので、局所ごとの全体の zonk を `Solver::head_type`（頭だけの解決）に替え、篩の基を頭だけ辿る `itu_sort_width_head` を使う。
- `ValueContext::from_outer` を足し、外側から内側の順の束縛から内側を先頭にした列を一度に作る。`Body::annotation` の局所の収集はこれを使い、`with_local_binding` を消した。`with_binding` も `insert(0)` をやめ、先頭に積んでから既存の列を延ばす形にした。
- 局所の `BodyBindingMap` は番号の昇順で辿れるので、`sort_by_key` を外した。

#### 値の文脈の読み手

- `src/typeck/decls.rs` の `refined_type`（`TermContext` を作り、述語の変数・射影・名目型・構成子の data・整数幅を引く。所見 2 で足した `nominal`・`constructor_data`・`receiver_ok` を含む）。
- 同 `alias_value_images`（別名の値引数の項）。
- 同 `uses_with_values`・`declared_uses`（`uses` の範囲と失敗の型）。
- 同 `named`（`value_args`・`scope` と、型引数・別名への値の文脈の受け渡し）と `function_type`（引数・結果・`uses` への受け渡し）。`ty_with_values`・`ty_inner` はこの三つへ渡す経路である。
- `ValueContext` 自身の `term_var`・`type_of`・`width`・`bound`・`local` が、束縛の型・sort・幅を読む。

### 11.10 反例の結果

| 所見 | 形 | 処置の前 | 処置の後 |
|---|---|---|---|
| 5 | `both(p: e, x: _)` を `function(x: Scope.PathIn[R]) -> Scope.PathIn[R]` へ束縛 | E0401（終了 2） | 終了 0 |
| 5 | `both(p: e, x: e)` の結果を `Scope.PathIn[R]` へ流す | E0401 | E0401 |
| 5 | 部分適用の結果 `f` に `Scope.PathIn["/etc/**"]` を渡す | E0401 | E0401 |
| 6 | `invoke[range R](f: function() -> Unit uses File.Read[R])` に `uses File.Read["/data/**"]` の `read` を渡す | 終了 3（内部） | 終了 0 |
| 6 | 同じ範囲パラメータに二つの候補（`/a/**` と `/b/**`） | 候補が一つに決まらない | E0519（内部停止なし） |
| 6 | `range R: host` の `File.Read[R]` に path の範囲 | 種類が合わない | E0519（内部停止なし） |
| 7 | `defer` が `uses File.Read[R]` のラムダを返す | E0519 | 終了 0 |
| 7 | ラムダが `uses` を宣言せずに同じ読み取りをする | 外側の効果で検査 | E0401 と E0519 |
| 7 | ラムダが `uses File.Read["/tmp/**"]` を宣言する | 外側の効果で検査 | E0519 |
| 8 | `caller` の本体の `size(p: p)` の開いた `TopFn` 列（コード生成） | 終了 0（読み飛ばし） | 処理系の不具合 |
| 8 | 同じ列（参照インタプリタ、`main` から閉じた範囲で `caller` を呼ぶ） | `Finished(Ok)` | 処理系の不具合 |
| 8 | 閉じた範囲だけの `size(p: p)` の呼び出し | 終了 0 | 終了 0 |
| 9 | `id` の参照の列を `[var(0)]` に変異 | 誤り 0 件 | 誤り 1 件以上 |
| 10 | `uses Failure.Fail[Integer{v | 0 < v}]` の定義 | コア IR の誤り 1 件 | 誤り 0 件 |
| 10 | 欄 `values: List[Integer{v | 0 < v}]` の record | コア IR の誤り 4 件 | 誤り 0 件 |
| 11 | `A` を別名の前に書いた `type PositiveA = A{x | 0 < A.n(x)}` | E0469（終了 2） | 終了 0 |
| 11 | `A` を別名の後に書いた同じ形 | 内部停止（レビュー） | 終了 0 |
| 11 | record の欄の篩が後の record の射影を読む形 | 内部停止（レビュー） | 終了 0 |
| 11 | record の欄の型が篩の別名を使う形 | 失敗 | 終了 0 |
| 11 | 別名と record が互いを要する循環 | 未検出 | E0431 |

### 11.11 足したテストと作成時の関門

- `typeck::tests::refinement::partial_application_keeps_the_callers_range_in_type_arguments`
- `typeck::tests::refinement::function_type_latent_effects_determine_ranges`
- `typeck::tests::refinement::lambda_open_effects_use_the_innermost_declared_effect`
- `typeck::tests::refinement::record_projection_refinements_resolve_in_declaration_order`
- `ir::desugar::tests::range_arguments_are_checked_without_a_range_signature`
- `ir::desugar::tests::refinement_erasure_covers_effects_projection_functions_and_adt_fields`
- `bytecode::codegen::tests::open_topfn_range_from_body_reaches_codegen`
- `refinterp::tests::open_topfn_range_stops_the_reference_interpreter`
- `refinterp::tests::closed_range_call_still_runs_in_the_reference_interpreter`

#### 作成時の関門

| テスト | 守る契約 | 現実的な退行 | 既存のテストが捕まえない理由 | 差し込み口 |
|---|---|---|---|---|
| 部分適用 | 呼出し元の型引数の中の範囲変数を、呼出し先の範囲で読み替えない | 範囲を型引数の代入後に当てる | 部分適用の型引数に範囲変数を置く反例が無かった | なし（`check_files`） |
| 関数型の効果 | 関数型の潜在エフェクトから範囲を決め、曖昧・種類違いを E0519 にする | 効果を読まずに内部停止する、最初の候補で進む | 効果だけに範囲が現れる関数型の引数の反例が無かった | なし（`check_files`） |
| ラムダの効果 | 最も内側のラムダの宣言した潜在エフェクトと比べる。検査は外さない | 外側の定義の効果で検査する、または検査を消す | ラムダを返す形の反例が無かった | なし（`check_files`） |
| 射影の順 | 別名と record の宣言の順に依存せず、射影の篩を変換する。循環は E0431 | 別名を record の後へ移すだけ、循環を受理する | 別名と record の相互参照の反例が無かった | なし（`check_files`） |
| IR の範囲引数 | 署名の無い関数への範囲引数を長さと文脈で断る | 署名が無いと列を見ない | 署名の無い関数の変異入力が無かった | なし（`check_program`） |
| IR の篩 | 脱糖の出力の全ての型から篩を消す | ADT の欄・定義の効果・射影の関数に残す | 型を全て走査する補助が無かった | なし（`compile` と `check_program`） |
| `TopFn` のコード生成 | 開いた列を処理系の不具合で止める | `ranges` を読まない | 組み込みの開いた列のテストしか無かった | なし（`codegen`） |
| 参照インタプリタ | 開いた `TopFn` の列で処理系の不具合、閉じた列は実行 | `ranges` を読まない | 参照インタプリタの `TopFn` のテストが無かった | なし（`refinterp::run`） |

### 11.12 変わった既存の期待

| 試験 | 旧 | 新 | 理由 |
|---|---|---|---|
| `typeck::tests::refinement::caller_range_function_value_call_is_accepted` のローカルのラムダ | `uses` を書かないラムダ | `uses File.Read[R]` を書く | 所見 7 により、ラムダの中の開いた組み込みは外側の関数の効果ではなくそのラムダの宣言した潜在エフェクトと比べる。受理の形を保ち、宣言の無い形は新しい試験で断る |

ゴールデン・仕様の例・統合テストの期待は変えていない。

### 11.13 途中の検査

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了 0 |
| 足したテストの `--exact`（9 件） | 各 `1 passed` |
| `cargo test -p benitoite --lib` | 1535 passed, 0 failed, 22 ignored（85.83s） |
| `--test golden` | 2 passed（60.34s） |
| `--test spec_examples` | 7 passed（3.67s） |
| `--test desugar_export` | 53 passed, 1 ignored（13.04s） |
| `--test coverage_export` | 3 passed, 1 ignored（1.11s） |
| `--test verify` | 3 passed（72.94s） |
| `--test declarations` | 33 passed, 1 ignored（20.01s） |
| `--test scoped_calls` | 34 passed（2.97s） |
| `--test scope_annotations` | 18 passed（2.77s） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0 |
| `cargo fmt --all -- --check` | 差なし |
| 追加行の禁止形 grep | 一致 0 |
| `sweep/run.sh <repo>/target/debug/benitoite` | misses=0 |

### 11.14 申し送り

- 所見 5 の修正で、範囲の候補は宣言のスキームの引数の型から集めるようにした。型引数の中の範囲変数は、呼出し先の範囲の候補にならない。`src/typeck/` の他の具体化（`scoped_calls` の `instantiate_open`・`RangeSignature::instantiate`、`effects/handle.rs`）は宣言のスキームに先に当てており、変更していない。
- 所見 6 の候補が全く無い場合は、従来どおり内部の誤り（終了 3）で止める。範囲が効果だけに現れ、値引数から候補が得られない形は、引き続き後段の課題である。
- 所見 7 で、`uses` を書かないラムダの中の開いた組み込みは E0519 になる。ラムダの効果を推論で決める形を受理するかは、R10b 以降の判断である。
- 所見 8 で、範囲パラメータを持つ関数の本体に開いた `TopFn` の列が残るプログラムは、閉じた範囲で呼んでもコード生成・参照インタプリタが処理系の不具合で止まる。本体は範囲パラメータごとに共有され、実行時に列を渡す表現がまだ無いためである。閉じた範囲だけを渡す呼び出しが実行できるのは、その本体に開いた列が無い場合である。実行時の列の表現は R30 までの課題として残る。
- 所見 9 の検査は、範囲の署名が無い宣言に列が渡された場合を長さの不一致として断る。署名がある場合の各添字の種類は `RangeSignature::kinds` で確かめる。
- 所見 10 の `assert_erased` は、脱糖の出力の型を走査する。式・局所・表の全てを見るが、`ConstValue` の中の型は持たない。
- 所見 11 の循環の検出は、型の参照と篩の述語が読む record・構成子の data のグラフによる。別名を経由しない record と data の相互再帰は許す。述語の中の measure の依存はグラフに含めていない。
- 性能の測り直しは取りまとめが行う。案 1・案 2 の変更で受理と診断が変わらないことは、lib 全件と上の統合テストで確かめた。

## 12. 作業末の検査（取りまとめ）

- 基準: `d45496400db21773da4f023bef74f74e64711f4b`（R10a 段末の Opus の処置の取り込み）。その1・その2・その1 の追加・その3 と文書の処置の未コミットの状態で実行した。
- コマンド: `scripts/check.sh --level work --base d45496400db21773da4f023bef74f74e64711f4b --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack --test golden --test spec_examples --test desugar_export --test coverage_export --test verify --test declarations --test scoped_calls --test scope_annotations`（先に `--dry-run` で選択を確かめた）。
- 結果: 終了 0。外側の時間 378.95 秒、最大常駐 5,018,304,512 バイト。テストの通過 1,698 件・失敗 0、release_stack 10 件。記録は 169,096 バイト、SHA-256 `5cb4f8d565b821dc1c1911516ff29508bda0be10bf5de3a40951da21e3fb03c0`。
- 反例: 取りまとめが `sweep/run.sh` を走らせ、外れ 0 件を確かめた。レビューの所見 6・7・8・11 の例（正しい形と断る形）も走らせ、期待どおりだった。所見 1 の処置の後に、篩を持つ関数を篩の無い関数型の位置へ渡す形（引数・束縛・リスト・ラムダ・generic・注釈なしの束縛の 6 件）も試し、全て断られた。
- 計画からのずれ: その1 の追加は、一回目の担当が未完で止まり、続きも進まなかったので、新しい担当へ依頼し直した（第9節の注記）。その3 も新しい担当へ依頼した。

## 13. その4（型検査の性能）

### 13.1 基準と範囲

- 基準はブランチ `m014/r10a-stage-fix` の HEAD `a7fccee47` で、その上の未コミットの変更として行った。触ったのは `crates/benitoite/src/typeck/solve.rs`、`crates/benitoite/src/typeck/solve/provenance.rs`、`crates/benitoite/src/typeck/context.rs` とこの記録だけである。
- 受理と診断、篩の義務を積む範囲は変えていない。計数器、環境変数による切り替え、測定用の出力は本番のコードに残していない。振る舞いの確認のための計数は、作業木の写しを一時ディレクトリに置いて行った。
- git の操作（commit・checkout・stash・reset など）はしていない。

### 13.2 案ごとの変更

#### 案 A: 由来の連結成分の経路を縮める

- `Provenance::connect`（`solve/provenance.rs`）で、`a` と `b` の根をそれぞれ一度だけ求め、大きさで親を選ぶ規則は変えずに、`a`・`b` から根までの節を根へ直接つなぎ直す `compress` を呼ぶ。同じ成分のときも経路を縮める。根の選択が同じなので、以後の `root` の答えと、根に要約した `size`・`confirmed`・`declaration` は変わらない。
- `root` が `BTreeMap` を何度も引き直し、経路を縮めないことが一回ごとの費用の中心だった。経路を縮めれば、同じ根を引く回数が減る。

#### 親を読む箇所の確かめ

- `OriginComponent.parent` を読む箇所は、変更の前は `Provenance::root`（根を求めるループ）と `Provenance::connect`（根を求めた後の二回の `component` 呼びと、根の付け替え）だけであった。変更の後は `root` と、`connect` が呼ぶ `compress`（辿った経路を根へつなぎ直すループ）だけである。`compress` は `connect` の仕事の一部であり、親を読む第三の算法ではない。
- 親を書く箇所は `connect`・`compress` と、根を求めてから書く `component` だけである。`origin_confirmed`・`origin_declaration`・`origin_neighbors`・`scope_annotation` は `root` を通してから `components` を引くので、途中の節の古い `size`・`confirmed`・`declaration` を読まない。
- 型変数の親 `Var.parent` は `Solver::root` が読み、`Solver::bind` が書く。契約の親 `ContractState.parent` は `contract_root` が読み、`equal_contracts` が書く。どちらも別の union-find であり、今回の変更の対象ではない。`bind` は型変数の根を求めてから `Provenance::connect` を呼ぶため、型変数の側の親の選び方も変わらない。

#### 案 B: 由来の外形を参照のまま辿る

- `Solver::origin_shape`（`solve/provenance.rs`）で、型を最初に複製するのをやめ、`&ITy` のまま `shapes` と変数の束縛を辿り、止まった型を最後に一度だけ複製する。
- 辿った変数の記録は、固定の配列 `[u32; 8]` に置き、八個を超えたときだけ `Vec` へ移す `ShapeLinks` を足した。連鎖は通常数節で終わるので、確保を避けられる。循環した束縛でも止まるように、記録は超えた後も続ける。
- `shapes` を優先し、無ければ変数の束縛を辿る順序、見た変数で止まる条件、止まった型を返す結果は元と同じである。

#### 案 C: 同じ組をもう一度記録しない

- `Solver::solve_pair`（`solve.rs`）の `Constraint::Base` の、`from` を zonk した結果が `Refined` でない腕で、`equal_base`（元の `equal`）の後に続けて呼ぶ `record_provenance(&to, &from, &reason)` を、次の条件が全て成り立つときだけ省く。
  - 基の型 `other` が元の `from` と等しい。
  - `other` が型変数も誤りの型も含まない。
  - `to` が誤りの型を含まない。
- `equal_base` は `to` と `other`（= `from`）の組をすでに記録している。`other` がそれ自身で確定していて、`to` にも誤りが無ければ、`equal` は必ず記録を行い、続く `record_provenance(&to, &from)` は同じ組を二度目に記録するだけになる。変数どうしの組ができないので辺も増えず、`shapes` も同じ値で埋まる。`to` の誤りの確認を条件に残したのは、`equal` が記録を行わない場合に省いて由来を落とさないためである。
- この節のコードのコメントにも、同じ理由を書いた。

#### 案 D: 基の型の zonk を重ねない

- `equal_with_outer` から、両側を zonk した後の単一化を `equal_after_zonk` として分けた。`equal_with_outer` の手順と、再帰の入口で子を zonk する順序は変えていない。
- `equal_zonked_right` を足した。右側が zonk 済みと分かっているとき、左側だけを `zonk_checked` し、`equal_after_zonk` を通す。由来の記録の可否は、元の型を `contains_error` で展開し直して確かめる。右側の展開を省くのは重なった展開を避けるためであり、確かめる条件は変えない。
- `equal_base` を足し、`Constraint::Base` を解く三箇所（`solve_pair` と、保留の列を解く二箇所）で `equal` の代わりに使う。`from` の zonk は一箇所だけで行い、その結果から作った基の型をそのまま渡す。
- `to` が束縛の無い新しい型変数（根であり、由来の外形も束縛も診断も無い）で、基の型が型変数も誤りも含まないときは、`equal` の中の zonk と誤りの走査を重ねず、`bind` と `record_provenance` だけを行う近道を入れた。`equal` でこの組が通る道は `bind` と同じであり、記録する組も `to` と基の型で同じである。条件が成り立たないときは `equal_zonked_right` を通す。
- zonk は冪等であり、`from` の zonk の結果を渡しても、元の `equal` が中で zonk し直した結果と同じになる。この前提は、下の 1049 個の入力の一致で確かめた。

#### 案 E: 篩の有無だけを束縛の走査で答える

- `Solver::has_refinement_reachable` と `follow_type_links`（`solve.rs`）を足した。`zonk(t).has_refinement()` の答えを、型を組み立てずに返す。
  - 変数の束縛は `zonk` と同じ規則（`provenance_shape`、無ければ変数の束縛、診断済みなら誤りの型）で辿る。深さと節の上限も `zonk` と同じ `TypeBudget` を使う。
  - 篩型は基を問わず真である。ただし `zonk` が基を展開する途中で上限を超えると全体が誤りの型になるので、基も走査して予算を数える。
  - 関数型は、引数と結果を束縛の先まで見る。潜在エフェクトの失敗の型は `zonk` が展開せずに保持するので、現れた形だけで `has_refinement` を当てる。その予算（`zonk` の `Count`）も同じように数える。
- `Solver::flow_pair` と `Body::finish_refine_obligations`（`context.rs`）の `zonk(..).has_refinement()` をこの関数に置き換えた。`flow_pair` は篩が無いときに型を組み立てずに元の組を返す。義務を積む範囲と、義務を選別する条件は変えていない。

### 13.3 F: higher-1-300 の `propagate_effects` の zonk

`higher-1-300` の入力を、`d45496400`（段末の処置の前）、`a7fccee47`（処置の後）、変更後の三つで `check` し、一時の計数器で数えた。計数器は作業木の写しにだけ入れ、作業木からは消した。

| 状態 | 効果制約の登録（登録呼び/実際に積んだ数） | `propagate_effects` の呼び | 巡 | 入口の `effects.len()` の和 | 巡ごとの pair の zonk の和 | 入口の `effects.len()` の最大 | 入口が 1024 以上の呼び |
|---|---:|---:|---:|---:|---:|---:|---:|
| `d45496400` | 2574 / 2248 | 299 | 400 | 6546 | 7756 | 1501 | 3 |
| `a7fccee47` | 2574 / 2248 | 300 | 401 | 8047 | 9257 | 1501 | 4 |
| 変更後 | 2574 / 2248 | 300 | 401 | 8047 | 9257 | 1501 | 4 |

- 効果の制約の数は三つとも同じである。登録の呼びが 2574、実際に積んだ数が 2248 で、重複を省く規則も同じである。
- 増えたのは、入口の `effects.len()` が 1501 の本体（`higher-1-300` の呼び出しとラムダをまとめる本体）の `propagate_effects` の呼びが三回から四回になり、巡も一回増えたことである。この本体は一回の巡で 1501 個の pair を zonk するので、和の増分 1501 がそのまま pair の zonk の増分 1501 になる。ほかの本体の制約の数と巡は変わっていない。
- 呼びが一回増えたのは、`Base` の制約の行き先が型変数のまま残ると次の巡へ保留され、`Body::solve` の外側のループが一回多く回るためである。`Failure.raise` が解決できる本体では、そのループの各回で `propagate_effects` を呼ぶ。処置の前は `Base` が無かったので、この一回が無かった。
- 変更後の数は処置の後と同じである。案 A〜E は効果の制約の数も巡の数も変えていない。この一回の巡を外す変更は、エフェクトの伝播を型の変化の後に走らせる順序を変え、診断を変えうるので入れていない。

### 13.4 受理と診断の一致

- 変更の前のビルドは、`a7fccee47` を `git archive a7fccee47 | tar -x -C <一時ディレクトリ>` で取り出し、release でビルドした。変更の後のビルドは作業木の release である。
- `crates/benitoite/testdata` と `crates/benitoite/tests` の全ての `.bnt` 1049 個について、`check --diagnostics=json <相対パス>` を二つの実行ファイルで同じ作業ディレクトリから走らせ、標準出力・標準誤差・終了状態を比べた。
- 結果は 1049 個すべて一致、食い違い 0 件であった。`.bnt` の入力は変更していない。一時ディレクトリは確認の後に消した。

### 13.5 性能

入力は `tools/bench/compare/scenarios/constraints.py` の生成と同じで、`interval_input(256, 'width', 's16')`、`interval_input(256, 'width', 's8')`、`higher(300, True)`、`classes(300)` を一時ディレクトリへ書き出した。三つの状態の release の `benitoite` で `check` を交互に 20 回ずつ測り、中央値を取った。状態の順は回ごとに巡らせ、各状態の前に 2 回の予備の実行を置いた。下は 2 回の測定のうち後の回で、前の回とも中央値の差は 0.06〜0.38 ms であった。

| 入力 | `d45496400` | `a7fccee47` | 変更後 | 変更後 − `a7fccee47` |
|---|---:|---:|---:|---:|
| interval-width-Integer16-256 | 17.54 ms | 19.52 ms | 18.66 ms | −0.86 ms（−4.4%） |
| interval-width-Integer8-256 | 17.39 ms | 19.34 ms | 18.83 ms | −0.51 ms（−2.6%） |
| higher-1-300 | 34.10 ms | 35.85 ms | 35.28 ms | −0.57 ms（−1.6%） |
| classes-300 | 49.93 ms | 43.13 ms | 42.85 ms | −0.28 ms（−0.6%） |

- 区間の幅の例の退行（`d45496400` との差）は、Integer16 で +1.98 ms から +1.12 ms、Integer8 で +1.95 ms から +1.44 ms に縮んだ。higher は +1.75 ms から +1.18 ms に縮んだ。
- classes-300 は処置の後で `d45496400` より速く、変更後もその差は保たれている。
- 正式の short は取りまとめが行う。この表は同じ計算機で交互に測った比較であり、公開候補の受け入れの記録ではない。

### 13.6 途中の検査

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了 0 |
| `cargo test -p benitoite --lib` | 1535 passed, 0 failed, 22 ignored（85.80s） |
| `--test golden` | 2 passed（59.59s） |
| `--test spec_examples` | 7 passed（3.65s） |
| `--test desugar_export` | 53 passed, 1 ignored（12.99s） |
| `--test coverage_export` | 3 passed, 1 ignored（1.09s） |
| `--test verify` | 3 passed（72.59s） |
| `--test declarations` | 33 passed, 1 ignored（19.72s） |
| `--test scoped_calls` | 34 passed（2.90s） |
| `--test scope_annotations` | 18 passed（2.76s） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0 |
| `cargo fmt --all -- --check` | 差なし |
| `git diff HEAD -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 一致 0 |
| `sweep/run.sh <repo>/target/debug/benitoite` | misses=0 |

- `scripts/check.sh --level work` は取りまとめが実行するので、実行していない。
- 新しいテストは足していない。test-audit の作成時の関門の四つの問いは、新しいテストが無いので当てはまらない。

### 13.7 申し送り

- 案 A〜E で、区間の幅の例の退行の約半分から四分の一、higher の約三分の一を戻した。残りの主な費用は、`Base` の制約そのもの（単一化と由来の記録）と、`Base` の保留による外側のループの一回分である。後者は F のとおりで、伝播の順序を変えずに外す明らかな形は見つかっていない。
- 案 D の近道は、`to` が束縛の無い変数で基の型が確定している場合だけを使う。それ以外は `equal_zonked_right` を通し、由来の記録の可否を元の型の展開で確かめる。zonk の冪等性と記録の一致は 1049 個の入力の一致で確かめたが、型の上限に近い入力の一致は個別には確かめていない。
- 案 A の経路の縮約は、同じ成分のときにも `components` の親を書き換える。根・`size`・`confirmed`・`declaration` の答えは変わらないが、内部の表現は変わる。受理と診断の一致は 1049 個の入力と上のテストで確かめた。
- 篩の義務を積む範囲は変えていない。`finish_refine_obligations` は選別の述語だけを替え、義務を作る箇所と、義務を最後まで保持する箇所はそのままである。
- 性能の残差の受け入れは取りまとめの short に委ねる。`classes-300` は処置の後で速くなっており、今回の変更でその差は縮んでいない。

### 13.8 取りまとめの直しと作業末の検査

- 取りまとめの点検で、`Solver::has_refinement_reachable` が型の予算の上限を越えたときと束縛を辿れないときに偽（篩なし）を返していた。元の `zonk(..).has_refinement()` も上限を越えると誤りの型になって偽になるので答えは同じだが、偽は篩の義務を捨てる側の答えなので、確かめられないときは真を返すように直した。上限を越える型は流れの検査（E0208）が別に断るので、受理は広げない。直した後も `sweep/run.sh` の外れは 0 件だった。
- 作業末の検査: `scripts/check.sh --level work --base a7fccee474d26abc456f14834c60c52b2c39f4ad --only fmt,lint_default,lib_default,tests_related,source_rules --test golden --test spec_examples --test desugar_export --test coverage_export --test verify --test declarations --test scoped_calls --test scope_annotations`（先に `--dry-run` で選択を確かめた）。終了 0。外側の時間 293.23 秒、最大常駐 1,863,352,320 バイト。テストの通過 1,688 件・失敗 0。記録は 162,117 バイト、SHA-256 `4b2bca3c3646b016a6d9ac37c905d6937a8545ea0d89e8428cfeaefd0891be8b`。release_stack は、この回の変更が型検査の制約の解決だけなので、同じ段の第12節の結果（終了 0）に任せた。

## 14. その5（再レビューの所見 3 の残り・15・17）

### 14.1 基準と範囲

- 基準はブランチ `m014/r10a-stage-fix5` の HEAD `e6d61133f` である。取りまとめの未コミットの変更（`reviews/RV-R10a-stage.md`、`sweep/run.sh`、`sweep/expected.tsv`）は読むだけで、触っていない。
- 触ったのは `src/typeck/context.rs`・`src/typeck/decls.rs`・`src/typeck/generate.rs`・`src/typeck/tests/refinement.rs` と、組み込みの型の定数を足すための `src/types/builtin.rs`、この記録だけである。
- git の操作（commit・checkout・stash・reset など）はしていない。
- 処置の前の状態は HEAD を `git archive e6d61133f | tar -x -C <一時ディレクトリ>` で取り出してビルドした。一時ディレクトリは確認の後に消した。

### 14.2 所見 3 の残り: 本体の注釈で sort を持たない局所を観測する

- 原因は `Body::annotation` が `itu_sort_width_head(..).is_some()` で局所をふるい、sort を持たない局所を `ValueContext` に入れていなかったことである。述語がその局所を観測すると、`refine_lower` の `lower_name` が束縛の種類を `BindingKind::Local` として見つける一方で `TermNames::variable` が番号を返せず、`refinement name is not a value` の処理系の不具合（終了 3）になっていた。署名の位置（`signature_with_file` の `with_binding`）は sort の有無によらず束縛を保つので、E0469 に到達していた。
- `Body::annotation` を、値の文脈を読む注釈では全ての局所を入れる形にした。sort は `itu_sort_width_head` の頭から引き、型は `finalize` で作る。頭がまだ決まっていない型変数は sort を `None` にした。`finalize` は決まっていない型変数を `Unit` にするため、その結果から sort を引くと誤った sort になる。
- `ValueContext::from_outer` は sort を呼び出し側から受け取る形にした。束縛の位置と、sort が無いこと（`None`）とを区別して保持する。`with_binding` の署名の経路は変えていない。
- 値の文脈を読まない注釈では局所を集めない `type_expr_reads_values` の形は保った。読む注釈では局所ごとに `finalize` するが、従来も sort を持つ局所は `finalize` しており、注釈あたりの費用は局所の型の大きさの和のままで、局所の数に対する二乗にはしていない。
- 反例の `bind y: Integer{v | Shape.isCircle(f)} <- 0`（`f: function() -> Unit`）は処置の前に終了 3 だったが、処置の後は E0469 だけになった。`bind y: Integer{v | x = x} <- 0`（`x: T`）、ラムダの引数の注釈で外側の sortless な局所を観測する形、`LB[Integer{v | Shape.isCircle(x)}]` の構築器の要素型も同じである。署名に同じ述語を置く対照は、処置の前後とも E0469 である。sort を持つ局所 `n: Integer` を本体の注釈で観測する対照（`bind y: Integer{v | n < v} <- n`）は、処置の前後とも E0473 である。

### 14.3 所見 15: ラムダの結果型がそのラムダの引数を参照できない

- 原因は `generate.rs` の `lambda` が `e.ret` を引数の変換と `ctx.locals`・値の文脈への登録より先に変換していたことである。結果型が引数を読むと、`lower_name` が `refinement name is not a value` の処理系の不具合（終了 3）になっていた。
- 引数の変換と登録を先に終え、結果型の変換をその後に移した。結果型が引数を読まないラムダは変換の順序が変わるだけで、引数と結果型の対応・診断は変えていない。
- 引数の注釈と結果型の注釈の両方が誤りのときは、引数の診断が先になる。変換の順を引数→結果にしたためである。既存の入力にこの順の違いが出る形は無く、1049 個の `check` の比較で違いは 0 件であった。
- `bind f <- lambda(x: Integer) -> Integer{v | x <= v} return x end lambda` と、同じラムダを関数型の引数を持つ `hof` へ渡す形は、処置の前に終了 3 だったが、処置の後はどちらも E0473 だけになった。名前付きの関数 `function f(x: Integer) -> Integer{v | x <= v}` の戻り値の流れが E0473 になることと同じである。

### 14.4 所見 17: `sort_of_builtin` が未分類の組み込みを `Data` で埋める

- 原因は `sort_of_builtin` の `_ => Sort::Data` である。`Reference`・`Lazy`・`Task`・`TaskGroup`・`IOError`・`NetworkError`・`Regex.Pattern` などの Lean の `Ty.sort?` が `none` を返す型にも `Data` を返していた。
- `sort_of_builtin` を `Option<Sort>` にし、組み込みの型を全て腕に書いた。sort を持たない型は明示的に `None` を返す。表に無い番号は sort を主張しない。表に組み込みを足して腕への追加を忘れたときに気づけるよう、デバッグのビルドでは `debug_assert!` で止める（公開のビルドでは `None` に倒し、受理を広げない）。
- 値引数の型の sort を決める `value_parameter_sort` も同じ `sort_of_builtin` を使うようにし、同じ表を二つ持たないようにした。`value_parameter_sort` の結果は変えていない（sort を持たない組み込みは以前から `None` だった）。
- `Reference` の `=`（`x: Integer{v | r = s}`、`r`・`s` は `Reference[Integer]`）は、処置の前に E0406（`data` 同士の比較）だったが、処置の後は sort が無いことによる E0469 になった。sort を持つ組み込み（`Integer`・`String`・`List`・`Map`）の述語は処置の前後とも受理する。

#### 組み込みの型の sort

Lean の `Ty.sort?`（`formal/Benitoite/Release/Refinement/Context.lean`）と `inductive Ty`（同 `Types.lean`）に合わせた。番号は `types/builtin.rs` の `BUILTIN_TYPES` の位置である。

| 番号 | Rust の型 | Lean の `Ty` | `Ty.sort?` |
|---:|---|---|---|
| 0 | `Benitoite.Integer.Integer` | `.base .integer` | `Integer` |
| 1 | `Benitoite.Float.Float` | `.base .float` | `Float64` |
| 2 | `Benitoite.String.String` | `.base .string` | `String` |
| 3 | `Benitoite.Character.Character` | `.base .character` | `Character` |
| 4 | `Benitoite.Boolean.Boolean` | `.base .boolean` | `Boolean` |
| 5 | `Benitoite.Unit` | `.base .unit` | `Unit` |
| 6 | `Benitoite.Byte.Byte` | `.base .byte` | `Integer` |
| 7 | `Benitoite.Decimal.Decimal` | `.base .decimal` | `Decimal` |
| 8 | `Benitoite.List.List` | `.list _` | `List` |
| 9 | `Benitoite.Map.Map` | `.map _ _` | `Map` |
| 10 | `Benitoite.Set.Set` | `.set _` | `Set` |
| 11 | `Benitoite.Bytes.Bytes` | `.bytes` | `Bytes` |
| 12 | `Benitoite.Reference.Reference` | `.reference _` | `none` |
| 13 | `Benitoite.Lazy.Lazy` | `.lazy _` | `none` |
| 14 | `Benitoite.Task.Task` | 不透明型（Lean の `Ty` に無い） | `none` |
| 15 | `Benitoite.TaskGroup.TaskGroup` | 不透明型（Lean の `Ty` に無い） | `none` |
| 16 | `Benitoite.IOError.IOError` | `.opaque "IOError" _` | `none` |
| 17 | `Benitoite.NetworkError.NetworkError` | `.opaque "NetworkError" _` | `none` |
| 18 | `Benitoite.IO.File.Reader` | 不透明型（Lean のモデルに無い） | `none` |
| 19 | `Benitoite.IO.File.Writer` | 不透明型（Lean のモデルに無い） | `none` |
| 20 | `Benitoite.IO.Random.Generator` | 不透明型（Lean のモデルに無い） | `none` |
| 21 | `Benitoite.Regex.Pattern` | 不透明型（Lean のモデルに無い） | `none` |
| 22 | `Benitoite.Regex.Match` | 不透明型（Lean のモデルに無い） | `none` |
| 23 | `Benitoite.Network.Http.Listener` | 不透明型（Lean のモデルに無い） | `none` |
| 24 | `Benitoite.Network.Http.Exchange` | 不透明型（Lean のモデルに無い） | `none` |
| 25 | `Benitoite.Integer8.Integer8` | `.base .integer8` | `Integer` |
| 26 | `Benitoite.Integer16.Integer16` | `.base .integer16` | `Integer` |
| 27 | `Benitoite.Integer32.Integer32` | `.base .integer32` | `Integer` |
| 28 | `Benitoite.UnsignedInteger16.UnsignedInteger16` | `.base .unsignedInteger16` | `Integer` |
| 29 | `Benitoite.UnsignedInteger32.UnsignedInteger32` | `.base .unsignedInteger32` | `Integer` |
| 30 | `Benitoite.UnsignedInteger64.UnsignedInteger64` | `.base .unsignedInteger64` | `Integer` |
| 31 | `Benitoite.Float32.Float32` | `.base .float32` | `Float32` |
| 32 | `Benitoite.Scope.PathIn` | `.scoped _ .path _` | `Target(Path)` |
| 33 | `Benitoite.Network.Http.RequestIn` | `.scoped _ .endpoint _` | `Target(Endpoint)` |

- `Option` と `Result` は `BUILTIN_TYPES` に無く、標準ライブラリの `data` の宣言である。Rust では `TyCon::Adt` になり、`sort_of_ty` の `TyCon::Adt(_) => Some(Sort::Data)` を通る。Lean では `.data "Option" _`・`.data "Result" _` であり、`Ty.sort?` は `some .data` を返す。この二つは `Data` のままで正しい。
- 番号 18・19・20・22・23・24 には `BuiltinTypeId` の名前付きの定数が無かったので、`FILE_READER`・`FILE_WRITER`・`RANDOM_GENERATOR`・`REGEX_MATCH`・`HTTP_LISTENER`・`HTTP_EXCHANGE` を足した。番号は変えていない。

### 14.5 反例と対照の結果

| 形 | 処置の前 | 処置の後 |
|---|---|---|
| 本体の注釈で `f: function() -> Unit` を観測（`Shape.isCircle(f)`） | 終了 3（`refinement name is not a value`） | 終了 2、E0469 |
| 本体の注釈で `x: T` を観測（`x = x`） | 終了 3（`refinement name is not a value`） | 終了 2、E0469 |
| ラムダの引数の注釈で外側の sortless な局所を観測 | 終了 3（`refinement name is not a value`） | 終了 2、E0469 |
| 構築器の要素型 `LB[Integer{v | Shape.isCircle(x)}]`（`x` は関数型） | 終了 3（`refinement name is not a value`） | 終了 2、E0469 |
| 署名に同じ述語を置く対照 | 終了 2、E0469 | 終了 2、E0469 |
| 本体の注釈で sort を持つ `n: Integer` を観測（`n < v`） | 終了 2、E0473 | 終了 2、E0473 |
| ラムダの結果型が引数を読む（束縛） | 終了 3（`refinement name is not a value`） | 終了 2、E0473 |
| ラムダの結果型が引数を読む（高階の引数） | 終了 3（`refinement name is not a value`） | 終了 2、E0473 |
| `Reference[Integer]` 同士の `=`（所見 17） | 終了 2、E0406 | 終了 2、E0469 |
| `Integer`・`String`・`List`・`Map` の述語（所見 17 の対照） | 終了 0 | 終了 0 |

### 14.6 受理と診断の比較

- 処置の前のビルドは HEAD `e6d61133f` を `git archive` で一時ディレクトリへ取り出して `cargo build -p benitoite --bin benitoite` で作り、処置の後のビルドは作業木の同じ構成で作った。
- `crates/benitoite/testdata` と `crates/benitoite/tests` の全ての `.bnt` 1049 個について、`check --diagnostics=json <リポジトリの根からの相対パス>` を二つの実行ファイルで同じ作業ディレクトリから走らせ、標準出力・標準誤差・終了状態を比べた。
- 結果は 1049 個すべて一致し、違いは 0 件であった。所見 3・15・17 の形は `testdata` と `tests` の入力には無く、上の反例で別に確かめた。`.bnt` の入力は変更していない。
- `sweep/expected.tsv` と `sweep/run.sh` は変えていない。`sweep/run.sh <repo>/target/debug/benitoite` の外れは 0 件（`misses=0`）であった。

### 14.7 足したテストと作成時の関門

- `typeck::tests::refinement::refinement_predicates_reject_missing_sort_and_wrong_nominal_receiver` に、本体の注釈の 4 形（関数型の局所・型パラメータの局所・ラムダの引数の注釈・構築器の要素型）と、`Reference` 同士の `=` の行を足した。診断が E0469 であり、E0406 でも処理系の不具合でもないことを確かめる。受理の対照に `Integer`・`String`・`List`・`Map` の述語を足した。
- `typeck::tests::refinement::sweep_counterexamples_are_rejected` に、sort を持つ局所を本体の注釈で観測する形と、ラムダの結果型が引数を読む 2 形（束縛・高階の引数）の行を足した。どれも E0473 になることを確かめる。
- 新しいテスト関数は足していない。どちらのテストも表の形であり、同じ契約の行を足す形にした。

#### test-audit の作成時の関門

1. **守る契約**: sort を持たない局所を本体の注釈・ラムダの引数の注釈・構築器の要素型で観測したときに、処理系の不具合ではなく E0469 で断ること。ラムダの結果型が自分の引数を読め、義務が残る流れを E0473 で断ること。sort を持たない組み込みの型を `Data` で埋めず E0469 にし、sort を持つ組み込みの述語は受理すること。
2. **現実的な退行**: `Body::annotation` の sort による除外を戻す、ラムダの結果型の変換を引数の登録より前に戻す、`sort_of_builtin` を `Data` の既定に戻す、のいずれかで失敗する。
3. **既存のテストがその失敗を捕まえない理由**: 所見 3 は署名の位置だけを確かめており、本体の注釈・ラムダの引数・構築器の要素型の経路が無かった。ラムダの結果型が引数を読む形と、`Reference` などの sort を持たない組み込みの比較も無かった。
4. **差し込み口**: なし。`check_files` の公開の入口だけで確かめる。本番のコードにテストのための分岐や引数を足していない。

- 退行テストが処置の前に失敗することは、HEAD の一時ディレクトリへこのテストのファイルを写して実行し、二つとも `refinement name is not a value` で失敗することを確かめた。
- 変わった既存の期待は無い。1049 個の `check` の比較で受理・診断の変化が 0 件であり、`cargo test -p benitoite --lib` と下の統合テストも全て通った。`expected.tsv` は変えていない。

### 14.8 途中の検査

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了 0 |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::refinement_predicates_reject_missing_sort_and_wrong_nominal_receiver` | 1 passed |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::sweep_counterexamples_are_rejected` | 1 passed |
| `cargo test -p benitoite --lib` | 1535 passed, 0 failed, 22 ignored（89.97s） |
| `--test golden` | 2 passed（63.09s） |
| `--test spec_examples` | 7 passed（3.71s） |
| `--test desugar_export` | 53 passed, 1 ignored（13.38s） |
| `--test coverage_export` | 3 passed, 1 ignored（1.11s） |
| `--test verify` | 3 passed（73.94s） |
| `--test declarations` | 33 passed, 1 ignored（20.36s） |
| `--test scoped_calls` | 34 passed（3.06s） |
| `--test scope_annotations` | 18 passed（2.85s） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0 |
| `cargo fmt --all -- --check` | 差なし |
| `git diff HEAD -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 一致 0 |
| `sweep/run.sh <repo>/target/debug/benitoite` | misses=0 |
| 1049 個の `.bnt` の `check --diagnostics=json` の前後の比較 | 違い 0 件 |
| HEAD の写しで新しいテストの行を実行 | 2 件とも失敗（`refinement name is not a value`） |

- 診断の表（`src/diag/codes.rs`）は変えていないので、`cargo run -p benitoite --example gen_skill` は実行していない。
- `scripts/check.sh --level work` は取りまとめが実行するので、実行していない。

### 14.9 申し送り

- （取りまとめが 14.10 で置き換えた）`sort_of_builtin` の表に無い番号は、デバッグのビルドでは `debug_assert!` で止め、公開のビルドでは `None` にする。新しい組み込みを `BUILTIN_TYPES` に足したときは、`sort_of_builtin` の腕にも足す必要がある。
- Lean の `Ty` に `Task`・`TaskGroup`・`IO.File.Reader` などの名前が無い型は、表では「不透明型（Lean のモデルに無い）」とし、`Ty.sort?` の `_ => none` に合わせて `None` にした。Lean のモデルへ名前を足すかは R10b 以降の形式化の担当が決める。
- `Body::annotation` は値の文脈を読む注釈で全ての局所を `finalize` する。値の文脈を読まない注釈では局所を集めない形は保ったが、sort を持たない局所が多い注釈の費用は測っていない。性能の測り直しは取りまとめの short に委ねる。
- `sweep/expected.tsv`・`sweep/run.sh` とレビューの文書は取りまとめの未コミットの変更であり、この回では触っていない。`sweep` の外れ 0 件は、その変更を含む台本で確かめた。

### 14.10 取りまとめの直しと作業末の検査

- `sort_of_builtin` の分類に無い番号の腕は、`debug_assert!` で debug のビルドを止めていた。処理系は失敗を panic で表さないので、分類に無いこと（`builtin_sort_class` が `None`）と sort を持たないこと（`Some(None)`）を分け、`sort_of_builtin` はどちらも sort なしとして返す形に取りまとめが直した。表の全ての組み込みが分類にあることは、試験 `typeck::decls::builtin_sort_tests::every_builtin_type_has_an_explicit_sort_class` で確かめる。分類から腕を一つ外した変異（`HTTP_EXCHANGE`）で、この試験が番号 24 を挙げて失敗することを確かめてから戻した。作成時の関門: (1) 守る性質は、組み込みの型の表と sort の分類の対応。(2) 壊れる変更は、表に組み込みを足して分類に書き忘れること。(3) 他の試験では、書き忘れは篩の述語の診断の違いとしてしか現れない。(4) 実装の詳細ではなく、表と分類の対応だけを見る。
- 取りまとめが、再レビューの所見 3 の残り（三つの形）・15（二つの形）・17 の例を走らせ、全て期待どおりだった（E0469・E0473・E0469）。`sweep/run.sh` は符号まで照合して外れ 0 件。
- 作業末の検査: `scripts/check.sh --level work --base e6d61133f647208e6f583a31ccef527c10c2ca0c --only fmt,lint_default,lib_default,tests_related,source_rules --test golden --test spec_examples --test desugar_export --test coverage_export --test verify --test declarations --test scoped_calls --test scope_annotations`（先に `--dry-run` で選択を確かめた）。一回目と二回目は、取りまとめが足した試験の書式（fmt）と、試験の子のモジュールの位置と `expect()`（clippy）で失敗した。直した後の三回目は終了 0。外側の時間 319.99 秒、最大常駐 2,355,167,232 バイト。テストの通過 1,689 件・失敗 0。記録は 162,296 バイト、SHA-256 `c590694fce677084f87a04c64e03fa5f0fd618f24d060535f0573ac492052cee`。release_stack は、この回の変更が型検査だけなので、第12節の結果に任せた。
