# R10a.05 の結果

2026-11-10。確定した型 `Ty` の値の束縛を扱う関数 `norm`・`base`・`shift_values`・`bind_values`・`has_refinement` と、`FnTy::is_dependent` を足した。

## 1. 基準と変えたファイル

- B_WORK: `8e99e38fe3bfe0fe71098892dacd464f2edea862`
- ブランチ: `m014/r10a.05`
- 変えたファイル:

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/types/mod.rs` | `impl Ty` に `norm`・`base`・`shift_values`・`bind_values`（非公開の `bind_values_raw` を含む）・`has_refinement`、`impl FnTy` に `is_dependent` を足した。値の番号を移す非公開の補助（`shift_value_tys`・`shift_value_effects`）、効果の Fail を正規化・置換する非公開の補助（`norm_effects`・`bind_value_effects`）、依存の判定の非公開の補助（`ty_references_own_values`・`pred_references_own_values`・`term_references_own_values`）を同じファイルに置いた |
| `crates/benitoite/src/types/refine.rs` | `ValueEnv` に非公開の `lifted`（Lean の `upValues`）を足した。`#[cfg(test)] mod tests` に三つのテストと、その補助（例の関数型と型の取り出し）を足した |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a.05/results.md` | 新規。この記録 |

ほかのファイルは変えていない。signatures.md の署名（名前・引数・戻り値の型）は変えていない。`RefinedTy` を構造体の式で作る箇所は増やしていない（`Ty::refined` だけを通る）。

## 2. 各関数と Lean の定義の対応

| Rust | Lean | 対応の要点 |
|---|---|---|
| `Ty::norm` | `Ty.norm`（`formal/Benitoite/Release/Refinement/Normalize.lean` 16 行） | 子を先に正規化する。`.refined a p` は `Ty.refineNorm a.norm p` なので、基を正規化して `Ty::refined` で包み直す。述語は Lean と同じく正規化しない（Lean に述語の正規化が無い）。効果は `Eff.norm`（同 52 行）に合わせ、Fail の型を正規化した後に型の固定順序で整列して重複を除く |
| `Ty::base` | `fieldBase`（`formal/Benitoite/Release/Refinement/Surface/Basic.lean` 463 行） | 篩を外し、篩でなくなるまで繰り返す。`Ty::refined` の正規形では一度で芯になる |
| `Ty::shift_values` | `Ty.shiftV`（`formal/Benitoite/Release/Refinement/ValueShiftSyntax.lean` 9 行）、`Tel.shiftV`（同 32 行）、`shiftVTys`（同 35 行）、`Eff.shiftV`（同 38 行）、`Pred.shiftV`（同 46 行） | 下の「切れ目の数え方」のとおり |
| `Ty::bind_values` | `Ty.bind`（`formal/Benitoite/Release/Refinement/Context.lean` 441 行。`rawBind` の後に `norm`）、`Tel.rawBind`（同 420 行）、`Ty.rawBind` の `.refined`（同 414 行）、`SubstEnv.valuesOnly`（`formal/Benitoite/Release/Refinement/ValueSubst.lean`） | `rawBind` に当たる非公開の `bind_values_raw` を掛け、最後に `norm` を一度掛ける。引数 i の型は i 回、結果型と効果は n 回（n は引数の数）環境を持ち上げる（`Tel.rawBind` の `.param` が `θ.up` を使う形）。篩の述語は 1 回持ち上げる |
| `ValueEnv::lifted` | `upValues`（`formal/Benitoite/Release/Refinement/TermSyntax.lean` 156 行） | `0 ↦ some (.var 0)`、`i+1 ↦ (ν i).map (termBind (fun j => some (.var (j+1))))`。処理系では「先頭に `Bound(0)` の像を足し、既存の像を 1 だけ移し、`shift_rest` を 1 増やす」形になる（R10a.02 の「ValueEnv と Lean の termBind の対応」の族と同じ） |
| `Ty::has_refinement` | 直接の定義は無い（Rust の補助） | 篩型か、依存する `FnTy` が型のどこかにあるか。`is_dependent` は Lean の `Ty.foldFn` が `.fn` に畳まない条件に対応する |
| `FnTy::is_dependent` | `Ty.foldFn`（`formal/Benitoite/Release/Refinement/FunctionNormalForm.lean` 94 行）と `Tel.fnView?` | 引数 i の型で番号 `0..i`、結果型と効果で番号 `0..n` が自身の引数を指す。篩の束縛と入れ子の関数型の引数を越えた分だけ番号を足して判定する |

### 2.1 `FnTy` の切れ目の数え方と `Tel.shiftV`

Lean の `Ty.shiftV` の `.fn ns ps r e` は、引数をすべて同じ切れ目 `c` で移す。しかし処理系は `.fn` と `.dependentFn` をどちらも `FnTy` で表し、その `params` は Lean の `Ty.toTel` で `Tel` に写した形に当たる。`Ty.toTel` は引数 i を i 個の束縛の下に置き（`shiftVTys 1 0 ps` の繰り返し）、`Tel.shiftV` は `.param n a t => .param n (a.shiftV k c) (Tel.shiftV k (c+1) t)` である。したがって `FnTy` では次の切れ目を使う。

| 位置 | 切れ目 | Lean |
|---|---|---|
| 引数 i の型 | `cutoff + i` | `Tel.shiftV` の `.param`（`c` を引数ごとに 1 増やす） |
| 結果型と効果 | `cutoff + n` | `Tel.shiftV` の `.done`（n 回増えた `c`） |
| 篩型の基 | `cutoff` | `Ty.shiftV` の `.refined` の `a.shiftV k c` |
| 篩型の述語 | `cutoff + 1` | `Ty.shiftV` の `.refined` の `predBind (fun i => some (.var (if i < c+1 then i else i+k)))` |

引数 i の型の番号 `0..i` は、この関数型自身の引数を指すので `cutoff + i` より小さく、移されない。Lean の `.fn` の一様な切れ目 `c` を写すと、これらの番号まで移してしまい、`Tel` の形と食い違う。

### 2.2 `bind_values` の持ち上げと `upValues`

`Tel.rawBind` は `.param n a t => .param n (a.rawBind θ) (Tel.rawBind θ.up t)` である。処理系の `FnTy` は引数 i が i 個の束縛の下にあるので、引数 i には環境を i 回持ち上げたものを掛け、結果型と効果には n 回持ち上げたものを掛ける。`Ty.rawBind` の `.refined` は `predBind (upValues θ.values) p` なので、述語には 1 回持ち上げたものを掛ける。

`ValueEnv::lifted` は `upValues` の形をそのまま作る。像の項を 1 ずらすときに番号が `u32` に収まらない場合は、この関数が失敗を返せないため、R10a.02 の `shifted_image` と同じくその項を `Term::Integer(0)` にする（像を落として篩の条件を黙って消すことはしない）。`shift_rest` が増やせないときは上限に留め、範囲の外の番号の移動を `shifted_image` の桁あふれと同じく `Term::Integer(0)` にする。どちらも実際の番号は束縛の深さより十分小さく、この分岐は通らない。

## 3. テストの行と期待の求め方

`types::refine::tests::bind_values_shifts_under_refinement_binder` は、signatures.md 第2.1節の例の関数型を `FnTy` で作り、篩の中・篩の外・入れ子の篩の中・結果型の篩の中の番号を、`shift_values(3, 0)` と `bind_values` の結果で確かめる。外の値の番号は、像が持ち上がることを見るために、例の各位置に一つずつ足した（型の等号には使わない）。

`shift_values(3, 0)` の期待は、上の表の切れ目で「番号が切れ目以上なら 3 を足す」で求める。自身の引数の番号は切れ目より小さいので変わらない。

| 位置 | 2.1 の行 | 篩の中の項と番号 | 切れ目 | shift の後 | bind の後（像は `Integer(7)`） |
|---|---|---|---|---|---|
| 篩の中（引数 1 `n` の型の篩） | `xs` は 0 が篩の束縛なので `Bound(1)` | `xs` = `Bound(1)` | 0+1+1 = 2 | `Bound(1)`（2 未満） | `Bound(1)`（自身の引数） |
| 同上 | — | 外の値 = `Bound(2)` | 2 | `Bound(2+3)` = `Bound(5)` | `Integer(7)`（2 回持ち上げた像） |
| 篩の外（引数 2 `p` の型 `Bounded(n)` の展開後） | `n` は `Bound(1)` | `n` = `Bound(1)` | 0+2+1 = 3 | `Bound(1)`（3 未満） | `Bound(1)`（自身の引数） |
| 同上 | — | 外の値 = `Bound(3)` | 3 | `Bound(3+3)` = `Bound(6)` | `Integer(7)`（3 回持ち上げた像） |
| 入れ子の篩の中（引数 3 `q` の List の要素の篩） | `n` は 0 が `y`、1 が `p` なので `Bound(2)` | `n` = `Bound(2)` | 0+3+1 = 4 | `Bound(2)`（4 未満） | `Bound(2)`（自身の引数） |
| 同上 | — | 外の値 = `Bound(4)` | 4 | `Bound(4+3)` = `Bound(7)` | `Integer(7)`（4 回持ち上げた像） |
| 結果型の篩の中 | `n` は 0 が `ys`、1 が `q`、2 が `p` なので `Bound(3)` | `n` = `Bound(3)` | 0+4+1 = 5 | `Bound(3)`（5 未満） | `Bound(3)`（自身の引数） |
| 同上 | — | 外の値 = `Bound(5)` | 5 | `Bound(5+3)` = `Bound(8)` | `Integer(7)`（5 回持ち上げた像） |

`bind_values` の期待は、`ValueEnv { images: [Some(Integer(7))], shift_rest: 0 }` を、引数 i では i 回、述語ではさらに 1 回持ち上げた環境で求める。`lifted` を j 回掛けた環境は `images = [Bound(0), …, Bound(j-1), Integer(7)]`、`shift_rest = j` になるので、深さ j の外の値の番号は `Integer(7)` に写り、自身の引数の番号は `images` の先頭にあって `Bound` のまま残る。持ち上げを省くと、外の値が `Integer(7)` にならず、桁あふれの経路の `Bound` に落ちるので、テストは失敗する。

### 3.1 篩の外の行

`Ty` には篩型の述語の外に項を置く位置が無い（Lean の `Ty` も `.refined` の述語だけが `Pred` を持つ）。signatures.md 第2.1節の「篩の外」の行は、別名 `Bounded(n)` の値引数という**展開前の型の式**の位置であり、展開後の `Ty` では篩の中の番号になる。そこで、この行は別名の本体の型で確かめた。

- 引数 2 の位置の値引数は、呼び出し側では番号 0（篩の外）である。
- 別名の本体の篩の中では、その値は束縛を一つ越えて番号 1 になる（2.1 の表の 3 行目と同じ）。
- テストでは本体 `List[Integer]{xs | List.length(xs) = Bound(1)}` に `ValueEnv { images: [Some(Bound(0))], shift_rest: 0 }` を掛け、結果が `Bound(1)` になること（像の 0 が篩の束縛の下で 1 に持ち上がること）を確かめる。`shift_values(3, 0)` では、篩の述語の切れ目 0+1 で `Bound(1)` が `Bound(4)` になる（外の値の番号 0 が 3 になる）。持ち上げを省くと `Bound(0)` に落ちる。

この読み替えは Lean との食い違いではなく、`Ty` の表現に合わせたテストの行の対応である。signatures.md の行そのもの（展開前の値引数）を `Ty` の関数で直接試すことはできない。

### 3.2 他の二つのテスト

- `fn_without_bound_references_is_not_dependent`: 引数 0 の型の篩が外の値（篩の中の `Bound(1)`）だけを参照する `FnTy` が依存せず、2 番目の引数の篩が 1 番目の引数（`Bound(1)`）を参照する `FnTy` が依存することを確かめる。
- `substitution_flattens_nested_refinements`: `Ty::subst` で、型パラメータ `Ty::Param(0)` を基にした篩 `T{x | p}` の `T` に、篩型 `Integer{y | q}` を代入する。結果が一つの篩 `Integer{x | q and p}` になり、基に篩が残らず、述語が内側（`q`）を先にすることを確かめる（Lean の `refineNorm` の並び）。使った関数は `crates/benitoite/src/types/mod.rs` の `Ty::subst` である。

## 4. test-audit の作成時の関門

問いは detail.md 4.0 の文のまま写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。

### 4.1 `types::refine::tests::fn_without_bound_references_is_not_dependent`

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** `FnTy::is_dependent` が、Lean の `Ty.foldFn` が `.fn` に畳まない条件（自身の引数を参照すること）を、篩の束縛を越えた番号で判定する契約を守る。外の値だけを参照する型を依存と誤らず、1 番目の引数を参照する篩を依存と判定する。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。** 篩の束縛を数えずに番号をそのまま比べる（`Bound(1)` を自身の引数と見ない）、引数 i の自身の引数の範囲を `0..i` でなく `0..=i` にする、依存の判定を常に偽にする、のいずれかで失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。** 既存のテストは `Pred` の `shift`・`bind`・`check_sorts` と `Ty::refined` だけを扱い、`FnTy` の依存の判定を通らない。この判定はこの単位で足した新しい契約であり、主となる境界はこのテストである。
4. **本番のコードが必要としない差し込み口を要するか。** 要しない。公開の `FnTy` の欄と `is_dependent` だけを使い、テストのためのフラグ・ラッパー・引数を足していない。

### 4.2 `types::refine::tests::bind_values_shifts_under_refinement_binder`

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** `shift_values` が `Tel.shiftV` の切れ目（引数 i は `c+i`、結果型と効果は `c+n`、篩の述語は `c+1`）で移し、`bind_values` が `Tel.rawBind`・`upValues` と同じく束縛を越えるごとに環境を持ち上げる契約を守る。自身の引数は移さず・置き換えず、外の値だけを移し・像へ置き換える。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。** 引数の移動を Lean の `.fn` の一様な切れ目 `c` にする、篩の述語の切れ目を `c+1` でなく `c` にする、`bind_values` で引数・篩の束縛の分の持ち上げを省く、像の番号を移さずに先頭へ足す、のいずれかで失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。** `shift_then_bind_matches_lean_predbind_examples` は `Term`・`Pred` の `shift`・`bind` を単体で確かめるが、`Ty` の `FnTy` の切れ目と `ValueEnv` の持ち上げを通らない。切れ目と持ち上げの主となる境界はこのテストである。表の形の行として、四つの位置と外の値の行を一つの関数に並べた。
4. **本番のコードが必要としない差し込み口を要するか。** 要しない。公開の `Ty`・`FnTy`・`ValueEnv` の欄と、`Ty::refined`・`FnTy` だけを使う。テストのための可視性の拡大や引数は足していない（`ValueEnv::lifted` は本番の `bind_values` が使う）。

### 4.3 `types::refine::tests::substitution_flattens_nested_refinements`

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 型パラメータを篩型で置き換える `Ty::subst` が結果を `Ty::refined` で作り直し、基が篩型になった場合に一つの篩へ平坦化し、述語を内側（`q`）から外側（`p`）の順に並べる契約を守る（Lean の `refineNorm`）。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。** `subst` が基の置換結果を篩型のまま包んで二重の篩にする、述語の順を外側から先にする、`Ty::refined` を通さずに `RefinedTy` を組み立てる（正規形を破る）、のいずれかで失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。** `refined_flattens_nested_refinements` は `Ty::refined` に直接入れ子の篩を渡して平坦化を確かめるが、型パラメータの置換の経路を通らない。置換の後に平坦化されることは `Ty::subst` の契約であり、主となる境界はこのテストである。
4. **本番のコードが必要としない差し込み口を要するか。** 要しない。公開の `Ty::subst`・`Ty::refined`・`TypeArg` と `Ty` の導出の等号だけを使う。

## 5. 途中の検査

すべてリポジトリの根で実行した。

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 19.10s` |
| `cargo test -p benitoite --lib -- --exact types::refine::tests::fn_without_bound_references_is_not_dependent` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1426 filtered out; finished in 0.00s` |
| `cargo test -p benitoite --lib -- --exact types::refine::tests::bind_values_shifts_under_refinement_binder` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1426 filtered out; finished in 0.00s` |
| `cargo test -p benitoite --lib -- --exact types::refine::tests::substitution_flattens_nested_refinements` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1426 filtered out; finished in 0.00s` |
| `cargo test -p benitoite --lib types::` | 0 | `test result: ok. 46 passed; 0 failed; 0 ignored; 0 measured; 1381 filtered out; finished in 0.36s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし（`Finished \`dev\` profile ... in 5.39s`） |
| `cargo fmt --all -- --check` | 0 | 差分なし |
| `git diff 8e99e38fe3bfe0fe71098892dacd464f2edea862 -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 1 | 0 行（`grep` が一致なしで終了 1） |

途中で二つ直した。

1. テストの `p` の期待を `And(And(0 <= i, i < n), 外)` と書いたが、`Ty::refined` は連言を右入れ子に組み直すので、実際は `And(0 <= i, And(i < n, 外))` になる。期待を右入れ子に直した。
2. clippy が `ValueEnv::lifted` の `manual_map` と、テストの補助の `match` の `wildcard_enum_match_arm` を指摘した。`Option::map` と、`Ty` の全ての場合を並べた腕に直した。

## 6. 計画からのずれと申し送り

### 6.1 ずれ

1. **「篩の外」の行の確かめ方。** 第3.1節のとおり、`Ty` に篩の述語の外の項を置く位置が無いので、signatures.md 第2.1節の「篩の外」の行（別名の値引数の番号 0）は、別名の本体の型への `bind_values` と `shift_values` で確かめた。Lean との食い違いではない。
2. **`Ty::norm` は効果の Fail の型も整列・重複除去する。** signatures.md 第2.2節の文は「子へ再帰して篩型を作り直す」とだけ書くが、Lean の `Ty.norm` は `Eff.norm` を通して Fail を `sortUnique` する。`EffectSet::failures` の「型の固定順序で整列し、重複を持たない」不変条件を保つため、Lean に合わせて整列・重複除去も行った。
3. **`is_dependent` は入れ子の関数型の引数も数える。** 引数の型の中に入れ子の関数型がある場合、その引数を越えた番号の分だけ足して、外側の関数型の引数への参照を判定する。単純に引数 i の型の番号 `< i` だけを見ると、入れ子の関数型の中の参照を取りこぼすためである。

### 6.2 申し送り

- R10a.06 へ: 推論の型 `ITy` の確定（zonk）と逆の写しでは、`FnTy` の引数 i を `c+i`、結果型と効果を `c+n`、篩の述語を `c+1` で移すこと。`Ty::shift_values`・`bind_values` と同じ数え方である。
- R10a.22 へ: 別名の展開では、値引数の置換に `Ty::bind_values` を使い、束縛名は `Ty::refined` が保つこと。値引数の数だけ引数を越えるので、`FnTy` の引数の型では `ValueEnv` が自動で持ち上がる。
- R10b へ: `has_refinement` は、篩の含意の義務を作る型の判定に使える。依存の無い `FnTy` の中の篩も辿る。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 8e99e38fe3bfe0fe71098892dacd464f2edea862 --test golden`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 選んだ単位 | fmt・lint_default・lib_default・tests_related（golden）・source_rules・skill_generated・spec_tally |
| 終了状態 | 0（selected checks passed）。lib 1,405 件成功・22 件 ignored、golden 2 件成功 |
| 外側の時間・最大常駐量 | 151.27 秒・1,621,295,104 バイト |
| ヒープの検査 | 対象外。`types/` だけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |
