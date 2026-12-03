# R20 群 A のレビュー所見の処置（r20-a-fix）の結果

## 基準と変えたファイル

- 基準: `822ff19ca`（ブランチ `m014/r20-a-fix` の HEAD。作業ディレクトリは `<repo>` の git worktree）。
- 変えたファイル（`git diff 822ff19ca -- crates/benitoite/src`）:
  - `crates/benitoite/src/proof/wide.rs`（+42 / −10）
  - `crates/benitoite/src/proof/certificate.rs`（+117 / −22）
  - `crates/benitoite/src/types/refine.rs`（+727 / −369）
- 作業を始めた時点で `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r20/signatures.md` に未コミットの変更があった（第1.3節の 3 に、`WideInt`・`Linear`・証明書と NNF の型の導出の `==`・`clone` を数えない使用の禁止を足す行）。この作業では同ファイルを変えていない。取り込みのときに一緒に扱う。
- コミット・ブランチ・stash・reset などの git の書き込みはしていない。

## 所見ごとの処置

### 所見 1（中）`WideInt::mul_pow10` の 0 の値

- `crates/benitoite/src/proof/wide.rs` の `mul_pow10` で、複製の後に `value.is_zero()` ならそのまま返すようにした。0 に何を掛けても 0 であり、指数の回数だけ `mul` の呼び出しを繰り返さない。数学の値は変えない。
- `proof::wide::tests::stops_before_the_operation_when_steps_run_out` の末尾に、`0 × 10^exponent` を `exponent = 0, 1, 100, u32::MAX` で走らせる行を足した。上限 10 で終わり、値が 0 のまま、使用数が 0（指数に依らない）ことを確かめる。
- 期待の操作列（`EXPECTED`）は、所見 6 の `mul` の確保前計上に合わせて別に直した（後述）。

### 所見 2（中）木の規則の表の行と二つの入口

- `proof/certificate.rs` の `tests::tree_rules_reject_malformed_arrays` に、`refutation_unreachable`（反証の届かない節）、`equality_unreachable`（等号の届かない節）、`refutation_shared_across_arrays`（反証の節を証明書の `Refute` と反証の `Consume` の両方から参照する）の 3 行を足した。期待はそれぞれ `UnreachableNode`・`UnreachableNode`・`SharedChild`。既存の行と期待は変えていない。
- 同テストの全行を、`from_parts` の経路と、`push_refutation`・`push_equality`・`push_certificate` で一節ずつ足して `set_root` する経路の両方に通すようにした。証明書の節は反証と等号を参照するので、二つ目の経路では反証・等号・証明書の順に足す。`push_*` が途中で断った行は、その時点の拒否を `expected` として比べる。両方の受理・拒否が一致することも `assert_eq!` で確かめる。
- 比べる Lean の規則は、反例の表 第1節 の行 8・行 11 と同じ規則である（コメントに書いた）。

### 所見 3（中）積み重ねの組み直しの埋め値

- `types/refine.rs` の `impl Clone for Term` を、親の枠が子の結果を持つ形に書き換えた。`TermLeaf`・`RebuildFrame`・`RebuildStep`・`RebuildTerm`・`rebuild_term` ほかの非公開の補助を足し、子を葉まで明示の積み重ねで下りる。結果の並びと数を対応させないので、取り出しが失敗する経路が無い。
- `Term::bind_opt` と `Term::bind` を同じ枠組みに載せた。位置の中の像の無い変数は `None` の位置にし、位置の外の像の無い変数は整数の 0 にする（Lean の `termBind?` と `slotBind`）。`bind_opt` が `None` を返すのは最上位が像の無い変数の場合だけであり、組み直しの途中の取り出しの失敗を表さない。
- `Pred::bind` の `BuildAnd`・`BuildOr`・`BuildNot` と末尾の `unwrap_or(Self::True)` を無くし、`AndRight`・`OrRight`・`Not` の枠が左の結果を持つ形にした。`Pred::False` で埋める形も使っていない。
- `impl Ord for Term` の、構成子の番号が同じで異なる構成子だったときの `_ => {}`（等しいものとして続ける）を無くした。同じ構成子の対は欄を比べ、構成子が違う対は `term_rank` の順を返す。`term_rank` は構成子ごとに一意なので、番号が等しくなる対は無い。
- 同じ形の腕として、`cmp_pred_leaf` の `_ => Ordering::Equal` も、構成子が違えば `pred_rank` の順を返す形に直した（`Pred::Ord` の呼び方では従来どおり同じ構成子の葉だけを受ける）。
- 振る舞いは変えない。`Term` の `shift` と `Pred::shift` の `Option` を返す結果の並びは、取り出しの失敗を埋め値にする形ではない（番号が `u32` に収まらないときの `None` だけを返す）ので、そのままにした。
- `Term::bind` の最上位の `None => Term::Integer(0)` は残した。Lean の `termBind` が `(termBind? ν t).getD (.integer 0)` であり、組み直しの失敗の埋め値ではなく言語の意味である。内部の組み直しには取り出しの失敗の腕が無い。
- 既存の `types::refine::tests` の全件と長いテスト 2 件は、そのまま通った（後述）。

### 所見 4（軽）深い項の長いテスト

- `types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` に、次の二つを足した。
  - 深い `Add` の項を `Pred::Le(深い項, 0)` に入れ、`Term::sort`、`Pred::check_sorts`、`Pred::shift`、`Pred::bind` を通し、`shift`・`bind` の結果の `check_sorts` も通す行。
  - `ListValue` の `Some` を 1 段ずつ入れ子にした深い鎖を作り、`Term::check_references` を通す行。
- 大きさは既存の長いテストと同じく、通常 1,000,000、`--features gc-stress` で 10,000。

### 所見 5（軽）`term_impls_match_derived` の同じ構成子の対

- `types::refine.rs` の `tests::term_impls_match_derived` の `terms` に、同じ構成子で違う値の行を足した。位置の並びの `None` と `Some`、位置の並びの長さの違い、対応の鍵を値より先に比べること、データの構成子を欄より先に比べること、欄の射影の `FieldRef` を受け手より先に比べること、`Scale` の係数を引数より先に比べることを含む。期待はテストの中の導出の写し `DerivedTerm` から作る（全対の比較）。
- 追加した行は 11 行（`ListValue` 3・`MapValue` 2・`DataValue` 2・`Field` 2・`Scale` 2）。

### 所見 6（軽）計上の外の可変長の仕事

- `proof/certificate.rs` の `validate` で、三つの節の総数を `meter.work_many(Phase::Input, Operation::Element, 節の総数)` で数えてから、印の配列（`vec![false; len]`）を作るようにした。上限が尽きたら確保しない。
- `proof/wide.rs` の `mul` で、結果の領域の長さを `meter.work_many(phase, Operation::Element, length)` で数えてから、`vec![0u32; length]` を作るようにした。0 を掛ける早期返しの後なので、0 の積では確保しない。
- `proof/wide.rs` の `tests::EXPECTED` を、計上の規則の変更に合わせて直した。
  - 段 5（5×8）: 結果の領域の長さ 2 語の `Element` を、確保の前に 2 回足した（`Mul` の前の `Element` が 3 → 5）。
  - 段 8（3×10^2）: 2 回の積のそれぞれで、結果の領域の長さ 2 語の `Element` を 2 回ずつ足した（各積の前の `Element` が 3 → 5）。
  - 操作列の長さの期待 `51` を `57` に直した。`EXPECTED` の説明のコメントも合わせた。
  - これは実装の出力に期待を合わせたのではなく、確保の前に数える規則に期待を合わせたものである。Lean の `StepState` の写しとの比較（`stops_before_the_operation_when_steps_run_out`）は、直した `EXPECTED` で通った。
- `proof/certificate.rs` のテストに、使用数の完全な期待値を持つ行は無い。長い鎖のテストの `usage.used >= length` は、節数の計上を足しても成り立つ。他に期待の使用数を直した行は無い。

### 所見 7（軽）`Debug` の `{:#?}`

- `impl fmt::Debug for Term` の直前に、導出と同じ書式なのは `{:?}` に限り、`{:#?}` の整形は導出と違う（手書きは一行で書き、`Decimal` だけ `debug_struct` を使う）旨のコメントを足した。本番のコードが項に `{:#?}` を使わないことも書いた。

### 所見 8〜10（情報）

- 所見 8（二つの入口の一致）は、所見 2 の二経路のテストで確かめる形にした。
- 所見 9・10 は情報であり、この作業ではコードを変えていない（R10b・R60 への申し送りは取りまとめが扱う）。

## 実行したコマンドと結果

### 関係するテスト（フィルタは一回に一つ）

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib types::refine` | `test result: ok. 22 passed; 0 failed; 2 ignored; 0 measured; 1564 filtered out; finished in 1.56s` |
| `cargo test -p benitoite --lib proof::` | `test result: ok. 19 passed; 0 failed; 1 ignored; 0 measured; 1568 filtered out; finished in 0.00s` |

### 長いテスト（`--ignored --exact`、同じものを gc-stress でも）

| 構成 | テスト | 出力の行 |
|---|---|---|
| 既定 | `types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 3.03s` |
| 既定 | `types::refine::tests::deep_negation_binds_and_sorts_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 1.45s` |
| 既定 | `proof::certificate::tests::long_chain_drops_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.46s` |
| gc-stress | `types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.04s` |
| gc-stress | `types::refine::tests::deep_negation_binds_and_sorts_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.01s` |
| gc-stress | `proof::certificate::tests::long_chain_drops_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.00s` |

### ビルド・lint・整形

| コマンド | 出力の行 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 15.83s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 7.75s`（警告なし） |
| `cargo fmt --all -- --check` | 出力なし（終了 0） |

### 補助として実行した全 lib テスト

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib` | `test result: ok. 1563 passed; 0 failed; 25 ignored; 0 measured; 0 filtered out; finished in 91.05s` |

### 取り出しの失敗を埋める腕の grep

```
grep -n 'unwrap_or(Self::True)\|unwrap_or(Pred::True)\|return Term::Unit' crates/benitoite/src/types/refine.rs
```

一致なし（0 行、終了 1）。テストのモジュールの外にも中にも無い。

## test-audit の作成時の関門の四つの問い

問いはスキルの文のままである。(1) そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。(2) どんな現実的な退行があれば、そのテストは失敗するのか。(3) 既存のテストがその失敗を捕まえないのはなぜか。(4) 本番のコードが必要としない差し込み口を要するか。

### `proof::wide::tests::stops_before_the_operation_when_steps_run_out` の「0 × 10^u32::MAX」の行

1. `WideInt::mul_pow10` が 0 の値を指数の回数だけ繰り返さず、使用数が指数に依らないという計上の契約（設計書 01-12「篩の係数と基本操作の計上」）。
2. 0 の早期返しを消す、又は各回の掛け算を数える形に戻すと、上限 10 で止まるか、使用数が指数に依存する。
3. 既存の `matches_i128_where_it_fits` は 0×`i128::MIN` の積を見るが `mul_pow10` を通さない。`stops_before...` の操作列は 3×10^2 だけで、0 の大きな指数を踏まない。
4. 要さない（公開の `mul_pow10` と `with_meter` だけを使う）。

### `proof::certificate::tests::tree_rules_reject_malformed_arrays` の `refutation_unreachable`

1. 反証の配列の届かない節を `UnreachableNode` で断る契約（J-R20-10）。
2. `validate` の `refutations_seen` のループ又は `mark_referenced` を消す・緩めると、この行が受理されて落ちる。
3. 既存の `certificate_unreachable` は証明書の配列だけを見ており、反証の配列の届かない節を見ていない。
4. 要さない。

### 同テストの `equality_unreachable`

1. 等号の配列の届かない節を `UnreachableNode` で断る契約。
2. `validate` の `equalities_seen` のループ又は印を消す・緩めると、この行が受理されて落ちる。
3. 既存の `equality_shared_across_certificates` は等号の共有だけを見ており、等号の届かない節を見ていない。
4. 要さない。

### 同テストの `refutation_shared_across_arrays`

1. 反証の節が証明書の `Refute` と反証の `Consume` の両方から参照されたら `SharedChild` で断る契約（配列をまたぐ共有の禁止）。
2. `refutations_seen` の印を配列ごとに分ける、又は `validate` の証明書の節から反証への参照の印を飛ばすと、この行が受理されて落ちる。
3. 既存の `refutation_shared_child` は一つの節の中の二度の参照だけ、`equality_shared_across_certificates` は等号の配列をまたぐ共有だけで、反証の配列をまたぐ共有を見ていない。
4. 要さない。

### 同テストの全行の二経路（`from_parts` と `push_*`＋`set_root`）

1. 二つの入口が、同じ節の列に対して同じ受理・拒否を返す契約（所見 8 の一致）。
2. `set_root` が `validate` を呼ばない、`push_*` の事前検査と `validate` の規則をずらす、片方の入口だけ規則を緩める変更で落ちる。
3. 既存は `from_parts` の表だけで、`push_*` は長い正しい鎖しか通していない。拒否の行を `push_*` に通していない。
4. 要さない（テストの中の `CertificateTree::new`、公開の `push_*`・`set_root` だけを使う）。

### `types::refine::tests::term_impls_match_derived` の追加 11 行（同じ構成子で違う値）

1. 手書きの `Clone`・`PartialEq`・`Ord`・`Hash` が導出と同じで、構成子の中では欄を宣言の順に比べる契約。位置の並びの `None` と `Some`、長さ、対応の鍵→値、データの構成子→欄、`FieldRef`→受け手、`Scale` の係数→引数の順を含む。
2. 欄の比較順を入れ替える、位置の `None`/`Some` や長さの比較を飛ばす、`FieldRef` を受け手の後に比べる、`Scale` の係数を後に比べる退行で落ちる。
3. 既存の 20 行は構成子ごとに 1 値だけで、同じ構成子の違う値の全対が無い。全対の比較は違う構成子どうしと自分自身だけになる。
4. 要さない。

### `types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` の深い `Pred::Le` の行

1. 深い `Add` の項を `Pred::Le` に入れた `Pred::shift`・`Pred::bind`・`Pred::check_sorts` と `Term::sort` が、再帰せずに完了する契約（設計書 02-01「関数の呼び出しと処理系のスタック」、07-03 の長いテスト）。
2. `Pred::bind` や `Term::bind_opt` を再帰に戻す、`check_sorts` の項の辿りを再帰にする退行で、1,000,000 段の入力がスタックを尽くして落ちる。
3. 既存の長いテストは `Add` の trait 実装（複製・等号・順序・hash・`Debug`・破棄）と浅い `Eq` の `Not` だけを通り、項の `shift`・`bind`・`sort` と述語の `check_sorts` の深い入力を通らない。
4. 要さない（既存の長いテストと同じ大きさの入力を組み立てるだけ）。

### 同テストの深い `ListValue` の `check_references` の行

1. `ListValue` の入れ子の深い鎖を `Term::check_references` が再帰せずに辿る契約。
2. `check_references` の位置の辿りを再帰に戻す、`push_slot_terms` を使わずに再帰で下りる変更で、1,000,000 段の入力がスタックを尽くして落ちる。
3. 既存の長いテストは `ListValue` の深い鎖を作らず、`check_references` の位置の経路を通らない。
4. 要さない。

### `EXPECTED` の期待の使用数の変更について

`EXPECTED` は新しいテストではなく、既存の Lean の `StepState` の写しとの比較の表である。所見 6 の確保前の計上を入れたため、段 5 と段 8 の `Element` の行と、操作列の長さの期待（51 → 57）を直した。契約は「確保の前に長さを数え、上限が尽きたら確保しない」であり、既存の `stops_before...` の比較がその契約を守る。

## 追加行の `unwrap`・`expect`・`as`・`clone` の点検

```
git diff 822ff19ca -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
```

出力は 19 行。ファイルは行の内容から補った。

| # | 追加行 | 場所 | 理由 |
|---:|---|---|---|
| 1 | `row.refutations.clone(),` | `proof/certificate.rs`（テスト） | テスト。二つの入口に同じ行を渡すための複製。 |
| 2 | `row.certificates.clone(),` | 同上（テスト） | 同上。 |
| 3 | `row.equalities.clone(),` | 同上（テスト） | 同上。 |
| 4 | `for node in row.refutations.clone() {` | 同上（テスト） | 同上。 |
| 5 | `for node in row.equalities.clone() {` | 同上（テスト） | 同上。 |
| 6 | `for node in row.certificates.clone() {` | 同上（テスト） | 同上。 |
| 7 | `constructor: constructor.clone(),` | `types/refine.rs` の `rebuild_data` | `ConName` の写し。項の trait の `clone` ではなく、旧 `Clone for Term` も構成子を写していた。 |
| 8 | `RebuildStep::Deliver(Term::Field(reference.clone(), Box::new(term)))` | `types/refine.rs` の `RebuildFrame::accept` | `FieldRef` の写し。旧 `Clone for Term` と同じ。`Term`/`Pred` の trait の `clone` ではない。 |
| 9 | `RebuildStep::Deliver(Term::Measure(measure.clone(), Box::new(term)))` | 同上 | `Measure` の写し。旧 `Clone for Term` と同じ。 |
| 10 | `TermLeaf::Var(value) => Term::Var(value.clone()),` | `types/refine.rs` の `CloneRebuild` | `TermVar` の写し。旧 `Clone for Term` と同じ。 |
| 11 | `TermLeaf::TargetValue(value) => Term::TargetValue(value.clone()),` | 同上 | `scope::Target` の写し。旧 `Clone for Term` と同じ。 |
| 12 | `TermLeaf::Var(value) => Term::Var(value.clone()),` | `types/refine.rs` の `BindRebuild` | `TermVar` の写し。束縛で変えない変数の複製。 |
| 13 | `TermLeaf::TargetValue(value) => Term::TargetValue(value.clone()),` | 同上 | `scope::Target` の写し。束縛で変えない値の複製。 |
| 14 | `sort: sort.clone(),` | `types/refine.rs` の `Pred::bind` | `Sort` の写し。旧 `Pred::bind` と同じ。 |
| 15 | `op: op.clone(),` | 同上 | `Comparison` の写し。旧 `Pred::bind` と同じ。 |
| 16 | `width: width.clone(),` | 同上 | `FloatWidth` の写し。旧 `Pred::bind` と同じ。 |
| 17 | `class: class.clone(),` | 同上 | `FloatClass` の写し。旧 `Pred::bind` と同じ。 |
| 18 | `range: range.clone(),` | 同上 | `scope::Range` の写し。旧 `Pred::bind` と同じ。 |
| 19 | `Term::Field(field.clone(), Box::new(Term::Integer(1))),` | `types/refine.rs`（テスト） | テスト。既存の行と追加の行で同じ `FieldRef` を使うための複製。 |

`as` による数値の変換と `unwrap`・`expect` の追加は無い。テストのモジュールの外の `clone` は、いずれも `Term`/`Pred` の trait の `clone` ではなく、旧実装も写していた小さなメタデータ（`ConName`・`FieldRef`・`Measure`・`TermVar`・`scope::Target`・`Sort`・`Comparison`・`FloatWidth`・`FloatClass`・`scope::Range`）の写しである。

## ずれと申し送り

- 所見 3 の `Term::bind` の最上位の `None => Term::Integer(0)` は残した。Lean の `termBind` の `(termBind? ν t).getD (.integer 0)` と同じ言語の意味であり、組み直しの取り出しの失敗を埋める値ではない。内部の組み直し（`bind_opt`・`RebuildFrame`）には取り出しの失敗の腕が無い。
- `Pred::shift` と `Term::shift` は、この作業では結果の並びから `?` で取り出す形のままにした。取り出しの失敗を `Pred::True`・`Term::Unit`・整数の 0 で埋める形ではなく、番号が `u32` に収まらないときの `None` を返すだけなので、所見 3 の対象外と判断した。ただし、取り出しの対応が崩れたときも `None` になり、桁あふれと区別できないことは所見 11 で指摘された。そのため「処置その2（2026-11-13）」で、`bind`・`clone` と同じく親の枠が子の結果を持つ形に直し、`None` を葉の番号の `checked_add` の失敗だけに絞った。振る舞いは変えていない。
- `cmp_pred_leaf` の `_ => Ordering::Equal` も同じ形の腕として、構成子が違えば `pred_rank` の順を返す形に直した。`Pred::Ord` の呼び方では従来どおり同じ構成子の葉だけを受ける。
- 所見 4 の行は `deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` に足した（`deep_negation_binds_and_sorts_without_recursion` ではない）。両方の長いテストは通っている。
- 所見 2 の二つ目の経路は、証明書の節が反証と等号を参照するため、テストの中で反証・等号・証明書の順に足している。`from_parts` に渡す配列の順は変えていない。
- 所見 6 の `EXPECTED` の変更は、実装の出力に合わせたのではなく、確保の前に長さを数える規則に合わせた。変更した行は段 5（+2 `Element`）、段 8（各積の前に +2 `Element`、合計 +4）、操作列の長さ（51 → 57）である。
- `signatures.md` の第1.3節の変更は、この作業を始めた時点で既に作業ディレクトリにあった。この作業では触っていない。取り込みの対象に含めるかは取りまとめが決める。
- `scripts/check.sh` は実行していない。依頼の「確かめること」のコマンドを実行し、補助として全 lib テストを実行した。統合テストは `cargo build --all-targets` でコンパイルだけを確かめ、実行はしていない（変更は `src/` の中だけで、全 lib テストが通っている）。
- テストの追加・変更に伴う本番のコードの差し込み口は足していない。`RebuildTerm`・`RebuildFrame`・`TermLeaf` などは非公開の補助であり、署名の型・構成子・公開の関数の引数と戻り値は変えていない。
- 申し送り: レビュー所見 6 の残りのうち、`proof/nnf.rs` の `truncate` の破棄の粒度（節一つを `Element` 一回で数え、`Literal` の `Pred` の破棄の大きさに依らない）は、群 B の NNF の後始末の予約（取り消しの記録）で決める。
- 申し送り: レビューの所見 9（R10b が `decide` の戻り値だけを根拠にすること、`ProofOutcome` の `usage.limit` と `limit.value` の一致、`CheckFailure` を作る関数を一つに絞ること）は、この作業の範囲外であり、R10b・R60 の詳細化で扱う。

## 取りまとめの検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（DeepSeek Harness、新しいセッション）。外側の時間 1,409 秒。
- 長いテスト 3 件（`types::refine` の 2 件と `proof::certificate::tests::long_chain_drops_without_recursion`）を `--ignored --exact` と gc-stress の構成で実行し直し、各 `test result: ok. 1 passed`。`types::refine` は `22 passed; 2 ignored`、`proof::` は `19 passed; 1 ignored`。
- work: `scripts/check.sh --level work --base 822ff19ca --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack --test golden --test random_programs --test desugar_export --test coverage_export --test declarations`。外側の時間 381.48 秒。lib は `1563 passed; 0 failed; 25 ignored`、golden など 4 本は通過、release_stack は通過。`random_programs` の `random_differential` だけが `FAILED`（ターゲットの所要 89.62 秒）。同じ時間に Lean の全体の build（LMR 段01）が動いており、このテストの 60 秒の予算の検査（`random differential exceeded the 60 second budget`）を超えたと見る。単独で `cargo test -p benitoite --test random_programs -- --exact random_differential` を走らせ直し、`test result: ok. 1 passed`（51.20 秒）。R20.04a の work でも同じターゲットは 50〜55 秒だった。
- stack_probe（`--release`、`max all`）: `list-type,all,997,770048,1540096,1543`（前 819200）、`function-type,all,997,491520,983040,985`、`refinement-predicate,all,993,49152,81920,65`。`list-type` の最小のスタックは小さくなった（16 KiB の刻みの外の差。悪化ではない）。
- 反例の台本 87 件: `misses=0`。

## 処置その2（2026-11-13）

### 変えた箇所

- 所見 11: `crates/benitoite/src/types/refine.rs` の `RebuildTerm` に `type Error` を足し、`leaf` が `Result<Term, Self::Error>` を返す形にした。`rebuild_term` も葉の失敗をそのまま返す。`CloneRebuild`・`BindRebuild` の失敗の型は `Infallible` であり、`Clone for Term` と `Term::bind_opt` はその失敗を `match never {}` で閉じる。この二つの組み直しの葉は失敗しないので、埋め値を作らない。
- 所見 11: `ShiftRebuild`（`k`・`cutoff`）と失敗の型 `ShiftOverflow` を足し、`Term::shift` を `rebuild_term` に載せた。番号を移すのは葉の `Bound` だけであり、`checked_add` に失敗したときだけ `ShiftOverflow` を返す。`Term::shift` の `None` はこの失敗だけであり、位置・子の組み直しの対応の崩れは `None` に混ざらない。親の枠が子の結果を持つので、結果の並びからの取り出しが無い。
- 所見 11: `Pred::shift` を `Pred::bind` と同じ枠の形にした。`AndLeft`・`OrLeft`・`AndRight`・`OrRight`・`Not` の枠が左又は引数の結果を持ち、`results.pop()?` の取り出しを無くした。`None` を返すのは、葉の項の `shift` が桁あふれで `None` を返したときだけである。
- 所見 11: `Term::shift` だけが使っていた `TermBuildTask`・`push_slot_tasks`・`take_slots` を消した。各構成子の `terms.pop()?` と `take_slots(..)?` も消えた。
- 所見 12: `types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` に、`shifted_pred == deep_pred` と `bound_pred == deep_pred` の `assert!` を足した（`==` は明示の積み重ねで比べる）。さらに、最も深い葉を `Bound(0)` にした深い項を作る `deep_add_term_from` と、最深の葉を返す `deepest_leaf` を足し、`shift(1, 0)` の最深の葉が `Bound(1)` に、像 `Integer(7)` を与えた `bind` の最深の葉が `Integer(7)` になることを確かめる行を足した。大きさは通常 1,000,000 段、gc-stress で 10,000 段である。
- 「ずれと申し送り」の `Term::shift`・`Pred::shift` の記述を、上の状態に直した。

### 実行したコマンドと出力

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib types::refine` | `test result: ok. 22 passed; 0 failed; 2 ignored; 0 measured; 1564 filtered out; finished in 1.51s` |
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.15s`（同じコマンドの初回は外側 41.44 秒） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.13s`（初回は外側 16.03 秒、警告なし） |
| `cargo fmt --all -- --check` | 出力なし（終了 0） |
| `cargo test -p benitoite --lib`（補助） | `test result: ok. 1563 passed; 0 failed; 25 ignored; 0 measured; 0 filtered out; finished in 86.61s`（外側 86.78 秒） |

### 長いテスト（`--ignored --exact`、同じものを gc-stress でも）

| 構成 | テスト | 出力の行 | 外側 |
|---|---|---|---|
| 既定 | `types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 3.44s` | 3.54 秒 |
| 既定 | `types::refine::tests::deep_negation_binds_and_sorts_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 1.27s` | 1.36 秒 |
| gc-stress | `types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.06s` | 34.90 秒（gc-stress のビルドを含む） |
| gc-stress | `types::refine::tests::deep_negation_binds_and_sorts_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1587 filtered out; finished in 0.01s` | 0.12 秒 |

### 取り出しの `?` の grep

```
$ grep -nE 'pop\(\)\?|take_slots\(' crates/benitoite/src/types/refine.rs
（一致なし、0 行、終了 1）

$ grep -n 'mod tests' crates/benitoite/src/types/refine.rs
3069:mod tests {
```

テストのモジュールの外にも中にも一致は無い。`take_slots` 自体を消したので、`take_slots(..)?` の取り出しは `shift` の経路に残っていない。

### test-audit の作成時の関門の四つの問い（足した行）

問いはスキルの文のままである。(1) そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。(2) どんな現実的な退行があれば、そのテストは失敗するのか。(3) 既存のテストがその失敗を捕まえないのはなぜか。(4) 本番のコードが必要としない差し込み口を要するか。

1. 深い `Pred::Le(Add の連なり, 0)` に対する `Pred::shift`・`Pred::bind` の結果が元の述語と等しく、最も深い葉の `Bound(0)` が `shift` で `Bound(1)` に、`bind` で与えた像になるという契約である。`Term`/`Pred` の `shift`・`bind` は公開の関数であり、結果は型検査と受理の判断に使われる。深い入力でも組み直しが葉まで届くことを、結果の等号で確かめる。
2. 枠の取り違え、段の落とし、深い位置の葉を別の整数の項にする、`cutoff` の判断を誤る、像を適用しない、又は明示の積み重ねを再帰に戻してスタックを尽くす変更で落ちる。`check_sorts` だけでは、整数の項が整数のままであれば通るため、等号の行がこの誤りを捕まえる。
3. `deep_negation_binds_and_sorts_without_recursion` は `Not` の連なりと本体だけを見て、`Add` の深い葉を見ない。`shift_then_bind_matches_lean_predbind_examples` は浅い例だけである。深い `Le` の行は `check_sorts` だけを通していたので、結果が元と違っても sort が整数なら通った。
4. 要さない。公開の `shift`・`bind` と、テストの中の `deep_add_term_from`・`deepest_leaf` だけを使う。本番のコードにテストのための引数、公開の拡大、フラグを足していない。

所見 11 の `None` の条件は、既存の `shift_then_bind_matches_lean_predbind_examples` の `var(u32::MAX).shift(1, 0)` と `Pred::Eq(var(u32::MAX), Term::Integer(0)).shift(1, 0)` の 2 行が引き続き確かめている（どちらも `None`）。`types::refine` の全件と全 lib テストも通ったので、振る舞いは変えていない。

## 取りまとめの検査（処置その2、2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 406 秒。
- 点検: `Term::shift` は `rebuild_term` の失敗を返せる変種（`ShiftRebuild`、誤りの型 `ShiftOverflow`）に載り、`None` は葉の `Bound` の `checked_add` の失敗だけから出る。`bind`・`clone` は誤りの型 `Infallible` で同じ枠を通る。
- 長いテスト 2 件を通常（3.48 秒・1.32 秒）と gc-stress（0.03 秒・0.01 秒）で実行し直し、各 `test result: ok. 1 passed`。`types::refine` は `22 passed; 2 ignored`。
- work: `scripts/check.sh --level work --base d8b3670d8 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test random_programs --test desugar_export --test coverage_export --test declarations`。`selected checks passed`、外側の時間 268.18 秒。lib は `1563 passed; 0 failed; 25 ignored`、統合テスト 5 本は全て通過（`random_programs` は 51.78 秒）。
- 反例の台本 87 件: `misses=0`。
