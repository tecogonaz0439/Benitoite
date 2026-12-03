# RV-R10a.D: R10a の群 D（型の変換）の独立レビュー

- 対象: `529c25247449547274023da81c6b859d0eda81c3`（基準）から `1edaaac16c7a1516d0ed3b6efc244e7ef1626abc`（群 D の最後の取り込み）までの差分。単位 R10a.17〜R10a.24 と R10a.22a。
- 方法: 差分・関係するソース・Lean の表層を読んだ。ビルドとテストの実行はしていない。各所見に「読めば確定する」か「実行しないと分からない」かを書く。
- 確かめたファイル: `typeck/solve.rs`（`equal_with_outer`・`flow_inner`）、`typeck/decls.rs`（`signature_with_file`・`refined_type`・`function_type`・`function_type_parameter_binding`・`alias_type`・`capture_in_type`・`declared_uses`・`named`・`check_data`・`check_record`・`record_refinement`・`tester_pred`・`check_range_signatures`）、`typeck/generate.rs`・`typeck/records.rs` の差分、`typeck/refine_lower.rs`、`resolve/walk.rs`・`resolve/scope.rs` の差分、`types/mod.rs` の `Ty::subst`、`types/refine.rs` の `ValueEnv`、Lean の `Surface/Basic.lean`（`fieldEnv`・`RecordDecl.refinement`・`testerPred`）、`Surface/Aliases.lean`（`AliasTypeArgs`・`expand_annotation`）、`Surface/RangeAliases.lean`（`expandOpen_annotation`）、`Typing.lean`（`bindParams`）。

## 観点 1: 受理を広げる経路

### D-1【重大】依存する篩の述語を、呼び出しの位置で置換せずに構造の等号で比べるので、含意を確かめずに受理する（読めば確定する）

- 箇所: `crates/benitoite/src/typeck/solve.rs` の `equal_with_outer` の `(ITy::Refined(x), ITy::Refined(y))` の腕（`x.pred == y.pred` なら成功）。`flow_inner` は関数型・型変数以外をこの等号へ落とす。`crates/benitoite/src/typeck/decls.rs` の `signature_with_file` は、引数と結果の型を signatures.md 第2.1節の番号（`TermVar::Bound`。署名の中の位置からの相対の番号）のまま `Scheme` に置く。
- 問題: 群 D は、前の引数を指す篩（依存する関数型）を作るようになった。しかし、次の二つがまだ無い。
  1. 呼び出しの位置で、呼ばれる関数の引数の型の `Bound` を実引数の項へ置換すること（detail.md の R10a.26 の `ArgSlot`）。
  2. 本体の中で、引数の型を本体の文脈の番号へ移すこと（Lean の `bindParams` は各引数の型を `shiftV ps.length 0` で本体の文脈へ移す。Rust の本体は署名の相対の番号をそのまま局所の型として使う）。
  このため、別の値を指す二つの述語が、番号の形が同じというだけで等しくなる。
- 反例（受理されるはずの形。期待は拒否）:

  ```text
  function f(n: Integer, x: Integer{v | v < n}) -> Unit
    ()
  end function
  function g(n: Integer, x: Integer{v | v < n}) -> Unit
    f(0, x)
  end function
  ```

  `f` の `x` の述語と `g` の `x` の述語は、どちらも `Lt(Var(Bound(0)), Var(Bound(1)))` である。`f(0, x)` の実引数 `x` の型と期待の型が `pred ==` で一致し、`x < 0` を確かめずに受理する。結果型 `-> Integer{r | r < n}` の呼び出しの結果を、別の `n` を持つ関数の結果型へ返す形も同じである。R10a.20 の取りまとめの点検は「`Refined` と基の型の間は E0401」を根拠に受理の拡大が無いとしたが、`Refined` どうしで述語が自由な値の変数を含む場合を見ていない。J-R10a-1 の案 A（義務が残る定義を断る）にも反する。
- 生成判定関数も同じ根から外れる: `Shape.isCircle(s)` の結果型は `Boolean{r | … ConstructorIs(Bound(1), Circle) …}` のまま呼出し元へ出る。`Bound(1)` は呼出し元の文脈では別の値を指す。今は同じ述語を書ける場所が限られるので反例は挙げないが、D-1 の直しで一緒に扱う必要がある。
- 修正案: 義務の単位（R10a.25・.26）までの間、`(Refined, Refined)` の等号は、両方の述語が束縛名（番号 0）の外の値の変数（`Bound(i)`、i ≥ 1、と `Local`）を含まないときだけ成功させ、含むときは処理系の不具合（または J-R10a-1 の仮の符号）で断る。あわせて、上の `f`・`g` の形と、結果型の形の拒否のテストを `typeck/tests/refinement.rs` に足す。根本の直しは R10a.26 の `ArgSlot` と、本体の引数の型の `bindParams` 相当の移し（どの単位が持つかを detail.md に書く）。

### D-2【中（再現が要る。再現したら重大）】`uses` の範囲の群に範囲パラメータと閉じた原子が混ざると、範囲が `TOP` に広がる

- 箇所: `crates/benitoite/src/typeck/decls.rs` の `declared_uses`。`e.scope` があるとき `range_index = self.range_index_from_scope(scope, e.id)` とし、`None` でも E0513 を出さない（条件は `e.args.is_some() && range_index.is_none()` だけ）。続く `if let Some(index) = range_index` が働かないので、`effect_name(id)` の既定の `RangeIndex::TOP` が残る。
- 根拠: `resolve/scope.rs` の効果の範囲の解決は、範囲パラメータの名前を含む群を「開いた範囲」として `Ok(None)` にし、範囲の表に置かず誤りも出さない（同ファイルの `normalize` の注記）。`range_index_from_scope` は、表に無く、要素が一つの名前でもない群（例: `["/tmp/**", R]` や `[R, S]`）に `None` を返す。型の位置（`named` の `BuiltinType` の枝）は同じ `None` を処理系の不具合「scoped type has no range index」で断るが、効果の位置だけが黙って `TOP` になる。基準の版でも、表に無い群は `TOP` のままだった。群 D が範囲パラメータを受けるようにしたので、この形に届くようになった。
- 影響: 宣言した `uses` が利用者の書いたものより広い範囲（全ての経路）になり、本体はその範囲の外の操作も受理される。権限の確認で人間が見る範囲とも食い違う。
- 実行しないと分からない点: 構文解析が `uses File.Read["/tmp/**", R]` の形を `e.scope` にするか（`e.args` なら E0513 になる）。
- 修正案: `e.scope` があって `range_index` が `None` のとき、型の位置と同じく処理系の不具合（または E0513）で断る。上の形のテストを足す。

### 確かめて問題が無かった経路

- 篩の型と基の型の間: `equal_with_outer` の `_` の腕で E0401。`f(5)`（`f(x: Integer{v | 0 < v})`）と、篩の付いた結果型へ基の型を返す形は断られる。
- data の構成子の欄の篩: `check_data` は値の文脈を渡さない `self.ty` を使い、`refined_type` が処理系の不具合で断る。
- record の全体の篩: `records::expr`（構築・更新）と `generate::name` の `BindingKind::Record`（構成子の値）が `record_has_refinement` で断る。欄の取得は基の型を返すので情報を落とすだけで広げない。
- 範囲パラメータを持つ関数の本体の範囲の呼び出しと、利用者の範囲付き関数の値としての参照: `check_range_calls_in` が断る。
- 型の位置の範囲付きの型で、表に無い群: 処理系の不具合で断る。

## 観点 2: 決定と Lean との一致

### D-3【中】値引数を持たない別名の型引数の捕獲を確かめないので、別名の本体の関数型の引数に捕獲される（読めば確定する）

- 箇所: `crates/benitoite/src/typeck/decls.rs` の `alias_type`。捕獲の判定（E0471）は `if !alias.value_params.is_empty()` のときだけ行う。`crates/benitoite/src/types/mod.rs` の `Ty::subst` は、文書コメントのとおり「関数型の引数や篩の内側へ置くときも値の束縛の番号を移さない」「型引数の捕獲を断る規則がこの前提を保つ」としている。
- 問題: 値引数を持たない別名でも、本体の関数型の引数の下に型パラメータを置けば捕獲が起きる。

  ```text
  type F[T] = function(y: Integer) -> T
  function g(n: Integer, h: F[Integer{v | v < n}]) -> Unit
    ()
  end function
  ```

  型引数 `Integer{v | v < n}` の `n` は `Bound(1)` である。`subst` が番号を移さずに `y` の束縛の下へ置くので、展開の後の `h` の型は `function(y: Integer) -> Integer{v | v < y}` になる。利用者が書いた契約と違う型を黙って作る（設計原則2）。
- Lean との関係: `Surface/Aliases.lean` の `AliasTypeArgs.wf` は、型引数が別名の値の文脈（`a.context.length`）の中で整形式であることを求める。値引数が無ければ、型引数は使う位置の値を参照できない。J-R10a-3 の文面は「値引数を持つ別名」に限っているが、Lean の前提は値引数の有無によらない。
- 修正案: 値引数の有無によらず、型引数が使う位置の局所の値を参照する形を E0471 で断る（ただし E0471 の help「別名の値引数として渡す」は値引数の無い別名に合わないので、help を出し分ける）。値引数の無い別名で捕獲が起きない形（本体が関数型・篩の束縛の下に型パラメータを置かない）だけを受ける案もあるが、Lean の前提に合わせる前者を推す。J-R10a-3 の範囲の解釈の変更になるので、設計者に確かめる。

### 確かめて一致したもの

- `record_refinement` と `fieldEnv`: 欄 i の述語の番号 k ≤ i を欄 i−k の観測、k > i を `Bound(k − (i+1) + 1) = Bound(k − i)` に移す（`ValueEnv` の `shift_rest: 1`）。Lean の `else some (.var (k - i))` と一致する。`fieldPreds` の順（内側が先）と `foldr .and .truth` も一致する。
- `tester_pred` と `testerPred`: 形・番号（結果が 0、引数が 1）が一致する。`testerDecl` の引数名 `value` も一致する。
- 構成子の欄を基の型にすること（`conDecl` の `fieldBase`）。
- 依存する関数型の番号（`signature_with_file` と `function_type` の `with_binding` の積み方）は signatures.md 第2.1節の表と一致する。入れ子の関数型の自分の引数も同じ規則で積む。
- 別名の展開の順（型引数の置換、範囲の写像、値引数の置換）は `expandOpen` と同じ。

## 観点 3: 取りまとめの判断の妥当性

- E0469・E0470 の再利用、DET-L28 の扱い（除外 module が空なので許可の表の外を E0469 で断る）は妥当と読んだ。暫定の `expect(dead_code)` は `refine_lower.rs` に残っていない（`git grep` で 0 件）。
- 複数の範囲パラメータを持つ別名への閉じた範囲の群を断ること（`resolve/scope.rs` の `type_scope` の E0520、`alias_type` の処理系の不具合）は、要素と範囲パラメータの対応を今の構文で決められない以上、妥当である。
- D-4【軽】型検査が関数型の引数の束縛を名前の位置（`Name.span`）で引くこと（`function_type_parameter_binding`）: `Span` はファイルを含むので別ファイルとの衝突は無い。ただし (1) 束縛の表全体を引数ごとに線形に走査する（`function_type` と `capture_in_type` の両方から呼ぶので、関数型の引数の数 × 束縛の数）。(2) 同じ型の式を名前解決が二度辿ると同じ位置の束縛が二つでき、`find_map` が最初の方を返す。(2) が起きる経路があるかは確かめていない（実行しないと分からない）。修正案: 名前解決が関数型の引数の名前の位置から束縛への表（または引数ごとの `NodeId` を AST に持たせる形）を出し、型検査はそれを引く。

## 観点 4: 入れ子の深さと再帰

- `and`・`or`・`+`・`-` の連なりは明示の積み重ねで下りる（`lower_sum`・`lower_logic`）。作る `Term::Add` の深さは構文解析の二項演算の上限で抑えられ、R10a.18 が 2 MiB のスレッドで 10,000 項の `Drop` を確かめている。`check_term_literals`・`check_expr_literal_widths` も同じ上限の内で再帰する。問題は見当たらない。
- D-5【軽】`crates/benitoite/src/typeck/decls.rs`: 基準の版で `function_type` に付いていた `#[inline(never)]` と、その理由のコメント「関数型だけに要る効果と予算の枠を、名前付きの型の各再帰段に積まない」が、間に挿入した `function_type_parameter_binding` に付いた（読めば確定する）。`function_type` は `ty_inner` へ畳み込まれうるので、型の構文を辿る再帰の一段の枠が大きくなりうる。修正案: 属性とコメントを `function_type` の直前へ戻す。

## 観点 5: 実装の規約

- `unwrap`・`expect`・添字・`as` の変換、作業 ID のコメントは、群 D の本番のコードに見当たらない（`git grep` で `R10a`・`DET-L`・`J-R10a` は `src` に 0 件）。
- 文言は `diag::codes`（E0469〜E0472）と `typeck::text` にまとまっている。処理系の不具合の説明は規約どおり表に載せていない。
- `skill/references/diagnostics.md` の差分は E0469〜E0472 の追加であり、生成物の作り直しと読める（手で直したかは差分からは区別できない）。
- 情報: E0472 の説明「A type parameter has no fixed refinement sort」は、`value_parameter_sort` が `None` を返す他の型（関数型など）を説明していない。

## 観点 6: テストと完了条件

### D-6【中】群 D の完了条件のうち、`testdata/types/refinement-*` のゴールデンと release_stack が満たされていない（読めば確定する）

- detail.md の群 D の完了条件は「O167 の DET-L03・L07・L28・L31 の拒否の例と受理の対照（`testdata/types/refinement-*`）」と「release_stack を .24 の work に入れる」を求める。
- 対象の版の `crates/benitoite/testdata/types/` の `refinement-*` は `refinement-alias-type-argument-capture` の一組だけである。DET-L03・L07・L28・L31 の拒否と受理の対照は単体テスト（`typeck/tests/refinement.rs`）にはあるが、ゴールデンには無い。
- `r10a/r10a.24/results.md` の `scripts/check.sh --level work` の指定に release_stack が無く、群 D の他の単位の results.md にも release_stack の実行の記録が無い。
- 修正案: DET-L03（幅の暗黙の変換）・L07（`div`・変数どうしの積）・L28（許可の表の外の measure）・L31（measure の入れ子）の拒否と、それぞれの受理の対照（義務を作らない形。detail.md 第6.5節）をゴールデンに足す。release_stack を、群 D を閉じる検査として実行して記録する。

### D-7【軽】D-1・D-2・D-3 の形のテストが無い

- `typeck/tests/refinement.rs` の受理・拒否の検査は、篩の付いた関数の宣言と、record の構築の拒否までである。篩の付いた関数の呼び出し（依存する引数を含む）、`uses` の開いた範囲の群、値引数の無い別名の捕獲を確かめるテストが無い。各所見の直しと同じ変更で足す。

### D-8【情報】生成判定関数を篩の外で使う受理の対照が無い

- detail.md 第6.5節は「生成判定関数を篩の外で呼ぶ形」を受理の対照に挙げる。`if Shape.isCircle(s) then …` は、結果型 `Boolean{r | …}` と条件の期待の型 `Boolean` が、D-1 の節の「篩の型と基の型の間は E0401」に当たって断られる可能性がある（実行しないと分からない）。脱糖は R10a.29 で作るので実行はまだできないが、型検査が通るかを単体テストで確かめておくとよい。断られるなら、R10a.25 の「篩から篩の無い型への Flow は義務を作らない」で解ける形かを detail.md に書く。

## 総評

条件付き可。篩の述語の写し、番号の付け方、record の全体の篩と判定の関数の型は Lean と一致している。ただし D-1 は、篩の含意を確かめずに受理する経路であり、群 E の前に塞ぐ必要がある。D-2 は再現を確かめ、再現すれば同じく塞ぐ。D-3 は Lean の前提との差であり、J-R10a-3 の範囲の解釈を設計者に確かめる。

| 重さ | 件数 | 所見 |
|---|---|---|
| 重大 | 1 | D-1 |
| 中 | 3 | D-2（再現が要る）、D-3、D-6 |
| 軽 | 3 | D-4、D-5、D-7 |
| 情報 | 1 | D-8（ほかに観点 5 の E0472 の説明の注記） |

## 処置の確認（2026-11-10）

- 対象: `1edaaac16c7a1516d0ed3b6efc244e7ef1626abc` から `fb41b71d5ab3c6a797a8bf41608c94c4e3516c6b`（ブランチ `m014/r10a-d-fix`）までの差分と、`r10a/r10a-d-fix/results.md`。
- 方法: 差分と関係するソースを読んだ。ビルドとテストの実行はしていない。

### D-1: 解けた

- `typeck/solve.rs` の `(ITy::Refined, ITy::Refined)` の腕は、どちらかの述語が自由な値の変数を持てば `dependent_refinement_failure` を立てて失敗する。`failure` の二つの入口がその印を見て、処理系の不具合「dependent refinement comparison reached type checking」を出す。
- 自由な値の変数の判定（`term_has_free_value`）は、`Bound(i)` の i ≥ 1・`Local`・`ArgSlot` を全て真にする。`ListValue`・`MapValue`・`SetValue`・`DataValue`・`Field`・`Measure`・`Neg`・`Scale`・`Add` の子へ下り、`Pred` の全ての構成子を辿る（`match` に `_` の腕が無いので、構成子を足せばコンパイルの誤りになる）。
- 入れ子の篩の番号のずれ: `Pred` は値の束縛を持つ構成子を持たないので、どの述語の中でも番号 0 はその篩自身の束縛名である。型の中の入れ子の篩（`List[Integer{v | v < n}]` など）は、`equal_with_outer` が子の型へ下りてそれぞれの `Refined` の節で判定する。依存する関数型の引数どうしの篩は、同じ関数型の前の引数を指す番号も自由として断るので、取りこぼしの側には外れない（受理が狭くなる点は下の情報 N-2）。
- 生成判定関数の結果型 `Boolean{r | … ConstructorIs(Bound(1), …) …}` は `Bound(1)` を持つので同じ規則に入る。基の型 `Boolean` との間は従来どおり E0401。
- 失敗の型の包含（`Fail[T]` の照合）も `self.equal` を通るので、`uses Fail[Integer{v | v < n}]` どうしの照合も同じ規則で断られる。
- テスト `dependent_refinement_comparison_is_not_structural` が、前のレビューの反例（引数と結果型）と、自由な値の変数を持たない篩どうしの受理の対照を確かめている。

### D-2: 解けた

- 構文解析が要素ごとの効果に分けるので再現しないという記録を、テスト `mixed_range_group_in_uses_is_not_widened` の期待（`File.Read` が二つ、片方が `RangeIndex::var(0)`、`TOP` が無い）が裏付けている。加えて `declared_uses` が「`e.scope` があり範囲の添字が無い」場合を処理系の不具合で断り、その効果を `continue` で飛ばすので、`TOP` は残らない。

### D-3: 解けた（範囲を広げる判断は設計者の見直しの対象のまま）

- 捕獲の判定を値引数の有無によらず行い、値引数の無い別名には help `avoid_capture` を出す。前のレビューの反例と、自己完結した篩を渡す受理の対照（`Plain[Integer{x | 0 <= x}]`）がテストにある。
- 新しい所見 N-1 を参照（この処置で誤検出の届く範囲が広がった）。

### D-4: 解けた

- `Decls::new` が `LocalKind::Param` の束縛を名前の位置から引く `HashMap<Span, BindingId>` を一度作り、`function_type_parameter_binding` は表を引くだけになった。同じ位置の束縛が二つある場合に最初を取る振る舞いは前と同じ（`entry().or_insert`）。前のレビューの (2)（同じ型の式を二度辿る経路があるか）は確かめていないままである。

### D-5: 解けた

- `#[inline(never)]` と理由のコメントが `function_type` の直前に戻った。

### D-6: 解けた

- `testdata/types/` に DET-L07（`div`・変数どうしの積）、DET-L31（measure の入れ子）、DET-L28（許可の表の外の関数の呼び出し。除外 module が空である取りまとめの判断に従う）、DET-L03（幅の暗黙の変換）の拒否と受理の対照の 8 組が加わった。受理の対照はいずれも義務を作らない形（宣言だけ）である。
- release_stack は、群を閉じる検査（`scripts/check.sh --level work --base 1edaaac16… --only …,release_stack …`）で 10 件成功と記録されている。

### D-7: 解けた

- D-1・D-2・D-3 の各テストで満たす。

### D-8: 未着手（記録どおり R10a.25 へ送る。妥当）

### 新しい所見

#### N-1【中】捕獲の判定が record の欄の射影（`Span.low(x)`）を局所の値として数える。D-3 の処置で、値引数を持たない全ての別名にこの誤検出が届く（読めばほぼ確定。テストで確かめる）

- 箇所: `typeck/decls.rs` の `is_local_value` は `BindingKind::Field { .. }` を局所の値とする。`capture_in_expr` は式の中の全ての名前を辿り、`bound` に無く局所の値である名前を捕獲とする。
- 問題: `BindingKind::Field` の束縛は record の宣言の欄（`resolve/collect.rs` で作る大域の宣言）であり、述語の中の公開の射影 `Span.low(x)` の頭の名前も、この束縛を指すと読める（`refine_lower` は射影を `names.field(binding)` で引く）。すると、`type Box[T] = List[T]` に `Box[Span{x | Span.low(x) <= 3}]` を渡す自己完結した形が E0471 で断られる。`Field` を局所の値に含めた理由は、record の宣言の中の欄の篩で欄の名前 `low` を直接書く形（record の欄の型の中の別名の型引数）の捕獲を捕らえるためと読める。処置の前は値引数を持つ別名だけに届いていた。
- 実行しないと分からない点: 射影の頭の名前の `refs` が `Field` の束縛を指すか。
- 修正案: 呼び出しの頭として書かれた射影（`Expr::Call` の頭の名前）を捕獲の判定から除き、欄の名前を直接書いた参照だけを局所の値として数える。`Box[Span{x | Span.low(x) <= 3}]` の受理と、record の宣言の中の欄の直接の参照の拒否をテストに足す。

#### N-2【情報】依存する関数型の値の受け渡しが、処理系の不具合で断られる

- D-1 の規則は、同じ関数型の前の引数を指す番号（関数型の中では正しく閉じた番号）も自由として扱う。このため、`function(n: Integer, x: Integer{v | v < n}) -> Unit` の型を持つ関数を、同じ型を期待する引数へ渡す形も断られる。誤って受理する側ではなく、R10a.26 で置き換わる暫定として妥当である。後の単位で受理を戻すときの確かめる対象として記録する。

#### N-3【軽】`dependent_refinement_failure` の印が、報告されなかった失敗の後に残りうる

- `equal` と `flow` の入口で印を下ろすが、依存する篩で失敗した `equal` の結果を呼出し側が報告せずに捨て、次の `equal` を呼ばずに別の失敗を `failure` へ渡すと、無関係な誤りが処理系の不具合として報告される。どちらにしても誤りとして断るので受理は広がらないが、診断の取り違えになる。修正案: 印を失敗の符号と組にして返す（例: `Err` の側に区別を持たせる）か、`failure` の入口で、渡された `expected`・`found` が自由な値の変数を持つ篩を含むときだけ不具合として報告する。

### 総評

可。D-1〜D-7 は所見を解いた。D-8 は R10a.25 へ送る判断が記録されている。新しい所見は中 1（N-1）、軽 1（N-3）、情報 1（N-2）である。N-1 は受理を狭める側の誤りであり、受理を広げる経路は見つからなかった。N-1 は R10a.25 の前に直すことを推す。D-3 の範囲の広げ方は、設計者の見直しの対象として残る。
