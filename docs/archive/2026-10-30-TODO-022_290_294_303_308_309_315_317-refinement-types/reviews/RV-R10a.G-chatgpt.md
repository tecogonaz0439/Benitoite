# RV-R10a.G-chatgpt: 段 R10a-G の段末のレビュー（ChatGPT Pro）

- 依頼: 2026-11-14、取りまとめ（設計者の決定により段末は Opus と ChatGPT Pro の二つ）。最初の依頼文はサイバーセキュリティの疑いで表示されず、型理論の中立な言葉に言い換えた依頼文で再依頼した（設計者の指示「言い換え版で再依頼」）。
- 対象: 枝 `review/r10a-g`（コミット `9e8616a85aaceb43678a440aa4e6d3a0d011d04f`）。
- 回答は設計者が ChatGPT Pro の会話から写した。以下の「回答」の節がその全文である。処置は末尾の「処置」の節に書く。

## 回答

**通常のソースを型検査で受理した後、節の剛な添字変数が外側のラムダの潜在効果に残る例を確認しました。最優先のスコープ保証は、指定コミットでは満たされていません。**

対象は `9e8616a85aaceb43678a440aa4e6d3a0d011d04f` です。Rust 1.98.1 で検査用プローブをビルドし、公開の `pipeline::check_text` → `desugar_checked` → `ir::check::check_program` を使って確認しました。Lean 側は指定された規則と関連する形成条件を読み合わせています。全テストと `lake build` の再実行はしていません。

以下の **2～4 は、正常な IR の一項目だけを変更して確認した、IR 検査器単独の問題**です。同じ不正 IR を通常のソースから生成できることまでは確認していません。重さは、ご指定の「Lean の規則にない型付けを許す」という基準に従って「重」とし、確認した入口を明記します。

| 番号 | 重さ | 確認した入口 | 所見 |
|---|---|---|---|
| 1 | **重** | 通常のソース | 効果の推論変数を経由して、節の添字が外側の潜在効果へ脱出する |
| 2 | **重〔IR 検査〕** | IR への直接入力 | 未使用の型実引数に含まれる、未束縛の節添字を見逃す |
| 3 | **重〔IR 検査〕** | IR への直接入力 | 範囲付き操作の節で `nranges = 0` を受理する |
| 4 | **重〔IR 検査〕** | IR への直接入力 | 節添字の種類を、束縛元の宣言と照合していない |
| 5 | **中** | 通常のソース | 結果型に添字を含む操作の部分適用を誤って拒否する |
| 6 | **情報** | 規則・実装の照合 | `Top.covers(Clause)` 自体は、直ちに Lean との不一致にはならない |

### 1. 重：効果の推論変数を経由して、節の剛な添字が脱出する

場所:

- `crates/benitoite/src/typeck/solve.rs` の `EffectState`、`fresh_effect`、`restrict_clauses`（943–995 行）、`propagate_effects` の失敗型の伝播（2951–2984 行）
- `crates/benitoite/src/typeck/effects/handle.rs` の `recheck`（102–127 行）

次のプログラムは、Rust の型検査をエラー 0・警告 0 で通る。

```text
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.Failure

effect Source
  function fetch[range R: path](path: Scope.PathIn[R]) -> Unit
end effect

function handled(p: Scope.PathIn["/data/**"]) -> Unit
  bind g <- lambda()
    handle
      fetch(path: p)
    with
      case fetch(path) ->
        Failure.raise(error: path)
    end handle
  end lambda
  ()
end function

function main() -> Unit
  ()
end function
```

しかし、推論結果の `g` の潜在効果には、次の形の失敗型が残る。ここで `κ` は `case fetch` が束縛した `Index::Clause` である。

```text
g : function() -> Unit
      uses Failure.Fail[Scope.PathIn[κ]]
```

実際に `TypeckOutput.lambda_effects` に `Clause { clause: NodeId(23), index: 0, kind: Path }` を含む失敗型が残り、脱糖後の IR 検査は次の理由で拒否した。

```text
frontend accepted=true, errors=0, warnings=0
ir errors=3
clause range variable ... is outside its binding clause
```

`g` は呼び出されていないため、外側の関数の効果宣言との比較では検出されない。節本体と `handle` 式の結果型はいずれも `Unit` なので、現在の `handle::recheck` の検査にも引っ掛からない。

原因は、通常の型変数には許される節集合 `clauses` がある一方、効果の推論変数 `EffectState` には対応するスコープ情報がないことである。`restrict_clauses` は、その時点で見える失敗型をたどるが、空の効果変数を通過した後に失敗型が流入することを制限できない。`propagate_effects` は、最初の失敗型についてスコープを検査せず `st.failures.push(ty)` している。

Lean との不一致: `HasTypeClausesQ.consRanges`（`Typing.lean` 508–521 行）は、外側の文脈 `Γ`・結果型 `t`・効果 `ε` を固定したまま、全ての適格な `us` について `body.instR us` を型付ける規則である。節の添字に依存する型を、外側のラムダの潜在効果へ残すことはできない。`Eff.Covers`（`Le.lean` 12–19 行）の失敗型の比較は同じ失敗型の所属を要求するので、失敗型の中の `κ` を単純に `Top` に置き換えて解決することもできない。

修正案:

- `EffInfer` にも、許される節集合を持たせる。
- `restrict_clauses` が関数型をたどる際、参照する効果変数の許容集合も共通部分へ狭め、既に解けた効果と、後から流入する効果の両方を検査する。
- 失敗型の最初の流入にも、`Ty::Rigid` と `Index::Clause` のスコープ検査を適用する。
- 節の効果を外へ流す専用の境界処理では、名前付き原子の `Top` 化を維持できる。失敗型や関数型の内部まで一律に `Top` 化する修正は避ける。

`fetch[T](value: T)` に置き換えた型パラメータ版でも、同じコミットで型検査は受理し、IR 検査が節外の `Ty::Rigid` を拒否する。既存の効果変数のスコープ制限の不足が、新しい添字変数にも残っていると整理するのが正確である。

### 2. 重〔IR 検査〕：未使用の型実引数に含まれる、未束縛の節添字を見逃す

場所: `crates/benitoite/src/ir/check.rs` の `instantiate`（529–546 行）、`type_arguments`。

`instantiate` は型実引数の種類などを検査した後、署名へ代入して得た型に対して `range_scope` を呼ぶ。型実引数そのものの添字スコープを、代入前には検査していない。型パラメータを署名で使わない関数（`function phantom[T]() -> Unit`）の呼び出しの IR で、型実引数だけを `Scope.PathIn[Clause(存在しない節, 0, path)]` に変えても、検査結果はエラー 0 だった。

Lean との不一致: `SignatureInstance`（`Admissible.lean` 117–129 行）は、具体化後の結果の形成だけでなく、`typeRanges` と `rowRanges` により、型実引数・効果実引数それぞれの範囲の閉性を独立に要求する。

修正案: 署名への代入前に、各 `TypeArg::Ty` に対して添字の形成と節スコープを検査する。効果実引数についても、名前付き原子と失敗型を同様に検査する。具体化後の型の検査は残し、「実引数自身が適格であること」と「代入結果が適格であること」を別々に確かめる。

### 3. 重〔IR 検査〕：範囲付き操作の節で `nranges = 0` を受理する

場所: `crates/benitoite/src/ir/check.rs` の `clause`（1726–1743 行）。

節の束縛数と操作の範囲パラメータ数の照合が `clause.nranges > 0 && …` の条件付きなので、束縛数をゼロにすると個数照合を通過し、その後は `clause_ranges` による閉じた範囲の選択へ進んで、利用者の操作にも `Top` の列を当てる。範囲パラメータが引数・結果に現れない操作（`function ping[range R: path]() -> Unit`）の節の IR で、`nranges` だけを 0 に変えてもエラー 0 だった。

Lean との不一致: `consRanges` は節の構文上の束縛数と `od.rkinds.length` の一致を要求する。通常の `cons` が使う `ClauseSig`（`HandlerContracts.lean` 54–59 行）は、利用者の操作について `od.rkinds = []` を要求する。

修正案: 操作が利用者の宣言か組み込みかを先に区別し、利用者の操作では、ゼロを含めて無条件に `nranges` と宣言の個数を照合する。組み込みの操作が使う「保護本体の効果から一つの範囲を選ぶ」経路へ、範囲付きの利用者の操作が入らないようにする。

### 4. 重〔IR 検査〕：節添字の種類を、束縛元の宣言と照合していない

場所: `crates/benitoite/src/ir/check.rs` の `Env.clause_ranges`・`range_index_scope`（768–784 行）、`crates/benitoite/src/types/signature.rs` の `RangeSignature::admits_indices`。

`Env.clause_ranges` が保持するのは節ごとの束縛数だけで、`range_index_scope` は `clause_variable()` の返す種類を捨てて節 ID と位置だけを検査する。`admits_indices` は `Index::Clause` が保持する種類と呼び出し先の種類を比べるので、添字の種類が束縛元の宣言と違っていても、呼び出し先に一致すれば通る。`path` を束縛する節の中で、範囲の実引数を `Clause(その節, 0, Endpoint)` に変えた IR がエラー 0 だった。

Lean との不一致: `RangesFit`（`RangeCode.lean` 159–164 行）は、各位置の閉じた範囲が宣言された種類に合うことを要求する。

修正案: 節の環境に、個数だけでなく宣言された種類の列を保持し、`(clause, position)` から束縛元の種類を引いて `Index::Clause` の種類と一致することを確かめてから、呼び出し先の種類と照合する。または、`Index::Clause` 内の種類を判定の根拠にせず、常に束縛の環境から種類を取得する設計にする。

### 5. 中：結果型に添字を含む操作の部分適用を誤って拒否する

場所: `crates/benitoite/src/typeck/calls.rs` の `generate` の部分適用の結果型の先行照合（412–423 行）、`resolve_arguments` の具体化後の結果型の照合（1009–1017 行）。

```text
import Benitoite.Unofficial.Scope

effect Source
  function keep[range R: path](
    p: Scope.PathIn[R],
    n: Integer
  ) -> Scope.PathIn[R]
end effect

function use(p: Scope.PathIn["/data/**"]) -> Unit uses Source
  bind f <- keep(p: p, n: _)
  bind _ <- f(n: 0)
  ()
end function

function main() -> Unit
  ()
end function
```

固定した引数 `p` から `R = "/data/**"` と決められるが、`error[E0401]: mismatched types expected Scope.PathIn["/data/**"], found Scope.PathIn[rvar 0]` で拒否される。通常の呼び出し `keep(p: p, n: 0)` はエラー 0。原因は、`generate` が範囲の具体化前に、部分適用の戻り値を宣言の `f.ret`（`Scope.PathIn[var(0)]`）と `Priority::Declared` の `Equal` で結び付けることである。

Lean・設計との不一致: `V_OpR`（`Typing.lean` 182–188 行）により固定した範囲で操作を具体化し、残りの引数をラムダで受ける形は型付けできる。設計第3.4節が認める部分適用とも整合する。受け過ぎではなく正当な入力の拒否なので中とする。原因の処理はメソッドとも共有されている。

修正案: 範囲の具体化が必要な直接の呼び出しでは、具体化前の `f.ret` へ部分適用の戻り値を結び付けず、範囲決定後の `expected_ret` と結ぶ経路に統一する。既存の部分適用のテストに「固定引数から添字が決まり、結果型にもその添字が現れる」場合を足す。

### 6. 情報：`Top.covers(Clause)` 自体は、直ちに Lean との不一致にはならない

場所: `crates/benitoite/src/types/builtin.rs` の `RangeIndex::covers`（732–750 行）、Lean の `RangeIx.Covers`・`Atom.Covers`（`Atoms.lean` 41–58 行）、`HasTypeClausesQ.consRanges`。

節の規則は `body.instR us` を全ての適格な閉じた `us` について検査するので、その段階では節の添字は固定範囲になり、同名の `Top` が各具体化を覆える。Rust の `Top` が `Index::Clause` を覆う一方、Lean の開いた構文の `Top` は `rvar` を覆わないという差だけでは反例にならない。この被覆分岐だけを原因とする追加の誤受理例は確認していない。分岐を単純に削除する修正は勧めない。保守性の改善として、開いた構文上の被覆と「全ての閉じた具体化で成立する被覆」を、API または明確な前提で区別するとよい。

### 確かめて問題が無かった点

| 確認項目 | 確認結果 |
|---|---|
| 呼び出しごとの具体化 | `user_instantiated_function` は、宣言の範囲を先に具体化し、その後に型・効果実引数を代入する。呼び出し元の型実引数に含まれる範囲変数を、呼び出し先の番号として読み替えない順序である（`calls.rs` 1510–1533 行）。 |
| 値位置での固定 | `signature_at_call` は、直接の呼び出しの頭を `NodeId` で判定し、それ以外のメソッド・操作の参照に `Top` の列を記録する（`scoped_calls.rs` 121–151 行）。 |
| 実装メソッドの個数・種類・順 | `impls::check` の `declared.kinds == found.kinds` で三つをまとめて照合し、範囲パラメータの名前を比較せず宣言順の番号で対応させる（`traits/impls.rs` 270–296 行）。 |

### 全体の結論

判断の主な根拠は所見1である。通常のソースから、節の剛な添字が外側の潜在効果へ脱出し、Rust の推論結果と Lean の節の規則が一致しなくなることを実行で確認した。IR 検査がこの例を拒否することは、フロントエンドの誤受理を解消しない。受け入れには、効果変数を含むスコープ制限を直し、所見1を型検査の段階で拒否できることを確かめる必要がある。あわせて、所見2～4の不正 IR を独立検査で拒否し、所見5の部分適用を受理できるようにすることを求める。

**全体の結論：不可。**
