# R10a.A-fix の結果

2026-11-09。独立レビュー RV-R10a.A（重大1・中2・軽4・情報3）への処置と、了承された案 (b) による中-2 の処置である。基準 B_WORK = `73dd99c520caaa720971c6f3bf0579d15621a80a`、ブランチ `m014/r10a-a-fix`。触ったのは `<repo>/crates/benitoite/src/types/refine.rs`・`types/mod.rs`・`typeck/solve.rs`・`typeck/effects/special.rs` と `<repo>/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/signatures.md` 第1節、このファイルである。レビューの記録は直していない。

## 1. 所見ごとの処置

| 所見 | 重さ | 処置 | 内容 |
|---|---|---|---|
| 重大-1 位置の中の変数の像が `None` のとき | 重大 | 直した | `Term::bind_opt`（非公開、Lean の `termBind?`）と `ValueEnv::image_opt` を置き、`bind` は最上位で `bind_opt(..).unwrap_or(Term::Integer(0))`、`bind_slots` は `slot.and_then(bind_opt)`（Lean の `slotBind`）にした。`Field`・`Measure`・`Add`・`Neg`・`Scale` の子は `bind`（同じく `getD 0`）のまま。テストの列・集合の期待を直し、位置の中の像の無い変数の行を列・対応・集合・データに一行ずつ足した。signatures.md 第1節の `bind` の文を直した |
| 中-1 `check_sorts` が位置の中の変数を見ない | 中 | 直した | `Term::check_references` を置き、Lean の `Term.VarsIn` と同じ範囲（`Var`、`Field`・`Measure`・`Neg`・`Scale` の子、`Add` の両辺、列・対応・集合・データの位置）を辿る。`sort_checked` の列・対応・集合・データの腕で `check_references` を呼ぶ。位置の項の sort は見ない（Lean の `Term.Shape` が要求しない）。テスト `check_sorts_requires_variables_inside_values` を足した |
| 中-2 長い `And`・`Or` の連なりと導出の再帰 | 中 | 直した | 前の依頼で案 (b) の根拠を調べ、了承された続きで `Pred` の `Clone`・`PartialEq`・`Eq`・`Hash`・`PartialOrd`・`Ord`・`Debug`・`Drop` を手書きし、`show_pred` も積み重ねで描く形にした。第4節に実装とテストを記す |
| 軽-1 届かない経路で制約を黙って捨てる腕 | 軽 | 直した | `solve.rs` の `bounds` に `BoundKind`（`Set(TySet)`・`Equality`・`Key`）を置き、集合を持つのは `Set` だけにして、`Bound::Set` と集合の無い組を型で消した。`effects/special.rs` は `SpecialConstraint`（`Try`・`Resource`）を置き、入口で他の制約を保留へ戻す。制約を捨てる `continue` は残っていない |
| 軽-2 `Term::Add` の連なり | 軽 | コードは直さない（指示どおり） | 第3.5節に調べた。連なりは構文の入れ子の上限で抑えられるので、いまの再帰で足りる |
| 軽-3 表示の関数の文言の断片 | 軽 | 直した | `types/mod.rs` の `text` に幅の名前・`" => "`・`" + "`・`" * "`・`"-"` の定数と、`Float64(0x…)`・`Float32(0x…)`・`#bytes[…]`・十進の表示の関数を置き、`show_pred`・`show_term` から使う。出力の字面は変えていない |
| 軽-4 `check_chain` が右の葉の誤りを先に返す | 軽 | 直した | 連なりを右・左の順に積み、取り出しを左・右にした。受理するかどうかは変わらず（`Pred.Sorted` は命題）、誤りの位置が Lean の連言を左から読む順になる |
| 情報-1 篩型と篩の無い型の混合 | 情報 | 申し送りに記した | 群 E で `equal` が篩型を受ける箇所（`INT_DIV`・`bind`・`bind_head`）の一覧を作り、部分型の義務へ回すか基で比べるかを決める（第7節） |
| 情報-2 篩の義務の出口が無い | 情報 | 申し送りに記した | R10a.28 で、解決の終わりに残った `Refine` を全て `refine_obligations` へ移し、捨てる経路が無いことをテストで確かめる（第7節） |
| 情報-3 型パラメータと範囲の置換が値の番号を移さない | 情報 | 反映した | `Ty::subst` の `///` に、置換する型が外の値の束縛を参照しないときだけ番号が正しいことと、型引数の捕獲を断る規則がこの前提を保つことを書いた |
| 情報 確かめた対応 | 情報 | 処置なし | レビューが Lean と一致を確かめた点は、こちらでも `Ty::refined`・`bind_values`・`FnTy` の番号・`check_sorts` の各腕を読んで一致を確かめた（第2節） |

## 2. Lean と照らした点

- `TermSyntax.lean` の `termBind?` は `Var i` を `ν i` のまま返し、`listValue`・`mapValue`・`setValue`・`dataValue` の位置を `bindSlots`（`slotBind`）で写す。`field`・`measure`・`add`・`neg`・`scale` の子だけ `(termBind? ν t).getD (.integer 0)` を使い、公開の `termBind` も最上位で `getD (.integer 0)` をする。処理系の `bind_opt`・`bind_slots`・`bind` をこの形に合わせた。
- `ValueEnv::lifted` は明示の `None` を `None` のまま保ち、像の範囲の外の番号を `shift_rest` で移す。Lean の `upValues` の `(ν i).map …` と同じであり、重大-1 の食い違いは位置の写しだけであった。
- `Context.lean` の `Term.HasSort Γ t s` は `t.References Γ ∧ t.Shape Γ s`、`Term.References` は `Term.VarsIn Γ.Readable` である。`Term.VarsIn` は列・対応・集合・データの位置の中の変数も辿るが、`Term.Shape` はそれらの位置の sort を見ない。処理系の `check_references` は変数の有無だけを確かめ、位置の項の sort は見ないようにした。
- `Pred.Sorted` の連言は左から読む並びである。`check_chain` の積む順を直し、最初の誤りを左の葉から返すようにした。`extend_conjuncts` の並びとも一致する。
- `Surface/Basic.lean` の `RecordDecl.refinement` は、全ての欄の `fieldPreds` を `foldr .and .truth` で一つの述語にまとめる。中-2 の「どれだけ長い連なりができうるか」の根拠に使った（第3.3節）。
- 中-1 の `ArgSlot` は、型の中の de Bruijn 番号でも本体の局所でもないので、`check_references` でも `UnboundVar` を返す。sort の検査の既存の扱いと同じである。

## 3. 中-2 の前提の調べ

### 3.1 構文解析器は二項演算の連なりを深さに数えるか

数える。`<repo>/crates/benitoite/src/syntax/parser/exprs.rs` の `parse_bp` と `continue_bp` が、左結合の二項演算を `while` で読み、演算子を一つ読むたびに `height = child(height)` として `p.enter(height)` を呼ぶ。`crates/benitoite/src/syntax/parser/mod.rs` の `Parser::enter` が `MAX_DEPTH = 1000` を超えたときに E0208 を報告して打ち切る。`child` は親の深さに 1 を加える関数である。

`and` と `or` は `exprs.rs` の `OPERATORS` に通常の二項演算子として並び（`KwOr` が 20、`KwAnd` が 30）、`+` も同じ表（50）にある。したがって、一つの式の中の `a and b and c …` も `a + b + c …` も、演算子の数だけ深さが増え、`MAX_DEPTH` で止まる。

既存のテスト `syntax::parser::tests::nesting_and_sequence_limits_use_the_default_test_thread_stack` の「operator chain」は、`x + x + …` の演算子 997 個を受理し、998 個を E0208 で拒否する。このテストを実行して成功を確かめた。`examples/stack_probe/support.rs` の形 `binary-left` も、構文解析器が数える深さを `k = 1`、`c = 4` としており、「演算子ごとに一段」と記している。

### 3.2 既存の AST と中間表現は長い連なりをどう扱うか

- AST の二項演算は `Expr::Binary(BinaryExpr { lhs: Box<Expr>, rhs: Box<Expr> })` で、`Clone` と `Drop` は導出のままである。ただし構文解析器が連なりの長さを深さに数えるので、AST の入れ子は `MAX_DEPTH` で抑えられる。
- 中間表現の脱糖 `ir/desugar/exprs.rs` の `binary` は左の子を再帰で辿るが、これも構文解析器の上限に抑えられる。`pipeline::tests::stages_fit_the_measured_stack_through_deep_operators` は `binary-left`・`binary-right` を `MAX_DEPTH` の深さで作り、16 MiB のスレッドで全段と破棄を通す。このテストを実行して成功を確かめた。
- 長い連言のテスト `types::refine::tests::long_conjunction_is_walked_without_recursion` は、もとは `shift`・`bind`・`check_sorts` が連なりをループで下りることを確かめ、最後に `dismantle` で `Box` の入れ子をループでほどいてから捨てていた。これは導出の `Drop` が連なりの長さだけ再帰するためであった。いまは `Pred` の手書きの `Drop` が同じ役目を持つので、`dismantle` は消した（第4.4節）。
- したがって、AST と IR の再帰は構文の上限の内側で足りている。`Pred` の連なりだけが構文の上限を超えて作られうる。

### 3.3 篩の述語の連言はどこからどれだけ長くできるか

`Ty::refined` は、基が篩型なら芯へ平坦化し、内側の篩の述語を `extend_conjuncts` で集めて `and_of_conjuncts` で右入れ子の一つの連言に組み直す（`types/mod.rs`、Lean の `Ty.refineNorm`）。連なりの長さは、平坦化する前に重なった篩の層の数と、それぞれの述語の `and` の葉の数の和になる。

ソースからこの層が増える形は二つある。

1. **record の全体の篩**。Lean の `RecordDecl.refinement`（`Surface/Basic.lean`）は、全ての欄の型の篩 (`fieldPreds`) を欄ごとに record 全体の値の観測へ写し、`foldr .and .truth` で一つの述語にする。欄が N 個あり、それぞれの型に篩があれば、一つの連言が約 N 葉になる。record 宣言の欄は `syntax/parser/items.rs` の `parse_record_decl` が一行ずつ `child(depth)` で読み、欄の位置で深さを増やさない（並びの要素のように `nth_child` を使わない）。したがって N は `MAX_DEPTH` に数えられず、ソースの大きさ（`base/source.rs` の `MAX_SOURCE_BYTES = 256 MiB`）だけに抑えられる。R10a.24 は Lean の `RecordDecl.refinement` と同じ形を作る予定である（`r10a/detail.md` 第4.1節）。
2. **別名の連鎖**。`type A1 = Integer{x | p1}`、`type A2 = A1{y | p2}` … のように、篩を付けた別名を次の別名の基にすると、`Ty::refined` の平坦化で層が一つずつ増える。別名の宣言の数も構文の入れ子に数えられない。ただし、処理系は別名ごとに型をキャッシュするので、N 層を作ると葉の複製が O(N²) になり、スタックより先に時間と記憶域が厳しくなる。record の欄の形は O(N) で連なりを作れるので、こちらが決定的である。

`typeck/limits.rs` の `TypeBudget::substituted` は「型の大きさは基で測る。述語は構文の上限で抑える」としている。この前提は、一つの型の式に書いた述語については成り立つが、record の欄の和と別名の連鎖については成り立たない。

### 3.4 結論

**案 (b)** を採る。連なりの長さは構文の入れ子の上限では抑えられない。record の欄の数だけ連言の葉が増え、その数は `MAX_DEPTH` ではなくソースの大きさに比例する。R10a.24 で record の全体の篩を作る前に、`Pred` の導出の `Drop`・`Clone`・`PartialEq`・`Hash`・`Ord`・`Debug` と `show_pred` を、連なりの長さで再帰しない形にしておく必要がある。この続きで実装した（第4節）。

### 3.5 軽-2 `Term::Add` の連なり

`Term::Add` は、一つの式の中の `a + b + c …` の `+` を一つずつ入れ子にしたものである。`+` は `exprs.rs` の `OPERATORS` にあり、`continue_bp` が演算子ごとに深さを増やすので、連なりの長さは `MAX_DEPTH` で抑えられる。record の欄や別名の展開のように、複数の宣言の篩を一つの `Add` にまとめる経路は無い（R10a.17 の述語の写しも、ソースの `+` をそのまま `Term::Add` にする予定である）。したがって `Term::Add` を辿る `shift`・`bind`・`sort_checked`・`term_bytes`・`term_references_own_values`・`show_term` の再帰は、いまの構文の上限の内側で足りる。連なりをループで下りる変更は行っていない。

## 4. 中-2 の処置（追記）

### 4.1 手書きにした trait と関数

`Pred` の導出をやめ、次の実装を `types/refine.rs` に置いた。

| 項目 | 実装 | 連なりの扱い |
|---|---|---|
| `Drop` | `impl Drop for Pred` と `take_pred_children` | `And`・`Or`・`Not` の子を `True` に置き換えて `Vec` へ積み、各節点は子を持たない形で落とす |
| `Clone` | `impl Clone for Pred`・`CloneFrame`・`clone_pred_spine` | 左を写し終えた相手 `Awaiting { left }` と、まだ写していない右 `Sibling { right }`、`Not` を積み重ねの節に持つ。結果の並びを数で対応させないので、`values.pop()` の崩れと `Pred::True` の逃げ道が無い |
| `PartialEq`・`Eq` | `impl PartialEq for Pred`・`impl Eq for Pred` と `eq_pred_leaf` | `(Pred, Pred)` の組を `Vec` に積み、連なりを左から比べる |
| `PartialOrd`・`Ord` | `impl PartialOrd for Pred`・`impl Ord for Pred` と `cmp_pred_leaf`・`pred_rank` | 構成子の宣言順の番号を比べ、連なりは左右の子を順に比べる |
| `Hash` | `impl Hash for Pred` と `hash_pred_leaf`・`pred_rank` | 節点ごとに構成子の番号を書き、連なりは左から欄を書く |
| `Debug` | `impl fmt::Debug for Pred` と `debug_pred_leaf` | 節点と区切りの `Vec` を積み、連なりを再帰せずに書く |
| 表示 | `show_pred`・`show_pred_leaf`（`types/mod.rs`） | `And`・`Or`・`Not` を仕事の `Vec` で書く。`show_connective` は消した |

`Term` は導出のままにした。`Term::Add`・`Field`・`Measure` の入れ子は第3.5節のとおり構文の上限で抑えられ、葉の中の `Term` の比較・写しは `Term` の導出に任せてよい。`RefinedTy` や `IRefinedTy` のように `Pred` を欄に含む型の導出は、`Pred` の手書きの実装を呼ぶので変えていない。`Pred` の導出の `Debug` と同じ字面になるよう、葉は `debug_tuple`・`debug_struct` で書いた（同じ字面は要求されていないが、既存の出力を変えないため）。

### 4.2 導出の意味を保ったことの確かめ方

- `pred_rank` は `Pred` の構成子の宣言順（`True` から `Not` まで）の番号を返す。`PartialEq`・`Ord`・`Hash` はこの番号を先に比べる・書くので、導出が構成子を区別する順序と同じになる。
- `eq_pred_leaf`・`cmp_pred_leaf`・`hash_pred_leaf` は、`Eq`・`Le`・`Lt` の左右、`Compare` の `sort`・`op`・`left`・`right`、`FloatClass` の `width`・`class`・`value`、`CharactersIn` の `text`・`lo`・`hi`、`Member` の `kind`・`value`・`range`、`ConstructorIs` の `value`・`constructor` を、欄の宣言の順に比べる・hash する。`DecimalRepresented` と `True`・`False` も同じである。
- `Hash` は構成子の番号を `u8` で書いてから欄を書く。導出の hash 値そのものとは一致しないが、`a == b` なら同じ順序で同じ値を書くので hash は一致する。この一致性をテストで確かめた。
- `PartialOrd` は `Some(self.cmp(other))` とし、導出の全順序と同じ結果にした。
- `Debug` は葉を `debug_tuple`・`debug_struct` で書き、連なりは `And(`・`, `・`)` を積み重ねで書く。導出の `Debug` と同じ形になる。`debug_pred_leaf` の `And`・`Or`・`Not` の腕は積み重ねが使うので届かないが、届いた場合の字面を本物の述語と取り違えない `"<chain>"` にし、`debug_assert!` の文も「連なりは積み重ねで書くので、この腕へは来ない」とした。
- `Clone` は木の形をそのまま写す（連なりの向きも変えない）。組み直しは `CloneFrame::Awaiting { left }`・`CloneFrame::Sibling { right }`・`CloneFrame::Not` を積み重ねの節に持ち、結果の並びを数で対応させない。そのため、`values.pop()` が `None` になる経路も、`debug_assert!` の後で `Pred::True` を返す逃げ道も無い。連なりを葉として写す腕も `clone_pred_spine` に持たせていない。
- `Drop` は全ての節点と葉を一度ずつ落とす。
- 既存の `shift`・`bind`・`check_sorts` の積み重ねの補助（`map_chain`・`bind_chain`・`check_chain`・`chain_children`）は振る舞いを変えずに残した。共通の「葉の列挙」へのまとめは、振る舞いを変えないことを優先して行っていない（依頼で「まとめてよい」とされていた任意の項目）。

### 4.3 テスト

**`long_conjunction_is_walked_without_recursion`（変更）**。テストの中の `dismantle` を消し、左右の両方の向きで 10 万個（`gc-stress` では 1/100 の 1,000 個）の連なりを、`shift`・`bind`・`check_sorts` に加えて `clone`・`==`・`cmp`・`partial_cmp`・`hash`・`format!("{:?}")`・`Ty::refined` を通した表示・`drop` に掛ける形にした。`drop` は `cloned`・`debug`・`shown`・`ty`・`original`・`shifted`・`bound` を明示的に落として確かめる。`Ty::refined` の表示は `Integer{` で始まること、`Debug` は `And(` で始まること、`clone` は元と同じ葉の並びを持つことを確かめる。

**`handwritten_traits_agree_with_structural_order`（新規）**。小さな述語の組について、手書きの `PartialEq`・`Ord`・`PartialOrd` の結果を、構成子と欄の宣言の順で比べた期待の表と照らす。各行で `right.cmp(&left)` が期待の逆順、`cmp` の `Equal` と `==` が一致することも確かめる。`a == b` の行では `Hash` が一致することを確かめる。表の行は次のとおりである（`a = Eq(x,1)`、`b = Eq(x,2)`、`c = Le(x,1)`）。

| 左 | 右 | 期待 | 確かめたこと |
|---|---|---|---|
| `True` | `False` | `Less` | 構成子の宣言順 |
| `Eq(x,1)` | `Eq(x,2)` | `Less` | 欄（右の項）の順 |
| `Eq(x,1)` | `Le(x,1)` | `Less` | 構成子の宣言順 |
| `And(a,b)` | `Or(a,b)` | `Less` | 構成子の宣言順 |
| `Compare{Float64,Eq,x,1}` | `Compare{Float64,Ne,x,1}` | `Less` | 欄 `op` の順 |
| `CharactersIn{"a",'a','z'}` | `CharactersIn{"a",'a','y'}` | `Greater` | 欄 `hi` の順 |
| `Member{Path,x,Top}` | `Member{Host,x,Top}` | `Less` | 欄 `kind` の順 |
| `ConstructorIs{x,1}` | `ConstructorIs{x,2}` | `Less` | 欄 `constructor` の順 |
| `Not(a)` | `Not(b)` | `Less` | 連なりの子の順 |
| `And(And(a,b),c)` | `And(a,And(b,c))` | `Greater` | 連なりの向き（木の形）の違い |
| `And(a,b)` | `And(a,c)` | `Less` | 連なりの右の葉の順 |
| `left_chain.clone()` | `left_chain.clone()` | `Equal` | 等しい連なりと hash の一致 |

## 5. 途中の検査

作業ディレクトリの根で実行した。`scripts/check.sh --level work` は取りまとめが実行するので、ここでは実行していない。

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 成功（`Finished dev profile`、0.07 秒。直前のビルドのキャッシュ） |
| `cargo test -p benitoite --lib types::` | `test result: ok. 48 passed; 0 failed; 0 ignored`（1.08 秒） |
| `cargo test -p benitoite --lib -- --exact types::refine::tests::long_conjunction_is_walked_without_recursion` | `test result: ok. 1 passed; 0 failed`（1.09 秒） |
| `cargo test -p benitoite --lib -- --exact types::refine::tests::handwritten_traits_agree_with_structural_order` | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact types::refine::tests::shift_then_bind_matches_lean_predbind_examples` | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib -- --exact types::refine::tests::check_sorts_requires_variables_inside_values` | `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib typeck::` | `test result: ok. 227 passed; 0 failed; 1 ignored`（37.51 秒） |
| `cargo test -p benitoite --lib --features gc-stress -- --exact types::refine::tests::long_conjunction_is_walked_without_recursion` | `test result: ok. 1 passed; 0 failed`（0.02 秒。コンパイルを含む外側の時間 14.75 秒） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 成功（`Finished dev profile`、0.18 秒） |
| `cargo fmt --all -- --check` | 差分なし（`cargo fmt --all` の適用後に再確認） |
| `git diff 73dd99c520caaa720971c6f3bf0579d15621a80a -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 一致 0 行（grep の終了状態 1） |

中-2 の根拠として、次の二つも前の依頼で実行し、成功を確かめた。

| コマンド | 結果 |
|---|---|
| `cargo test -p benitoite --lib -- --exact syntax::parser::tests::nesting_and_sequence_limits_use_the_default_test_thread_stack` | `test result: ok. 1 passed; 0 failed`（0.16 秒） |
| `cargo test -p benitoite --lib -- --exact pipeline::tests::stages_fit_the_measured_stack_through_deep_operators` | `test result: ok. 1 passed; 0 failed`（1.17 秒） |

20 分を超えたコマンドは無い。

## 6. test-audit の作成時の関門

新規のテストは `types::refine::tests::handwritten_traits_agree_with_structural_order`、変更したテストは `types::refine::tests::long_conjunction_is_walked_without_recursion` である。

### `handwritten_traits_agree_with_structural_order`

1. **どの観察可能な振る舞い、不変条件、独立した契約を守るか**: `Pred` の手書きの `PartialEq`・`Ord`・`PartialOrd`・`Hash` が、導出のときの構成子と欄の宣言の順による構造の等号・順序を保つ契約を守る。`a == b` なら hash が一致し、`cmp` の `Equal` と `==` が一致することも守る。
2. **どんな現実的な退行で失敗するか**: `pred_rank` の構成子の順を入れ替える、葉の欄の比較を落とす・順を変える、`PartialEq` を葉だけで比べる、`Hash` で欄を書き落とす、`PartialOrd` を `Ord` と別の規則にする、といった退行で、該当する行が失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか**: `binder_names_do_not_affect_equality` は `BinderName` の等号・hash だけを見る。`refined_flattens_nested_refinements` は `Ty` の等号と hash を見るが、`Pred` の構成子・欄の順序は表で確かめていない。`shift_then_bind_matches_lean_predbind_examples` は `bind` と `shift` だけで `Ord`・`Hash` を使わない。構成子と欄の順序を一行ずつ確かめる表が無かった。
4. **本番のコードが必要としない差し込み口を要するか**: 要さない。公開の `Pred` とテストの `hash_of` だけを使い、公開の範囲・フラグ・ラッパー・注入の引数を増やしていない。

### `long_conjunction_is_walked_without_recursion`（変更）

- 守る契約: 本番の `Clone`・`PartialEq`・`Ord`・`PartialOrd`・`Hash`・`Debug`・表示・`Drop` が、左右どちらの向きの長い連なりも再帰で辿らない。10 万個（`gc-stress` では 1,000 個）でスタックが溢れない。
- 失敗する退行: これらの trait や表示を導出に戻す、`Drop` を既定に戻す、連なりの片方の向きの仕事を積み忘れる、`Clone` が連なりの向きを変える、といった退行で、スタックの溢れか `assert_chain` の不一致になる。
- 既存のテストがその失敗を捕まえないのはなぜか: 変更前のテストは `shift`・`bind`・`check_sorts` だけを長い連なりに掛け、最後に `dismantle` で手動でほどいていた。本番の trait・表示・`Drop` は長い連なりで通していなかった。
- 差し込み口は要さない（既存の `Pred`・`Ty::refined`・`Ty::show` を使う）。

監査としての報告は次のとおりである。消したテストは無い（`dismantle` はテストの補助で、本番の `Drop` が同じ役目を持つため消した）。本番のコードは、`Pred` の連なりを扱う手書きの実装を加え、`BoundKind` と `SpecialConstraint` で不可能な組を型で消した。テストのためだけの公開の範囲・大域の値・ラッパーは増やしていない。候補として残したテストは無い。実行した検査は第5節のとおりで、本番の 4 ファイルは 1,118 行を足して 147 行を消した（`git diff --stat`）。次は record の篩を入れる段である。

## 7. 計画からのずれと申し送り

### 計画からのずれ

- 中-2 は前の依頼ではコードを直さず、この続きで案 (b) を実装した。軽-2 は引き続きコードを直していない（構文の上限で足りる）。
- 手書きの `Clone` は、取りまとめの指摘で `values.pop()` が `None` のときの `debug_assert!` と `Pred::True` の逃げ道を消し、`bind_chain` の `ChainFrame` と同じく、組み直しの相手を積み重ねの節に持つ形に直した。
- 軽-4 は受理するかどうかが変わらない（診断の位置だけ）ため、テストは足していない。
- 情報-3 を `Ty::subst` の文書コメントに反映した。これは所見が指す `types/mod.rs` の中の文書だけで、署名は変えていない。
- 既存の `shift`・`bind`・`check_sorts` の積み重ねの補助は、任意の項目「まとめてよい」を採らず、振る舞いを変えないことを優先してそのまま残した。
- 検査は依頼の指定に加えて、中-2 の根拠として parser の深さのテストと pipeline の深い演算子のテストを前の依頼で実行した。

### 申し送り

- **別名の連鎖**（第3.3節）も `Ty::refined` の平坦化で層を増やす。別名の展開を入れる R10a.22 の段で、連なりの長さの上限をどこに置くかを決める。`typeck/limits.rs` の `TypeBudget::substituted` の「述語は構文の上限で抑える」という前提は、record の欄と別名の連鎖については成り立たないので、コメントを直すか、前提を保つ検査を足す。
- **signatures.md 第11節 #1**（`TermVar` の三つの形）に、中-1 の修正で `ArgSlot` も位置の中では `UnboundVar` になることを書き添える。今回は第1節の文だけを触る指示なので、第11節は直していない。
- **情報-1**: 群 E で `equal` が篩型を受ける箇所（`TySet::INT_DIV` のほか、`bind`・`bind_head` の経路）の一覧を作り、部分型の義務へ回すか基で比べるかを決める。
- **情報-2**: R10a.28 で、解決の終わりに残った `Constraint::Refine` を全て `refine_obligations` へ移し、移さずに捨てる経路が無いことをテストで確かめる。今回の `effects/special.rs` の変更で、試行とリソースの解く段が `Refine` を持ち回ることは無くなった。
- **情報-3**: R10a.23 の型引数の捕獲の検査が、`Ty::subst` の「置換する型が外の値の束縛を参照しない」という前提を保つことを確かめる。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 73dd99c520caaa720971c6f3bf0579d15621a80a --test golden --test desugar_export --test coverage_export`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 選んだ単位 | fmt・lint_default・lib_default・tests_related（golden・desugar_export・coverage_export）・source_rules・skill_generated・spec_tally |
| 終了状態 | 0（selected checks passed）。lib 1,407 件成功・22 件 ignored。統合テストは 3・49・2 件成功 |
| 外側の時間・最大常駐量 | 172.41 秒・2,542,485,504 バイト |
| ヒープの検査 | 対象外。`types/` と `typeck/` だけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめの判断: 中-2 は担当の調べ（record の篩の連言は欄の数だけ長くなり、入れ子の上限で抑えられない）を受けて案 (b) とした。書ける形を変えず、実装を AGENTS.md「再帰の深さ」に合わせる処置なので、設計者には問わない。取りまとめの点検で、手書きの `Clone` が値の積み重ねの崩れの時にリリースのビルドで `Pred::True` を返していた点を、崩れようのない節の形へ直させた。
