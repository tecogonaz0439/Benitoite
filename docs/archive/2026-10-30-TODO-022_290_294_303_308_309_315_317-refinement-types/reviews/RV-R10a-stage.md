# RV-R10a-stage: R10a 段末レビュー（ChatGPT Pro）

- 対象: `review/r10a-stage`（コミット `d45496400db21773da4f023bef74f74e64711f4b`）。依頼文は取りまとめの案を設計者が了承したもの。Claude（Opus）の段末レビュー [RV-R10a.F](RV-R10a.F.md) と処置の確認 [RV-R10a.F-confirm](RV-R10a.F-confirm.md) の処置の後の状態である。

- 回答: 設計者が受け取った回答を、次の「回答」の節にそのまま写した（見出しの段だけを二段下げた）。回答の中のリンクは公開のリポジトリの指定コミットを指す。

- 処置: 末尾の「取りまとめの判断と処置」の節に書く。

## 回答

### レビュー結果：不可

指定コミット **`d45496400db21773da4f023bef74f74e64711f4b`** を対象に、計画・処置記録・Rust 実装・対応する Lean の定義を照合し、反例を実行しました。**Lean の規則より広い受理に当たる「重」の所見が4件あります。** 特に、篩の義務が作られない経路と、篩の述語の形成検査の不足は、R10b の含意判定を待つ問題ではありません。R10a の受理範囲を守るために、この段で処置が必要です。

Rust のビルドは成功しました。以下では、CLI の `check`・必要な例の `run` に加え、公開 API から篩の義務件数、脱糖結果、`ir::check::check_program`、コード生成を個別に確認しています。既存テスト全件と Lean の証明の再実行はしていません。リポジトリのソースは変更していません。

以下の行番号はすべて指定コミットのものです。表記を短くするため、次の略記を使います。

- `src/`：`crates/benitoite/src/`
- `Refinement/`：`formal/Benitoite/Release/Refinement/`
- `改造/`：ご指定の `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/`

なお、以下の一部の反例では、問題の関数を空の `main` から呼んでいません。Lean の `Program.WellTyped.defs` は**全定義**の検査を要求し、`Def.WellTyped` は本体とは別に署名の `Ty.AnnotationR` を要求します。そのため、未使用であることは反例を無効にしません。[全定義の条件](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Surface/Theorems.lean#L123-L127)、[定義の型付け](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Surface/Program.lean#L35-L39)

#### 1. 【重】パイプと `resume` が篩の義務を作らず、演算結果に誤って残った篩を受け入れる

**場所**

- `src/typeck/generate.rs:595–642` の `apply`、`:1417–1473` の `unary`、`:1478–1488` の `pipe`
- 同 `:651–684` の `binary_constraints`
- `src/typeck/effects/mod.rs:162–195` の `resume_expr`
- `src/typeck/solve.rs:856–869`、`:2190–2209`

[パイプの適用経路](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/typeck/generate.rs#L595-L642)、[`resume` の経路](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/typeck/effects/mod.rs#L162-L195)

**内容・反例**

次を `check` が終了状態 **0** で受理します。

```benitoite
function need(x: Integer{v | 0 < v}) -> Unit
  ()
end function

function bad(x: Integer{v | 0 < v}) -> Unit
  (-x) |> need
end function

function main() -> Unit
  ()
end function
```

この例について、篩の義務は **0件**、コア IR 検査の誤りも **0件**、コード生成も成功しました。一方、パイプを通常の呼出し `need(-x)` に変えると **E0473** になります。

二つの問題が組み合わさっています。

1. `unary` は数値演算が可能かを検査した後、被演算子の型 `t` をそのまま返します。`OneOf` の検査は篩の基の型で行うため、`-x` にも `Integer{v | 0 < v}` が残ります。`x - x` も同様に正の篩を保持します。
2. 名前だけを右辺に置くパイプは `apply` に入り、引数に通常の `flow` を使います。この経路は `RefineObligation` を作りません。その結果、同じ閉じた述語の構造比較が通り、誤った演算結果の型を受け入れます。

`x = 1` なら `-x = -1` なので、`need` の引数契約は成り立ちません。`(x - x) |> need` に変えた例も受理されました。

`resume` にも同じ義務の欠落があります。

```benitoite
effect Positive
  function positive() -> Integer{v | 0 < v}
end effect

function bad(x: Integer{v | 0 < v}) -> Integer
  return handle positive() with
    case positive() -> resume(-x)
  end handle
end function

function main() -> Unit
  ()
end function
```

これも `check` が終了状態 **0** で受理します。`resume_expr` は操作の結果型への通常の `Constraint::Flow` だけを作っています。

Lean のパイプ規則は引数列の `ValsTel` を要求し、負号の規則は組込みの結果から結果型への `Ty.LeQ` を要求します。`resume` も継続の入力型で引数を型付ける必要があります。入力の正の篩を負号の結果へ無条件に保存する規則ではありません。[パイプ規則](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean#L565-L583)、[負号の規則](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean#L713-L721)、[`resume` の規則](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean#L928-L931)

**修正案**

- 算術演算の結果を、証明なしに被演算子の篩型にしないでください。R10a では基の型を結果とする処置が可能です。
- パイプによる適用と `resume` を含め、篩の位置への値の流れから義務を作り、R10a では E0473 に到達させてください。
- `apply` の期待引数型は生成時点では新しい型変数です。単に `flow` を `flow_with_refinement` に置き換えるだけでは、生成時の `has_refinement()` が偽になる可能性があります。通常の呼出しと同じ遅延処理に載せるなど、**行先の型が解決した時点で義務を作る**必要があります。

**確度：実行と読解で確定。**

#### 2. 【重】篩の中の射影・構成子判定で、受け手の名目型を検査していない

**場所**

- `src/typeck/refine_lower.rs:131–150` の `lower_call`
- 同 `:936–956` の `lower_predicate_call`
- `src/typeck/decls.rs:128–180` の `TermContext`
- `src/types/refine.rs:1271–1273`、`:1523`

[射影の変換](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/typeck/refine_lower.rs#L131-L158)、[構成子判定の変換](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/typeck/refine_lower.rs#L936-L956)

**内容・反例**

別の record の欄を読む述語が受理されます。

```benitoite
record A
  n: Integer
end record

record B
  s: String
end record

function bad(x: B{v | 0 < A.n(v)}) -> Unit
  ()
end function

function main() -> Unit
  ()
end function
```

`check`・`run` は終了状態 **0** です。篩の義務は **0件**、コア IR 検査も通ります。

`lower_call` は射影名から `FieldRef` を得ると、その受け手が射影元の record かを確認せず `Term::Field` を作ります。その後の sort 検査も、受け手が `Sort::Data` であることしか要求しません。

同様に、別々に宣言した `Shape` と `Color` に対して、`Color{v | Shape.isCircle(v)}` という注釈も受理されました。構成子判定でも、受け手の data と構成子の所属 data の一致を確認していません。

Lean では、射影の `FieldRef.Declared` が `Term.HasData … receiver ref.owner …` を要求し、構成子判定の `Pred.Declared` が受け手の data と構成子の所属 data の一致を要求します。両者の sort が `Data` であるだけでは足りません。`Term.HasData.widen` も名目型を保ち、型引数だけを読み替えるため、この反例は救済されません。[Lean の宣言検査](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Declared.lean#L17-L74)

**修正案**

値の文脈に sort と整数幅だけでなく、名目型と型引数を確認できる情報を保持し、注釈を構築するときに `Term.HasData`・`FieldRef.Declared`・`Pred.Declared` に相当する検査を行ってください。射影の結果 sort も、受け手の型引数で欄型を具体化した結果から確認する必要があります。

これは含意の証明ではなく、述語をそもそも形成できるかの検査です。R10b へ送るべき問題ではありません。

**確度：実行と Lean の必要条件の読解で確定。**

#### 3. 【重】sort を持たない型を `Data` として扱い、形成不能な述語を受理する

**場所**

- `src/typeck/decls.rs:183–218` の `sort_of_ty`・`sort_of_builtin`
- 同 `:1073` の `refined_type`
- 同 `:2232` の `signature_with_file`、入れ子の関数型を扱う同種の処理

[`sort_of_ty` の実装](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/typeck/decls.rs#L183-L218)

**内容・反例**

```benitoite
data Shape
  Circle
  Square
end data

function bad[T](x: T{v | Shape.isCircle(v)}) -> Unit
  ()
end function

function main() -> Unit
  ()
end function
```

`check`・`run` は終了状態 **0**、篩の義務は **0件**、コア IR 検査も通ります。

`sort_of_ty` は、型パラメータ、関数型、型適用、剛な型変数、外部型などにも `Some(Sort::Data)` を返します。呼出し側にも `unwrap_or(Sort::Data)` があります。しかし Lean の `Ty.sort?` は、型変数や関数型などについて `none` を返します。`constructorIs` の述語は実際の `Data` sort を要求するため、この注釈は形成できません。[Lean の sort](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Context.lean#L19-L39)、[構成子判定の sort 条件](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Context.lean#L125-L127)

先行する関数型の引数 `f: function() -> Unit` を、後続引数の篩の中で `Shape.isCircle(f)` として使う例も受理されました。

**修正案**

Lean の `Ty.sort?` に合わせて「sort がない」状態を保持してください。その状態を `Data` で埋めず、述語中で観測しようとした位置で拒否する必要があります。文脈の束縛位置は保持したまま、sort を `Option` または元の型から求める設計が適切です。

なお、`T{v | true}` のように `v` を観測しない述語まで一律に禁止する必要はありません。必要なのは、存在しない sort を仮定しないことです。

**確度：実行と読解で確定。**

#### 4. 【重】範囲パラメータを持つ `main` を入口として受理する

**場所**

`src/typeck/decls.rs:3048–3075` の `check_entry`、特に `:3060`。[入口の検査](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/typeck/decls.rs#L3048-L3075)

**内容・反例**

```benitoite
function main[range R: path]() -> Unit
  ()
end function
```

`check`・`run` とも終了状態 **0** です。

`check_entry` は型パラメータとエフェクトパラメータを調べますが、別表にある範囲パラメータを調べていません。Lean の `Program.HasMain` は明示的に `d.rangeParams = []` を要求し、開始の閉包も空の範囲列で `main` を呼びます。[Lean の入口条件](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/SurfaceMain.lean#L31-L37)

ここで確認した影響は、Lean の実行開始条件を満たさない入口の受理です。

**修正案**

`main` の検査で `range_signatures` も参照し、範囲パラメータが空であることを要求してください。同じく型・エフェクトパラメータだけを確認している `@test` の入口検査も合わせて点検してください。コア IR 側でも入口の引数列の条件を検査すると、脱糖とは独立した確認になります。

**確度：実行と読解で確定。**

#### 5. 【中】部分適用で、型引数を経由した呼出し元の範囲変数を捕獲する

**場所**

- `src/typeck/calls.rs:381–392` の部分適用の結果型の等置
- 同 `:839–845` の範囲具体化
- 同 `:1501–1538` の `instantiate_function_ranges`・`instantiate_ity_ranges`

[部分適用の等置](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/typeck/calls.rs#L381-L392)、[具体化を適用する箇所](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/typeck/calls.rs#L835-L855)

**内容・反例**

```benitoite
import Benitoite.Unofficial.Scope

function both[range Q: path, T](p: Scope.PathIn[Q], x: T) -> T
  return x
end function

function outer[range R: path](e: Scope.PathIn["/etc/**"], r: Scope.PathIn[R]) -> Scope.PathIn[R]
  bind f: function(x: Scope.PathIn[R]) -> Scope.PathIn[R] <- both(p: e, x: _)
  return f(x: r)
end function

function main() -> Unit
  ()
end function
```

`check` は **E0401、終了状態2** になります。診断では、本来 `Scope.PathIn[R]` のままである `x` と結果型が `Scope.PathIn["/etc/**"]` に変わっています。

部分適用の期待結果型から `T := Scope.PathIn[R]` が決まった後、具体化済みの関数型全体に呼出し先の範囲置換を適用します。呼出し元の `R` と呼出し先の `Q` がともに番号0なので、型引数の中の `R` まで置換されます。

対照として、`outer` に未使用の範囲パラメータを先に追加して、

```benitoite
function outer[range S: path, range R: path](...)
```

とし、`R` の番号を1にすると **終了状態0** になります。直接の `both(p: e, x: r)` も通ります。

Lean の直接呼出しは `instantiatedTel (openRangeTel xs fd.tel) ts es` としており、宣言の範囲置換を先に行い、その後に呼出し元の型引数を入れます。[Lean の具体化順序](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean#L136-L142)

**修正案**

F-1 の脱糖側の修正と同じ原則を、型検査の部分適用にも適用してください。宣言スキームに対して範囲を具体化してから型・行引数を代入するか、範囲変数の所属を区別する必要があります。既に呼出し元の型が入った関数型全体へ、呼出し先の番号による置換をかけてはいけません。

**確度：実行と読解で確定。今回の反例の結果は誤拒否であり、受理拡大までは確認していません。**

#### 6. 【中】関数型の引数の潜在エフェクトを範囲推定で読まず、具体化可能な呼出しが内部停止する

**場所**

`src/typeck/calls.rs:1461–1498` の `collect_range_indices`、特に関数型の腕 `:1486–1490`。内部停止は同 `:857–867`。[範囲を集める処理](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/typeck/calls.rs#L1461-L1498)

**内容・反例**

```benitoite
import Benitoite.Unofficial.IO.File

function invoke[range R: path](f: function() -> Unit uses File.Read[R]) -> Unit uses File.Read[R]
  f()
end function

function read() -> Unit uses File.Read["/data/**"]
  ()
end function

function main() -> Unit uses File.Read["/data/**"]
  invoke(f: read)
end function
```

`check` は終了状態 **3** となります。

```text
user range parameter was not determined by call arguments
```

引数 `f` の型から `R := "/data/**"` という妥当な具体化を得られますが、`collect_range_indices` の関数型の腕は引数型と結果型しか走査せず、潜在エフェクトを読みません。`invoke` の `R` を固定の `"/data/**"` に置き換える対照は受理されます。

既存の F レビューにある「範囲が効果だけに現れる」例は、値引数のない `f[range R: path]() …` です。今回の例では、**実際に渡した値引数の型に範囲像があります**。後段一覧の同じ行に含めるとしても、この形と原因を明記する必要があります。[既存レビューの例](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/reviews/RV-R10a.F.md#L112)

**修正案**

関数型の潜在エフェクトも範囲の照合対象にしてください。エフェクト名・範囲の位置・被覆関係を確認して具体化し、複数候補や不一致を処理する必要があります。暫定的に未対応とする場合は、この形を担当段付きで一覧に記載してください。

**確度：実行と読解で確定。**

#### 7. 【中】ラムダ内の開いた組込みの効果を、ラムダ自身ではなく外側の関数の宣言で検査する

**場所**

`src/typeck/scoped_calls.rs:189–207`、特に次の検査です。

```rust
open_effects_covered(&self.scheme.effects, &scheme.effects)
```

[該当箇所](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/typeck/scoped_calls.rs#L189-L207)

**内容・反例**

```benitoite
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File

function defer[range R: path](p: Scope.PathIn[R]) -> (function() -> Unit uses File.Read[R])
  return lambda() -> Unit uses File.Read[R]
    bind _ <- File.readTextIn(path: p)
    return ()
  end lambda
end function

function main() -> Unit
  ()
end function
```

`check` は **E0519、終了状態2** です。外側の `defer` にも `uses File.Read[R]` を追加すると受理されます。

しかし、`defer` が行うのはクロージャの構築です。読み取りはラムダを呼んだときの効果であり、ラムダには既に正しい宣言があります。Lean の `E_Lam` も、ラムダ本体を潜在エフェクトで型付け、ラムダ式自体の効果を `Eff.empty` とします。[Lean のラムダ規則](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean#L773-L777)

**修正案**

現在の式・ラムダのエフェクト文脈に対して検査してください。生成時点で文脈が未確定なら、適切な文脈を保持した制約として解く段へ送る必要があります。過去の「ラムダの効果を落とす」欠陥を再導入しないよう、検査を削除する処置は避けてください。

**確度：実行と読解で確定。**

#### 8. 【中】`TopFn` の開いた範囲列をコード生成が捨て、R30 までの停止条件を実施していない

**場所**

- `src/bytecode/codegen/emit.rs:1235–1243`
- `src/refinterp/eval.rs:258–262`
- 記録：`改造/r10a/r10a.29a/results.md:72,141,201`

[コード生成](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/bytecode/codegen/emit.rs#L1235-L1252)、[参照インタプリタ](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/refinterp/eval.rs#L258-L274)

**内容・反例**

```benitoite
import Benitoite.Unofficial.Scope

function size[range R: path](p: Scope.PathIn[R]) -> Integer
  return 1
end function

function caller[range R: path](p: Scope.PathIn[R]) -> Integer
  return size(p: p)
end function

function main() -> Unit
  match Scope.checkPathIn(pattern: "/tmp/**", path: "/tmp/x") with
    case Result.Ok(p) -> bind _ <- caller(p: p)
    case Result.Error(_) -> ()
  end match
end function
```

`caller` 内の `size` 参照には開いた範囲列が載りますが、`check`・`run` とも終了状態 **0** です。コア IR 検査とコード生成も成功します。

組込みの腕は `closed_ranges` で開いた列を拒否する一方、利用者関数の腕は `ValKind::TopFn { def, .. }` として `ranges` を読みません。参照インタプリタにも同じ欠落があります。

記録には W16 を「`TopFn` と `Builtin` の両方の開いた列を実行の段で止める」として解消済みにしていますが、指定コミットの実装とは一致しません。[処置記録](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a.29a/results.md#L135-L141)

**修正案**

R30 までは `TopFn.ranges` にも閉じの検査を適用し、開いていれば指定どおり内部停止させてください。組込みを含まない利用者関数間の呼出しで回帰検査を置くと、この欠落を直接検出できます。

この純粋な反例だけで範囲付き I/O の逸脱を示したとはしていません。R10a の停止契約と記録への違反として「中」とします。

**確度：バイトコード経路は実行で確定。参照インタプリタの同じ欠落は読解で確定。**

#### 9. 【中】コア IR 検査器が、範囲パラメータを持たない関数への余分な範囲引数を検査しない

**場所**

`src/ir/check.rs:405–445` の `instantiate`、特に範囲署名がない場合の `:443–445`。`TopFn` からの呼出しは `:596–601`。[該当処理](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/ir/check.rs#L405-L445)

**内容・反例**

次のプログラムを脱糖します。

```benitoite
function id(x: Integer) -> Integer
  return x
end function

function main() -> Unit
  bind _ <- id(x: 1)
end function
```

その後、`main` の `id` 参照の IR を、次のように変更しました。

```rust
ranges = vec![RangeIndex::var(0)];
```

変更前・変更後とも、`check_program` の誤りは **0件** でした。

`id` は範囲引数を0個要求し、`main` にも範囲変数はありません。したがって、余分な引数と範囲外の変数の両方を含みます。しかし `range_signatures` に項目がない場合、検査器は渡された列を確認せず、元のスキームを使います。Lean の `RangeArguments` は列の長さの一致と各添字の有効性を要求します。[Lean の範囲引数条件](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Surface/RangeAliases.lean#L12-L19)

これは**独立検査器への変異入力による反例**です。この不正 IR を生成するソース言語の経路まで確認したという主張ではありません。

**修正案**

範囲署名がない場合を「要求個数0」として扱い、渡された列が空であることを確認してください。すべての参照について、列の個数・呼出し元の範囲文脈・各添字の有効性を検査する必要があります。

**確度：IR の変更実験と読解で確定。**

#### 10. 【中】IR の篩の一律消去が、定義の効果・射影関数・ADT 表で徹底されていない

**場所**

- `src/ir/desugar/decls.rs:20–25`：ADT 表は複製、スキーム表だけ消去
- 同 `:214–225,276–277`：通常の定義に元のスキームの結果・効果を使用
- 同 `:433–438,474,496–497`：record の射影関数に元の型を使用

[IR の表の作成](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/ir/desugar/decls.rs#L15-L29)、[定義の作成](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/ir/desugar/decls.rs#L214-L277)

**内容・反例**

次の例は型検査を通りますが、脱糖結果をコア IR 検査器が拒否します。

```benitoite
import Benitoite.Unofficial.Failure

function f() -> Unit uses Failure.Fail[Integer{v | 0 < v}]
  ()
end function

function main() -> Unit
  ()
end function
```

スキーム表では失敗型が `Integer` に消去されている一方、`Def.eff` には `Integer{v | 0 < v}` が残り、比較が不一致になります。

次の例にも残ります。

```benitoite
record Box
  values: List[Integer{v | 0 < v}]
end record

function main() -> Unit
  ()
end function
```

確認結果は次のとおりです。

| 例 | 型検査 | 篩の義務 | コア IR 検査 |
|---|---:|---:|---:|
| 篩付きの失敗型 | 成功 | 0件 | 1件の誤り |
| `List` の要素に篩を持つ record | 成功 | 0件 | 4件の誤り |

どちらもコード生成自体は成功しました。したがって、ここでの所見は CLI の終了状態3ではなく、**受理したソースから、独立検査器が拒否する不整合な IR を生成すること**です。

「脱糖が IR に書く全ての型から篩を消す」という取りまとめ判断を、実装が満たしていません。[判断の記録](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/plan.md#L562)

**修正案**

IR 用の宣言環境を作る時点で、スキーム、定義の結果と効果、射影関数、ADT の欄型を一貫して消去してください。式・局所の型だけを消去する方式では漏れます。コア検査器の比較を緩める処置は適切ではありません。

**確度：脱糖・独立検査・コード生成の実行で確定。**

#### 11. 【中】record の射影を使う篩が、別名の処理順や record の宣言順によって内部停止する

**場所**

- `src/typeck/decls.rs:2658` の `prepare_aliases`
- 同 `:2664–2672` の data・record の処理順
- 同 `:2120,2146–2154` の欄の変換と射影表の登録
- `src/typeck/refine_lower.rs:145–158`

[前処理の順序](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/typeck/decls.rs#L2658-L2672)

**内容・反例**

```benitoite
record A
  n: Integer
end record

type PositiveA = A{x | 0 < A.n(x)}

function main() -> Unit
  ()
end function
```

`check` は終了状態 **3** となります。

```text
refinement field has no projection
```

`A` を別名より前に書いても、別名の準備が record の欄表の作成より先なので失敗します。

また、record の欄の篩から後続の record の欄を読む例も同じ内部停止になり、参照先 record を前に移すと終了状態0になります。record の値を構築する必要はなく、既知の「篩付き record の構築・更新」の制限とは別の経路です。

この二つの懸念は `.24/results.md` に残っていますが、中央の後段一覧に担当付きで載っていません。[単位の申し送り](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a.24/results.md#L219-L223)

**修正案**

射影を解決できる宣言情報の収集と、欄型・篩の変換を分けるか、依存に沿って遅延処理してください。単純に別名を record の後へ移すだけでは、record の欄型が別名を使う依存に対応できません。

後段へ送る場合も、別名経由と record 間の参照を区別して、担当段と受理へ移す条件を一覧に明記してください。

**確度：宣言順を変えた対照を含め、実行で確定。**

#### 12. 【中】data の構成子の欄と `implement` 対象の篩の仮拒否が、中央の後段一覧から漏れている

**場所**

- `src/typeck/tests.rs:2154–2156,2164–2166`
- `src/typeck/decls.rs:1047–1057`
- `改造/r10a/r10a.31/correspondence.md:106–137`

[現行の仮拒否テスト](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/typeck/tests.rs#L2153-L2166)、[中央の一覧](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a.31/correspondence.md#L106-L137)

**内容・反例**

```benitoite
data Box
  Box(Integer{v | 0 < v})
end data

function main() -> Unit
  ()
end function
```

この例は終了状態 **3**、`refined type reached type checking` になります。`implement C[Integer{v | 0 < v}]` に篩を記述する形も、同じ内部停止を実行で確認しました。

拒否自体は既知の暫定処置で、現行テストにも残っています。しかし、中央一覧には篩付き定数が追加された一方、この二つはありません。data の構成子を呼ばない例でも止まるため、「篩付き record の構築」の行では表せません。

**修正案**

少なくとも次の二行を追加し、担当段と完了条件を割り当ててください。

| 形 | 明記すべき作業 |
|---|---|
| data の構成子の欄に篩型 | 欄型の変換、構築時の義務、必要なパターン側の事実化 |
| `implement` の対象の型引数に篩型 | 実装対象の型形成、メソッド署名の照合における篩の扱い |

この所見は、意図的な拒否を新しい受理拡大と評価するものではありません。後段への引継ぎが欠けているという記録上の問題です。

**確度：現行テスト・記録・実行で確定。**

#### 13. 【中】`admits_indices` と Lean の `AdmitsCheck` の対応付けが別概念になっている

**場所**

`改造/r10a/r10a.31/correspondence.md:89`。[対応表の行](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a.31/correspondence.md#L89)

**内容**

対応表は `RangeSignature::admits_indices` を `OpenLeafFormation.AdmitsCheck` に対応させていますが、検査対象が異なります。

| 定義 | 検査対象 |
|---|---|
| Rust `admits_indices` | 範囲列の個数、固定範囲・呼出し元の範囲変数の種類、`Any`・`Covers` |
| Lean `AdmitsCheck` | 型引数の制約 `SatAll`、型の形成・`Ordinary`、行引数の個数・形成、行変数の位置、`NoFail` の移し |

Lean の `AdmitsCheck` は、範囲実引数の列自体を引数に持ちません。[Rust の検査](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/crates/benitoite/src/types/signature.rs#L225-L267)、[Lean の定義](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Surface/OpenLeafFormation.lean#L29-L37)

**修正案**

範囲列の検査は、次に分けて対応付けてください。

- 個数・種類：`Surface.RangeArguments`
- 標準組込みの追加条件：`Surface.RangeStandard.RangeCheck`
- 全具体化についての意味上の条件：`Surface.OpenSurface.RangesAdmit`

`RangeStandard.ranges_of_check` が、前二つから全具体化での条件を導いています。[該当定義と定理](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/formal/Benitoite/Release/Refinement/Surface/RangeStandard.lean#L119-L131)

Rust の TOP と範囲変数の組合せには既知の保守的な拒否があるため、対応を同値と記さず、その差も注記してください。型・行引数についての `AdmitsCheck` の条件は別行で追跡する必要があります。

この対応誤りだけから、型・行引数の検査全体が未実装だとは判断していません。ただし、この行はそれらの検査を満たした根拠にはなりません。

**確度：読解で確定。**

#### 14. 【中】R10a 全体の完了条件と、LMR 待ちの群 G の位置付けが整合していない

**場所**

- `改造/r10a/method-range-params.md:261–265`
- `改造/plan.md:561,569`
- `改造/r10a/detail.md:206`

[群 G と段末レビューの条件](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/method-range-params.md#L257-L265)、[段末の記録](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/plan.md#L561-L569)

**内容**

`method-range-params.md` は、次の5単位を LMR 待ちの群 G とし、F の後にレビューして R10a の段末の独立レビューへ含めるとしています。

`R10a.15m・.21m・.27m・.27n・.29m`

また `.31` も「待つ（最後）」です。一方、`plan.md` は今回のレビューの処置後に R10a を閉じるとしています。

メソッド・操作の範囲パラメータを現在断ることは、LMR 待ちという計画どおりです。問題は、**A〜F の完了と R10a 全体の完了の区別が記録上で失われていること**です。

**修正案**

次のどちらかを明示してください。

1. 今回は A〜F の段末相当レビューとし、群 G と `.31` の追記・確認後に R10a 全体を閉じる。
2. 設計者の判断として群 G を別段へ移し、関連する計画・対応表・完了条件を更新する。

**確度：記録の読解で確定。**

#### 設計者の見直し対象についての評価

ご指定の四つの判断については、次のように評価します。判断の出どころは `plan.md` の群 E・F の項です。[群 E の判断](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/plan.md#L565)、[群 F の判断](https://github.com/tecogonaz0439/Benitoite/blob/d45496400db21773da4f023bef74f74e64711f4b/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/plan.md#L562)

| 判断 | 評価 |
|---|---|
| 義務の文脈の根を `Fact(Pred::True)` にする | 真を仮定へ加えるだけなら論理的に中立です。今回、この判断自体による受理拡大は確認していません。 |
| TOP の `uses File.Read` でも開いた組込みを断る | 保守的な制限として既に記録されています。新規所見には数えていません。ただし所見7は、正確な `File.Read[R]` をラムダに宣言しても断る別の問題です。 |
| 脱糖時に篩を一律に消す | この方式を採ると、コア検査器は元の篩の形成・含意を再検査できません。型検査側での義務生成の完全性と注釈形成が前提になりますが、所見1〜3でその前提が崩れています。また、消去自体にも所見10の漏れがあります。独立検査の保証範囲を明記する必要があります。 |
| 部分適用・パイプで範囲付き関数を受理する | 受理へ広げる判断そのものを不適切とはしません。ただし所見5の捕獲を修正し、R30 までは所見8の停止条件を守る必要があります。 |

#### 全体の結論

**判定は「不可」です。**

最も重い理由は、**「篩の義務が残る定義を E0473 で断る」という仕組みが、義務を作らない経路を防げていないこと**です。加えて、述語の形成検査では Lean が要求する名目型と sort の条件を満たさない注釈が受理されています。これらは、既知の保守的な拒否を一覧に送る処置では解決しません。

再レビューでは、少なくとも次を確認する必要があります。

1. 所見1〜4の受理拡大を閉じ、通常呼出し・パイプ・`resume` と、述語の射影・構成子判定・入口検査を、それぞれ反例で固定すること。
2. `TopFn` の開いた範囲列の停止、範囲引数0個の関数に対する IR 検査、IR の篩消去の一貫性を直すこと。
3. 残る正しいプログラムの拒否・内部停止について、修正するか、具体的な形・担当段・解除条件を後段一覧に残すこと。
4. Lean 対応表と、群 G を含む R10a の完了範囲を整合させること。

R10b の含意判定を前倒しする必要はありません。R10a で必要なのは、**義務が必要な流れを取りこぼさずに断ることと、書かれた述語・範囲引数が Lean の形成条件を満たすことを確実に検査すること**です。

## 取りまとめの判断と処置

### 設計者の決定

- 所見 14: 群 G（R10a.15m・.21m・.27m・.27n・.29m。メソッドと操作の範囲パラメータ）を別の段 R10a-G へ移す。R10a は群 A〜F で閉じ、今回のレビューを群 A〜F の段末レビューとする。記録は [detail.md](../r10a/detail.md) と [method-range-params.md](../r10a/method-range-params.md) の第6節。
- 処置の確認は ChatGPT Pro に頼む。
- 洗い出し（下の「所見 1 の処置の後の洗い出し」）の D3 は案 (b)（利用者のモジュールの全ての値の流れに遅延の義務を付け、確定した行き先が篩を持てば E0473 で断る）とする。

### 所見ごとの処置

| 所見 | 重さ | 処置 | 回 | 状態 |
|---|---|---|---|---|
| 1 パイプと `resume` の義務、演算の結果の篩 | 重 | パイプ（`apply`）と `resume` に義務を作る。演算の結果の篩は、その1 の直しが効いていなかった（D1）ので、その1 の追加で基の型だけを渡す制約に替えた | その1・その1 の追加 | 済 |
| 2 射影と構成子の判定の受け手の名目型 | 重 | 値の文脈に名目型を持たせ、受け手が射影元の record・判定の構成子の data でなければ E0469 で断る | その2 | 済 |
| 3 sort を持たない型を `Data` とする | 重 | `sort_of_ty` が sort の無い型に `None` を返す。述語がその束縛を観測する位置で断る | その2 | 済 |
| 4 範囲パラメータを持つ `main` | 重 | `main` の範囲パラメータを E0415、`@test` の範囲パラメータを E0806 で断る。コアの IR の検査も入口の範囲パラメータを確かめる | その1 | 済 |
| 5 部分適用で呼出し元の範囲変数を置き換える | 中 | 宣言のスキームの範囲を先に具体化してから型引数を入れる | その3 | 済 |
| 6 関数型の引数の潜在エフェクトを範囲の推定で読まない | 中 | 潜在エフェクトも照合の対象にし、候補が一つに決まらなければ利用者向けの誤りで断る | その3 | 済 |
| 7 ラムダの中の効果を外側の宣言で検査する | 中 | 最も内側のラムダの潜在エフェクトと比べる。検査は外さない | その3 | 済 |
| 8 `TopFn` の開いた範囲の列を実行の段が読まない | 中 | コード生成と参照インタプリタで、開いた列を処理系の不具合で止める | その3 | 済 |
| 9 範囲パラメータを持たない関数への範囲引数 | 中 | 範囲の署名が無い参照は要求の個数を 0 として確かめる | その3 | 済 |
| 10 IR の篩の消去の漏れ | 中 | IR 用の宣言の環境を作る時点で、スキーム・定義の結果と効果・射影の関数・ADT の欄の型を一貫して消す | その3 | 済 |
| 11 record の射影を使う篩の処理順 | 中 | 射影の情報の収集を欄の型と篩の変換より前に分ける | その3 | 済 |
| 12 data の構成子の欄と `implement` の対象の篩が後の段への一覧に無い | 中 | [correspondence.md](../r10a/r10a.31/correspondence.md) の第5.1節に行を足した（篩の定数、関数型の引数の潜在エフェクトの行も足した） | 文書 | 済 |
| 13 `admits_indices` と `AdmitsCheck` の対応 | 中 | 対応表の行を `Surface.RangeArguments`・`RangeStandard.RangeCheck`・`OpenSurface.RangesAdmit` に分け、TOP と範囲変数の組で Rust が狭いことを注記した | 文書 | 済 |
| 14 群 G の位置付け | 中 | 設計者の決定（上）を記録した | 文書 | 済 |

### 所見 1 の処置の後の洗い出し

その1 の後、取りまとめの依頼で調査担当（Opus）が篩の義務の取りこぼしを洗い出し、受理を広げる反例を 29 件見つけた（記録は [r10a-stage-fix/sweep/report.md](../r10a/r10a-stage-fix/sweep/report.md)、反例と期待は同じディレクトリ）。原因は次の四つで、その1 の追加で処置した。処置の後、87 件の反例は全て期待どおりになった（外れ 0 件。受理を広げる 29 件は全て断り、正しいプログラムを断っていた 3 件は受理し、処理系の不具合になっていた `e02` は E0473 で断る）。

| 記号 | 原因 | 処置 |
|---|---|---|
| D1 | 演算の結果の型変数が、解く段で被演算子の篩型に束縛される | 基の型だけを渡す制約に替える |
| D2 | その1 で足した条件が、入れ子の篩の義務を捨てる | 篩をどこにも持たない行き先だけを捨てる |
| D3 | 行き先が型変数の流れは義務を作らない | 設計者の決定 (b) |
| D4 | `@external` の結果型の篩を信じる | R10a では結果型に篩を書いた宣言を E0821 で断る |

### 性能の退行

性能の short（[2026-11-10-d4549640-m014-r10a-cdef](../../../../tools/bench/results/2026-11-10-d4549640-m014-r10a-cdef/)）で classes-300 が約 +20% になった。原因は R10a.25 が入れた `Body::annotation` の値の文脈の作り直し（本体の大きさの二乗）である。設計者の判断で、その3 で直した（篩などを読まない注釈では文脈を作らない、文脈を作るときの二乗の費用を除く）。

その3 の後の short（処置の前 `d45496400` と比べた [2026-11-11-a7fccee4-m014-r10a-stage-fix-vs-d454](../../../../tools/bench/results/2026-11-11-a7fccee4-m014-r10a-stage-fix-vs-d454/)）で、classes-300 は −7.0 ms になった一方、区間の幅の例の 8 件が揃って +9〜12% になった（退行の疑いは 1 件）。調査担当（Opus）の調べで、原因は演算の結果へ基の型だけを渡す新しい制約を解くたびの由来の記録と、記録の一回ごとの費用と分かった（篩の義務は原因でない。記録は [perf/findings.md](../r10a/r10a-stage-fix/perf/findings.md)）。設計者の判断で、この段のうちにその4 で直した（由来の成分の経路を縮める。OCaml・GHC・rustc の型推論と同じ方式。同じ組を二度記録しない、篩の有無を型を組み立てずに答える、など）。受理と診断は試験の 1,049 個のプログラムで変わらない。

その4 の後の short（[2026-11-11-5d62a854-m014-r10a-stage-fix4](../../../../tools/bench/results/2026-11-11-5d62a854-m014-r10a-stage-fix4/)、`d45496400` と比べた）で退行の疑いは 0 件。classes-300 は −7.6 ms（−14%）、区間の幅の例は +1.3〜1.6 ms（+7〜9%、閾値の中）、全 94 件の中央値は +0.17 ms。残りの増えは、基の型の制約が型変数のまま次の巡へ保留されて制約の解決の外側の繰り返しが一回多く回ることによる（[results.md](../r10a/r10a-stage-fix/results.md) の第13節）。なお、R10a の前（`80e8127a`）と比べた [2026-11-11-a7fccee4-m014-r10a-stage-fix](../../../../tools/bench/results/2026-11-11-a7fccee4-m014-r10a-stage-fix/) は、計算機の再起動の後に before の値が前回より 10〜15% 速く出ており、差を前回の測定と並べて読めない。

### 検査

- 作業末の検査（work。基準 `d45496400`、fmt・clippy・lib 全件・関係する統合テスト 8 本・ソースの規約・生成物・仕様の集計・release_stack）は終了 0（テストの通過 1,698 件・失敗 0、release_stack 10 件）。詳細は [r10a-stage-fix/results.md](../r10a/r10a-stage-fix/results.md) の第12節。
- 取りまとめが反例 87 件（外れ 0 件）と、所見 6・7・8・11 の例を走らせた。所見 1 の処置の後に、篩を持つ関数を篩の無い関数型の位置へ渡す 6 件も試し、全て断られた。
- 弱める形の点検: 一回目の担当の、篩型の値を型変数へ流すと型変数を基の型に決める変更と、遅延の義務を最後の巡で捨てる形を見つけ、新しい担当へ依頼し直して除いた。その3 の射影の手掛かりの表（仮の型と `TOP` の範囲）は、本物の欄の型で上書きされ、読めない欄は sort を持たないので篩から観測すると断る（狭める側）。

### R10b 以降への一覧

処置で R10a の間は断る形にしたもの（出どころの正しい流れの E0473、`@external` の結果の篩の E0821、`uses` を書かないラムダの中の開いた組み込みの E0519、開いた列を持つ本体を閉じた範囲で呼ぶ実行の停止）を、[correspondence.md](../r10a/r10a.31/correspondence.md) の第5.1節に足した。

## 処置の確認（DeepSeek V4.1 Flash）

- 担当: 設計者の決定で、処置の確認は ChatGPT Pro に頼んだ。しかし、依頼を貼った会話で ChatGPT の側が「サイバーセキュリティ上のリスクが疑われる」として内容を表示せず、言い換えても変わらなかった。設計者は、確認を DeepSeek Harness と DeepSeek V4.1 Flash 1017 に頼んだ（依頼文は ChatGPT Pro 向けの案と同じ）。
- 対象: `review/r10a-stage`（コミット `e6d61133f647208e6f583a31ccef527c10c2ca0c`）。
- 回答: 設計者が受け取った回答を、次にそのまま写した（見出しの段を二段下げ、表の中の `|>` の縦線を `\|` に替えた）。
- 処置: 末尾の「確認の処置」の節に書く。

### R10a 段末レビューの処置の確認（再レビュー）

#### 対象と方法

対象は `review/r10a-stage` の `e6d61133f647208e6f583a31ccef527c10c2ca0c` である。前回の `d45496400db21773da4f023bef74f74e64711f4b` との差分、`RV-R10a-stage.md` の「取りまとめの判断と処置」、`r10a-stage-fix/results.md`、`sweep/report.md`、`cases/`・`ext/`・`expected.tsv` を照合した。

実行した確認は次のとおりである。

- `cargo build -p benitoite` で指定コミットをビルドした（リポジトリのソースと `target/` は変更していない）。
- `sweep/run.sh` を再実行し、87 件が `misses=0` で、`after-fix1b.txt` と全列が一致することを確かめた。
- 前回の所見 1〜11 の反例と、その近くの形（別の経路）を CLI で実行した。所見 5〜8・11 の対照も実行した。
- `d454964` と `e6d61133` の両方で、`crates/benitoite/testdata` と `crates/benitoite/tests` の `.bnt` 1,049 個を `check` し、終了状態と最初の符号を比べた。
- 受理を広げる追加の反例（`List.map`・`List.fold`・`Option.map`・`Set.add`・レコード欄の読み出し・部分適用の固定引数と穴・パイプの呼び出し形・定数と束縛の注釈・別名・`try`・ハンドラの `resume`・`@test`/`main` の入口・`@external` の別名と入れ子）を試した。

Lean の証明の本体、診断の文言の細部、性能、`docs/archive/` は見ていない。全テスト（記録の 1,698 件）も実行していない。

#### 1. 前回の所見 1〜14

##### 1.1 所見 1〜11（処理系）

| 所見 | 判定 | 確認した形と結果 |
|---|---|---|
| 1 パイプ・`resume`・演算結果の篩 | 閉じた | `(-x) \|> need`・`(x - x) \|> need`・`resume(-x)` は E0473。`(-x) \|> plain`・`(x - x) \|> plain`・`resume(-x)`（操作の結果が `Integer`）は終了 0。`List.map`・`List.fold`・`Option.map`・`Set.add` に負の演算結果を渡す形も E0473。演算結果が基の型になる向きと、義務で断る向きの両方を確認した。 |
| 2 射影・構成子判定の名目型 | 閉じた | `B{v \| 0 < A.n(v)}`・`Color{v \| Shape.isCircle(v)}` は E0469。正しい `A.n` と `Shape.isCircle` は終了 0。本体の注釈（`bind y: Integer{v \| 0 < A.n(b)}`、`b: B`）も E0469 になり、署名の位置だけの処置ではない。 |
| 3 sort を持たない型 | **閉じていない（本体の注釈の経路）** | 署名の位置は `T{v \| Shape.isCircle(v)}` と関数型の引数を観測する形が E0469、`T{v \| true}` は終了 0。しかし同じ述語を本体の注釈に置くと終了状態 3 になる。詳細は 1.2 節。 |
| 4 範囲パラメータを持つ入口 | 閉じた | `main[range R]` は E0415、`@test` の範囲パラメータは E0806。型・エフェクトパラメータを持つ `main`/`@test` も従来どおり断る。コア IR の入口検査も読んだ。 |
| 5 部分適用の範囲変数の捕獲 | 閉じた | 前回の反例は終了 0。未使用の範囲パラメータを先に足した対照も終了 0。部分適用の結果へ `Scope.PathIn["/etc/**"]` を渡す形は E0401 のまま。 |
| 6 関数型の潜在エフェクトの範囲 | 閉じた | 前回の反例は終了 0。ラムダの宣言した `uses File.Read["/data/**"]` から範囲が決まる形も終了 0。二候補の衝突と種類の不一致は E0519 で、内部停止にならない。 |
| 7 ラムダ内の開いた組み込み | 閉じた | `defer` が `uses File.Read[R]` のラムダを返す形は終了 0。`uses` を書かないラムダと別の範囲を宣言したラムダは E0519。入れ子のラムダで内側が正しい効果を宣言する形も終了 0。 |
| 8 `TopFn` の開いた範囲列 | 閉じた | `run` が codegen の段で終了 3 になる。閉じた範囲だけの対照は `check`・`run` とも終了 0。停止は前回の修正案が求めたもので、R30 として 5.1 に記録されている。 |
| 9 範囲署名の無い関数への範囲引数 | 閉じた | 変異入力の試験が追加され、`instantiate` が署名なしを要求 0 個として列の長さと文脈を確かめる。コードの読解でも、署名がある場合の添字の種類と `vars_in` の検査を確認した。 |
| 10 IR の篩の消去 | 閉じた | 篩付きの失敗型と `List[Integer{v \| 0 < v}]` の欄を持つ record は `check` が終了 0 で、脱糖の出力をコア検査器が通る。`assert_erased` はスキーム・定義・式・局所・ADT の欄・実装の対象を走査する。 |
| 11 射影を使う篩の宣言順 | 閉じた | 別名を record の前・後に書いた形がともに終了 0。別名を含む循環は E0431。record の自己再帰・record 同士の相互再帰・data と record の相互再帰は終了 0 で、循環の検出が正当な再帰を巻き込んでいない。 |

##### 1.2 所見 3 の残り

所見 3 の処置は、署名の位置では閉じている。しかし、**本体の注釈**では閉じていない。

```benitoite
data Shape
  Circle
end data

function bad(f: function() -> Unit) -> Unit
  bind y: Integer{v | Shape.isCircle(f)} <- 0
  ()
end function

function main() -> Unit
  ()
end function
```

このプログラムは終了状態 **3** になり、`refinement name is not a value` の内部エラーになる。同じ述語を署名に置いた対照は E0469 である。

```benitoite
data Shape
  Circle
end data

function bad(f: function() -> Unit, x: Integer{v | Shape.isCircle(f)}) -> Unit
  ()
end function
```

型パラメータの局所を観測する形（`bind y: Integer{v | x = x}`、`x: T`）も同じ内部エラーになる。ラムダの引数の注釈と、`LB[Integer{v | Shape.isCircle(x)}]` のような構築器の要素型でも同じである。

**場所**は `crates/benitoite/src/typeck/context.rs:564` の `Body::annotation` と、同 `:1196` の `itu_sort_width_head` である。`Body::annotation` は `ctx.locals` の局所を `itu_sort_width_head(...).is_some()` でふるい分け、sort を持たない局所を値の文脈へ加えない。そのため述語がその局所を観測すると、`refine_lower` の `lower_name` が「値でない名前」として内部エラーにする。処置の記録 8.1 は「`ValueBinding` に元の型を持たせ、`ValueContext` の sort を `Option<Sort>` にした。sort が無い束縛も位置は保つ」としているが、この節の実装はその記述と一致していない。署名の位置（`signature_with_file`）は `with_binding` で sort の有無にかかわらず束縛を保つので、E0469 に到達する。

**修正案**は、`Body::annotation` の sort による除外をやめ、sort を持たない局所も `ValueContext` に加えることである。`ValueContext::from_outer` は `sort: Option<Sort>` を保持できるので、未確定でない局所はそのまま加えればよい。未確定の型は sort なしとして加える（`finalize` が未確定の変数を `Unit` にするため、そのまま `sort_of_ty` に通すと誤った sort になる）。観測時は `SortCtx::local` が `None` を返し、既に署名で使われている E0469 の経路に合流する。署名と本体注釈の両方で同じ E0469 になることを試験で固定する。

**確度：実行と読解で確定。** `d454964` でも同じ結果であり、処置で新しく生じたものではない。ただし、所見 3 の原因（sort の無い束縛を観測したときの扱い）が本体の注釈に残っている。

##### 1.3 所見 12〜14（記録）

- 所見 12: `r10a/r10a.31/correspondence.md:136–137` に data の構成子の欄と `implement` の対象の型引数の行があり、`r10a/r10a-stage-fix/results.md` の 10.7 と整合する。`const` の行（同 140）も残っている。
- 所見 13: 同 89 行は `Surface.RangeArguments`・`RangeStandard.RangeCheck`・`OpenSurface.RangesAdmit` に分かれ、Rust が `TOP` と範囲変数の組で Lean より狭いことを注記している。前回指摘した `AdmitsCheck` との混同は解消している。
- 所見 14: `r10a/detail.md:208` と `r10a/method-range-params.md:269` に、R10a を群 A〜F で閉じ、群 G を R10a-G へ移す決定が書かれている。`plan.md` の「R10a 段は ChatGPT Pro の段末レビューの処置の後に閉じる」は、R10a の範囲を A〜F とする記述と矛盾しない。

#### 2. 新しい所見

##### 15. 【中】ラムダの結果型の注釈が、そのラムダの引数を参照できない

**場所**

- `crates/benitoite/src/typeck/generate.rs:797–806` の `lambda`。`e.ret` の変換（`:799`）が、引数の変換と `ctx.locals` への登録（`:808–822`）より前にある。
- `crates/benitoite/src/typeck/context.rs:564` の `Body::annotation`。

**内容と反例**

次は終了状態 **3** になり、`refinement name is not a value` の内部エラーになる。

```benitoite
function bad() -> Unit
  bind f <- lambda(x: Integer) -> Integer{v | x <= v} return x end lambda
  ()
end function

function main() -> Unit
  ()
end function
```

同じ依存する結果型を名前付きの関数に書くと、署名は受理され、戻り値の流れが E0473 になる。

```benitoite
function f(x: Integer) -> Integer{v | x <= v}
  return x
end function
```

ラムダの引数の注釈は、前の引数まで参照できる（`lambda(x: Integer, y: Integer{v | x < v})` は E0473）。結果型だけが引数の登録より先に変換されるため、自分の引数を参照できない。Lean の `Ty.dependentFn` はこの形を表現できるので、形成できない形ではない。

**修正案**

引数の変換と `ctx.locals`・`ctx.value_context` への登録を先に終え、`e.ret` の変換をその後に移す。名前付き関数と同じく、本体の戻り値の流れが E0473 になることを試験で固定する。`lambda` の結果型が引数を参照する形は、`hof` の引数の関数型としても、単独の束縛としても同じ経路を通る。

**確度：実行で確定。** `d454964` でも同じ結果であり、処置で新しく生じたものではない。R10b の一覧（`correspondence.md` 5.1）にもこの形は無い。

##### 16. 【情報】反例の走査が診断の符号を固定していない

**場所**

`docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10a/r10a-stage-fix/sweep/run.sh:9–17`。

**内容**

`reject` は終了状態 2 だけを求め、診断の符号を照合しない。`internal-listed` は出力を一切照合しない。したがって、E0473 だった反例が E0401 や別の利用者向けの誤りに変わっても `misses=0` になり、`c09` の内部エラーが別の内部エラーに変わっても通る。今回の確認では全件が記録どおりだったが、この走査だけでは「義務で断った」ことを固定できない。

**修正案**

`expected.tsv` に期待する符号（`E0473`・`E0821` など）を書き、`reject` は符号の一致も要求する。`internal-listed` は `internal error` の後に続く理由（`record refinement obligation reached type checking` など）を照合する。

**確度：読解で確定。**

##### 17. 【情報】`sort_of_builtin` の未分類の組み込みが `Data` のまま

**場所**

`crates/benitoite/src/typeck/decls.rs:248–273` の `sort_of_builtin`。`_ => Sort::Data` が残っている。

**内容**

`Reference`・`Lazy`・`Task`・`TaskGroup`・`IoError`・`NetworkError`・`RegexPattern` など、Lean の `Ty.sort?` が `none` を返す組み込みが `Sort::Data` になる。処置の記録 8.6 はこの残りを申し送っているが、中央の R10b 一覧には担当段と解除条件が無い。

実行で試した範囲では、これらの型の値を述語で観測する形は、`=`・`<` が E0406、構成子判定が名目不一致の E0469 になり、受理を広げる反例は見つからなかった。`Sort::Data` が効くのは Data 同士の比較や Data の構成子判定だけで、これらの型にはそのどちらも無いためである。それでも、所見 3 の原因（sort の無い型を `Data` で埋める）は残っている。

**修正案**

`sort_of_builtin` を Lean の `Ty.sort?` に対応させ、未対応の組み込みは `None` にする。すぐに直さないなら、5.1 に「未分類の組み込みの sort」の行を足し、担当段と解除条件を書く。

**確度：実行と読解。受理を広げる反例は見つかっていない。**

#### 3. 全体の結論

**条件付き可。**

前回の重 4・中 10 のうち、所見 1・2・4〜11 は反例と近くの形で閉じている。所見 12〜14 の記録も十分である。受理を広げる経路、篩の義務の取りこぼし、正しいプログラムを新しく内部停止させる形は、87 件の反例、29 件の受理拡大の再実行、1,049 個の `check` の比較、追加の反例では見つからなかった。`Solver::has_refinement_reachable` は `zonk(..).has_refinement()` と同じ束縛の辿り方をしており、上限を越えたときと辿れないときに真を返す 13.8 の直しも、義務を落とす側ではない。`flow_pair` の早期の戻りも、行き先に篩が無いことの確認に使われている。

条件は二つある。

1. 所見 3 の本体の注釈の経路（`Body::annotation` の sort による除外）を直し、署名と同じ E0469 にする。直さない場合は、5.1 に担当段と解除条件を書く。
2. 所見 15 のラムダの結果型の変換順を直し、名前付き関数と同じ E0473 にする。直さない場合は、5.1 に担当段と解除条件を書く。

どちらも受理を広げる問題ではなく、形成できない述語または R10a で断るべきプログラムを内部エラー（終了状態 3）で止める問題である。前回の「不可」の理由だった受理の広がりは解消している。

## 確認の処置

取りまとめが、所見 3 の残り・15・17 を処置の後の処理系（`e6d61133f`）で再現した（3 の残りと 15 は終了状態 3、17 は `Reference` どうしの `=` が E0406）。

| 所見 | 重さ | 処置 | 状態 |
|---|---|---|---|
| 3 の残り（本体の注釈で sort を持たない局所を観測する） | 中（条件） | `Body::annotation` は、値の文脈を読む注釈では sort を持たない局所も値の文脈に入れる（まだ決まっていない型は sort なし）。観測は署名の位置と同じ E0469 になる | 済（その5） |
| 15（ラムダの結果型がそのラムダの引数を読む） | 中（条件） | `lambda` は引数の変換と登録を終えてから結果型を変換する。名前付きの関数と同じく、戻り値の流れが E0473 になる | 済（その5） |
| 16（反例の台本が診断の符号を照合しない） | 情報 | 取りまとめが `expected.tsv` に期待する符号（処理系の不具合の形は理由の文）の列を足し、`run.sh` が終了状態と合わせて照合するようにした。期待を三つ書き換えた写しで、三つとも外れとして見つかることを確かめた | 済 |
| 17（`sort_of_builtin` が未分類の組み込みを `Data` で埋める） | 情報 | Lean の `Ty.sort?` に合わせ、組み込みの型を全て分類の腕に書いた。`Reference`・`Lazy`・`Task` など 13 個は sort を持たない。分類に無い番号も sort を主張せず、表の全ての組み込みが分類にあることを試験で確かめる（取りまとめが、debug のビルドで止める `debug_assert!` を試験に置き換えた） | 済（その5） |

- 受理と診断: 処置の前（`e6d61133f`）と後で、試験の 1,049 個のプログラムの `check --diagnostics=json` に違いは無い。反例 87 件は、符号まで照合して外れ 0 件。詳細は [results.md](../r10a/r10a-stage-fix/results.md) の第14節。
