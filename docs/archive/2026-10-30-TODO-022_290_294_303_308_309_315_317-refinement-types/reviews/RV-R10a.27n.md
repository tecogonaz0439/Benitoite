# RV-R10a.27n: ハンドラの節の範囲パラメータ（R10a.27n）の独立レビュー

- 対象: 枝 `m014/r10a-g` のコミット `24909ade218b5171b16ec2f55c8f08de298e4355`（R10a.27n の取り込み）。差分は `61d184871433bfa9a8c005cf731b70ea5e0c0c8e..24909ade218b5171b16ec2f55c8f08de298e4355`（処理系の 8 ファイルと [results.md](../r10a/r10a.27n/results.md)）。
- 照らした文書: [method-range-params.md](../r10a/method-range-params.md) の第3.3節・第5.2節と設計者の決定 Q1〜Q4、[s15-handoff.md](../r10a/lmr-codex/s15-handoff.md) の R10a.27n の行、Lean の `Typing.lean` の `HasTypeClausesQ.consRanges`、`Surface/OpenSurface.lean` の `HasClausesQ.consRanges`、`Atoms.lean` の `RangeIx.Covers`・`Atom.Covers`、`Le.lean` の `Eff.Covers`。
- 方法: 差分と関係するソースを読んだ。対象のコミットを `git archive` で作業木の外へ書き出してビルドし、その CLI の `check`・`run` で反例と対照を確かめた。追加された 5 件のテスト（`typeck::tests::refinement::clause_` で始まるもの）は写しで走らせ、全て成功した。lib 全件・clippy・統合テストは走らせていない（取りまとめの作業末の検査の記録を引く）。リポジトリのソースは変えていない。
- 各所見に「読めば確定」か「試して確かめた」かを書く。

## 結論

**不可**。節の剛な範囲の変数が、節の本体の型と `handle` の式の型以外の経路で節の外へ漏れ、型検査が受理する（F-1）。Lean の `consRanges` は `handle` の結果型・効果・関数の戻り値の型（`t`・`ε`・`R`）を外の文脈に置いて節の変数を書けなくしているので、処理系の受理の集合が Lean より広い。型パラメータの剛な変数（`ITy::Rigid`）では同じ形を既存の逃げ出しの検査が E0401・E0514 で断っており、範囲の剛な変数にだけ同じ検査が無い。F-1 を直し、反例を退行テストにしてから取り込みを確定することを求める。F-2（Lean の開いた表層の被覆との食い違い）は R10a.31・R50 の判断が要る。

## 観点 1: 受理を広げていないか

### F-1【重】節の剛な範囲の変数が、ラムダの戻り値の型・失敗の型・外で作った型変数と効果の変数を経て節の外へ漏れる（試して確かめた）

- 場所: `crates/benitoite/src/typeck/effects/handle.rs` の `recheck` の漏れの検査（追加の 99〜119 行目付近）と `contains_clause_range`。根の原因は `crates/benitoite/src/typeck/solve.rs` の `Solver::restrict_clauses`（908 行目付近）が `ITy::Rigid { clause, .. }` だけを節の外への逃げ出しとして断り、`ITy::Con(_, _, index)` の `index.clause_variable()` と関数型の潜在効果の原子を見ないことである。
- 内容: 漏れの検査は、範囲パラメータを持つ節の本体の型と `handle` の式の型だけを、解いた後に調べる。しかし節の本体からは、次の経路でも値と型が外へ出る。
  1. `return`（節の中の `return` は、それを含む関数かラムダから戻る。`docs/reference/benitoite.md` の第3節「Program structure」）。ラムダの戻り値の型は推論の型変数であり、節の外で作られている。
  2. `Failure.raise` の失敗の型。節の効果から外側の `handle` の失敗の節へ流れる。
  3. 節の外で作った型変数（ラムダの引数の型など）との単一化。
  4. 節の効果を外側の効果へ流す `rigid_clause_effect ⊆ ctx.effect` の被覆の制約。`ctx.effect` がラムダの本体の効果の変数のときは、`File.Read[節の変数]` の原子がそのままラムダの潜在効果に入る。
  1・2 は、節の外の呼び出しに節の変数を含む範囲の列が残り、`run` が codegen の処理系の不具合（終了状態 3）で止まる。記録の第7節 6 の「節の中の範囲の呼び出しが codegen で止まる」こととは別で、節の中に範囲の呼び出しが無くても起きる。
- 反例 1（ラムダの戻り値。`check` は終了 0、`run` は `open range reached the bytecode generator` で終了 3）:

  ```text
  import Benitoite.Unofficial.Scope
  import Benitoite.Unofficial.IO.File
  effect Source
    function fetch[range R: path](path: Scope.PathIn[R]) -> Unit
  end effect
  function handled(p: Scope.PathIn["/data/**"]) -> Unit uses File.Read
    bind g <- lambda()
      handle
        fetch(path: p)
      with
        case fetch(path) ->
          return Option.Some(path)
      end handle
      return Option.None
    end lambda
    match g() with
      case Option.Some(q) ->
        bind _ <- File.readTextIn(path: q)
        ()
      case Option.None -> ()
    end match
  end function
  function main() -> Unit
    ()
  end function
  ```

  対照: 節の外の `File.readTextIn(path: q)` を `bind _ <- q` に変えると、`check`・`run` ともに終了 0 になる。したがって終了 3 は、節の外へ漏れた `q: Scope.PathIn[rvar 0]` の読み取りによる。
- 反例 2（失敗の型。`check` は終了 0、`run` は同じく終了 3）: 上と同じ前置き（`import Benitoite.Unofficial.Failure` を加える）で、

  ```text
  function handled(p: Scope.PathIn["/data/**"]) -> Unit uses File.Read
    handle
      handle
        fetch(path: p)
      with
        case fetch(path) ->
          Failure.raise(error: path)
      end handle
    with
      case Failure.raise(error) ->
        bind _ <- File.readTextIn(path: error)
        ()
    end handle
  end function
  ```

- 反例 3（外で作った型変数。`check` は終了 0）: `handle` の前に `bind f <- lambda(x)`（本体は `bind _ <- x` と `()`）を置き、節の中で `f(x: path)` を呼ぶ。`f` の引数の型は節の外の型変数であり、`Scope.PathIn[rvar 0]` に束縛されたまま受理される。`handle` の後に `f(x: p)` を足すと、節の中の `f(x: path)` の位置に「expected `Scope.PathIn["/data/**"]`, found `Scope.PathIn[rvar 0]`」の E0401 が出るので、外の型変数が節の変数で束縛されていることが分かる。Lean ではラムダの引数の型は外の文脈の型であり、節の変数を書けないので型付かない。
- 対照（型パラメータ）: 操作を `function fetch[T](x: T) -> Unit` にし、反例 1 と同じ形で `return Option.Some(x)` とすると E0401（注記 "`T` is a type parameter of the operation `fetch`; a value of this type cannot leave the clause"）、反例 2 と同じ形で `Failure.raise(error: x)` とすると E0514、反例 3 と同じ形で `f(x: x)` とすると E0401 で断られる。範囲の剛な変数にだけ逃げ出しの検査が無い。
- 効果の変数への漏れ（経路 4）も確かめた。ラムダの中の `handle` の節で `File.readTextIn(path: path)` を呼び、そのラムダを `function() -> Unit uses File.Read["/data/**"]` の引数へ渡すと、E0519 の文言が `File.Read[rvar 0]` をラムダの潜在効果として示す。この形は Lean でも拒否される（固定の範囲は全ての具体化を覆わない）ので受理は広がらないが、節の変数が節の外の型に残っている。
- Lean との対応: `HasTypeClausesQ.consRanges`（核）と `Surface.OpenSurface.HasClausesQ.consRanges`（開いた表層）はどちらも、`handle` の結果型 `t`、効果 `ε`、関数の戻り値の型 `R` を外の文脈に置き、節の本体の型付けでは `shiftR (nr + 1) 0` で節の範囲の束縛の外へ移す。したがって `t`・`ε`・`R` は節の範囲の変数を含めず、反例 1・2 は Lean では型付かない。処理系の受理の集合は Lean より広い（観点 2 の問いへの答え）。
- 修正案:
  1. `restrict_clauses` を範囲の剛な変数にも広げる。`ITy::Con(_, args, index)` で `index.clause_variable()` の節が、束縛される型変数の節の文脈（`n.clauses`）に無ければ、`ITy::Rigid` と同じく `escaped` を立てて E0401 にする。関数型の潜在効果の原子（`f.effect.fixed.names` の添字）も同じく調べる。型パラメータの経路とそろうので、`recheck` の後付けの検査は不要になるか、念のための二重の検査として残すかを決める。
  2. 効果の変数の側も同じ文脈の制限を掛ける。節の外で作った効果の変数へ節の変数を含む原子が入るのは、Lean の `ε` に節の変数が書けないことに反する。被覆の制約（`rigid_clause_effect` から外側への `Cover`）で、外側が変数のときは節の変数の原子を同名の Top に置き換えて流す（Lean の核の「全ての具体化を覆うのは Top だけ」に当たる）か、文脈の外の効果の変数への束縛を断るかを選ぶ。前者は受理を変えず型だけを外の文脈に戻す。
  3. 反例 1〜3 を `typeck::tests::refinement` の退行テストにする（表の形で、型パラメータの対照と同じ符号を確かめる）。test-audit の作成時の関門の 3 の答えは「`clause_range_variable_does_not_leak_into_handler_type` は節の本体の型と `handle` の式の型だけを見る」である。
  4. `RangeIndex::vars_in` の文書のコメントの「節の外への漏れは型検査のハンドラの節が別に断る」は、直すまでは事実と違う（F-3）。
- 確度: 試して確かめた（反例 1〜3、対照の 4 件、効果の変数の 1 件）。根の原因の位置は読めば確定。

### F-2【中】Top が節の変数を覆う規則は、Lean の開いた表層の被覆より広い。また処理系では全ての被覆の比較に及ぶ（読めば確定。処理系の側は試して確かめた）

- 場所: `crates/benitoite/src/types/builtin.rs` の `RangeIndex::covers`、`crates/benitoite/src/typeck/scoped_calls.rs` の `index_covers_all`。Lean は `formal/Benitoite/Release/Refinement/Atoms.lean` の `RangeIx.Covers`・`Atom.Covers`（`| .name l (.fixed r), .name m (.fixed s) => …`、`| .name l (.rvar i), .name m (.rvar j) => l = m ∧ i = j`、それ以外は `False`）と `Le.lean` の `Eff.Covers`。
- 内容:
  1. 処理系の範囲: `RangeIndex::covers` は全ての `EffectName::covers` から呼ばれるので、Top が節の変数を覆う規則は `rigid_clause_effect` の外側への流れに限らない。`EffectRelation::Cover` を使う全ての制約（関数の本体と宣言の `uses`、呼び出し、ラムダの宣言した潜在効果、コールバックの引数）、`open_effects_covered`、`RangeAdmission::Covers` の許容（`symbolic_ranges`・`admits_indices`）、`ir/check.rs` の `EffectSet::covers` に及ぶ。節の変数が正しく節の中にだけ現れるなら、どの比較でも「全ての閉じた範囲の具体化について覆う」の意味で健全である（Top は全ての閉じた範囲を覆う）。広がるのは F-1 で節の外へ漏れた変数に対してだけであり、F-1 を直せばこの点は受理を広げない。
  2. Lean との食い違い: Lean の開いた表層（`Surface.OpenSurface.HasClausesQ.consRanges`）は節の本体を `od.rkinds ++ ks` の開いた範囲変数で型付け、効果の比較は `Eff.Covers` → `Atom.Covers` を使う。`Atom.Covers (.name l (.fixed .top)) (.name l (.rvar 0))` は定義により `False` である。したがって完了条件のテスト `clause_range_effect_is_covered_only_by_top` の受理の行（外側が `uses File.Read`、節の本体で `File.readTextIn(path: path)`）は、Lean の開いた表層の検査器では受理されない。核の `HasTypeClausesQ.consRanges` は節の本体を全ての閉じた `us` について `body.instR us` で型付けるので、`File.Read[us]` を Top が覆い、受理される。つまり処理系は核と一致し、開いた表層より広い。Lean の例（`CheckOperationRangeExamples.shifted_effect_checked` など）にも、節の範囲の原子を外側の Top で覆う形は無い。
  設計（第3.3節の案 A の「実用への影響」）と申し送りの行（「内側の File.Read[R] を全具体化で使う節の外側は Top で覆う」）は処理系の形を求めているので、決定と食い違うのは Lean の開いた表層の側である。
- 修正案: 処理系は変えない。R10a.31 の対応表と R50 の F-CONN の前に、次のどちらかを取りまとめが決める。(a) Lean の開いた表層に「節が束縛した範囲変数（`i < nr + 1`）の原子は同名の Top が覆う」被覆を足す（外の範囲変数 `ks` には足さない。処理系の R10a.21m の判断とそろえる）。(b) 処理系の受理が開いた表層より広い形として対応表に記録し、F-CONN の比較の対象から外す理由を書く。(a) なら Lean の作業として LMR の担当へ回す。
- 確度: Lean の側は読めば確定（定義の場合分け）。処理系の受理は完了条件のテストと CLI で確かめた。

### 観点 1 のその他の確かめ（所見なし）

- `RangeIndex::covers` の書き直しは、従来の組（Top・固定・宣言の範囲変数）の判断を変えていない。旧の `(range(), range())` の場合分けと新の場合分けを組ごとに比べた。`RangeIndex::fixed` は `Range::Top` を `None` にそろえるので `Index::Fixed(Range::Top)` は現れず、`(None, Fixed)` が真になるのは旧の `Range::Top.covers(r)` と同じである。`index_covers_all` と `symbolic_ranges` の `Covers` の腕も、従来の組では旧と同じ値を返す。（読めば確定）
- `admits_indices` の節の変数の腕は、種類だけを比べて個々の位置の許容を飛ばすが、その後の `RangeAdmission::Covers` の判定は残る。`(Top, 節)` だけが真、`(固定, 節)`・`(節, 固定)`・`(宣言の変数, 節)` は偽であり、全ての具体化の意味と一致する。（読めば確定）
- `caller_has_ranges` に `self.clauses.iter().any(|clause| clause.rigid_ranges)` を加えたことで、剛な節の中の範囲の位置の呼び出しは、節の変数と無関係なものも開いた列の経路（`symbolic_ranges` と `open_effects_covered`）を通る。保留した節の走査でも `Environment` が `clauses` を保存・復元するので、入れ子の `handle` の節の中でも外の剛な節は見える。開いた経路は既存の閉じた経路より多く断ることはあっても受理を広げない。（読めば確定）
- `pending_io` の条件に `clause_variable()` を加えた変更は、節の変数を持つ単一対象の操作の入力を、宣言の範囲変数と同じく開いた列として呼び出しの列と潜在効果へ写すだけである。（読めば確定）
- `ity_has_range_variable` に節の変数を加えた変更は、注釈の無い `bind` の局所の型を開いた範囲のまま記録するだけで、受理の判断に関わらない。（読めば確定）
- `vars_in` が節の変数に真を返す影響: `ir/check.rs` の範囲の実引数と `indices_valid` は節の変数を素通りさせる（取りまとめが R10a.29m の依頼に明記済み）。`cli/inspection.rs` の入口の契約は `ix.range()` が `None` を返すので節の変数を処理系の不具合として止める。`file_origins` は節の変数を含む `File.Read` を正しい読み取りの由来として数えるが、範囲の値は使わない。codegen は開いた範囲を処理系の不具合で止める。どれも、F-1 の漏れが無ければ節の外で節の変数を見ることは無い。（読めば確定）
- 漏れの検査（`contains_clause_range`）は、`Ty::Con` の型引数と添字、`Ty::App` の型引数、`Ty::Fn` の引数・結果・潜在効果の原子・失敗の型、`Ty::Refined` の基の型を辿る。篩の述語は型を含まない。`widen_clause_ranges` は診断の期待側の表示にだけ使い、検査の判断には使わない。辿る位置に欠けは無い。欠けているのは調べる型の集合（F-1）である。（読めば確定）

## 観点 2: Lean の規則との対応

- 節の本体を全ての閉じた範囲の具体化について型付ける: 処理系は節の範囲パラメータを `RangeIndex::clause_var(clause, i, kind)` で置き、閉じた範囲へ具体化しない。値の型の照合では不変（`Scope.PathIn` の Top や固定の範囲と一致しない。完了条件のテストの `top parameter`・`fixed annotation` の行）、`resume` の入力の型も節の変数で読む。核の `consRanges` の `∀ us` と一致する。
- 外の範囲変数と節の変数の区別: `Index::Var` と `Index::Clause` を別の種類にし、`covers` も互いに覆わない。`clause_inside_range_function_keeps_both_contexts` の `mixed ranges` の行が確かめる。入れ子の同じ操作の二つの節（内の `inner` と外の `path` を同じ範囲の引数へ渡す形）も CLI で E0519 になることを確かめた。Lean の二重の節（`Nested.nested_lists_checked`・`Nested.wrong_resume_rejected`）と同じ区別である。
- 外への漏れの拒否: F-1 のとおり不足している。
- 効果の被覆: F-2 のとおり、処理系は核と一致し、開いた表層より広い。外の範囲変数 `R` の原子を Top が覆わない点（`top only` の行）は、Lean の `Atom.Covers` とも一致する。
- 組み込みが選ぶ S と利用者の全具体化の区別: `select` と `finish` は `user_declaration`（`Entry`・`User`・`Package` のモジュール）で分ける。標準ライブラリの `.bnt` に範囲パラメータを持つ操作は無いことを確かめた（`[range ` を含む `.bnt` は無い）。
- U-9: 記録の第2.6節のとおり、末尾で再開するかの判定は構文だけで範囲パラメータを見ない。読んで同意する。

## 観点 3: 組み込みの節の選択と E0521

所見なし。`select` は利用者の操作を `ranges` に入れなくしただけで、組み込みの操作の `clause_ranges` の呼び出し、`handled` の計算、`recheck` の E0521 の比較は変えていない。組み込みの節の効果は従来どおり `clause_effect` から構造上の包含で外側へ流れ、剛な節の効果だけが別の `rigid_clause_effect` から被覆で流れる。基準で終了状態 3 だった経路（利用者の操作の署名に組み込みの `signature_valid` を掛けていた `RangeSignature::instantiate`）は、利用者の操作では通らなくなった。（読めば確定）

## 観点 4: 規約

### F-3【軽】コメントの根拠の引用と記述の不正確（読めば確定）

- `crates/benitoite/src/types/builtin.rs` の `RangeIndex` の文書のコメントは「（設計書 01-06「エフェクトの宣言とハンドラの型付け」）」と引くが、見出しは「エフェクトの宣言とハンドラの型付け（初回リリース版）」である（AGENTS.md「章ファイルの構成」は見出しを名前で引く）。`handle.rs` の引用は正しい。
- `RangeIndex::vars_in` のコメントの「節の外への漏れは型検査のハンドラの節が別に断る」は、F-1 を直すまで事実と違う。直した後の検査の場所（`restrict_clauses` など）を書く。
- `scoped_calls.rs` の `index_covers_all` のコメントは「Top は節の剛な範囲の変数も覆う」の根拠に 01-06「エフェクトの包含」を引くが、同節はまだその規則を書いていない（記録の第7節 12 のとおり設計書の改訂は段末）。段末の改訂で同節に規則を加えることを申し送りに残す。
- 修正案: 上の 3 点を直す。

`unwrap`・`expect`・添字・`as` の数値変換・新しい大域の状態・`unsafe`・`#[allow]` は加えていない。処理系の不具合の説明（`user operation clause signature instantiation failed`）を本体に直接書くのは、AGENTS.md「文言」の例外に当たる。計上しない仕事の形（解決のたびに全体を再訪する走査など）と、等しい要素で順を早く決める形は見当たらない。`recheck` の漏れの検査はハンドラごとに一度だけ診断を出し、節の順（ソースの順）で最初の漏れを示すので、結果は決定的である。

## 観点 5: テスト

### F-4【軽】拒否の行の符号を固定していない。漏れの経路のテストが足りない（読めば確定。符号は試して確かめた）

- `clause_inside_range_function_keeps_both_contexts` の拒否の 3 行（`outer only`・`top only`・`mixed ranges`）は「何かの誤りがある」ことと処理系の不具合が無いことだけを確かめる。記録の第3節の表は 3 行とも E0519 と書き、CLI でも `top only`・`mixed ranges` が E0519 であることを確かめた。源の文字列の書き誤りや無関係な誤りでも通るので、`C::E0519` を確かめる形にする。
- 漏れの退行テストは `clause_range_variable_does_not_leak_into_handler_type`（節の結果の関数型）だけで、F-1 の経路（`return`、失敗の型、外の型変数、外の効果の変数）を捕まえない。F-1 の修正と一緒に加える。
- その他の 4 件は、記録の第4節の関門の答えのとおり、現実的な退行（節の範囲を Top や閉じた範囲で具体化する、節の変数を宣言の変数と取り違える、固定の範囲が節の変数を覆う）を捕まえる。特に `clause_range_effect_is_covered_only_by_top` の `File.Read["/**"]` の行は、固定の範囲の被覆を節の変数へ広げる退行を捕まえる。

### I-1【情報】節の変数から Top への明示の拡大（`Scope.widenPathIn`）は断られる（試して確かめた）

剛な節の中で `bind q: Scope.PathIn <- Scope.widenPathIn(path: path)` と書くと E0519 になる。効果の被覆では Top が節の変数を覆うのに、値の拡大の許容では覆わないので、二つの規則の向きが違う。Lean の開いた表層（`RangeIx.Covers`）と処理系の宣言の範囲変数の扱いとは一致し、受理を広げる側ではない。核の全ての具体化の意味では受理してよい形なので、設計書の段末の改訂か R60 で扱いを決める候補として記録する。原因の経路（`symbolic_ranges` のどの列が Top にならないか）は調べていない。

## 所見の一覧

| 番号 | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| F-1 | 重 | `typeck/solve.rs` の `restrict_clauses`、`typeck/effects/handle.rs` の `recheck` | 節の剛な範囲の変数が `return`・失敗の型・外の型変数と効果の変数を経て節の外へ漏れ、`check` が受理し `run` が終了 3。型パラメータでは同じ形を断る。Lean より広い | 試して確かめた |
| F-2 | 中 | `types/builtin.rs` の `RangeIndex::covers`、Lean の `Atom.Covers` | Top が節の変数を覆う規則は核と一致し、Lean の開いた表層より広い。処理系では全ての被覆の比較に及ぶ（F-1 を直せば受理は広がらない） | 読めば確定・試して確かめた |
| F-3 | 軽 | `types/builtin.rs`、`typeck/scoped_calls.rs` のコメント | 見出しの引用の欠け、漏れを断るという事実と違う記述、設計書にまだ無い規則の引用 | 読めば確定 |
| F-4 | 軽 | `typeck/tests/refinement.rs` | 拒否の行の符号を固定していない。漏れの経路のテストが足りない | 読めば確定・試して確かめた |
| I-1 | 情報 | 値の拡大の許容 | 節の変数から Top への `widenPathIn` は断られる。効果の被覆と向きが違う | 試して確かめた |
