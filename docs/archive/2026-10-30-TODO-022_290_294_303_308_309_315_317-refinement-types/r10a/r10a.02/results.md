# R10a.02 `Term`・`Pred` の `shift`・`bind`・`and`・`check_sorts`: 結果

## 基準

- B_WORK: `4813995a0792886091662ab25573d6fe0a424e59`
- 作業ディレクトリ: `<repo>`（ブランチ `m014/r10a.02`）
- 実行の場所: リポジトリの根

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/types/refine.rs` | `ValueEnv`・`SortCtx`・`SortError` と、`Term` の `shift`・`bind`・`sort`、`Pred` の `shift`・`bind`・`and`・`check_sorts` を足した。非公開の補助（`Measure::input`・`FloatWidth::sort`・`Comparison::allowed`・`ChainOp`・`ChainFrame`・連なりを下りる補助）も同じファイルに置いた。`#[cfg(test)] mod tests` にテストを足した |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a.02/results.md` | 新規。この記録 |

ほかのファイルは変えていない。signatures.md の署名（名前・引数・戻り値の型）は変えていない。

`ValueEnv` には signatures.md 第1節の冒頭「全ての型は `Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord` を導出する」に従って同じ導出を付けた（欄の形は変えていない）。`SortError` は指定の四つ（`Clone, PartialEq, Eq, Debug`）だけを導出する。

## ValueEnv と Lean の termBind の対応

### Lean の定義

- `formal/Benitoite/Release/Refinement/TermSyntax.lean` の `ObservationEnv`（`Nat → Option Term`）、`termBind?`・`termBind`・`slotBind`・`bindSlots`、`predBind`、`upValues`。
- 同ファイルの `termBind_var`: `termBind ν (.var i) = (ν i).getD (.integer 0)`。`ν i = none` のときは `.integer 0` になる。
- `termBind_*` の `@[simp]` の定理は、変数以外の構成子を変えず、`listValue`・`mapValue`・`setValue`・`dataValue` の slot は `slotBind` で `none` を `none` のまま残し、`field`・`measure`・`add`・`neg`・`scale` は部分項へ同じ置換を掛ける。

### 処理系の `ValueEnv` が表す像

`ValueEnv { images, shift_rest }` が表す像 ν は、`i < images.len()` なら `ν i = images[i]`、そうでなければ `ν i = some (.var (i - images.len() + shift_rest))` である。`bind` はこの ν で `termBind`・`predBind` をそのまま計算する。すなわち、像があればその項、明示の `None` なら `termBind_var` に合わせて `Term::Integer(0)`、範囲の外なら `Term::Var(Bound(i - images.len() + shift_rest))` を返す。

### Lean が実際に渡す ν との一致

- `formal/Benitoite/Release/Refinement/ValueShiftSyntax.lean` の `Ty.shiftV` は、`.refined a p` で `predBind (fun i => some (.var (if i < c+1 then i else i+k))) p` を掛ける。これは `ValueEnv { images = [Bound(0), …, Bound(c)], shift_rest = c+1+k }`（`c+1` 個の像）と同じ像である。
- `formal/Benitoite/Release/Refinement/Surface/Basic.lean` の `liftRef k p = predBind (fun i => some (.var (if i < 1 then i else i+k))) p` は、`ValueEnv { images = [Bound(0)], shift_rest = k+1 }` と同じ像である。`Pred::shift(k, 1)` がこの形に当たる。
- `formal/Benitoite/Release/Refinement/ValueSubst.lean` の `SubstEnv.valuesOnly σ = ⟨Ty.tvar, [], [], σ⟩` と、`formal/Benitoite/Release/Refinement/Context.lean` の `Ty.rawBind` の `.refined a p => .refined (a.rawBind θ) (predBind (upValues θ.values) p)` が、束縛を越える経路である。`upValues ν` は `0 ↦ some (.var 0)`、`i+1 ↦ (ν i).map (termBind (fun j => some (.var (j+1))))` である。ν が `ValueEnv { images, shift_rest }` の形なら、`upValues ν` は `ValueEnv { images = some (.var 0) :: images を 1 だけ移した列, shift_rest = shift_rest+1 }` の形になり、同じ形の族の中で閉じる（像の `None` は `None` のまま残る）。`Tel.param` を越えるときの `SubstEnv.up` も同じ `upValues` を使う。
- `ValueSubst.lean` の `upTerms c σ`（`i < c` なら `some (.var i)`、そうでなければ `(σ (i-c)).map (termBind (fun j => some (.var (j+c))))`）も、σ が `ValueEnv` の形なら `ValueEnv { images = [Bound(0), …, Bound(c-1)] ++ σ の像, shift_rest = c + σ.shift_rest }` の形になる。

したがって、処理系が組み立てる像（先頭の有限個の明示の像と、残りを一様に移す番号）は、Lean が `termBind`・`predBind` に渡す ν と同じ族に入り、`bind` の結果は Lean の `termBind`・`predBind` と一致する。ただし、Lean の `Capture.env`（`formal/Benitoite/Release/Refinement/Capture.lean`）は像の外の番号を `.const .unit` にする。置換の対象の型は `WF` によって像の範囲の番号しか参照しないので、その範囲を像が覆う限り、外の番号の既定の違いは結果に現れない。像の外の番号の移し方は、束縛を越える `upValues`・`upTerms` の形を表すために置く。像の外の既定が一様な移し方でない環境（`Capture.env` のような既定）は `ValueEnv` では表せないので、処理系は、参照する番号を覆う像と一様な移し方の残りを渡す。`Term::Var(TermVar::Local(..))` と `Term::Var(TermVar::ArgSlot { .. })` は Lean に対応する形が無い処理系だけの変数（signatures.md 第1節）なので、変えない。

### signatures.md の文との食い違い

signatures.md 第1節の `bind` の文「像の無い番号はそのまま残す（termBind）」は、二点で Lean の実際の振る舞いを写していない。

1. `images` の範囲の外の番号は、そのまま残るのではなく `Bound(i - images.len() + shift_rest)` へ移る（`shift_rest = images.len()` のときだけ番号が変わらない）。
2. `images` の中の明示の `None` は、その番号を残すのではなく、`termBind_var` に従って `.integer 0` になる。

実装は Lean に合わせた（1 は与えられた `ValueEnv` の意味のとおり、2 は `termBind_var` のとおり）。signatures.md は触るファイルの外なので直していない。この文書の `bind` の文書コメントには、Lean に合わせた意味を書いた。

`bind` は `Term` を返し失敗を返せないため、移した番号が `u32` に収まらない場合だけ、像の無い番号と同じ `Term::Integer(0)` にした（実際の番号は束縛の深さより十分小さく、この分岐は通らない）。`shift` は `checked_add` で `None` を返す。

## `sort` を Lean に合わせた点

Lean の `Term.Shape`（`formal/Benitoite/Release/Refinement/Context.lean`）は、`sort` が項の形だけでは決まらない場合に部分項の sort も要求する。指示の要約（`Field(r, _)` は `r.result`、`Measure(_, _)` は `Sort::Integer`）のままでは、Lean が拒む項に sort を与えてしまうので、次の点を Lean に合わせた。

- `Field(r, x)`: `x` の sort が `Data` のときだけ `r.result` を返す。そうでなければ sort を持たない（`sort` は `None`、`check_sorts` は `Mismatch { expected: Data, found }`）。
- `Measure(m, x)`: `x` の sort が `m.input()`（`StringBytes`・`StringCharacters` は `String`、`ListLength` は `List`、`BytesLength` は `Bytes`、`MapSize` は `Map`、`SetSize` は `Set`、`CharacterCode` は `Character`）のときだけ `Sort::Integer` を返す。`Measure.output` はすべての measure で `Integer` である。
- `Add`・`Neg`・`Scale`: 引数が `Integer` のときだけ `Integer` を返す。
- `TargetValue(t)`: `Sort::Target(t.kind())`。
- `Var(ArgSlot { .. })`: `SortCtx` に引く口が無いので `UnboundVar` にする（呼び出しの具体化の前に通常の変数へ置き換える前提）。
- Lean の `Term.HasSort` は `References`（変数が読めること）も要求するが、`SortCtx` は sort だけを返す。読めるかは文脈を作る側が保証し、引けない番号は `UnboundVar` にする。

`check_sorts` は Lean の `Pred.Sorted` に沿う。

- `Eq`・`Le`・`Lt` は両辺が `Integer`。
- `Compare` は、Lean の連言の順に、その `sort` に比較の種類が許されること（`Comparison.Allowed`）を先に確かめ、その後に両辺が記録した `sort` を持つことを確かめる。許されない組は `SortError::ComparisonNotAllowed { sort, op }` になる。
- `FloatClass` は幅に応じた `Float32`・`Float64`、`DecimalRepresented` は `Decimal`、`CharactersIn` は `String`。
- `Member` は `Target(kind)`。Lean と同じく、`kind` が `Path`・`Host` のときは `String` も許す。
- `ConstructorIs` は `Data`。`And`・`Or` は両方、`Not` は中身。

## 途中の検査

### `cargo build -p benitoite --all-targets`

- 1 回目: 終了状態 1。テストの補助 `chain_leaves` の `match` が `Pred::Not` を網羅していなかった（`error[E0004]`）。
- 修正: `chain_leaves` の葉の並びに `Pred::Not(..)` を足した。
- 2 回目: 終了状態 0。出力の末尾は `Finished dev profile [unoptimized + debuginfo] target(s) in 53.41s`。外側の時間は約 53 秒。
- 文書コメントだけを直した後の再実行: 終了状態 0、`... in 15.10s`。取りまとめの点検の処置の後の最終の再実行: 終了状態 0、`... in 14.93s`。

### 完了条件の三つのテストと足したテスト（`--exact`）

`cargo test -p benitoite --lib -- --exact types::refine::tests::shift_then_bind_matches_lean_predbind_examples`

- 終了状態: 0
- 出力の写し:

```text
running 1 test
test types::refine::tests::shift_then_bind_matches_lean_predbind_examples ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1421 filtered out; finished in 0.00s
```

`cargo test -p benitoite --lib -- --exact types::refine::tests::check_sorts_rejects_measure_on_integer`

- 終了状態: 0
- 出力の写し:

```text
running 1 test
test types::refine::tests::check_sorts_rejects_measure_on_integer ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1421 filtered out; finished in 0.00s
```

`cargo test -p benitoite --lib -- --exact types::refine::tests::check_sorts_follows_lean_comparison_allowed`

- 終了状態: 0
- 出力の写し:

```text
running 1 test
test types::refine::tests::check_sorts_follows_lean_comparison_allowed ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1421 filtered out; finished in 0.00s
```

`cargo test -p benitoite --lib -- --exact types::refine::tests::long_conjunction_is_walked_without_recursion`

- 終了状態: 0
- 出力の写し:

```text
running 1 test
test types::refine::tests::long_conjunction_is_walked_without_recursion ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1421 filtered out; finished in 0.39s
```

- 外側の時間: 最終の確認は約 0.52 秒（`time` で測った。テストの実行時間は 0.39〜0.40 秒）。

### `cargo test -p benitoite --lib --features gc-stress -- --exact types::refine::tests::long_conjunction_is_walked_without_recursion`

- 終了状態: 0
- 出力の写し:

```text
running 1 test
test types::refine::tests::long_conjunction_is_walked_without_recursion ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1421 filtered out; finished in 0.01s
```

- 大きさ: 既定は `100_000` 個、`cfg!(feature = "gc-stress")` の構成では `1_000` 個（1/100）。
- 外側の時間: 初回は `gc-stress` の構成のビルドを含めて約 37 秒、最終の確認はビルド済みで 1 秒未満。

### R10a.01 の二つのテスト

`cargo test -p benitoite --lib -- --exact types::refine::tests::binder_names_do_not_affect_equality`

- 終了状態: 0
- 出力の写し:

```text
running 1 test
test types::refine::tests::binder_names_do_not_affect_equality ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1421 filtered out; finished in 0.00s
```

`cargo test -p benitoite --lib -- --exact types::refine::tests::integer_constants_cover_all_widths`

- 終了状態: 0
- 出力の写し:

```text
running 1 test
test types::refine::tests::integer_constants_cover_all_widths ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1421 filtered out; finished in 0.00s
```

上のテストと R10a.01 の二つ、`gc-stress` の長い連なり、clippy、fmt は、取りまとめの点検の処置の後の最終の状態でもう一度実行し、すべて終了状態 0 だった。

### 参考: 同じモジュールの全テスト

`cargo test -p benitoite --lib types::refine::tests`（終了状態 0、`running 7 tests`、`test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1415 filtered out`）。

### `cargo clippy -p benitoite --lib --tests -- -D warnings`

- 1 回目: 終了状態 1。新しい連なりの下降を `loop` と `match` で書いたため、`clippy::while_let_loop` が 4 箇所で出た。
- 修正: 4 箇所を `while let Some((left, right)) = chain_children(cursor, op)` に直した。
- 2 回目: 終了状態 0。出力の末尾は `Finished dev profile [unoptimized + debuginfo] target(s) in 11.69s`。同じ状態の最終の確認は `... in 0.13s`（キャッシュ）。

### `cargo fmt -p benitoite -- --check`

- 終了状態: 0（差分なし）。作業の途中で `cargo fmt -p benitoite` を一度実行した。

### `unwrap`・`expect`・`as` の検査

`git diff 4813995a0792886091662ab25573d6fe0a424e59 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'`

- 出力: なし
- 終了状態: 1（一致 0 件のため）。テストのモジュールの中にも該当は無い。`usize` との変換は `usize::try_from`、`u32` との変換は `u32::try_from`・`checked_add`・`checked_sub`・`saturating_*` を使った。

## 表の形のテストの行の一覧

`types::refine::tests::shift_then_bind_matches_lean_predbind_examples` の行。環境は `ValueEnv { images: [Some(Integer(10)), None], shift_rest: 1 }` である（`Bound(0) → 10`、`Bound(1) → Integer(0)`、`Bound(2) → Bound(1)`、`Bound(5) → Bound(4)`）。

### `termBind_*` に当たる行

| Lean の定理 | 入力 | 期待 |
|---|---|---|
| `termBind_var`（像あり） | `Var(Bound(0))` | `Integer(10)` |
| `termBind_var`（明示の `None`） | `Var(Bound(1))` | `Integer(0)` |
| `termBind_var`（範囲の外） | `Var(Bound(2))` | `Var(Bound(1))` |
| `termBind_var`（範囲の外） | `Var(Bound(5))` | `Var(Bound(4))` |
| （Lean に対応なし） | `Var(Local(31))` | `Var(Local(31))` |
| （Lean に対応なし） | `Var(ArgSlot { call: 41, index: 3 })` | 同じ |
| `termBind_integer` | `Integer(-3)` | 同じ |
| `termBind_character` | `Character('あ')` | 同じ |
| `termBind_float64` | `Float64(0x7ff8_0000_0000_0000)` | 同じ |
| `termBind_float32` | `Float32(0x7fc0_0000)` | 同じ |
| `termBind_decimal` | `Decimal { coefficient: 125, scale: 2 }` | 同じ |
| `termBind_boolean` | `Boolean(true)` | 同じ |
| `termBind_unitValue` | `Unit` | 同じ |
| `termBind_string` | `String("text")` | 同じ |
| `termBind_listValue` | `ListValue([Some(Bound(0)), None, Some(Bound(1))])` | `ListValue([Some(10), None, Some(0)])` |
| `termBind_bytesValue` | `BytesValue([1, 2, 3])` | 同じ |
| `termBind_mapValue` | `MapValue { keys: [Some(Bound(0))], values: [None, Some(Bound(2))] }` | `MapValue { keys: [Some(10)], values: [None, Some(Bound(1))] }` |
| `termBind_setValue` | `SetValue([None, Some(Bound(1))])` | `SetValue([None, Some(0)])` |
| `termBind_dataValue` | `DataValue { constructor: 51, fields: [Some(Bound(0)), None] }` | `DataValue { constructor: 51, fields: [Some(10), None] }` |
| `termBind_targetValue` | `TargetValue(Scope.Path("/tmp"))` | 同じ |
| `termBind_field` | `Field(f, Bound(0))` | `Field(f, 10)` |
| `termBind_measure` | `Measure(ListLength, Bound(0))` | `Measure(ListLength, 10)` |
| `termBind_add` | `Add(Bound(0), Bound(2))` | `Add(10, Bound(1))` |
| `termBind_neg` | `Neg(Bound(5))` | `Neg(Bound(4))` |
| `termBind_scale` | `Scale(7, Bound(0))` | `Scale(7, 10)` |

### `predBind` に当たる行

| 述語 | 入力 | 期待 |
|---|---|---|
| `truth` | `True` | `True` |
| `falsity` | `False` | `False` |
| `eq` | `Eq(Bound(0), Bound(2))` | `Eq(10, Bound(1))` |
| `le` | `Le(Bound(2), Bound(5))` | `Le(Bound(1), Bound(4))` |
| `lt` | `Lt(Bound(0), Bound(1))` | `Lt(10, 0)` |
| `compare` | `Compare { sort: Float64, op: Lt, left: Bound(0), right: Bound(2) }` | 左右だけ `10`・`Bound(1)` |
| `floatClass` | `FloatClass { width: Binary64, class: Finite, value: Bound(0) }` | 値だけ `10` |
| `decimalRepresented` | `DecimalRepresented(Bound(0))` | `DecimalRepresented(10)` |
| `charactersIn` | `CharactersIn { text: Bound(2), lo: 'a', hi: 'z' }` | 文字列だけ `Bound(1)` |
| `member` | `Member { kind: Path, value: Bound(0), range: Top }` | 値だけ `10` |
| `constructorIs` | `ConstructorIs { value: Bound(0), constructor: 51 }` | 値だけ `10` |
| `and` | `And(Eq(Bound(0), Bound(1)), Eq(Bound(2), Bound(5)))` | `And(Eq(10, 0), Eq(Bound(1), Bound(4)))` |
| `or` | `Or(Eq(Bound(0), Bound(2)), True)` | `Or(Eq(10, Bound(1)), True)` |
| `not` | `Not(Eq(Bound(0), Bound(1)))` | `Not(Eq(10, 0))` |

### `shift`・`shift` の後の `bind`・`and` の行

| 内容 | 入力 | 期待 |
|---|---|---|
| `shift` の cutoff 未満は残す | `Eq(Bound(0), Bound(2)).shift(3, 1)` | `Eq(Bound(0), Bound(5))` |
| `shift` は部分項へ掛かる | `Add(Bound(0), Bound(2)).shift(3, 1)` | `Add(Bound(0), Bound(5))` |
| `shift` は `Local` を変えない | `Var(Local(31)).shift(3, 0)` | 同じ |
| `shift` は slot の `None` を残す | `ListValue([Some(Bound(0)), None]).shift(1, 0)` | `ListValue([Some(Bound(1)), None])` |
| `shift` の `u32` の上限 | `Var(Bound(u32::MAX)).shift(1, 0)` | `None` |
| `shift` の `u32` の上限（述語） | `Eq(Bound(u32::MAX), Integer(0)).shift(1, 0)` | `None` |
| `shift` の後に `bind`（合成） | `Eq(Bound(0), Bound(2)).shift(2, 0)`、環境 `images: [1, 2, 3]`・`shift_rest: 0` | `Eq(Integer(3), Var(Bound(1)))` |
| `liftRef` に当たる形 | `Eq(Bound(0), Bound(1)).shift(3, 1)`、環境 `images: [Bound(0), Integer(9)]`・`shift_rest: 1` | `Eq(Bound(0), Var(Bound(3)))` |
| `and`（左が `True`） | `Pred::and(True, p)` | `p` |
| `and`（右が `True`） | `Pred::and(p, True)` | `p` |
| `and`（どちらでもない） | `Pred::and(p, False)` | `And(p, False)` |

`and` の行は `types::refine::tests::conjunction_drops_true` に置いた。他の行は `shift_then_bind_matches_lean_predbind_examples` に置いた。長い連なりのテストの行（10 万個の `Eq` の左に伸びる形と右に伸びる形、`shift`・`bind`・`check_sorts`、葉の順と段の数の確認）は `long_conjunction_is_walked_without_recursion` に置いた。

## test-audit の作成時の関門

問いは `detail.md` 4.0 の文をそのまま写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。完了条件のテストの名前は、表の形のテストの一つの関数の名前でもよい（その場合、行の一覧を results.md に書く）。

### `types::refine::tests::shift_then_bind_matches_lean_predbind_examples`

1. `Term::bind` が Lean の `termBind`（`termBind_*` の `@[simp]` の定理）と同じく、像・明示の `None`・範囲の外の番号・slot の `None`・各部分項を扱うこと、`Pred::bind` が `predBind` のすべての構成子を保つこと、`shift` が `cutoff` の上下と `u32` の上限を扱うこと、`shift` の後に `bind` を続けた結果が Lean の `predBind` の合成と同じになることを守る。観察するのは公開の `shift`・`bind` の戻り値だけである。
2. 像の参照を `images.get` から添字や `unsafe` に変える、`None` を `Integer(0)` ではなく残す、範囲の外の番号の移し方を変える、slot の `None` を `Integer(0)` にする、部分項への再帰を落とす、`shift` の `checked_add` を外す、`Pred` の構成子の一つで項を移し忘れる、といった退行で失敗する。Lean の定理と行が一対一なので、どの構成子が壊れたかも行で分かる。
3. `types::refine` は新しいモジュールで、`bind`・`shift` を使う本番の型もテストもまだ無い。契約の持ち主の境界は新しい公開の関数そのものなので、同じモジュールに主となる表の形のテストを一つ置いた。`Pred::bind` の構成子ごとの行を別のテストに分けず、この表にまとめた。
4. 要さない。公開の関数と構成子、`std` の `Arc` だけを使い、テストのためだけの公開・フラグ・ラッパー・引数を足していない。表の形のテストなので、行の一覧を上の節に書いた。

### `types::refine::tests::check_sorts_rejects_measure_on_integer`

1. `Term::sort` と `Pred::check_sorts` が、measure の引数の sort を Lean の `Term.Shape`（`Measure.input`）どおりに確かめ、`ListLength` を `Integer` の項に掛けた述語を `SortError::Mismatch { expected: List, found: Integer }` で拒み、`List` の項なら通すことを守る。あわせて、文脈に無い変数が `UnboundVar` になることを守る。
2. measure の引数の sort の検査を落とす、`Measure.input` の対応を書き違える、`sort_checked` の誤りを `NoSort` に潰す、`UnboundVar` を `NoSort` にする、といった退行で失敗する。
3. `types::refine` は新しいモジュールで、`check_sorts` を使う本番の型検査もテストもまだ無い。契約の持ち主の境界は `Term::sort`・`Pred::check_sorts` そのものなので、同じモジュールに主となるテストを一つ置いた。
4. 要さない。`SortCtx` のテスト用の実装と公開の構成子だけを使い、本番にテスト用の差し込み口を足していない。表の形のテストではない。

### `types::refine::tests::check_sorts_follows_lean_comparison_allowed`

1. `Pred::check_sorts` の `Compare` が、Lean の `Comparison.Allowed` の全ての場合（文字・十進・浮動小数点数は 6 種類すべて、真偽値・文字列・単位は `Eq`・`Ne` だけ、整数・`List`・`Bytes`・`Map`・`Set`・`Data`・`Target` はどれも許さない）を Lean と同じ結果で判定し、許されない組を `SortError::ComparisonNotAllowed` で返すことを守る。あわせて、Lean の連言の順（比較の種類が先、両辺の sort が後）を守る。
2. `Comparison::allowed` の sort ごとの場合分けを書き違える（`Integer` を許す、`Boolean` の順序比較を許す、など）、`check_sorts` の `Compare` で `ComparisonNotAllowed` を返さない、両辺の sort の検査を先に行う、といった退行で失敗する。全ての場合を走査するので、どの sort と比較の組が壊れたかも分かる。
3. `types::refine` は新しいモジュールで、`check_sorts` を使う本番の型検査もテストもまだ無い。`Comparison.Allowed` の契約の持ち主は `Pred::check_sorts` の `Compare` の場合なので、同じモジュールに主となるテストを一つ置いた。既存の `check_sorts_rejects_measure_on_integer` は measure の引数の契約を持つので、`Compare` の行をそこへ混ぜず、独立した表の形のテストにした。
4. 要さない。公開の構成子と `SortCtx` のテスト用の実装だけを使い、本番にテスト用の差し込み口を足していない。表の形のテストなので、上の節に場合の分け方を書いた。

### `types::refine::tests::long_conjunction_is_walked_without_recursion`

1. `Pred` の `And` の同じ演算子の連なりを `shift`・`bind`・`check_sorts` が再帰で下りず、10 万個（`gc-stress` では 1,000 個）でもスタックを溢れさせずに終わり、葉の順と連なりの形（左に伸びる形と右に伸びる形）を保つことを守る。`bind` の結果は葉の左辺が像になり、`shift` の結果は番号が 1 だけ増え、`check_sorts` は整数の変数の連なりを通す。
2. 連なりを再帰で下りる実装に戻す、左または右の子だけを辿る、組み直しで形や葉の順を変える、葉の変換を一部だけ掛ける、といった退行で失敗する（再帰に戻すとスタックの溢れで失敗する）。
3. `Pred` を使う本番の型もテストもまだ無く、長い連なりを下りる契約を持つテストは無い。契約の持ち主の境界は `Pred::shift`・`bind`・`check_sorts` そのものなので、同じモジュールに主となるテストを一つ置いた。左に伸びる形と右に伸びる形は同じ契約の行として一つの関数にまとめた。
4. 要さない。公開の構成子だけを使い、本番にテスト用の差し込み口を足していない。テストの中では、`Box` の入れ子を再帰で落とすとスタックが溢れるため、連なりをループでほどく補助（`dismantle`）を使う。本番の `Pred` に `Drop` は足していない。

### `types::refine::tests::conjunction_drops_true`

1. `Pred::and` が片方の `True` を消し、どちらでもないときだけ `And` を作る契約を守る。この関数は `Ty::refined` の正規形（`Pred::True` を消す連言）から使う。
2. `True` を消さずに `And(True, p)` を作る、左右の `True` の片方だけを消す、どちらでもないときも `True` を返す、といった退行で失敗する。
3. `types::refine` は新しいモジュールで、`Pred::and` を使う本番の型（`Ty::refined`）もそのテストもまだ無い。この単位の三つの完了条件のテストは `and` を呼ばないので、独立した契約として一つ置いた。
4. 要さない。公開の構成子だけを使い、本番に差し込み口を足していない。表の形のテストではない。

## 計画からのずれと申し送り

- 計画からのずれ: 完了条件の三つに加えて `types::refine::tests::conjunction_drops_true` を足した。`Pred::and` の `True` を消す契約が、この単位の三つのテストのどれからも呼ばれないためである（detail.md の完了条件のテスト名は変えていない）。
- 計画からのずれ: `ValueEnv` に signatures.md 第1節の冒頭の導出（`Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord`）を付けた。署名の欄・型は変えていない。
- 計画からのずれ: `sort` の要約（`Field` は `r.result`、`Measure` は `Sort::Integer`）を、Lean の `Term.Shape` に合わせて受け手・引数の sort も確かめる形にした。`check_sorts` の `Member` は Lean と同じく `Path`・`Host` の `String` も許す。
- 計画からのずれ（取りまとめが了承）: `SortError` に `ComparisonNotAllowed { sort: Sort, op: Comparison }` を足し、`check_sorts` の `Compare` が Lean の `Comparison.Allowed` を両辺の sort より先に確かめるようにした。signatures.md の `SortError` を広げる変更である。
- 取りまとめの点検の処置: `bind_chain` が `map_chain` の `None` で黙って `Pred::True`・`Pred::False` を返す経路を無くし、葉の変換が失敗しない専用の積み重ね（`ChainFrame`）で組み直すようにした。`map_chain` は `shift` だけが使い、`None` は葉の変換（`u32` の上限）だけを表す。`Comparison.Allowed` の検査と `check_sorts_follows_lean_comparison_allowed` を足した。
- 申し送り: signatures.md 第1節の `bind` の文「像の無い番号はそのまま残す（termBind）」は、明示の `None` が `.integer 0` になる点と、範囲の外の番号が `shift_rest` で移る点を写していない。実装は Lean に合わせた。signatures.md は触るファイルの外なので、後の単位で文を直すかを判断してほしい。
- 申し送り: 本番の `Pred` に `Drop` は足していない。`And`・`Or` の長い連なりをそのまま落とすと `Box` の再帰で解放されるため、本番で長い連なりを作る経路ができる単位（R10a.05 以降）で、`Drop` を足すか、連なりを作る段で長さを抑えるかを判断してほしい。この単位の長いテストは、テストの中で連なりをループでほどいてから捨てている。
- 申し送り: `bind` は失敗を返せないため、範囲の外の番号を移した結果が `u32` に収まらない場合だけ `Term::Integer(0)` にした。実際の番号は束縛の深さより十分小さく、この分岐は通らない。
- 作業末の `scripts/check.sh --level work` は取りまとめが実行する。この単位では実行していない。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 4813995a0792886091662ab25573d6fe0a424e59 --test golden`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 選んだ単位 | fmt・lint_default・lib_default・tests_related（golden）・source_rules・skill_generated・spec_tally |
| 終了状態 | 0（selected checks passed）。lib 1,400 件成功・22 件 ignored、golden 2 件成功 |
| 外側の時間・最大常駐量 | 169.41 秒・2,204,565,504 バイト |
| ヒープの検査 | 対象外。`runtime/heap`・`vm`・`builtins/iface.rs` を変えず、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめの点検で、`bind_chain` が組み直しの失敗時に黙って `Pred::True`／`Pred::False` を返していた点と、`Compare` で Lean の `Comparison.Allowed` を確かめていなかった点を、同じ担当の続きで直した（`SortError::ComparisonNotAllowed` の追加は取りまとめが了承した）。群 A のレビューへの申し送り: signatures.md の `bind` の文を Lean の `termBind` に合わせて直すこと（取りまとめ）、長い `And`・`Or` の連なりの `Drop` の再帰の扱い、範囲の外の番号の桁あふれを整数の 0 にしていること。
