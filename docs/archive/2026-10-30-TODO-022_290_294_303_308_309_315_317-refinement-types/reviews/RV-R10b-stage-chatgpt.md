# R10b 段末レビューの回答（ChatGPT Pro）

- 対象: `review/r10b-stage`（`303cb67485ed78eeb37a66d66db215fc54962e8e`）。依頼文は [RV-R10b-stage-chatgpt-request.md](RV-R10b-stage-chatgpt-request.md)。
- 受け取り: 2026-11-17、設計者が ChatGPT Pro の回答を写した。
- 写し方: 本文はそのまま。レビュー担当の作業環境の路へのリンク（`sandbox:` で始まるもの）は、リンクの文字だけを残して外した。
- 処置: [RV-R10b-stage-chatgpt-handling.md](RV-R10b-stage-chatgpt-handling.md)。

---

## 結論

**現コミットの受け入れは不可です。重い所見を6件確認しました。内訳は P1 違反が5件、P3 違反が1件です。** 加えて、対応表への追記が必要と思われる狭さを、情報として1件報告します。

対象は指定の `303cb67485ed78eeb37a66d66db215fc54962e8e` です。ソースを変更せず、Rust 1.98.1 で CLI をビルドして反例と対照入力を実行しました。以下では、**Rust の実行で確認した結果**と、**Lean の推論・検査コードを読んで確認した根拠**を区別しています。Lean の `CheckAccept.checkProgramAccepted` に今回の入力を渡す実行は行っていません。

| 番号 | 重さ | 対象 | 要点 |
|---|---|---|---|
| 1 | **重・P1** | 呼び出しの `refinement_free` | 別保存された篩を見落とし、関数の反変・`Reference` の不変の検査を省く |
| 2 | **重・P1** | 部分適用の `HoleTelescope` | 入れ子の関数の引数を、外側の穴へ誤って置換する |
| 3 | **重・P1** | 依存するレコード欄 | 芯の不一致を検出すると、その欄の唯一の検査まで捨てて受理する |
| 4 | **重・P1** | 二項演算子の `Base` | 内側の固定層の衝突を検査せず、異なる不変の型を同じ演算子へ渡す |
| 5 | **重・P1** | `try … or die` の辞書 | 誤り型を第一相の芯に固定し、第二相後の実際の型と辞書が食い違う |
| 6 | **重・P3** | `try … or return` の失敗型 | 戻り値注釈の層が、先行する無注釈束縛とパターン変数へ逆流する |
| 7 | **情報** | `data` のパターン束縛 | 宣言した欄の篩を失う狭さが、最終の対応表に見当たらない |

以下の Rust ファイルは `crates/benitoite/src/typeck/` 以下、Lean ファイルは `formal/Benitoite/Release/Refinement/` 以下を指します。

---

## 1【重・P1】`refinement_free` が別保存された注釈の層を見落とし、必要な義務を作らない

### 場所

- calls.rs：786行の `generate` 内の判定、1611行の `resolve_arguments` 内の義務省略。
- solve.rs：514行の `Solver::known`、866行の `Solver::has_refinement_reachable`。

### 反例と実行結果

```benitoite
function takes(cb: function(x: Integer) -> Unit) -> Unit
  cb(x: 0)
end function

function need(x: Integer{v | 0 < v}) -> Unit
  ()
end function

function main() -> Unit
  bind cb: function(x: Integer{v | 0 < v}) -> Unit <- need
  takes(cb: block cb end block)
end function
```

**`check --diagnostics=json` は終了状態0、診断なしです。**

最後の呼び出しを `takes(cb: cb)` に変えた対照は、終了状態2、E0474になります。また、`need` の本体で引数を表示する版を、必要な `Console.Write` を宣言して実行すると、終了状態0で **`0` を表示**しました。正の整数を受け取る契約の本体へ、実際に0が届いています。

### 内容

`Solver::known` は、注釈の元の篩付き型を `layers.known` に保存し、通常の型変数の `binding` には芯だけを置きます。一方、`has_refinement_reachable` は通常の型リンクを辿るため、この別保存された層を見ません。

その結果、注釈済みの `cb` が「確定した篩なしの型」と判断されます。直接の局所変数なら `candidate_keeps_relation` が義務省略を防ぎますが、`block cb end block` には同じ値の候補が付かず、`refinement_free` が真になります。

`resolve_arguments` はこの場合、`Constraint::Flow` だけを作り、`RefineObligation` を作りません。第一相では両者の芯が同じ関数型なので通り、第二相にもこの流れの適合を再検査する処理がありません。

必要なのは、関数型の反変により生じる次の判断です。

\[
\text{Integer}\;\leq\;\text{Integer}\{v\mid 0<v\}
\]

CheckOpenInfer.lean の直接呼び出しは431行で `valTelInfo` Le.lean の `TelLe.param` は引数を反変に比較するため、この受理を正当化できません。

同じ原因で、注釈済みの `Reference[Integer{v | 0 < v}]` をブロックで包み、`Reference[Integer]` の引数へ渡す例も受理されました。直接渡す対照は E0401 です。**構造分解の規則自体が正しくても、そこへ義務が届かないため、不変性も破れます。**

### 修正案

義務省略の判断を、層が確定した後へ移してください。生成時の近道を残すなら、通常の `zonk` 相当の検査では足りず、`layers.known` と後で層を得る可能性まで含めて「篩が現れない」と確認する必要があります。

少なくとも、層を別保存しうる型変数を含む引数では義務を生成し、第三相の自明な義務の判定へ任せるのが確実です。回帰試験には、注釈済みの局所を直接渡す場合とブロックで包む場合を、反変の関数型・不変の `Reference` の両方で含めてください。

設計書02-05 の680行・682行・684行にある、後で現れる層を考慮して義務を残す決定にも反しています。

**確度：確定。Rust の誤受理・対照での拒否・契約外の値が届く実行を確認済み。Lean 側は必須の検査前提をソースで確認しました。**

---

## 2【重・P1】部分適用が、入れ子の関数自身の引数を外側の穴へ誤って置換する

### 場所

calls.rs：

- 2122行：`HoleTelescope::ty` の `ITy::Fn`。
- 2167行：`HoleTelescope::predicate`。
- 2189行：`HoleTelescope::predicate_mappable`。
- 1585行：写像済みの穴について、元の引数契約への義務を省く分岐。

### 反例と実行結果

```benitoite
function needOne(n: Integer{v | v = 1}) -> Unit
  ()
end function

function consume(cb: function(x: Integer, y: Integer) -> Integer{v | v = y}, a: Integer) -> Unit
  needOne(n: cb(x: 0, y: 1))
end function

function zero(x: Integer, y: Integer) -> Integer{v | v = 0}
  return 0
end function

function main() -> Unit
  bind h <- consume(a: _, cb: _)
  h(a: 0, cb: zero)
end function
```

**`check` は終了状態0、診断なしです。**

`main` を直接の `consume(cb: zero, a: 0)` に変えた対照は、終了状態2、E0474です。同じ最小例で `needOne` の引数を表示する版も実行し、**`v = 1` の契約の本体で0を表示**することを確認しました。

### 内容

元の `consume` が要求するコールバックは、自分の第2引数 `y` を返す関数です。常に0を返す `zero` は、この契約に適合しません。

ところが `HoleTelescope` は、入れ子の `Fn` に入る際に `depth` と `target` を増やすだけで、内側の束縛と外側の引数を区別しません。外側の穴の対応表を、内側の関数自身の引数にも適用します。

この例の宣言順は `[cb, a]`、穴の記述順は `[a, cb]` です。

| 対象 | 値 |
|---|---|
| 外側の穴の対応 | `hole[0] = 1`、`hole[1] = 0` |
| `cb` の結果型を写す際の深さ | `depth = 2`、`target = 3` |
| 元の `y` の番号 | `Bound(1)` |
| 誤った写像結果 | `Bound(3)`、すなわち外側の `a` |

結果として `h` のコールバック契約が、**「`y` を返す」から「外側の `a` を返す」へ変わります。** `h(a: 0, cb: zero)` は後者に適合するので通りますが、実行する `consume` の本体は前者の契約を信用しています。

`predicate_mappable` も同じ位置の読み違いをするため、事前検査では止まりません。さらに、写像済みの穴は `Equal` で結ぶだけで、元の署名への適合を再検査していません。

Lean の CheckInfer.inferPartialFuel と CheckOpenInfer.inferPartialFuel は、穴の型を環境へ入れたうえで、**元の署名に対する `valTelInfo`** を行います。後者の該当箇所は949行です。

誤写像した型を Lean に与えると、独立した整数 `a` と `y` について「`v = a` なら `v = y`」が必要になります。正しい穴の型を与えると、後続の `zero` を渡す呼び出しが拒否されます。

### 修正案

外側の引数を置換する範囲と、内側で導入した束縛の深さを分離してください。既存の `bind_ity_values` と同様に、置換環境を内側の束縛ごとに持ち上げ、内側の引数を指す番号を保存する方式が適します。

`ty` だけでなく、`predicate_mappable`・`ty_mappable`・穴を読むかどうかの走査も同じ規約に揃える必要があります。また、生成した穴の型から元の引数契約への検査を残し、写像の誤りを無検査で通さない構造にしてください。

回帰試験の中心は、**入れ子の関数が自身の第2引数を参照することと、外側の穴を並べ替えることの組合せ**です。

**確度：確定。最小反例の受理、直接呼び出しの拒否、契約違反の実行を確認済み。Lean の両推論入口の必要条件も確認しました。**

---

## 3【重・P1】依存するレコード欄で芯が違うと、診断を出さずに欄の検査を捨てる

### 場所

records.rs の `expr`：

- 208行：`unshaped_field` の設定。
- 213行：依存欄を `pending_fields` に回す分岐。
- 264行：`unshaped_field` による `create_pending_fields` の省略。
- 283行：全体の篩の義務を作る条件。

### 反例と実行結果

```benitoite
record Span
  low: Integer
  high: Integer{h | low <= h}
end record

function main() -> Unit
  bind s <- Span(low: 1, high: false)
  ()
end function
```

**`check` と `run` の両方が終了状態0、診断なしです。**

対照は次のとおりです。

| 入力の変更 | 結果 |
|---|---|
| `high: 2` | 終了0 |
| `high: 0` | 終了2、E0474 |
| `high` の宣言を非依存の `Integer{h | 0 <= h}` にして、`false` を渡す | 終了2、E0401 |
| 元の依存する宣言へ `false` を渡す | **終了0** |

有効な `Span(low: 1, high: 2)` を作った後、`Span(..s, high: false)` で更新する場合も、`check`・`run` の両方が終了0でした。

### 内容

`high` は前の欄 `low` を読むため、通常の `flow` ではなく、後で作る義務へ回されます。

`false` の型と欄の基の型が違うため、208行で `unshaped_field = true` になります。しかし、**この判定自体は診断を出しません。**

その後、依存欄の分岐は `continue` して通常の `flow` を飛ばします。末尾では `unshaped_field` のため `create_pending_fields` も実行されません。したがって、`Boolean` から `Integer` への芯の制約も、依存する篩の義務も残りません。全体の篩の義務も省かれ、基のレコード型を返します。

これは、受理を狭める方向の層の忘却ではありません。**構築に必要な検査を削除して受理を広げています。**

CheckOpenInfer.lean のレコード構築は389行、更新は411行で、全欄について `valTysInfo` を要求します。`Boolean` を `Integer` の欄へ渡す導出はなく、全体の篩を忘れてもこの前提は消えません。

### 修正案

依存する篩の検査を後回しにする場合も、**欄の値から宣言した基の型への制約を必ず保持**してください。芯の不一致が確定した時点で E0401 を出し、その診断を根拠に派生する篩の義務だけを抑える方法でも構いません。

「形が違う」というフラグを、「既に診断済み」と同じ意味で使わないことが必要です。回帰試験では、誤っている欄を依存欄一つだけにし、構築と更新の両方を確認してください。

**確度：確定。誤受理は `check`・`run` で確認済み。制約が両経路から脱落することと、Lean の必要な欄検査をソースで確認しました。**

---

## 4【重・P1】二項演算子の `Base` が、内側の固定層の衝突を検査しない

### 場所

- generate.rs：1136行の `binary_constraints`、特に1146行の `Constraint::Base`。
- solve/layers.rs：847行の `Base` の接続、1638行の `decide_fixed`、674行からの最終再検査。

### 反例と実行結果

```benitoite
type Pos = Integer{v | 0 < v}

function equalSets(a: Set[Pos], b: Set[Integer]) -> Boolean
  return a = b
end function

function main() -> Unit
  ()
end function
```

**`check` は終了状態0、診断なしです。**

`b` も `Set[Pos]` にする対照は正常に受理されます。問題は、共通の演算子型へ渡せない二つの不変な型を受理している点です。

### 内容

二項演算子は、両入力を共通型変数 `t` へ `Base` だけで結び、篩の義務を作りません。第二相の `Base` は頂上だけを飛ばし、内側を `equate` します。

この例では共通型変数の要素位置の `fixed` 列に、次の両方が入ります。

- `Set[Pos]` 側の `Some(Pos の層)`。
- `Set[Integer]` 側の `None`。

`decide_fixed` は先頭の固定層を選ぶだけです。固定層の衝突を後で見つける検査は `PairKind::Equal` に限定され、**`Base` は674行のループで検査対象から外れます。** このため、内側の型の不一致が残りません。

Lean の CheckOpenInfer.lean の二項演算子では、通常の経路は455行で両入力を共通型へ `coerceExpr` し、関係を使う経路も465行で実際の入力型から演算子署名への `valTelInfo` を行います。

`Set` CheckInferCertificates.lean の `leFuel` も、この形では正規化後の型の一致を必要とする `convert` に至ります。`Set[Pos]` と `Set[Integer]` は一致しません。

### 修正案

`Base` による頂上の忘却と、内側の型の適合を分けてください。固定層が複数ある場合の一致を検査し、書き戻し後にも `Base` の内側の適合を確認する必要があります。

より直接には、選択した演算子の共通引数型へ、両入力の義務を生成して変性に従って分解する方法があります。`List[Pos]` と `List[Integer]` は共変により共通の弱い型を選べるため、回帰試験には本例の `Set` や `Map` の鍵のような不変位置を使ってください。

設計書02-05 の781行・783行の「内側を Equal として扱う」「固定の層どうしが衝突した場合は拒否する」という説明を、現実装は満たしていません。

**確度：確定。Rust の受理は実行確認済み。固定層の衝突が最終検査から漏れる経路と、Lean の両推論経路で必要な適合を確認しました。**

---

## 5【重・P1】`try … or die` が第一相の芯を辞書の対象に固定し、書き戻した誤り型との不適合を検査しない

### 場所

- effects/special.rs：145行の `solve_try`、159行の `zonk(target)`、210行の `Constraint::Class` の生成。
- solve/layers.rs：1485行の `select_class_cores`。

### 反例と実行結果

```benitoite
import Benitoite.Unofficial.IO.Process

type Pos = Integer{v | 0 < v}

function f(r: Result[Unit, Set[Pos]]) -> Unit uses Process.Exit
  bind copied <- r
  bind x <- try copied or die
  ()
end function

function main() -> Unit
  ()
end function
```

**`check` は終了状態0、診断なしです。**

コピーを除き、`try r or die` とする対照は、終了状態2、E0705で、`Integer{v | 0 < v}` に `Show` の実装がない旨を報告します。

### 内容

`copied` を通す場合、第一相の `zonk(target)` は `Result[Unit, Set[Integer]]` を返します。`solve_try` は、そこから得た誤り型を **具体型 `Set[Integer]` として** `Constraint::Class` に保存します。

第二相で `copied` の型が `Result[Unit, Set[Pos]]` に戻っても、この具体化済みのクラス要求は追従しません。`select_class_cores` が扱うのは `IClassArg::Ty(ITy::Var(...))` の要求なので、この要求は同期の対象外です。

辞書を解く時刻自体が第二相より後でも、**辞書を要求する対象が第一相の芯に固定されている**ため、実際の誤り型と辞書の対象が食い違います。

Lean の CheckOpenInfer.inferDieFuel は、990行で対象を推論し、実際の誤り型から作った変数を1000行の `valTelInfo` で `Show` Surface/Rules.lean の `E_TryResultDie` も904行で同じ前提を要求します。

この例で `Show[Set[Integer]]` を選ぶなら、必要なのは `Set[Pos] ≤ Set[Integer]` です。`Set` が不変なので成立しません。`copied` 自体を芯の型へ落とした書き出しを考えても、今度は `bind copied <- r` の適合が同じ理由で失敗します。

ここで `Set` を使うことが重要です。誤り型が単に `Pos` なら、`Pos ≤ Integer` の忘却で `Show[Integer]` に渡せる余地があり、それだけでは同じ P1 反例になりません。

### 修正案

`DieShow` の対象は、第二相後の対象の誤り型から決めるか、層の書き戻しに追従する射影として保持してください。

芯の型の辞書を選ぶことを許す場合にも、**実際の誤り値の型から、選択したメソッドの引数型への義務**が必要です。クラス要求だけを芯へ置き換えて通してはいけません。

回帰試験では、直接の仮引数、無注釈のコピー、注釈付きのコピーを比較し、誤り型に不変な内側の篩を含めてください。

**確度：確定。コピー経由の受理と直接使用の拒否を実行確認済み。辞書要求の固定と、Lean が要求する値の適合検査の欠落をソースで確認しました。**

---

## 6【重・P3】`try … or return` の失敗型の同値化が、先行する束縛・パターン変数へ戻り値注釈を逆流させる

### 場所

- solve/layers.rs：604行からの `try_returns` の処理、特に612行の `equate`。
- effects/special.rs：328行の `check_try_layers`。

### 反例と実行結果

```benitoite
type Pos = Integer{v | 0 < v}

function need(x: Pos) -> Unit
  ()
end function

function makeError[T](x: T) -> Result[Unit, T]
  return Result.Error(x)
end function

function f() -> Result[Unit, Pos]
  bind r <- makeError(x: 1)
  match r with
  case Result.Ok(_) -> ()
  case Result.Error(e) -> need(x: e)
  end match
  bind x <- try r or return
  return Result.Ok(())
end function

function main() -> Unit
  ()
end function
```

**`check` は終了状態0、診断なしです。**

後ろの `bind x <- try r or return` だけを削除すると、**それより前の** `need(x: e)` が E0474 で拒否されます。

### 内容

第二相は、`try` の対象の失敗型と、関数の戻り値の失敗型について、無条件に次の処理を行います。

```rust
let left = self.error_atoms(&target);
let right = self.error_atoms(&ret);
self.equate(&left, &right, false);
```

これにより、戻り値注釈の `Pos` が、既に無注釈で束縛した `r` と、`Result.Error(e)` の `e` の型へ入ります。

`attach_checked_destinations` が合成位置を保護する処理より前に、層が `fixed` として書き込まれます。そのため、行き先候補に対する `protected` の条件を改良するだけでは防げません。`check_try_layers` も、逆流後に同じ `Pos` になった両側を比較するので、この問題を検出できません。

三相設計の design.md の132行は、行き先から型引数を選べる条件として、すべての入力が検査されることに加え、**無注釈束縛やパターン変数と類を共有しないこと**を要求しています。190行で層を共有してよい例に挙げる try の接続も、「try の結果と成功型」です。今回の「失敗型と関数の戻り先の要求」は別の接続です。

### P1 との区別

**この入力自体を P1 の反例とは判定しません。** `makeError` の型引数を最初から `T = Pos` と明示し、引数1を検査すれば、Lean が受理できる選択はあります。

しかし、合意された P3 と行き先の規則は、無注釈束縛・パターン変数と共有した類を、この選び直しから明示的に除いています。したがって、今回はユーザー指定の「P3 を破る」に該当する重い所見です。

### 修正案

対象の失敗型の層は、出どころから独立に決めてください。関数の戻り値との適合は、その後の `check_try_layers` で検査する必要があります。

Surface/Rules.lean の874行の `E_TryResult` が要求する誤り型の同一性は維持し、注釈側から対象側へ層を入れる `equate` をなくす方向が適切です。直接の総称呼び出しなどで行き先選択を残すなら、通常の `checked`・`protected` の条件を通してください。

**確度：確定。後続の try による受理差は実行確認済み。逆流の機構と、P3 の例外条件への違反を確認しました。P1 違反とは区別した所見です。**

---

## 7【情報】`data` の構成子の欄の篩をパターン束縛で失う狭さが、最終の一覧に見当たらない

### 場所

- decls.rs：`Decls::check_data` の2384行、`fields.push(field_base(&ty).clone())`。
- r10b.39/correspondence.md 第3節。

### 再現

```benitoite
data PosBox
  Box(Integer{v | 0 < v})
end data

function unwrap(box: PosBox) -> Integer{v | 0 < v}
  match box with
    case PosBox.Box(value) -> return value
  end match
end function

function main() -> Unit
  ()
end function
```

**Rust は `return value` を E0474 で拒否します。**

### 内容

Rust は宣言した欄の頂上の篩を除いた型を `CtorDef.fields` に保存し、パターンの `value` を `Integer` として束縛します。

Lean の CheckPatterns.lean の `patRaw` は、117行の `.var, a => some [a]` で欄の型をそのまま保持します。構成子の処理も137行で `cd.args` を代入した型を渡すため、この例では `value` に正の整数の篩が残ります。宣言的な `PatTy` だけでなく、実際のパターン推論の選択にも受理の根拠があります。

対応表の N10b はレコードの欄についての保留であり、通常の `data` のこの例にはそのまま当てはまりません。

### 修正案

まず、`data` 専用の狭さとして対応表へ追記してください。P1 のために直ちに受理を拡張する必要はありません。将来対応する場合は、IR 用の基の欄型と、表層のパターン束縛へ渡す宣言型を分けるのが適切です。

**確度：Rust の拒否と原因は実行・読解で確認済み。Lean の受理根拠は `patRaw` を含むソース照合であり、実入口の実行は未実施です。**

---

## 対応表・既存レビューの処分について

今回の5件の P1 違反は、**「Lean より狭い点」として管理する対象にはできません。** 義務の欠落、型の誤写像、辞書対象の不一致として修正対象にする必要があります。

既存の記録へ反映する際は、次を区別するのが適切です。

| 記録 | 今回必要な反映 |
|---|---|
| 対応表の C-1「部分適用の穴」 | 当時の固定引数・後の穴を読む反例の処置と、所見2の入れ子の束縛の誤写像を区別して追加する |
| D-10「recovering は受理を広げない」 | 所見3では診断が存在しないまま検査を省くため、抑制の前提を満たしていないことを記録する |
| J-R10b-7 推論／N15b「型引数と辞書を同じ芯へ」 | 所見5では型が復元されても具体化済みのクラス要求が追従しない経路があることを追加する |
| `.38c5` の P3 レビュー | try の成功型の射影に加え、所見6の失敗型から先行する束縛・パターンへの接続を追加する |
| 設計書02-05の固定層・義務・辞書の説明 | 所見1・4・5・6を修正し、記述した不変条件が実装でも成立することを確認する |

これらは、過去の各最小反例が現在も未修正だという指摘ではありません。今回確認した別の経路を、既存の「閉じた」という処分だけで覆わないようにする必要があります。

## 確認した範囲と試験結果

今回実行した既存試験は次のとおりです。

| 試験 | 結果 |
|---|---|
| `cargo test --locked --lib typeck::tests::refine_check::` | 151件成功、0件失敗、1件無視 |
| `cargo test --locked --test refinement_domains` | 22件成功、0件失敗 |

これに加えて、上記の反例・対照を CLI の `check --diagnostics=json` で確認し、所見1・2の契約違反と、所見3の構築・更新は `run` でも確認しました。リポジトリの追跡対象ファイルに変更はありません。

構造分解・変性の通常経路では、関数引数の反変、結果の共変、`Reference`・`Set`・`Map` の鍵の不変、`Fail` の正規化後の同一性、`@opaque` の全不変について、今回別の不一致は確認しませんでした。`if`・短絡演算・`match` の文脈の復元や、通常の呼び出し結果の同時置換にも、上記以外の確定した所見はありません。

ただし、今回の主要な問題は、**正しい構造分解や第三相の判定へ到達する前に、必要な検査が失われること**です。既存試験の成功だけでは、この5つの P1 経路を防げていません。

## 全体の結論：不可

所見1〜5には、Lean の規則が要求する適合を満たさない受理経路があります。所見6は、合意された P3 の保護条件を迂回します。

**重6件を修正し、それぞれの反例と対照を回帰試験へ加え、対応表と処分表へ反映したうえで再レビューが必要です。** 所見7は受理を狭める方向なので、即時の受理拡張ではなく、一覧への記録で扱えます。
