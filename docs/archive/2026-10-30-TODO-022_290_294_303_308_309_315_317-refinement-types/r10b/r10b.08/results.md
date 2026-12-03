# R10b.08 関数型の分解（F3） — 結果

2026-11-14。作業ディレクトリは `<repo>`（ブランチ `m014/r10b.08`、基準 B_WORK は
`1a62eea37e0faa0a5b569f21b58843abcbbe008a`）。git の操作（commit・checkout・branch・
stash・reset など）はしていない。`git diff`・`git status` は読むだけに使った。

## 1. 読んだもの

- `r10b/units.md` の冒頭と R10b.08 の節、`r10b/detail.md` 第4.0節（依頼文に写された
  共通の指示）、`r10b/signatures.md` 第5節（番号の規約）、`decisions.md` の D10・D11、
  `plan.md` の O069 の行。
- `formal/Benitoite/Release/Refinement/Le.lean` の `Ty.LeQ.fn_effect`・
  `Ty.LeQ.dependentFn`・`TelLe`・`TelClosure`・`Eff.Covers`、
  `formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean` の
  `functionFuel`・`telescopeFuel`、`Surface/CheckSubtyping.lean` の
  `TelCertificate.check`（`param` は引数の葉を先に、`done` は結果の葉の後に効果を見る）。
  `Syntax.lean` の `signatureTel`、`Context.lean` の `Ctx.extend` と `Ctx.facts`、
  `Surface/CheckCompare.lean` の `failSub`、`StandardHigherPositions.lean` の
  callback・結果中・効果・List 内・Fail の例（O069 の位置の表）。
- `src/typeck/refine_check.rs` の既存の `decompose`・`builtin_variances`・
  `check_outcome`、`src/typeck/refine_query.rs` の `site_query`・`open_facts_within`、
  `src/types/mod.rs` の `Ty::Fn`・`FnTy::is_dependent`・`Ty::shift_values`・
  `EffectSet::covers`、既存の `typeck::tests::refine_check` の試験。
- AGENTS.md「実装の規約」「テストの運用」、スキル `test-audit`。

## 2. 変えたファイル

`git diff 1a62eea37e0faa0a5b569f21b58843abcbbe008a --numstat -- crates/benitoite/src`:

```text
232	124	crates/benitoite/src/typeck/refine_check.rs
331	4	crates/benitoite/src/typeck/tests/refine_check.rs
```

| ファイル | 変えたこと |
|---|---|
| `src/typeck/refine_check.rs` | `decompose` を `Decomposer`（依存列 `binders` と葉の列）へ分け、`(Fn, Fn)` を `TelLe` の順で分解する `decompose_fn` を足した。非依存で名前・引数・結果が同じなら `cover_effects` で効果だけを比べる（`Ty.LeQ.fn_effect`）。それ以外は外側の引数から逆変に比べ、期待側の引数の型を `binders` へ足して結果を共変に比べ、最後に効果を比べる。効果は名前・行を `EffectName::covers` と所属で、Fail の型を正規化後の等号で比べる。名前・行の被覆の失敗と Fail の縮小は `Mismatch::Effect`、Fail の型が同じ個数以上で対応しない形は `Mismatch::Invariant` とした。 |
| `src/typeck/tests/refine_check.rs` | `function_positions_follow_f3`（14 行の表）と `two_parameter_result_leaf_uses_inner_binder` を足した。関数型を作る補助 `function`、効果の名前の原子を作る `named_effect`、束縛を持つ葉を作る `site_at` も足した。 |

署名（`decompose`・`SubtypeSite`・`Mismatch`・`LeafKind` の欄・引数・戻り値）は
変えていない。本番のコードへ作業 ID は足していない。`r10b/sweep/` は変えていない
（第8節の 3）。

## 3. 実装した形

- `Decomposer::decompose` は Lean の `leFuel` と同じく、最初に構造等号、次に正規化後の
  等号を試す。以降は両側の篩、forget、introduce、List・Lazy、Map の値、scoped、関数型の
  順である。
- 関数型は Lean の `telescopeFuel` と同じ順で比べる。引数 i の比較は、i 番目の束縛を
  まだ足していない深さ（`binders.len() == i`）で、期待側（`to`）の引数の型 ≤ 元の側
  （`from`）の引数の型として行う。比較の後に期待側の引数の型を `binders` へ足す。
  結果は全ての引数を足した後で `from.ret ≤ to.ret` として比べる。
- 葉の `binders` はその時点の依存列の写しである。引数の葉は束縛を足す前の深さ、
  結果の葉は期待側の引数を全て足した深さになる。`SubtypeSite` の型は
  `signatureTel` と同じ Tel の数え方（自己の篩の `Bound(0)` はそのまま）で持ち、
  `site_query` が `binders[i]` を `n − i` だけ移す規約にそのまま渡せる。
- 効果は `EffectSet::covers`（行き先が元を覆う）を先に試し、名前・行の所属が
  成り立たないときは `Mismatch::Effect` を返す。Fail の型は正規化後の等号で対応を
  探し、行き先の Fail が元より少ない形（縮小）は `Mismatch::Effect`、同じ個数以上
  あるのに対応しない形（型の不一致）は `Mismatch::Invariant` を返す。
  `EffectSet::covers` の Fail は生の等号なので、Lean の `failSub` の `normTyEq` に
  合わせて正規化後の等号でも対応を探す。
- 節の境界の被覆（`covers_at_clause_boundary`）は使っていない。

## 4. 完了条件の確かめ

すべて `<repo>` の根で実行した。`cargo test -p benitoite --lib -- --exact <名前>` の
出力をそのまま写す。

### 4.1 `typeck::tests::refine_check::function_positions_follow_f3`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::function_positions_follow_f3
test typeck::tests::refine_check::function_positions_follow_f3 ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1816 filtered out; finished in 0.01s
```

表の行（`F a r` は引数 `a`・結果 `r` の一引数の関数型、`I` は `Integer`、
`R` は `Integer{v | v == 7}`、`U` は `Unit`）:

| 行 | 位置・契約 | Lean の規則 | 期待 | 結果 |
|---|---|---|---|---|
| 1 | `F I U ≤ F R U` | `TelLe.param`（引数中。O069 の callback） | `Ok`、葉なし（`R ≤ I` の forget） | ok |
| 2 | `F R U ≤ F I U` | `TelLe.param`（引数中の逆向き） | `Ok`、`Introduce(I, R)` を束縛なしで 1 葉 | ok |
| 3 | `F U R ≤ F U I` | `TelLe.done`（結果中。O069 の結果中） | `Ok`、葉なし（`R ≤ I` の forget） | ok |
| 4 | `F U I ≤ F U R` | `TelLe.done`（結果中の逆向き） | `Ok`、`Introduce(I, R)` を `binders = [U]` で 1 葉 | ok |
| 5 | `List[F I R] ≤ List[F R I]` | `Ty.LeQ.list`（型引数の中の関数。O069 の List 内） | `Ok`、葉なし | ok |
| 6 | `List[F R I] ≤ List[F I R]` | `Ty.LeQ.list` と `TelLe.param`・`done` | `Ok`、引数の `Introduce(I, R)`（束縛なし）と結果の `Introduce(I, R)`（`binders = [I]`） | ok |
| 7 | `(a: Integer, b: Integer{v \| a < v}) -> Unit ≤ (a: Integer, b: Integer{v \| 0 < v}) -> Unit` | `TelLe.param`（依存する引数の篩） | `Ok`、`Refine(from = 0 < v, to = a < v)` を `binders = [Integer]` で 1 葉 | ok |
| 8 | 効果 `File.Read` の範囲 `/data/input` → `/data/**` | `Eff.Covers`・`Ty.LeQ.fn_effect`（効果の拡大） | `Ok`、葉なし | ok |
| 9 | 効果 `File.Read` の範囲 `/data/**` → `/data/input` | `Eff.Covers`（効果の縮小） | `Err(Mismatch::Effect)` | ok |
| 10 | 効果なし → Fail `Integer` | `Eff.Covers`・`failSub`（O069 の効果の拡大） | `Ok`、葉なし | ok |
| 11 | Fail `Integer` → 効果なし | `Eff.Covers`（O069 の効果の縮小） | `Err(Mismatch::Effect)` | ok |
| 12 | `function(a: Integer) -> Unit ≤ function(b: Integer) -> Unit` | `telescopeFuel` の名前の一致 | `Err(Mismatch::Names)` | ok |
| 13 | 効果の Fail が `Integer` と `Integer{v \| v == 7}` | `failSub`（Fail の型は不変） | `Err(Mismatch::Invariant)` | ok |
| 14 | 引数 1 個と 2 個の関数型 | `telescopeFuel` の長さの一致 | `Err(Mismatch::Shape)` | ok |

行 7 の `to` の `a < v` は `Bound(1)`（自己が `Bound(0)`）のままであり、束縛の後の
文脈へ取り違えていない。行 4・6 は、結果の葉が期待側の引数を束縛した後の深さにできる
ことを、行 2・6 は引数の葉が束縛を足す前の深さにできることを確かめる。

### 4.2 `typeck::tests::refine_check::two_parameter_result_leaf_uses_inner_binder`

```text
$ cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::two_parameter_result_leaf_uses_inner_binder
test typeck::tests::refine_check::two_parameter_result_leaf_uses_inner_binder ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1816 filtered out; finished in 0.00s
```

この試験は次を確かめる。

- `(a: Integer{v | 0 < v}, b: Integer) -> Integer{v | v == b}` ≤
  `(a: Integer{v | 0 < v}, b: Integer) -> Integer{v | 0 < v}` の分解は 1 葉で、
  `LeafKind::Refine`、`binders = [Integer{v | 0 < v}, Integer]`、
  `from = Integer{v | v == b}`、`to = Integer{v | 0 < v}` である。
- `site_query` と `decide` を通すと `Proved` にならない。前提は `v == b`、`a` の
  `0 < a` と整数の上下限、`b` の整数の上下限であり、`b` の正値は無い。
- 外側の事実を内側の引数へ取り違えた位置（`binders = [Integer, Integer{v | 0 < v}]`）
  では `v == b` と `b` の `0 < b` から `0 < v` が出て `Proved` になる。正しい位置が
  `Proved` にならないことが、この取り違えを捕まえる。

### 4.3 途中の検査

```text
$ cargo test -p benitoite --lib typeck::tests::refine_check
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 1801 filtered out; finished in 0.19s
```

## 5. 局所の検査

```text
$ cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.50s

$ cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.94s

$ cargo fmt --all -- --check
（出力なし、終了状態 0）
```

## 6. test-audit の作成時の関門への答え

1. **どの観察可能な振る舞い、不変条件、独立した契約を守るか。** 関数型の部分型の
   分解が Lean の `TelLe` と同じ位置・向き・束縛の番号を作ること。具体的には、
   引数が逆変、結果が共変、効果が一原子の被覆で比べられ、Fail の型が不変であること。
   依存する引数の篩の `a` が束縛後の別の引数へ取り違えられないこと。
2. **どんな現実的な退行で失敗するか。** 引数を共変で比べる、名前の違いを無視する、
   引数の葉を束縛の後の文脈で作る、`binders` の順または移しを逆にする、効果の向きを
   逆にする、Fail の型の不一致を受理する、個数の違いを名前の違いにする、のいずれかで
   表の行か 4.2 の `Proved` の期待が変わる。
3. **既存の試験がその失敗を捕まえないのはなぜか。** `decompose_follows_lean_le_rules`
   は関数型を convert の行でしか持たず、関数型の腕を通らない。
   `site_query_shifts_across_nested_function_type` は `decompose` を使わない。
   R10b.07a の三つの試験は束縛の番号の移しを見るが、関数型の分解は E0473 で未接続の
   ままなので、分解の位置・向き・効果を確かめない。関数型の分解の試験は無かった。
4. **本番のコードがテストのためだけの差し込み口を要するか。** 要さない。既存の公開の
   `decompose`・`site_query`・`decide` と、`types` の公開の型だけを使う。テストの
   ための公開の範囲・フラグ・ラッパーは足していない。

## 7. 共通の指示の 9 の grep

```text
$ git diff 1a62eea37e0faa0a5b569f21b58843abcbbe008a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+    let inner_range = RangeIndex::fixed(Range::Path(PathPattern::parse("/data/input").unwrap()));
+    let outer_range = RangeIndex::fixed(Range::Path(PathPattern::parse("/data/**").unwrap()));
+    let leaves = decompose(&from, &to, &BindingMap::new()).unwrap();
+    let query = site_query(&obligation, site).unwrap();
+    let result = decide(&query, StepLimit::default_limit()).unwrap();
+    let mistaken_query = site_query(&obligation, &mistaken).unwrap();
+            .unwrap()
```

すべて `src/typeck/tests/refine_check.rs` の試験のモジュールの中の行である。本番の
コードの行は無い。試験の失敗は panic で表してよい（AGENTS.md「実装の規約」の
「`#[allow]` を書いてよい箇所」）。

## 8. 計画からのずれと申し送り

1. **data の分解は .11 に残した。** `decompose` の `TyCon::Adt` は今までどおり
   正規化後の等号だけを通す。`Decomposer` の `_variances` はその単位で読む。
2. **`check_outcome` への接続は .13 に残した。** この単位では `decompose` の関数型の
   腕と葉の位置を作るところまでである。R10b.07a の三つの試験が今も E0473 を期待する
   のは、判定の接続がまだ無いためであり、期待を変えていない。`r10b/sweep/` の
   `expected.tsv` も、受理・拒否・診断の符号が変わらないので変えていない。
3. **Fail の型の不一致を `Mismatch::Invariant`、名前・行の被覆の失敗と Fail の
   縮小を `Mismatch::Effect` とした。** 単位の完了条件の行がこの区別を名指しして
   いる。`EffectSet::covers` は Fail を生の等号で比べるので、Lean の `failSub` の
   `normTyEq` に合わせて正規化後の等号でも対応を探し、正規化後の等号で対応する形は
   受理する。行き先の Fail が元より少ない形は被覆の失敗、同じ個数以上あるのに対応
   しない形は不変の位置の型の不一致として返す。この区別が `.13` の `Mismatch` の
   扱いで問題になる場合は、そこでの対応表に記録する。
4. **依存しない関数型の近道は Lean の `.fn` の腕に合わせた。** 名前・引数・結果が
   同じで、両側が依存しない関数型のときだけ効果だけを比べる。依存する関数型は
   `telescopeFuel` の側で比べる（同じ形なら葉は増えず、効果だけが残る）。
5. **署名は変えていない。** 非公開の `Decomposer` と補助の関数だけを足した。
6. 次の単位への申し送り: .11 は `Decomposer` の `_variances` を
   `TyCon::Adt` の腕へ渡し、.13 は `decompose` の葉の順（引数、結果）と
   `Mismatch` の区別を `check_outcome` の経路へ写す。`SubtypeSite` の `binders` は
   期待側（`to`）の引数の型を外側から順に持ち、葉の型はその深さの Tel の数え方の
   ままである。

## 取りまとめの確かめ（2026-11-14）

- 第8節のずれを読んだ。どれも受け入れる（3 の `Mismatch` の区別は .13 の対応表で確かめる）。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base 1a62eea37e0faa0a5b569f21b58843abcbbe008a --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs`。終了 0、外側の時間 508 秒（ビルドと台本を含む。Lean の build と重なり load average は 9〜21）、lib 1,785 件（ignored 32）。`--only` なしの dry-run の自動の選択は固定集合に含まれていた。
