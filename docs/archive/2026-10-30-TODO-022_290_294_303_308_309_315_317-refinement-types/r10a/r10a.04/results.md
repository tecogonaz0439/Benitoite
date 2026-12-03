# R10a.04 の結果

2026-11-09。確定した型 `Ty` に `Ty::Refined`・`RefinedTy`・`Ty::refined` を足し、arms.md の `Ty` の腕、型の表示、`ty_bytes` の述語の計数、`tests/`・`examples/` の腕をそろえた。

## 1. 基準と変えたファイル

- B_WORK: `2c0098b4289ab9ac5b983011246fb1b51db69461`
- ブランチ: `m014/r10a.04`
- 変えたファイル: 25。腕を足したファイルは arms.md の行の番号を添える。第5節の `tests/`・`examples/` は節の名前で示す。

| ファイル | arms.md | 内容 |
|---|---|---|
| `crates/benitoite/src/types/mod.rs` | 第1節 1〜7 | `Ty::Refined`・`RefinedTy`（欄は非公開）・`Ty::refined`・`show_ty` と述語の表示 |
| `crates/benitoite/src/types/refine.rs` | — | 連言の葉を集める `extend_conjuncts`、右入れ子に組み直す `and_of_conjuncts`、二つのテスト |
| `crates/benitoite/src/types/signature.rs` | 第1節 10・11 | 範囲変数の検査を基へ、具体化を篩を保って写す |
| `crates/benitoite/src/ir/decision.rs` | 第1節 12 | パターンの分岐を基の型で決める |
| `crates/benitoite/src/ir/check.rs` | 第1節 13〜18・20・22・23 | 篩型をコアの検査の処理系の不具合にする |
| `crates/benitoite/src/ir/decision/arena.rs` | 第1節 35（迷う） | `ty_bytes` を案 B（基と述語を数える）にし、述語の計数を足す |
| `crates/benitoite/src/ir/desugar/exprs.rs` | 第1節 32〜34 | 引数名と組み込みの型の番号を基へ委ねる |
| `crates/benitoite/src/runtime/assert.rs` | 第1節 36・37 | 型パラメータの検査を基へ、代入を篩を保って写す |
| `crates/benitoite/src/builtins/table.rs` | 第1節 38 | 標準署名に来た篩を既存の `None` で断る |
| `crates/benitoite/src/bytecode/codegen/emit.rs` | 第1節 39 | 等値のコード生成で処理系の不具合を返す |
| `crates/benitoite/src/external/types.rs` | 第1節 40・41 | 外部型の検査と構築を基へ委ねる |
| `crates/benitoite/src/external/expansion.rs` | 第1節 42・43 | 走査と依存の収集を基へ委ねる |
| `crates/benitoite/src/typeck/consts.rs` | 第1節 44 | 型パラメータの検査を基へ委ねる |
| `crates/benitoite/src/typeck/traits/collect.rs` | 第1節 45 | 同上 |
| `crates/benitoite/src/typeck/patterns.rs` | 第1節 47・48 | パターンの費用と形を基で決める |
| `crates/benitoite/src/typeck/limits.rs` | 第1節 49 | 置換した型の大きさを基で測る |
| `crates/benitoite/src/typeck/decls.rs` | 第1節 50〜53、ほか 1 箇所 | 子の収集・行・戻り値・要約を基へ委ねる。`has_param` は第3節を見よ |
| `crates/benitoite/src/typeck/context.rs` | 第1節 59〜61 | 修飾名と剛な型の名前を基へ、`Ty` から `ITy` への写しは第4節を見よ |
| `crates/benitoite/tests/coverage_export.rs` | 第5節 `gen_pat`・`ty_json`・`named_ty_json` | 基へ委ねる（`named_ty_json` は既存の panic のまま） |
| `crates/benitoite/tests/desugar_export/exchange.rs` | 第5節 `ty` | 篩型を処理系の不具合にする |
| `crates/benitoite/tests/desugar_export/builtins.rs` | 第5節 `opaque_arguments`・`remap_ty` | 基へ委ねる・篩を保って写す |
| `crates/benitoite/tests/desugar_export/named.rs` | 第5節 `well_formed` | 基へ委ねる |
| `crates/benitoite/examples/derive_inventory/mod.rs` | 第5節 `dependencies` | 基へ委ねる |
| `crates/benitoite/examples/derive_inventory/schema.rs` | 第5節 `ty` | 未対応の型として拒む |
| `crates/benitoite/examples/try_actions_inventory.rs` | 第5節 `inventory` | 効果を基の関数型から読む |

## 2. `Ty::refined` と Lean の `Ty.refineNorm` の照合

Lean の定義は `Ty.refineNorm a p = Ty.packRefinements a.core (a.refinementPredicates ++ p.conjuncts)` であり、`packRefinements` は空の並びなら芯を返し、空でなければ `Pred.ofConjuncts` を述語にした一つの篩を返す。`Pred.conjuncts` は `True` を消し、`And` を左右とも葉までほどき、`Or`・`Not` を葉として残す。`Pred.ofConjuncts` は `[p]` を `p`、`p :: q :: ps` を `And(p, ofConjuncts(q :: ps))` にする。

| 基 | `pred` | Lean の `Ty.refineNorm` | Rust の `Ty::refined` |
|---|---|---|---|
| 篩型でない | `True` | 芯（基）をそのまま返す | 葉が空なので基を返す |
| 篩型でない | `And` の連なり | 葉にほどく。すべて `True` なら基、葉があれば `基` の篩を一つ作る | 葉にほどく。空なら基、空でなければ `and_of_conjuncts` で右入れ子にして篩を一つ作る |
| 篩型でない | 葉（`True` 以外） | `基` の篩を一つ作り、述語をその葉にする | 葉が一つなので同じ述語の篩を一つ作る |
| 篩型 | `True` | 芯と基の述語の並びを取り、空でなければ一つの篩に組み直す | 基の篩を外側から内側へ辿り、芯と述語を内側から集める。述語が空でなければ外側の束縛名で一つの篩を作る |
| 篩型 | `And` の連なり | 基の述語の並びに葉を後ろへ足し、一つの篩に組み直す | 同じ。`And` の入れ子の向きによらず葉の順は内側を先、外側を後にする |
| 篩型 | 葉（`True` 以外） | 基の述語の並びに葉を後ろへ足し、一つの篩に組み直す | 同じ |

- 芯は `Ty.core` と同じく、篩をすべて外した型である。基の篩は正規形なので、その述語をほどいても同じ葉の並びになる。
- 束縛名は Lean に無い。Rust は外側の `binder` を使う。`BinderName` は等号・hash・順序に影響しないので、Lean の構造との差は型の等号に出ない。
- 述語の値の番号は移さない。番号を移すのは別名の展開・捕獲・依存する引数の単位である（arms.md 第0節）。
- 葉の収集と組み直しは、長い連なりで再帰しないよう、どちらも `Vec` の積み重ねとループで書いた。

## 3. arms.md に無かった `match`

コンパイラが示した未掲載の `match` は 0 である。ただし、`Ty::Refined` を足した後に clippy の `wildcard_enum_match_arm` が `crates/benitoite/src/typeck/decls.rs` の `has_param` の `_ => false` を指摘した。この関数は grep の `Ty::Rigid {` に現れないため arms.md の 61 行に入っていないが、篩型を黙って「型パラメータを含まない」としないため、次の腕を足した。

| ファイル:関数 | 振り分け | 理由 |
|---|---|---|
| `crates/benitoite/src/typeck/decls.rs` の `has_param` | 基へ委ねる | 型パラメータは基の型にだけ現れる |

なお、`src/ir/decision.rs` の `build_tree` では基の型を列へ戻してから同じ関数を呼び、`src/ir/desugar/exprs.rs` の引数名の腕でも基の `Fn` を見る小さな `match` を内側に置いた。どちらも arms.md の行の腕の実装の一部であり、新しい分類ではない。

## 4. 計画からのずれと申し送り

### 4.1 ずれ

1. **`typeck/context.rs` の `substitute`（`Ty` から `ITy` へ）は `ITy::Error` を返す。** arms.md 第1節 61 は「篩を保って写す（`ITy::Refined` を作る）」だが、`ITy::Refined` は R10a.06 で足す構成子であり、この単位では存在しない。推論の型に篩の構成子が入るまでの仮置きである。篩型を書く構文がまだ無いのでこの経路へは届かないが、`ITy::Error` はどの型とも等しいので、届けば診断なしに受理を広げる。R10a.06 で `ITy::Refined` を足したときに、篩を保つ腕へ置き換えること。
2. **`ty_bytes` は保守的に数える。** 述語の `Vec` の枠は `Option<Term>` の大きさで数え、各項の節点の分を引いて二重に数えない。`Arc<str>`・`Arc<[u8]>` は長さを足し、`scope::Range` は既存の `range_bytes`、対象の値は `scope::Target` の大きさとパス・ホスト名の文字列を足す。上限は既存の `add_bytes` と同じ `MAX_TABLE` で、桁あふれは `LowerError` にする。
3. **`show_ty` の述語の表示は内部の形の最小のものにした。** `True`・`False`・`and`・`or`・`not`・比較の演算子・measure の名前を出し、浮動小数点数の分類や範囲などは構成子の名前と最小の引数で示す。診断の文言の見直しは後の段で行う。

### 4.2 申し送り

- R10a.05 へ: `Ty::base`・`Ty::norm`・`shift_values`・`bind_values`・`has_refinement` を足すとき、`Ty::refined` が唯一の構築の入口であることを保つこと。`RefinedTy::into_parts` は基を写して作り直すための非公開の入口であり、取り出した後は必ず `Ty::refined` を通すこと。
- R10a.06 へ: `typeck/context.rs` の `substitute` を `ITy::Refined` を保つ腕へ置き換えること。今の `ITy::Error` は仮置きであり、どの型とも等しいので、届けば診断なしに受理を広げる。`equal_with_outer`・`zonk_checked`・`EffectConstraintKey` の腕も arms.md の `ITy` の表のとおりにすること。
- R10a.30 へ: 交換の書き出しは `Ty::Refined` を処理系の不具合にする。依存する `FnTy` はその依存が篩の述語の中の `TermVar::Bound` に現れるため、同じ腕で拒まれる。実際の依存する `FnTy` を使う入力で確かめること。
- R10b へ: `ty_bytes` は述語を数えるようにしたので、arms.md の「迷う」の案 A を前提にした申し送りは不要になった。

## 5. 途中の検査

すべてリポジトリの根で実行した。

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)` |
| `cargo test -p benitoite --lib -- --exact types::refine::tests::refined_drops_true_predicate` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1423 filtered out; finished in 0.00s` |
| `cargo test -p benitoite --lib -- --exact types::refine::tests::refined_flattens_nested_refinements` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1423 filtered out; finished in 0.00s` |
| `cargo test -p benitoite --lib types::` | 0 | `test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 1381 filtered out; finished in 0.37s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし |
| `cargo fmt --all -- --check` | 0 | 差分なし |
| `grep -rn 'RefinedTy {' crates/benitoite/src` | 0 | 3 行（下記） |
| `grep -rn 'base_mut' crates/benitoite/src` | 1 | 0 行 |
| `git diff 2c0098b4289ab9ac5b983011246fb1b51db69461 -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 1 | 0 行（`grep` が一致なしで終了 1） |

`RefinedTy {` の 3 行:

```text
crates/benitoite/src/types/mod.rs:298:pub struct RefinedTy {
crates/benitoite/src/types/mod.rs:304:impl RefinedTy {
crates/benitoite/src/types/mod.rs:760:        Ty::Refined(Box::new(RefinedTy {
```

追加で、腕を足した統合テストを実行した。`cargo test -p benitoite --test coverage_export --test desugar_export --test declarations` は終了 0 で、それぞれ `3 passed`・`33 passed`・`49 passed`（各 1 ignored）であった。

## 6. test-audit の作成時の関門

問いは detail.md 4.0 の文のまま写す。

### 6.1 `types::refine::tests::refined_drops_true_predicate`

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** `Ty::refined` が `True` の述語（`And(True, True)` のような `True` だけの連なりを含む）を落として基の型をそのまま返す契約を守る。D07 の正規形の「`True` を消す」に対応し、余計な篩を付けて型の等号・hash・表示を変えないことを確かめる。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。** 葉の収集が `True` を落とさずに残す、`and_of_conjuncts` が空の並びで `True` を返す、`Ty::refined` が常に `Ty::Refined` を作る、のいずれかで結果が基と等しくなくなり失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。** `Ty::refined` はこの単位で足した新しい入口であり、既存の `Pred::and`・`shift`・`bind` のテストは述語だけを扱い、型の構築を通らない。`True` を落とす契約の主となる境界はこのテストである。
4. **本番のコードが必要としない差し込み口を要するか。** 要しない。公開の `Ty::refined` と `Ty` の導出の等号だけを使い、テストのためのフラグ・ラッパー・引数を足していない。

### 6.2 `types::refine::tests::refined_flattens_nested_refinements`

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 篩型を基にした篩型が一つの篩へ平坦化されること、述語が「内側を先、外側を後」の右入れ子の `And` になること、束縛名だけが違う二つの結果が `==` で等しく `Hash` も同じになること、`And` の入れ子の向きが違う入力が同じ結果になることを守る。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。** 基の篩を平坦化せず入れ子のまま残す、述語の順を外側から先にする、`of_conjuncts` を左入れ子にする、`BinderName` の等号・hash を型の等号へ戻す、のいずれかで失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。** `binder_names_do_not_affect_equality` は `BinderName` と述語の組だけを見て、型の平坦化と `And` の向きを通らない。`Ty::refined` の平坦化はこの単位で新しく足した契約であり、主となる境界はこのテストである。
4. **本番のコードが必要としない差し込み口を要するか。** 要しない。公開の `Ty::refined`・`Ty` の導出の等号と hash・`BinderName` だけを使っている。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 2c0098b4289ab9ac5b983011246fb1b51db69461 --test golden --test desugar_export --test coverage_export`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 選んだ単位 | fmt・lint_default・lib_default・tests_related（golden・desugar_export・coverage_export）・source_rules・skill_generated・spec_tally |
| 終了状態 | 0（selected checks passed）。lib 1,402 件成功・22 件 ignored。統合テストは 3・49・2 件成功 |
| 外側の時間・最大常駐量 | 181.39 秒・2,545,401,856 バイト |
| ヒープの検査 | 対象外。`runtime/heap`・`vm`・`builtins/iface.rs` を変えず（`runtime/assert.rs` の型の置換の腕だけ）、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめの点検で三点を同じ担当の続きで直した。(1) 完了条件の grep に数えさせないための `#[rustfmt::skip]` を外し、条件の方を 3 行（定義・`impl RefinedTy`・構築）へ改めた。(2) 正規形の抜け道になる `RefinedTy::base_mut` を消し、持ち主ごと取り出して `Ty::refined` で作り直す形にした。(3) `typeck/context.rs` の `substitute` の `ITy::Error` の仮置きのコメントを実際の振る舞いに合わせた。この仮置きは R10a.06 の完了条件で置き換える（取りまとめが R10a.06 の依頼に入れる）。
