# RV-R10a.A: R10a の群 A（型の表現）の独立レビュー

2026-11-09。レビューの担当（Claude）。基準 `97f6d1dfed72462185e534f446496f7c5116894b`、対象 `73dd99c520caaa720971c6f3bf0579d15621a80a`。差分・各単位の results.md・`r10a/r10a.03/arms.md`・`r10a/detail.md`・`r10a/signatures.md` と、Lean の `formal/Benitoite/Release/Refinement/` の `TermSyntax.lean`・`Context.lean`・`ValueShiftSyntax.lean`・`RefinementNormalForm.lean`・`Conjunction.lean`・`Normalize.lean`・`FunctionNormalForm.lean`・`ScopeSyntax.lean` を読んだ。ビルドとテストは実行していない（依頼の条件）。以下の「読めば確定」は、定義を読み比べて確定した誤り、「要再現」は実行して確かめるべき振る舞いである。

## 観点 1: Lean との対応

### 重大-1: 列・対応・集合・データの値の位置の変数の像が `None` のとき、Lean は位置を `None` にするが、処理系は整数の 0 を置く（読めば確定）

- 場所: `crates/benitoite/src/types/refine.rs` の `bind_slots`（536 行付近）と `ValueEnv::image`。テスト `shift_then_bind_matches_lean_predbind_examples` の 1104〜1108 行と 1125〜1129 行の期待。
- 問題: Lean の `bindSlots` は各位置を `slotBind ν` で写し、`slotBind ν (some t) = termBind? ν t` である。`termBind? ν (.var i) = ν i` なので、位置に置かれた変数の像が `none` なら、位置は `none`（表していない値）になる。`getD (.integer 0)` が掛かるのは、`termBind` の最上位と、`field`・`measure`・`add`・`neg`・`scale` の子の位置だけである（`TermSyntax.lean` の `termBind?` 55〜76 行、`slotBind` 77〜79 行、`termBind` 85〜86 行）。処理系の `bind_slots` は `slot.as_ref().map(|term| term.bind(env))` で、`bind` が `image` の `Some(None) => Term::Integer(0)` を返すので、位置は `Some(Integer(0))` になる。
- 根拠の例: `env = { images: [Some(10), None], shift_rest: 1 }` で `ListValue([Some(var 0), None, Some(var 1)])` を写すと、Lean は `[some 10, none, none]`、処理系は `[Some(10), None, Some(0)]`。テストはこの処理系の値を「Lean の例」として期待しており、`SetValue([None, Some(var 1)])` の行も同じく誤っている。
- 影響: 「その要素を項として表していない」値が「要素が 0 の値」に変わる。列の値の等号や所属の判定の述語で、表していない要素を具体値として扱うので、篩の意味が Lean の `predBind` と変わる（事実として使えば強く、義務として使えば別の義務になる）。Lean の `predBind` についての定理（合成・同一性・意味の保存）を処理系へ写す根拠が、この位置で成り立たない。
- 修正案: Lean の `termBind?` に当たる非公開の `fn bind_opt(&self, env) -> Option<Term>` を置き、`Var(Bound(i))` は像が明示の `None` なら `None`、ほかは `Some(...)` を返す。`field`・`measure`・`add`・`neg`・`scale` の子は `bind_opt(..).unwrap_or(Term::Integer(0))`、公開の `bind` は最上位で同じく `unwrap_or(Term::Integer(0))`、`bind_slots` は `slot.as_ref().and_then(|t| t.bind_opt(env))` とする。テストの二行の期待を `None` に直し、`DataValue`・`MapValue` の位置にも像が `None` の変数を置く行を足す。signatures.md の `bind` の文（取りまとめの改め）にも「位置の中の明示の None の像は位置を None にする（slotBind）」を足す。
- 補足: `ValueEnv::lifted` は明示の `None` を `None` のまま保ち（`upValues` の `(ν i).map …` と同じ）、像の範囲の外の番号の扱い（`shift_rest`）も `upValues` と一致することを確かめた。食い違いは位置の写しだけである。

### 中-1: `check_sorts` が、列・対応・集合・データの値の位置の変数が文脈にあるかを確かめない（読めば確定）

- 場所: `refine.rs` の `Term::sort_checked` の `ListValue`・`MapValue`・`SetValue`・`DataValue` の腕（681〜685 行）。
- 問題: Lean の `Term.HasSort Γ t s` は `t.References Γ ∧ t.Shape Γ s` であり（`Context.lean` 102 行）、`References` は `VarsIn Γ.Readable` で、列などの位置の中の変数も辿る（`TermSyntax.lean` の `Term.VarsIn` 126〜138 行）。処理系は位置の中を見ずに `Ok(Sort::List)` などを返すので、`ListValue([Some(Var(Bound(99)))])` のように文脈に無い番号を含む項を sort の検査が通す。`Pred.Sorted` はこれを断る。
- 影響: 範囲の外の番号を含む述語が検査を通り、後の `bind` で `shift_rest` に従って別の束縛へ写る（または像の無い番号として 0 になる）。
- 修正案: 四つの腕で、位置の `Some(term)` ごとに変数が文脈にあることを確かめる（`Shape` は位置の sort を要求しないので、`References` だけを確かめる補助 `check_references` を置く）。誤りは `SortError::UnboundVar`。テストに、位置の中の文脈に無い番号を断る行と、文脈にある番号を通す行を足す。

### 情報: 確かめた対応

次は Lean と一致することを確かめた。

- `Term::shift`・`Pred::shift` と `Ty.shiftV`（`ValueShiftSyntax.lean`）。篩の述語の切れ目 `c+1`。
- `Ty::shift_values` の `FnTy` の切れ目（引数 i は `c+i`、結果と効果は `c+n`）と `Tel.shiftV`。処理系の `FnTy` は Lean の `.fn` も `Ty.toTel` で写した `Tel` の形で持つので、`.fn` の「全引数を同じ切れ目」の規則を写さないことは正しい（signatures.md 第2.1節の番号の付け方とも一致）。
- `Ty::bind_values_raw` の引数ごとの `lifted` と篩の `lifted`（`Tel.rawBind` の `θ.up`、`Ty.rawBind` の `.refined` の `upValues`）、最後の `norm`（`Ty.bind = (rawBind θ t).norm`）。
- `Ty::refined` と `Ty.refineNorm`（`core` へ平坦化、`refinementPredicates ++ p.conjuncts`、空なら芯、`ofConjuncts` の右入れ子）。`extend_conjuncts` と `Pred.conjuncts`（`truth` を落とし `and` だけほどく）。
- `Ty::norm` の `.refined a p => Ty.refineNorm a.norm p`、`Eff.norm` の整列と重複の除去。`.dependentFn` の `foldFn` を写さない理由のコメントも正しい。
- `FnTy::is_dependent` と `Tel.fnView?`（`FnView.toTel` の像にあること ⇔ 引数 i が `0..i` を、結果と効果が `0..n` を参照しないこと）。入れ子の関数型と篩で越えた束縛の数を足す計算も正しい。
- `Comparison::allowed` と `Comparison.Allowed`、`check_sorts` の各腕と `Pred.Sorted`（`Member` の path・host の文字列を含む）、`Measure.output = .integer`。
- 表の形のテスト `bind_values_shifts_under_refinement_binder` の期待は、signatures.md 第2.1節の例から手で数え直して全行一致した。`shift_then_bind_matches_lean_predbind_examples` は重大-1 の二行を除いて Lean から正しく導かれている。

## 観点 2: 篩を黙って弱める経路

### 軽-1: 届かない経路で制約を黙って捨てる腕が二つある（読めば確定）

- `crates/benitoite/src/typeck/solve.rs` の `bounds` の `ITy::Refined(rf)` の腕（2096 行付近）: `Bound::Set` で `set` が `None` のとき `continue` で境界の制約を捨てる。`mode == Bound::Set` は `set == Some(..)` と同時にしか作られないので届かないが、届いたときは基の型の検査が消える。`(mode, set)` を一つの列挙（`Set(TySet)` など）にまとめて不可能な組を型で消すか、届いたら処理系の不具合として報告する。
- `crates/benitoite/src/typeck/effects/special.rs` の `solve`（37 行）: `pending` は `Try`・`Resource` だけを集めているので `Constraint::Refine(_) => continue` は届かないが、届けば義務が消える。既存の腕の並びに合わせた形なので、少なくとも「入口で `Try`・`Resource` だけに絞るので届かない」とコメントを置く。

### 情報: 抜き取りで確かめた腕

`arms.md` の振り分けのうち、次を抜き取りで読み、振り分けどおりで篩を無視してよい箇所であることを確かめた。

- 「基へ委ねる」: `Scheme::signature_no_fail`・`Ty::indices_valid`・`single_failure`・`failure_rows_valid`（行・Fail・範囲変数は基にだけある）、`typeck/calls.rs` の関数の契約と値の署名（呼び出しの形は基の関数型で決まる）、`solve.rs` の境界の制約を基の型で積み直す腕（鍵・等値・集合の境界は基の型の性質）、`traits/solve.rs` の頭の解決、`ir/decision/arena.rs` の `ty_bytes`（述語も数える。案 B は妥当）、`external/expansion.rs`。
- 「処理系の不具合」: `ir/check.rs` の八つの腕は、いずれも `false` を返すか誤りを報告しており、受理する側へ倒れていない。
- 「篩を保って写す」: `instantiate_ranges`・`subst`・`finalize` の三経路・`diagnostic_type` は、いずれも `Ty::refined` で作り直し、述語と束縛名を保つ。

## 観点 3: 正規形の不変条件

- `RefinedTy` の欄は非公開で、構造体の式は `types/mod.rs` の中にしか無い。外から作れるのは既存の `RefinedTy` を写して包むことだけで、正規形を壊さない。`into_parts` は `pub(crate)` で、作り直しは `Ty::refined` を通している。`BinderName` の `Eq`・`Hash`・`Ord` は互いに整合し、導出の等号が D07 の等号に一致する。

### 情報-1: `IRefinedTy` が正規化されないまま作れることの影響（取りまとめの判断に同意。後の群への申し送りを足す）

- `solve.rs` の単一化の `(ITy::Refined(x), ITy::Refined(y))` は `x.pred == y.pred` の構造の等号で比べ、篩の有無が違う組は既存の誤り（E0401）へ落ちる。zonk で基が篩型になった `IRefinedTy` は平坦化されないので、同じ型を違うと判定する方向（断る側）にしか誤らない。受理する側へ倒れる経路は見つからなかった。取りまとめの「厳しい側の誤り」の判断は妥当である。
- ただし、群 E で篩の部分型を入れるときに、同じ「篩の型と篩の無い型の混合は誤り」の扱いが残る箇所がある。例: `bounds` の `TySet::INT_DIV` の経路は `self.equal(&integer, &ty, &r)` を呼ぶので、`Integer{x | …}` の値が整数の除算に来ると E0401 になる。群 E の詳細化で、`equal` が篩型を受ける箇所（INT_DIV のほか、`bind`・`bind_head` の経路）の一覧を作り、部分型の義務へ回すか基で比べるかを決める。

## 観点 4: AGENTS.md「実装の規約」

### 中-2: 長い `And`・`Or` の連なりを、導出の `Clone`・`PartialEq`・`Hash`・`Ord`・`Debug`・`Drop` と表示の関数が再帰で辿る（読めば確定。溢れる長さは要再現）

- 場所: `refine.rs` の `Pred` の `#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]` と既定の `Drop`。`types/mod.rs` の `show_pred`・`show_connective`。
- 問題: `shift`・`bind`・`check_sorts`・`extend_conjuncts`・`pred_bytes`・`pred_references_own_values` は連なりをループで下りるが、導出の各トレイトと解放と表示は連なりの長さだけ再帰する。`Ty` は表の鍵・集合・等号に使われ（`Hash`・`Ord`・`==`）、`Ty::refined` は葉を `clone` し、単一化は `x.pred == y.pred` で比べ、診断は `show_pred` で描くので、ループで下りる関数を通しても、同じ値が直後に再帰で辿られる。テストが `dismantle` でほどいてから捨て、葉ごとに比べているのは、この再帰を避けるためであり、本番の経路は守られていない。AGENTS.md「再帰の深さ」は、長さで積み重なるものをループで下りることを求める。
- 判断が要る点: 連なりの長さに上限があるかどうかで対処が変わる。利用者の書いた述語の `and` の連なりが構文の入れ子の上限に数えられるなら、篩の連なりの長さは「書いた葉の数の和」で抑えられ、導出のままでよい。数えられない、または別名の展開や事実の積み重ねで連なりが伸びるなら、`Drop` と等号・順序・hash・表示を手で書いてループにする必要がある。
- 修正案: 群 B（構文）の詳細化で、`and`・`or` の二項の連なりが構文の入れ子の上限に数えられるかを確かめ、篩の連なりの長さの上限を signatures.md に書く。上限が無いなら、`Pred` に積み重ねで下りる `Drop` を足し（`dismantle` を本番へ移す）、`PartialEq`・`Hash`・`Ord` を連なりの葉の列で比べる手書きの実装にし、`show_pred` を積み重ねで描く。どちらにしても、`long_conjunction_is_walked_without_recursion` の後に、本番の `drop`・`clone`・`==`・`show` を長い連なりに掛ける行を足すと、退行を捕まえられる。
- 再現の手順: 既定のビルドのテストのスレッド（2 MiB）で、`conjunction_chain(100_000, false)` をそのまま `drop` する、`clone` する、`==` で比べる、`Ty::refined` で包んだ型を `show_ty` で描く、の四つを個別に走らせ、スタックの溢れを確かめる。

### 軽-2: `Term::Add` の連なりは再帰で辿る（要確認）

`a + b + c + …` の長い和は `Term::Add` の入れ子になり、`shift`・`bind`・`sort_checked`・`term_bytes`・`term_references_own_values`・`show_term` が再帰する。中-2 と同じく、構文の入れ子の上限に数えられるかを群 B で確かめ、数えられないなら `Add` の連なりもループで下りる。

### 軽-3: 表示の関数に文言の断片を直接書いている（読めば確定）

`types/mod.rs` の `show_pred`・`show_term` に、`"Float32"`・`"Float"`・`" => "`・`" + "`・`" * "`・`"#bytes[{}]"`・`"Float64(0x…)"` などの断片を直接書いている。他の断片は `text` に集めているので、AGENTS.md「文言」に合わせてこれらも `text` へ移す（診断の文言の見直しは R60 だが、置き場所はこの段で揃えられる）。

### 軽-4: `check_chain` が右の葉の誤りを先に返す（読めば確定）

`refine.rs` の `check_chain` は左・右の順に積み、右から取り出すので、連なりの右端の葉の誤りを先に返す。`check_sorts` のコメントは「最初の誤り」「Lean の連言の順」と書いている。`Pred.Sorted` は命題なので意味は変わらないが、診断の位置が左から読む順とずれる。右・左の順に積む（`extend_conjuncts` と同じ）。

### 情報: 確かめた規約

`unwrap`・`expect`・添字・`as` の変換は本番のコードに見つからなかった（`u32::try_from`・`checked_add` を使っている）。`#[allow(clippy::panic)]` はテストのモジュールだけにある。コメントに作業 ID は見つからなかった。`ir/check.rs` の `"refinement type reached the core checker"` は処理系の不具合の説明であり、AGENTS.md「文言」の例外に当たる。

## 観点 5: テスト

- 足したテストは、表の形（Lean の各構成子に一行）と契約（束縛名が等号に効かない、True の除去、平坦化、依存の判定、Tel の数え方での持ち上げ、比較の許可）で書かれ、観察できる公開の振る舞いを確かめている。重複は見つからなかった。
- 長い連なりのテストは `cfg!(feature = "gc-stress")` で 1,000 に縮めている。
- 直すべき点は重大-1 の期待の二行と、中-1・中-2 の修正案に書いたテストの追加である。

## 観点 6: 取りまとめが控えた申し送り

| 申し送り | 判断 |
|---|---|
| signatures.md の `bind` の文を `termBind` に合わせた | 最上位と子の位置は正しい。位置（slot）の中の扱いが Lean と違う（重大-1）ので、文と実装を合わせて直す |
| 長い連なりの `Drop` を本番に足していない | 群 B で上限を確かめるまで保留してよいが、`Drop` だけでなく導出の等号・hash・順序・写しと表示も同じ問題を持つ（中-2）。一つの判断として扱う |
| 像の範囲の外の番号の桁あふれを整数の 0 にする | 届かない経路であり、受理する側への影響も見当たらないので、今の群では直さなくてよい。直すなら `bind` を `Option` にする必要があり、署名の変更になる |
| `SortError::ComparisonNotAllowed` を足した | `Pred.Sorted` の `Comparison.Allowed` を表すのに要る。妥当 |
| `ty_bytes` で述語を数える（案 B） | 大きさの見積もりから述語を落とさない。妥当 |
| `IRefinedTy` が正規化されないまま作れる | 断る側にしか誤らない（観点 3）。正規化の位置は群 E で決めてよい。情報-1 の申し送りを足す |

### 情報-2: 篩の義務の出口がまだ無い

`TypeckOutput::refine_obligations` は `Default` で空のまま、書く箇所が無い。各段は `Constraint::Refine` を保留の列へ戻すが、解決の最後に残った制約から義務を取り出す経路は無い。R10a の間は `Refine` を作らないので今は観察できない。R10a.28 で、解決の終わりに残った `Refine` を全て `refine_obligations` へ移し、移さずに捨てる経路が無いことをテストで確かめる。

### 情報-3: 型パラメータと範囲の置換は値の番号を移さない

`Ty::subst` と `instantiate_ranges` は、置換した型を関数型の引数や篩の内側へ置くときに値の番号を移さない。置換する型が外の値の束縛を参照しないとき（J-R10a-3 の案 A で型引数の捕獲を断る）にだけ正しい。`Ty::subst` の `///` にこの前提を書き、R10a.23 の検査がこの前提を保つことを確かめる。

## 観点 7: signatures.md の改め

- `RefinedTy` の完了条件（3 行）、`ValueEnv` の導出、`SortError` の拡張、`ProofSteps`・`TesterInfo` の導出は、実装と一致する。
- `bind` の文は重大-1 のとおり位置の中の扱いを足す必要がある。
- 未確定 #1（`TermVar` の三つの形）: 型を置き、`ArgSlot` の sort を `UnboundVar` にする扱いを書いて R10a.26 と R10b へ送ったのは妥当である。ただし中-1 の修正で位置の中の変数も確かめるときは、`ArgSlot` も同じく `UnboundVar` になることを書き添える。
- 未確定 #5（開いた範囲。J-R10a-5 は案 A）: 群 A ではコメントだけを改め、表現と許容の検査を R10a.21・.27・.29 へ送ったのは妥当である。
- 未確定 #12: `arms.md` の表と表示の関数の場所で閉じたのは妥当である。表示の関数の再帰は中-2 で扱う。
- 群 B 以降が読む形としては、第2.1節の番号の付け方が、依存しない関数型でも外の値の番号を引数 i の型の中で i だけずらすこと（`Ty.toTel` の形）を例で示しているので足りる。型の変換（群 C）の詳細化で、この規則を `FnTy` を作る全ての箇所の義務として表に挙げるとよい。

## 総評

条件付き可。重大-1 は Lean の `slotBind` と食い違う確定した誤りで、テストの期待も同じ誤りを固定しているので、群 B に進む前に直す。中-1 は Lean の `References` の条件の抜けで、同じく群 A の中で直せる。中-2 は連なりの長さの上限の判断に依存するので、群 B の詳細化で上限を確かめ、上限が無ければ手書きの実装にする。ほかの対応（shift・bind_values・正規形・依存の判定・Tel の数え方）は Lean と一致した。

| 重さ | 件数 |
|---|---:|
| 重大 | 1 |
| 中 | 2 |
| 軽 | 4 |
| 情報 | 3（情報-1〜3。確かめた対応の記録は数えない） |

## 処置の確認

2026-11-09。レビューの担当（Claude）。対象は `73dd99c520caaa720971c6f3bf0579d15621a80a` から `51e476da589bdc2e79de142106bb4044d89b588e` への差分（処置の取り込み）と、`r10a/r10a-a-fix/results.md`。差分と、Lean の `TermSyntax.lean`・`Context.lean`・`Surface/Basic.lean`、構文解析器の `syntax/parser/exprs.rs`・`items.rs` を読んだ。ビルドとテストは実行していない（依頼の条件）。

### 所見ごとの判定

| 所見 | 判定 | 確かめたこと |
|---|---|---|
| 重大-1 位置の中の像の無い変数 | 解決 | `bind_opt` は Lean の `termBind?` と同じく、`Var(Bound)` だけが `image_opt` の `None` を返し、ほかの構成子は `Some` を返す。`Field`・`Measure`・`Add`・`Neg`・`Scale` の子は `bind`（`getD 0` に当たる）、`bind_slots` は `and_then(bind_opt)`（`slotBind`）、公開の `bind` は最上位で 0 にする。`ValueEnv::image_opt` の範囲の外は `Some(shifted_image)` で、`upValues`・`lifted` の扱いも変わらない。テストの期待を直し、列・対応・集合・データの各位置の行が足されたことは results.md の記録による |
| 中-1 位置の中の変数の参照 | 解決 | `check_references` は Lean の `Term.VarsIn` と同じ範囲（変数、`field`・`measure`・`neg`・`scale` の子、`add` の両辺、四種の値の位置）を辿り、sort は引かない。`sort_checked` の四つの腕がこれを呼ぶ。位置の中の変数は、外側が `Field`・`Measure` の子であっても、子の `sort_checked` が値の腕を通るので必ず確かめられる。`ArgSlot` は `UnboundVar` で、既存の扱いと揃う |
| 中-2 長い連なりと導出の再帰 | 解決 | 次の小節 |
| 軽-1 届かない経路で制約を捨てる腕 | 解決 | `solve.rs` は `BoundKind::Set(TySet)` で、集合を持たない集合の境界を型で作れなくした。`effects/special.rs` は `SpecialConstraint` を入口で作り、他の制約は全て `ctx.add` へ戻す。捨てる `continue` は残っていない |
| 軽-2 `Term::Add` の連なり | 解決（直さない判断が妥当） | `continue_bp` は演算子を一つ読むごとに `height = child(height)` と `p.enter(height)` を行い（`exprs.rs` 178〜179 行）、`+` も `and` も同じ表の二項演算子である。一つの式の和の長さは入れ子の上限で抑えられる。複数の宣言の和を一つの `Add` にまとめる経路は Lean にも処理系にも無い |
| 軽-3 表示の文言の断片 | 解決 | 幅の名前・`" => "`・`" + "`・`" * "`・`"-"` と、浮動小数点数・十進・バイト列の書式を `text` へ移した |
| 軽-4 `check_chain` の誤りの順 | 解決 | 右・左の順に積み、左の葉から取り出す |
| 情報-1〜3 | 解決（申し送りと文書コメント） | 情報-1・2 は results.md 第7節の申し送り、情報-3 は `Ty::subst` の `///` に反映した |

### 中-2 の処置（手書きの trait）の確認

- **構成子の順**: `pred_rank` は `True`（0）から `Not`（13）まで、`Pred` の宣言の順と一致する。`PartialEq`・`Ord`・`Hash` はいずれも番号を先に比べる・書く。
- **欄の順**: `eq_pred_leaf`・`cmp_pred_leaf`・`hash_pred_leaf` は、各構成子の欄を宣言の順（`Compare` は `sort`・`op`・`left`・`right`、`Member` は `kind`・`value`・`range` など）に扱う。`Ord` は `(left, right)` の組を右・左の順に積み、左の部分木の組を全て比べ終えてから右へ進むので、導出の辞書式の順序（第一の欄を先に、その中を深さ優先に）と同じ結果になる。`And(And(a,b),c)` と `And(a,And(b,c))` が `Greater` になるテストの行も、第一の欄の構成子（`And` の 11 と `Eq` の 2）で決まる導出の結果と一致する。
- **`a == b` なら hash が一致**: `Hash` は前順に節点ごとの番号と葉の欄を書き、`PartialEq` は同じ形の木の同じ位置の節点を比べる。等しい木は同じ列を書くので hash は一致する。導出の hash の値そのものとは違うが、値を永続化していないので問題にならない。
- **再帰しないこと**: `Clone`（`CloneFrame`）・`PartialEq`・`Ord`・`Hash`・`Debug`（`Step`）・`Drop`（`take_pred_children`）・`show_pred` は、いずれも `And`・`Or`・`Not` を積み重ねで下りる。葉の中の `Term` だけが `Term` の導出で再帰するが、軽-2 のとおり構文の上限で抑えられる。`Drop` は子を `True` と置き換えてから節点を落とすので、節点ごとの解放の深さは 2 段までである。長い `Not` の連なりも同じく積み重ねで扱う。
- **黙って弱める逃げ道**: `Clone` は組み直しの相手を積み重ねの節に持ち、`Pred::True` を返す腕が無い。`clone_pred_spine` は `And`・`Or`・`Not` を葉として写す腕を持たない。`PartialEq` の `_ => false` と `Ord` の `_ => Equal` は、番号が等しい葉の組では届かない（同じ番号の異なる構成子は無い）。`hash_pred_leaf` の連なりの腕と `debug_pred_leaf`・`show_pred_leaf` の連なりの腕は届かず、届いても表示と hash が変わるだけで、篩の意味（等号の判定・写しの結果）には影響しない。
- **他の型の導出**: `Term`・`ValueEnv`・`RefinedTy`・`Ty` の導出は変わっていない。`RefinedTy` と `IRefinedTy` の導出は `Pred` の手書きの実装を呼ぶ。
- **テスト**: `long_conjunction_is_walked_without_recursion` は 10 万個（gc-stress で 1,000 個）の連なりに、`clone`・`==`・`cmp`・`partial_cmp`・`hash`・`Debug`・`Ty::refined` を通した表示・`drop` を掛ける。`handwritten_traits_agree_with_structural_order` は構成子・欄・連なりの形の順序と hash の一致を表で確かめる。前の所見の再現の手順を満たす。

### 担当の調べ（中-2 の前提）の確認

結論は正しい。

- 一つの式の中の `and`・`or`・`+` の連なりは、`continue_bp` が演算子ごとに深さを一つ増やして `p.enter` で確かめるので、入れ子の上限（`MAX_DEPTH`）で抑えられる（`exprs.rs` 142〜179 行）。
- record の欄は、`parse_record_decl` が欄ごとに `push_field(p, child(depth), …)` で読み、欄の数で深さを積まない（`items.rs` 848〜876 行）。
- Lean の `RecordDecl.refinement`（`Surface/Basic.lean` 482〜486 行）は、全ての欄の `fieldPreds` を `predBind (r.fieldEnv c i)` で写して `flatMap` で並べ、`foldr .and .truth` で一つの連言にする。欄の数だけ葉が増え、その数は入れ子の上限に数えられない。
- したがって、篩の連言の長さは構文の上限で抑えられず、案 (b) が要る。別名の連鎖についての記述（層の数も宣言の数に比例する）も、`Ty::refined` の平坦化の形から正しい。

### 新しい所見

#### 軽-5: `Pred` の `Debug` が `{:#?}` の整形を連なりにだけ当てない（読めば確定）

`impl fmt::Debug for Pred` は、連なりを `"And("`・`", "`・`")"` の固定の文字で書き、葉は `debug_tuple`・`debug_struct` で書く。整形の指定（`{:#?}`）では葉だけが改行と字下げを持ち、導出の出力と字面が変わる。比較や判定には使わないので、処理系の振る舞いには影響しない。直すなら `f.alternate()` で区切りを変えるか、コメントに「整形の指定では導出と字面が違う」と書く。

#### 情報-4: `pred_rank` と宣言の順の対応はテストの一部だけが守る

`pred_rank` の `match` は網羅的なので、構成子を足せばコンパイルが更新を求める。並べ替えたときは、`handwritten_traits_agree_with_structural_order` の行（`True`/`False`、`Eq`/`Le`、`And`/`Or`）にかかる組だけが捕まる。宣言の順を変えるときは `pred_rank` を一緒に直すと、型のコメントに書いてある。今は対処を要さない。

#### 情報-5: 前の観点 7 の書き添えが残っている

signatures.md 第11節 #1 への「位置の中の `ArgSlot` も `UnboundVar`」の書き添えと、`typeck/limits.rs` の `TypeBudget::substituted` の「述語は構文の上限で抑える」というコメントの見直しは、results.md 第7節の申し送りに残っている。前者は群 A の文書の直しで済み、後者は R10a.22・.24 で連なりの上限を決めるときに直す。どちらも次の群へ進むことを妨げない。

### 総評（処置の確認）

可。重大-1・中-1・中-2 と軽-1〜軽-4 は解決し、情報-1〜3 は申し送りと文書コメントに反映された。手書きの trait は導出の意味（構成子と欄の順、等号と hash の一致）を保ち、長い連なりを再帰せずに辿り、篩を弱める逃げ道を持たない。新しい所見は軽1・情報2で、いずれも次の群へ進む前に直す必要はない。

| 判定 | 件数 |
|---|---:|
| 解決 | 10（重大1・中2・軽4・情報3） |
| 一部 | 0 |
| 未解決 | 0 |
| 処置で新しく生じた問題 | 1（軽-5。ほかに情報-4・5） |
