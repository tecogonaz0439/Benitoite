# メソッドとエフェクトの操作の範囲パラメータ: Lean と処理系の調査と設計案

2026-11-09。設計者の決定（範囲パラメータを `implement` のメソッド・型クラスのメソッド・エフェクトの操作にも書けるようにする）を受けて、Lean の形式化（`formal/Benitoite/Release/Refinement/`）と処理系（`crates/benitoite/src/`）の今の形を調べ、意味の決め方・変更の設計・作業の分け方を案として示す。ブランチ `san_benito` の 959d8f3d1（R10a.16 の取り込み）の状態を読んだ。本書は案であり、設計者の答えを受けて計画（[plan.md](../plan.md)・[detail.md](detail.md)）へ写す。

取りまとめの注（2026-11-09）: 本書が読んだ 959d8f3d1 の後、群 C のレビューの処置で名前解決の符号を名前の章へ移した。本書の E0473 は今の E0345 である。設計者は第3節の推す案（Q1〜Q3）と第7節 U-4 の推す案（Q4）を選んだ（[plan.md](../plan.md) の同日の項）。

用語は `docs/design/00-overview/00-04-glossary.md` に揃える。依頼文の「処理器（handler）」は、用語集の語「ハンドラ」で書く。

## 1. 決定と範囲

- 決定（2026-11-09、設計者）: 範囲パラメータ（`[range R: path]`）を、次の三つの宣言にも書けるようにする。
  1. 型クラス（`trait`）のメソッドの宣言。
  2. `implement` のメソッドの定義。
  3. 利用者が宣言したエフェクト（`effect`）の操作の宣言。
- 理由（設計者）: トップレベルの関数に限ると、範囲を呼び出しごとに変えたい処理を型クラスで書けず、ソースが冗長になる。
- 対象外のまま: 外部の型・外部の関数の宣言、data・record（u02 の決定 R5 のとおり）、`implement` の頭（`implement[range R: path] Store[Scope.PathIn[R]]` の形。決定の対象に含まれていない。第7節の未確定の点 U-1）、`trait` の頭、定数、ラムダ。
- u02 の決定 R5（「関数と型の別名に書ける」）は、この決定で「関数・型の別名・型クラスと `implement` のメソッド・エフェクトの操作に書ける」に改まる。設計書（01-02・01-06・01-07・01-12、02-04・02-05）と用語集の「範囲変数」の行（今は「利用者は宣言できず」と書く）の改訂は、R 段の各単位が実装に合わせて行う（第5節）。
- 処理系の今の拒否: 名前解決の `crates/benitoite/src/resolve/walk.rs` の `type_parameters`（15行目〜）は、所有者の宣言が `Item::Fn` か `Item::Alias` でないとき、範囲パラメータを **E0473**（`diag/codes.rs` 916行目、"a range parameter cannot be declared here"）で断る。依頼文の E0345 は符号の取り違えと見られる（`diag/codes.rs` に E0345 の範囲パラメータの行はない）。型クラスのメソッドと操作の宣言は `signature`（同 233行目）を経て、`implement` のメソッドは `Item::Impl` の腕（同 529行目〜）を経て、どれも `type_parameters` に入るので、今は全て E0473 になる。

## 2. Lean の今の形

確かめた定義と定理を、ファイルと行で示す（パスは `formal/Benitoite/Release/Refinement/` からの相対）。

### 2.1 範囲の変数と具体化の道具

| 名前 | ファイル:行 | 内容 |
|---|---|---|
| `RangeIx`（`fixed`・`rvar`） | `ScopeSyntax.lean:29` | 範囲の添字。`rvar i` は範囲の変数 |
| `Ty.rawMapRanges`・`Eff.rawMapRanges`・`Ty.mapRanges` | `RangeSubst.lean:26`・`:54`・`:133` | 範囲の変数の写像（正規化の前と後） |
| `Ty.instR`・`Eff.instR`・`Ty.shiftR`・`Eff.shiftR` | `RangeSubst.lean:327`〜`:330` | 閉じた範囲の列による具体化と、範囲の変数の番号の移し |
| `Val.mapRanges`・`Comp.mapRanges`・`Val.instR`・`Comp.instR` | `RangeCode.lean:14`・`:45`・`:156`・`:157` | 項の範囲の写像と具体化 |
| `rangeTy`・`rangeEff`・`rangeTel`・`rangeCtx` | `RangeTyping.lean:12`〜`:20` | 列が空なら恒等、空でなければ具体化 |

### 2.2 トップレベルの関数の範囲パラメータ（L70 で入った形）

- 核の定義 `Def`（`Syntax.lean` 255行目付近）は欄 `rkinds : List Scope.Domain.Kind := []`（262行目）を持つ。表層の `FunDecl.rangeParams`（`Surface/Syntax.lean:284`）と `AliasDecl.rangeParams`（同 `:299`）が宣言の種類の列で、脱糖（`Surface/Desugar.lean:524`）が `rkinds := d.rangeParams` へ写す。
- 本体の型付け: `Def.WellTyped`（`ProgramTyping.lean:39`）は `Ty.AnnotationR P d.rkinds …` と `TelBodyTyR P B … d.rkinds …`（`RangeTyping.lean:128`）を求める。`TelBodyTyR` は、`ks = []` なら従来の `TelBodyTy`、そうでなければ **種類の合う全ての閉じた範囲の列 `rs`（`RangesFit rs ks`）について、`body.instR rs` を `rangeTel rs t` で型付ける** 判断である。範囲パラメータを持つ本体は、範囲の変数を開いたまま型付けるのではなく、全ての具体化で型付ける。
- 参照の型付け: 値 `Val.fnRef f tys effs (rs : List RangeIx := [])`（`Syntax.lean:142`）。規則 `HasTypeVQ.V_Fun`（`Typing.lean:166`）は、閉じた範囲の列 `rs` について `Def.RangeAdmissible d rs` を求め、型を `d.instTel rs` で具体化し、項を `.fnRef f ts es (rs.map RangeIx.fixed)` とする。閉じた文脈では範囲の実引数は閉じている。範囲パラメータを持つ関数の本体の中で呼出し元の範囲の変数を渡す形（`rvar`）は、本体の型付けが全ての具体化で行うので、具体化の後には閉じた列になる。
- 実行: `Step.lean:79` の `.app (.fnRef f ts es ranges) ws` は、`closedRanges ranges` が閉じた列 `rs` を返すときだけ進み、本体を `(d.body.instR rs).substTy ts es` で具体化する。
- 表層の検査器: `Surface/CheckDeclarations.lean` の `checkDef`（110行目・222行目付近）は、`d.rangeParams = []` なら閉じた検査器（`Surface/Check.lean`）、そうでなければ開いた検査器（`Surface/CheckOpen.lean`。`Surface/CheckOpenDeclarations.lean:15` で `rangeKinds := d.rangeParams` を入力に置く）へ分ける。開いた検査器の健全性は `Surface/CheckOpenSound.lean` などにある。
- 呼び出しの許容: 範囲パラメータを持つ関数の本体で範囲の変数を含む型を組み込みへ渡すときの許容（`PrimSig.admits`）と制約の照合（`B.sat`）は、範囲の具体化で保たれないので（plan.md 2026-11-06 の群 D 再開5の項）、開いた検査器が呼出し元の範囲文脈の全ての適格な具体化について求める（`Surface/OpenLeafFormation.lean` の `PrimitiveCheck`（16行目）・`AdmitsCheck`（29行目）と `type_scope` など）。

### 2.3 型クラスのメソッド

- 宣言 `MethSig`（`Syntax.lean:295`）の欄は `tparams`・`neffs`・`names`・`params`・`ret`・`eff` だけで、**範囲の種類の欄を持たない**。`ClassDecl`（同 `:304`）は `argumentKind`・`supers`・`methods`。実装 `ImplDecl`（同 330行目付近）の `methods : MethName → Option Comp` は本体だけを持ち、署名は型クラスの宣言から決める。表層の `ImplSig`（`Surface/Syntax.lean:288`）と `ImplDecl`（同 `:337`。`methods : MethName → Option Block`）も同じである。
- 呼び出しの項 `Comp.meth (d : Val) (m) (tys) (effs) (args)`（`Syntax.lean:203`）は **範囲の列を持たない**。規則 `HasTypeCQ.C_Meth`（`Typing.lean:348`）は、辞書 `v : .dict cl τ` を型付け、`ms.tel` を `ss ++ [τ]` と `es` で具体化する。
- 実装の型付け `ImplDecl.WellTyped`（`ProgramTyping.lean:47`）は、各メソッドの本体を **範囲の文脈なしの `TelBodyTy`** で型付ける。補題 `ImplDecl.WellTyped.method_body`（同 `:63`）が C-Meth の代入前の形で本体を取り出す。
- 実行: `Step.lean:182` の `.meth (.dict i ts vs) m ss es ws` は実装を引き、本体を `body.substTy (ss ++ ts) es` で具体化する。範囲の具体化はない。
- 表層: `Expr.methName (dict) (m) (tys) (effs) (dicts) (names) (params)`（`Surface/Syntax.lean` 146行目付近）は範囲の列を持たない。`funName`・`funDicts`・`primName` は `ranges : List RangeIx` を持つ（同 141〜150行目）。脱糖（`Surface/Desugar.lean:81`・`:256`）は `methName` を `.meth` に、値として使う形を `.ret (.lam names ps (.meth …))` に写す。表層の実装の検査 `checkImpl`（`Surface/CheckDeclarations.lean:125`）は閉じた検査器だけを使う。
- **`MethodRowsCheck (ks …)` の意味**（`Surface/OpenLeafFormation.lean:40`）: `ks` はメソッドの範囲パラメータではなく、**メソッドを呼ぶ側（範囲パラメータを持つ関数の本体）の範囲文脈** である。開いた検査器の `methodRowsCheck`（`Surface/CheckOpenAdmissible.lean:61`）が `q.rangeKinds`（呼出し元の関数の範囲パラメータ）を渡し、`MethodRowsCheck.sound`（`OpenLeafFormation.lean:183`）が行の実引数の形成を全ての具体化へ移す。メソッドが自分の範囲パラメータを持つ形は、核にも表層にもまだない。

### 2.4 エフェクトの操作とハンドラ

- 宣言 `OpDecl`（`Syntax.lean:273`）の欄は `eff`・`tparams`・`names`・`params`・`ret`・`dictParams` で、**範囲の種類の欄を持たない**。値 `Val.op (o) (tys)`（同 `:151`）も範囲の列を持たない。規則 `HasTypeVQ.V_Op`（`Typing.lean` 180行目付近）は `od.tel` を型の列だけで具体化する。
- 実行: `Step.lean:90` の `.app (.op o ts) ws` は、ハンドラを探して節の本体を `c.body.substTy ts []` で具体化する。範囲の具体化はない。
- 節の型付け: `HasTypeClausesQ.cons`（`Typing.lean:481`）は `ClauseSig`（`HandlerContracts.lean:37`）の署名で節を型付ける。`opSigAt P B S`（同 `:17`）は、**組み込みの操作**（範囲の変数を持つ `PrimSig.rkinds`）について、引数の最上位の範囲の位置だけを一つの閉じた範囲 `S` で具体化する（`Ty.instTarget`、同 `:7`）。`S` は保護本体のエフェクトの同名の原子がちょうど一つの範囲なら、その範囲、それ以外は Top（`ClauseIxOk`、同 `:31`。設計書 01-06 の 623 行目の規則）。**利用者の操作**は `S` によらず宣言のままの署名を使う。
- 組み込みの操作で範囲の変数を持つものは、エフェクトを `{L[rvar 0]}` の形に限り、結果型に範囲の変数を置かない（`HandlerGeneral.lean:1303` の `primitive_effect_shape`、設計書 01-06 の 623 行目）。
- 利用者のエフェクトの原子は Top の添字に固定される（処理系 `typeck/effects/declarations.rs:137` の `EffectName::User(id, RangeIndex::TOP)`）。利用者の操作のエフェクトは `{L}`（Top）であり、範囲付きの利用者のエフェクトはない。

### 2.5 主定理と表層の定理

- 進行と保存・エフェクトの健全性: `MainTheorems.lean` の `preservation`（16行目）・`steps_preservation`（22行目）・`progress`（29行目）・`step_sound`（35行目）・`initial_typing`（43行目）・`step_target_sound`（52行目）・`reachable_target_sound`（58行目）・`reachable_target_sound_event`（67行目）。前提は `Program.WellTyped`（`ProgramTyping.lean:80`。欄 `defs`・`impls`）と `Program.WellFormed` など。
- 脱糖の型の保存（性質 1）: `Surface/Theorems.lean:399` の `desugar_typed`。範囲パラメータの扱いは同ファイルの `desugarProgram_ranges`（134行目）・`desugarProgram_ranges_no_ranges`（167行目）・`BodyTyR.scoped`（258行目）・`Program.wellFormed_no_ranges`（95行目）。
- 検査器の健全性: `Surface/CheckProgramSound.lean` の `checkPreparedProgram_sound`（31行目）・`checkProgram_sound`（132行目）。範囲パラメータを持つ関数は `checkDef_ok`（`CheckDeclarations.lean:131`、前提 `d.rangeParams = []`）と開いた検査器の側（`CheckOpenDeclarations.lean:82`、前提 `d.rangeParams ≠ []`）に分かれる。

### 2.6 まとめ: 広げるときに要るもの

| 項目 | 関数（今） | メソッド（要るもの） | 操作（要るもの） |
|---|---|---|---|
| 宣言の欄 | `Def.rkinds`・`FunDecl.rangeParams` | `MethSig.rkinds`（核と、表層が使う `ClassDecl` の両方） | `OpDecl.rkinds` |
| 項の範囲の列 | `Val.fnRef … rs`・`Expr.funName … ranges` | `Comp.meth … rs`・`Expr.methName … ranges` | `Val.op … rs`・`Expr.opName`/`opDicts … ranges` |
| 呼び出しの型付け | `V_Fun`（`instTel rs`・`RangeAdmissible`） | `C_Meth` に同じ形を足す | `V_Op` に同じ形を足す |
| 本体の型付け | `Def.WellTyped`（`TelBodyTyR`） | `ImplDecl.WellTyped` を `TelBodyTyR` に | `HasTypeClausesQ.cons` の節の本体を、範囲の文脈を足して型付ける（第3.3節） |
| 実行 | `Step.lean:79`（`closedRanges`・`instR`） | `Step.lean:182` に同じ形 | `Step.lean:90` の節の本体を `instR` |
| 表層の検査器 | `checkDef` の閉じた／開いた分岐 | `checkImpl` に同じ分岐 | `checkClausesAt` の節で範囲の文脈を延ばす（入れ子の範囲文脈。第4節） |

## 3. 意味の論点ごとの推す案と代替案

### 3.0 他の言語の出典の確かめ方

Rust は公式の文書で確かめた（下記の URL、2026-11-09 に閲覧）。Haskell・Scala・OCaml・Lean 4 は、この作業の環境で該当のページを取得する許可が得られず、一次資料で確かめられなかった。以下の Haskell・Scala・OCaml・Lean 4 の記述は **未確認** であり、筆者の知識に基づく。設計者に諮る前に、取りまとめが記した URL の該当節で確かめる。未確認の記述は推す案の理由の主な根拠にしない。

| 言語 | 確かめたこと | 出典 | 状態 |
|---|---|---|---|
| Rust | トレイトの実装のメソッドは、宣言と同じ数の型パラメータを持たなければならない（"An attempted implementation of a trait method has the wrong number of type or const parameters."。例では宣言の `fn foo<T: Default>(x: T) -> Self` に対し実装も `fn foo<T: Default>(x: T) -> Self` と書く） | https://doc.rust-lang.org/error_codes/E0049.html | 確認済み |
| Rust | トレイトオブジェクトで呼べる関数は "Not have any type parameters (although lifetime parameters are allowed)."。例のコメントは "Generics are not compatible with vtables."。型パラメータを持つメソッドは、実装（vtable）を選んだ後に呼び出しごとに単相化されるので、表には置けない | https://doc.rust-lang.org/reference/items/traits.html （Dyn compatibility の節） | 確認済み |
| Haskell 2010 | 型クラスのメソッドの型は、型クラスの変数のほかの型変数で多相にでき（4.3.1 の `∀u,w̄.(C u, cxi) ⇒ ti` の形）、インスタンスの宣言ではメソッドの型を書き直さない（型クラスの宣言から決まる）。辞書を選んだ後に、メソッド自身の多相が呼び出しごとに具体化される | https://www.haskell.org/onlinereport/haskell2010/haskellch4.html （4.3.1・4.3.2） | 未確認 |
| Scala 2.13 | 多相なメソッドの上書きは、型パラメータの数が同じで、型パラメータを揃えた上で型が一致するときに「一致する（match）」 | https://scala-lang.org/files/archive/spec/2.13/05-classes-and-objects.html （Overriding） | 未確認 |
| OCaml 5 | エフェクトは `type _ Effect.t += E : a -> b Effect.t` の形で型の引数を持てる。ハンドラの `effc` は `'b. 'b Effect.t -> …` の多相の型を持ち、各節は呼び出しごとに具体化される型について型付けられる（局所的に抽象な型） | https://ocaml.org/manual/5.2/effects.html | 未確認 |
| Lean 4 | 型クラスは構造体で、メソッドはその欄である。欄の型は自分の暗黙の引数（`Functor.map : {α β : Type u} → …`）で多相にでき、インスタンスを選んだ後に呼び出しごとに具体化される | https://lean-lang.org/doc/reference/latest/Type-Classes/ | 未確認 |

取りまとめの確かめ（2026-11-09、U-7）: Haskell 2010 の 4.3.1 で、型クラスのメソッドの型が型クラスの変数のほかの型変数でも多相になれること（例 `op :: Num b => a -> b -> a` の型が `∀ a, b. (Foo a, Num b) ⇒ a → b → a`）を確かめた。OCaml 5.2 のエフェクトの章で、ハンドラの `effc` を局所的に抽象な型 `(type a)` で書き、エフェクトごとに異なる型パラメータを持つ `a Effect.t` の全てについて型付けることを確かめた。Scala と Lean 4 は確かめていない（Lean 4 の参照の文書の型クラスの章の冒頭には、メソッド自身の多相の記述が見当たらなかった）。推す案の理由は、確かめた Rust・Haskell・OCaml で支える。

### 3.1 型クラスのメソッドと `implement` のメソッドの範囲パラメータの一致

- **推す案 A（一致を求める）**: 型クラスのメソッドが範囲パラメータを宣言したら、各 `implement` のメソッドは、**同じ個数・同じ種類・同じ順** の範囲パラメータを宣言しなければならない。名前は違ってよい（位置で対応させる）。引数・結果・エフェクトの型は、範囲の変数を位置で揃えた上で照合する。処理系の今の型パラメータの照合（`typeck/traits/impls.rs` 260〜283行目。型クラスの側の型パラメータの数と種類の一致、引数と結果の型の一致、実装のエフェクトが宣言のエフェクトの部分集合であること。違えば E0711）に、範囲パラメータの数と種類を加える。宣言が範囲パラメータを持たないメソッドに、実装が範囲パラメータを足すことも E0711 とする。
  - 理由: Lean の核では実装は本体だけを持ち、署名は型クラスの宣言から決まる（第2.3節）ので、一致を求めれば実装の本体の型付けを宣言の署名で書ける。Benitoite の型パラメータの扱い（処理系の照合）と Rust の E0049（確認済み）と揃う。
  - 実用への影響: 実装ごとに範囲を固定すること（宣言は `[range R: path]` を持つが、ある実装は `"/etc/app/**"` だけを読む）はできない。呼出し側が R を選ぶので、実装が R を固定すると、呼出し側が選んだ範囲の外を読む実装を許すことになり、範囲付きのエフェクトの上限が成り立たない。
- 代替案 B（実装は書き直さない）: Haskell のように、実装のメソッドは範囲パラメータを書かず、宣言から受け継ぐ（Haskell の扱いは未確認）。今の Benitoite の実装は署名を書き直す形（`typeck/traits/impls.rs` が書き直した署名を照合する）なので、範囲パラメータだけ書き方を変えることになり、同じ役割の構文を増やす（設計原則5）。推さない。
- 代替案 C（実装がより一般でよい）: 宣言が範囲パラメータを持たないメソッドを、実装が範囲パラメータで一般化してよい。型パラメータでは今これを許していないので、範囲だけ許すと規則が分かれる。推さない。
- エフェクトの部分集合: 今の照合は実装のエフェクトが宣言のエフェクトの部分集合であることを許す（`is_subset`）。範囲の変数を位置で揃えた後、同じ部分集合の判定（`File.Read[R]` は `File.Read[R]` か Top の `File.Read` に含まれる）をそのまま使う。被覆（覆う範囲）による拡大をここで使うかは、今の型パラメータの照合と同じく使わない（構造上の部分集合だけ）を推す。

### 3.2 範囲パラメータの具体化と辞書の選択の順

- **推す案（辞書の選択と独立に、呼び出しごとに具体化する）**: 呼び出し `Store.load(path: p)` では、(1) 型クラスの引数 τ（ここでは `Config`）から辞書（実装）を選び、(2) メソッド自身の型引数・エフェクトの引数と同じく、範囲パラメータを呼び出しの引数の型から具体化する。核では呼び出しの項 `Comp.meth d m ss es rs ws` に範囲の列 `rs` を足し、実行（`Step.lean:182` の腕）は実装を引いた後に本体を `(body.instR rs).substTy (ss ++ ts) es` で具体化する。具体化は辞書の選択の **後** に本体へ当てるが、どの列を当てるかは型検査の時点（呼び出しの位置）で決まる。
  - 辞書が範囲に依らないことの保証: 辞書の値 `Val.dict i tys args`（`Syntax.lean` の `dict`）は範囲の列を持たない。メソッドの範囲パラメータはメソッドの署名の中で束縛され、型クラスの引数 τ はその外にあるので、τ はメソッドの範囲の変数を含めない（形成の条件で検査する）。したがって辞書の型付け（`.dict cl τ`）と選択は `rs` に依らない。Lean では、`C_Meth` の前提のうち辞書の型付けの前提に `rs` が現れないことが、この保証の形である。
  - 理由: Rust（確認済み）は実装を `Self` の型で選んだ後に型パラメータを持つメソッドを呼び出しごとに単相化し、型パラメータを持つメソッドを表（vtable）に置かない。Haskell・Lean 4（未確認）は辞書を選んだ後に欄の多相を具体化する。どれも、型クラスの引数による選択とメソッド自身のパラメータの具体化を分けている。
- 代替案（辞書を範囲ごとに作る）: 実装を範囲の列で添字付けし、辞書に範囲を含める。辞書の型 `.dict cl τ` に範囲が入り、上位の型クラスの辞書・制約の解決（`DictEv`）の全てに範囲の扱いが要る。利点がない。推さない。
- 呼出し元の範囲文脈との関係: 範囲パラメータを持つ関数の本体で、τ が呼出し元の範囲の変数を含む型（`Scope.PathIn[R]`）になる場合は、この変更と独立の既存の論点である（実装の頭は範囲パラメータを持たないので、その τ に合う実装は閉じた範囲か Top の実装だけで、全ての具体化で同じ実装を選べない）。今の範囲パラメータを持つ関数でも同じであり、本書では扱いを変えない（第7節 U-2）。

### 3.3 エフェクトの操作の範囲パラメータとハンドラの節

想定する形:

```
effect Source
  function fetch[range R: path](path: Scope.PathIn[R]) -> String
end effect
```

`Source.fetch(path: p)`（`p: Scope.PathIn["/etc/app/**"]`）で R は `"/etc/app/**"` に具体化され、呼び出しの型は `(path: Scope.PathIn["/etc/app/**"]) -> String`、呼び出しのエフェクトは `{Source}` である。利用者のエフェクトの原子は Top に固定されているので（第2.4節）、操作の範囲パラメータは操作のエフェクトに現れず、引数と結果の型にだけ現れる。

- 呼び出しでの具体化: 関数と同じく、呼び出しの引数の型から具体化する。核では値 `Val.op o tys rs` に範囲の列を足し、規則 `V_Op` は `od.tel` を `rs` で具体化する（`V_Fun` の `instTel rs` と `RangeAdmissible` と同じ形）。
- **節の型付け — 推す案 A（全ての具体化について型付ける）**: ハンドラの節は操作の範囲パラメータを束縛し、節の本体を、種類の合う **全ての閉じた範囲の列** について型付ける（関数の本体の `TelBodyTyR` と同じ形。節の引数 `path: Scope.PathIn[R]` と `resume` に渡す値の型（結果型の R）を、各具体化で読む）。実行では、操作の呼び出しが持つ範囲の列 `rs` を、捕えた節の本体に `instR` で当てる（`Step.lean:90` の腕を `(c.body.instR rs).substTy ts []` にする）。
  - 理由: 関数・メソッドと同じ「宣言は全ての具体化で型付け、呼び出しは閉じた列で具体化」の一つの規則で扱える。節は既に操作の型パラメータを束縛して型付けており（`HasTypeClausesQ.cons` の `sg.tparams ++ C`）、範囲パラメータも同じく節の束縛として扱える。OCaml 5 の `effc` の多相の型（未確認）も、節を呼び出しごとの具体化の全てについて型付ける形である。
  - 実用への影響: 節の本体で `File.readTextIn(path: path)` と書くと、その呼び出しのエフェクトは `File.Read[R]` であり、全ての R について、`handle` の式のエフェクト（R を含まない）がこれを覆わなければならない。範囲の被覆の規則（01-06 の 139 行目。Top を覆うのは同名の Top だけ）では、全ての R を覆うのは Top の `File.Read` だけである。したがって、この形のハンドラを書く関数は `uses File.Read`（Top）を宣言することになる。呼出し側の `Source.fetch` の呼び出しは `{Source}` だけを持ち、実際の読み取りの範囲は実行時に `rs` で閉じる（IO の対象の確かめは具体化した範囲で行う）。範囲の上限を静的に狭く示したい場合は、範囲パラメータを持つ関数（`function fetch[range R: path](...) uses File.Read[R]`）を使う。
- 代替案 B（組み込みの操作と同じく、一つの範囲 S で広げる）: 節の引数の最上位の範囲の位置を、`opSigAt` と同じく一つの閉じた範囲 S で具体化する（第2.4節）。利用者のエフェクトの原子は Top なので S は常に Top になり、節では引数が `Scope.PathIn`（Top）になる。範囲の変数を結果型や入れ子の位置（`List[Scope.PathIn[R]]`）に置く操作は、組み込みと同じく断ることになる（書ける形を狭める）。既存の経路を使えるので Lean の作業は小さいが、引数と `resume` の型の R の結び付きを失う。推さない。
- 代替案 C（利用者のエフェクトに範囲を持たせる）: エフェクトの原子を `Source[R]` の形にし、操作のエフェクトを `{Source[R]}` とする。ハンドラが `Source["/etc/**"]` を処理する形になり、組み込みの操作の S の選択を利用者の操作にも使える。利用者のエフェクトの宣言・原子・被覆・ハンドラの選択の全てを変える大きな拡張であり、今回の決定（メソッドと操作に範囲パラメータを書ける）の範囲を超える。推さない（必要なら別の TODO にする。第7節 U-3）。
- **設計者に問う（Q1）**: 節の型付けを案 A（全ての具体化）にするか案 B（Top に広げる）にするか。推す案は A。案 B は書ける形を狭める（範囲の変数を結果型と入れ子の位置に置けない。節で引数の範囲を `resume` の値の型へ結び付けられない）。

### 3.4 範囲パラメータを持つメソッドと操作を値として使う形

- 今の扱い: Lean の表層では、範囲パラメータを持つ関数の名前 `Expr.funName f tys effs ranges`（`Surface/Syntax.lean` 141行目付近）が範囲の列を持ち、脱糖が `.fnRef f ts es rs` へ写す。値として使う位置で範囲を一つの列に決め、値は範囲について単相である（範囲について多相な関数値はない）。組み込みの範囲付きの操作を関数値として使うときも、期待する入力の型や後の呼び出しの入力型の制約から範囲を具体化し、制約が最後までなければ Top とする（設計書 01-06 の 69 行目）。メソッドの名前を値として使う形は、脱糖で `.ret (.lam names ps (.meth …))` に写す（`Surface/Desugar.lean:256`）。
- **推す案（関数と同じく許し、値にする位置で具体化する）**: メソッドの名前（`Store.load` を `List.map` に渡すなど）と操作の名前を値として使う形・部分適用を許し、値にする位置で範囲を一つの閉じた列（範囲パラメータを持つ関数の本体の中では呼出し元の範囲の変数を含む列）に決める。表層の `methName`・`opName`・`opDicts` に範囲の列を足し、脱糖は `.lam … (.meth … rs …)`・`.op o tys rs` に写す。範囲の列を決める制約がなければ、組み込みの操作の規則（01-06 の 69 行目）と同じく Top にする。
  - 理由: トップレベルの関数と組み込みの操作の今の扱いに揃え、多相な名前の扱い（用語集「多相」: 多相な名前は使うたびに異なる型で使える。値は単相）を変えない。
- 代替案（値として使う形を断る）: 範囲パラメータを持つメソッドと操作は直接の呼び出しにだけ書ける。実用への影響: `List.map(xs, Store.load)` のような高階関数への受け渡しと、名前だけを置く部分適用が書けない。パイプの右辺の扱い（直接の呼び出しとして読むか）は処理系で確かめていない（第7節 U-5）。推さない。

## 4. Lean の変更の設計と作業の分け方・見込み

第3節の推す案（3.1 A、3.2、3.3 A、3.4）を前提にする。

### 4.1 定義

| 対象 | 変更 | ファイル |
|---|---|---|
| `MethSig` | 欄 `rkinds : List Scope.Domain.Kind := []` を足す。`embedMethSig` は既定の空の列のまま | `Syntax.lean` |
| `OpDecl` | 欄 `rkinds : List Scope.Domain.Kind := []` を足す。範囲の変数は引数と結果の型にだけ置け、`eff`（`{L}`）には置かない（形成の条件） | `Syntax.lean` |
| `Comp.meth` | 範囲の列 `rs : List RangeIx` を足す（`fnRef` と同じく既定 `[]` を末尾に置く案を推す） | `Syntax.lean` と全ての照合の腕 |
| `Val.op` | 範囲の列 `rs : List RangeIx` を足す（既定 `[]`） | 同上 |
| `Clause.mk` | 節が束縛する範囲の変数の個数 `nranges : Nat` を足す（`ntys` と同じく節が持つ）。節の本体では、操作の範囲の変数を番号 `0..nranges-1` に置く | 同上 |
| 範囲の写像 | `Comp.mapRanges`・`mapRangesN`（`RangeCode.lean:45`・`:74`・`:143`）を、節の下では `nranges` だけ持ち上げた写像で本体を写すように直す。今は節の下でも同じ写像を当てている（`RangeCode.lean:74`）。型の変数の束縛（`shiftTypes sg.tparams.length`）と同じ扱いである | `RangeCode.lean`・`RangeSubst.lean` と、その交換・合成の補題 |
| 実行 | `Step.lean:182` のメソッドの腕に `closedRanges rs` と `body.instR`、`Step.lean:90` の操作の腕に同じものを足す（関数の腕 `Step.lean:79` と同じ形） | `Step.lean` |
| 形成 | `ProgramWellFormed.lean` の `SignatureScopedR` を、型クラスのメソッド（`ms.rkinds`）と操作（`od.rkinds`）の署名にも求める。型クラスの引数 τ（実装の `target`）がメソッドの範囲の変数を含めないことは、τ が実装の頭の文脈で形成されること（範囲の深さ 0）から従う | `ProgramWellFormed.lean` |

節の範囲の変数を束縛として扱う理由: 範囲パラメータを持つ関数の本体の中に、範囲パラメータを持つ操作の節を書くと、外の関数の範囲の変数と節の範囲の変数が同じ本体に並ぶ。核の型付けは範囲を閉じた文脈で行う（`Ty.WF 0 …`。関数の本体は `TelBodyTyR` で先に閉じる）ので、外の具体化（`instR`、切り口 0）は節の変数を飛ばし、節の変数は節の具体化で閉じる必要がある。`rangeAt` は列の外の番号を下げない（`RangeSubst.lean:318`）ので、束縛にせず通し番号（外の変数の後に節の変数）で置く代替もあるが、一般の写像（`shiftR` や改名）で節の番号の基点が崩れる。束縛として扱う案を推し、LMR.01 の担当が最初に両案を Lean で確かめて報告する（第7節 U-6）。

### 4.2 型付けの規則

- `HasTypeCQ.C_Meth`（`Typing.lean:348`）: 閉じた範囲の列 `rs` を受け取り、`RangesFit rs ms.rkinds` と、関数の `Def.RangeAdmissible` に当たるメソッドの許容を前提に足す。型は `rangeTel rs ms.tel` を `ss ++ [τ]` と `es` で具体化し、項は `.meth v m ss es ws (rs.map RangeIx.fixed)` とする。辞書の型付けの前提（`HasTypeVQ … v (.dict cl τ)`）には `rs` を入れない（第3.2節の保証）。
- `HasTypeVQ.V_Op`（`Typing.lean` 180行目付近）: 同じく `rs`・`RangesFit rs od.rkinds` を足し、`rangeTel rs od.tel` を具体化する。
- `ImplDecl.WellTyped`（`ProgramTyping.lean:47`）: 各メソッドの本体の判断 `TelBodyTy` を `TelBodyTyR … ms.rkinds …` に替える。範囲パラメータのないメソッドでは `telBodyTyR_nil`（`RangeTyping.lean:132`）で今の判断に戻る。
- `HasTypeClausesQ.cons`（`Typing.lean:481`）と `ClauseSig`・`opSigAt`（`HandlerContracts.lean`）: 利用者の操作が `rkinds ≠ []` なら、節の本体を全ての `rs`（`RangesFit rs od.rkinds`）について、`body.instR rs` と具体化した署名で型付ける。組み込みの操作の節（`S` で広げる経路）と、範囲パラメータのない利用者の操作の節は変えない。
- 表層: `Expr.methName`・`Expr.opName`・`Expr.opDicts` に範囲の列 `ranges : List RangeIx`（既定 `[]`）、`Clauses.cons` に `nranges`（既定 0）を足す（`Surface/Syntax.lean`）。開いた表層の型付け（`OpenSurface*`）の規則は、関数の `funName`・`funDicts` の範囲の規則（呼出し元の範囲文脈の全ての具体化での許容。第2.2節）を写す。節の本体は、呼出し元の範囲文脈 `ks` の前に節の範囲パラメータを置いた文脈（`od.rkinds ++ ks`、外の変数は `shiftR` で移す）で型付ける。

### 4.3 定理への影響

| 定理 | 言明 | 証明で直すもの |
|---|---|---|
| `preservation`・`steps_preservation`・`progress`・`step_sound`・`initial_typing`（`MainTheorems.lean`） | 変えない（`Program.WellTyped` の中身が変わるだけ） | メソッドの腕と操作の捕捉の腕の保存（`TelBodyTyR.instR` に当たる補題で本体を取り出す）、進行の `closedRanges`（型付けから範囲が閉じていることを得る） |
| `step_target_sound`・`reachable_target_sound`・`reachable_target_sound_event` | 変えない | 具体化した本体の IO の対象。関数の範囲パラメータで作った補題を、メソッドと節の本体へ当てる |
| エフェクトの健全性（`HandlerGeneral.lean` などの handled の補題） | 変えない | 利用者の操作の節の署名の具体化。組み込みの経路は変えない |
| `ImplDecl.WellTyped.method_body`（`ProgramTyping.lean:63`） | **変える**: 全ての具体化の後の本体を返す形にする（関数の `Def.WellTyped.inputs` を同じ理由で変えた前例が plan.md 2026-11-06 の群 K 再開3の項にある） | 呼び出し元の全て |
| 脱糖の型の保存 `desugar_typed`（`Surface/Theorems.lean:399`） | 変えない | `methName`・`opName`・`opDicts`・節の新しい場合。`desugarProgram_ranges` に当たる補題をメソッドと操作へ |
| 検査器の健全性 `checkPreparedProgram_sound`・`checkProgram_sound`（`Surface/CheckProgramSound.lean`） | 変えない | `checkImpl` の開いた分岐（`checkDef` の `rangeParams` の分岐と同じ形）、`checkClausesAt` の範囲文脈の延長、`methodRowsCheck` の `ks` |
| `checkImpl_ok`（`Surface/CheckDeclarations.lean` 141行目付近） | 前提 `∀ m ms, … → ms.rkinds = []` を足す（`checkDef_ok` の `hk` と同じ形） | — |

主な言明（`MainTheorems.lean` の八つと `desugar_typed`・`checkProgram_sound`）は変えず、前提に当たる判断の中身と補助の補題の言明（`method_body`・`checkImpl_ok` など数件）を変える見込みである。変えた補助の言明は、群 K と同じく差の表に載せてレビューへ出す。

### 4.4 作業の分け方と見込み

所要時間は能動時間で、関数の範囲パラメータの実績（効果の記録 effort-ledger.md: 核の群 K は 2026-11-06 の初回14分・再開4で1時間45分・再開5で28分、表層の群 D 再開5〜7は約4時間）から読んだ。構成子 `Comp.meth`・`Val.op` と規則 `C_Meth`・`V_Op` を参照するファイルは、それぞれ 48・31・50・59（2026-11-09 に `grep -l` で数えた。重複を含む）で、群 K の読者 100 モジュールと同じ程度である。

| ID | 目的 | 主なファイル | 完了条件 | 依存 | 見込み |
|---|---|---|---|---|---|
| LMR.01 | 核の構文・範囲の写像・実行 | `Syntax.lean`・`RangeCode.lean`・`RangeSubst.lean`・`Step.lean` と照合の腕の追随 | 4.1 の欄と構成子があり、既定 build が `sorry` なしで通る。節の束縛の扱い（U-6）を確かめて報告 | — | 2〜3時間 |
| LMR.02 | 核の型付けの規則と形成 | `Typing.lean`・`HandlerContracts.lean`・`ProgramTyping.lean`・`ProgramWellFormed.lean`・`RangeTyping.lean` | 4.2 の核の規則。範囲のない場合の系（`rkinds = []` で今の規則に戻る補題） | .01 | 2〜3時間 |
| LMR.03 | 移し・置換・改名の補題の追随 | `TypingShift.lean`・`SubstTyping.lean`・`TypeSubstCalls.lean`・`TypeShiftExchange.lean`・`AdmissibleMap.lean`・`ContextTransport.lean` など `C_Meth`・`V_Op` の読者 | 既定 build。言明の差の表 | .02 | 2〜3時間 |
| LMR.04 | 主定理の追随 | `MainProgress.lean`・`MainStepSound.lean`・`FiniteStepPreservation.lean`・`HandlerGeneral.lean` など | 4.3 の主な言明が変わらず、公理が増えない | .03 | 2〜3時間 |
| LMR.05 | 表層の構文・型付け・脱糖・性質 1 | `Surface/Syntax.lean`・`Surface/Desugar.lean`・`Surface/OpenSurface*.lean`・`Surface/Theorems.lean` | `desugar_typed` が新しい場合を含めて通る | .04 | 2〜3時間 |
| LMR.06 | 表層の検査器と健全性 | `Surface/CheckDeclarations.lean`・`CheckOpenDeclarations.lean`・`CheckOpen.lean`・`CheckOpenAdmissible.lean`・`CheckProgramSound.lean` | `checkProgram_sound` が通る。範囲パラメータのある実装と節を検査器が受ける | .05 | 2〜3時間 |
| LMR.07 | 受理の例・反例と写し | 新しい例のモジュール（第1節の `Store`・第3.3節の `Source` の受理、宣言と実装の範囲パラメータの不一致・τ に範囲の変数を置く形の拒否）、`docs/design/01-spec/01-12-core-calculus.md` の写し、07-04 の表 | 例が既定 import で通る。01-12 と 07-04 を同じ変更で直す | .06 | 1〜2時間 |
| RV-LMR | 本レビュー1回と処置の確認1回 | — | 定義・言明・仮定のレビュー（07-04「01-12 との対応」の 1512 行目の決まり） | .07 | 1時間30分〜3時間 |
| 計 | | | | | **14時間30分〜23時間** |

60 分の目安を超える単位は全てで、理由は構成子と規則の変更が読者全体へ及び、全ての腕が揃うまで build が通らないことである（群 K と同じ）。LMR.02 と .03 は一つの作業として続けて行ってもよい。

### 4.5 メモリの上限（`-M 12288`）の下で重くなりそうな箇所

- `Typing.lean` の相互帰納の判断（`HasTypeVQ`・`HasTypeCQ`・`HasTypeClausesQ`）: 構成子の前提を足すと、相互帰納の再生成と、全ての `cases`・`induction` の読者の再検査が起きる。
- `Surface/Check.lean`（917行目の `eq_def` の束）と `Surface/CheckOpen.lean`（903行目）の相互再帰の定義: 表層の式の構成子に欄を足すと、展開の等式の生成が重くなる。
- `HandlerGeneral.lean`（節の型付けの補題が集まる）と `CheckOpenSound.lean`。
- 対策: 担当は一つのファイルを検査するときも `lake env lean -M 12288` を使い、具体的な大きい項（全ての具体化の列の具体値）を作らない（L70 と同じ）。作業末の最大常駐量を記録する。

## 5. 処理系の変更の設計と単位の案・見込み

### 5.1 今の処理系の形（確かめたもの）

- 名前解決: 第1節のとおり、`resolve/walk.rs` の `type_parameters` の `allow_range` が、所有者がトップレベルの `Item::Fn`・`Item::Alias` かだけを見る。型クラスのメソッドは `Item::Trait` の腕（同 495行目〜）で `signature(…, method.id, &method.type_params, …)`、操作は `Item::Effect` の腕（同 512行目付近）で `signature(…, op.id, …)` を経る。所有者がトップレベルの宣言でないので、今は E0473 になる。
- 型クラスの照合: `typeck/traits/impls.rs` 228〜312行目が、実装のメソッドの署名を宣言の署名と照合する（第3.1節）。範囲パラメータは見ていない。
- IR: `ir/core_ir.rs` の `MethodCall`（218行目）は辞書・メソッドの位置・型引数・辞書の引数・値の引数を持ち、範囲の列を持たない。`Clause`（240行目）も範囲の束縛を持たない。節の操作の型パラメータは、節の中の型で `Ty::Rigid { clause, index }` として表す（同 247〜249行目のコメント）。組み込みの値 `ValKind::Builtin` の `ranges`（152行目）は閉じた範囲の列であり、J-R10a-5 の案 A で R10a.29a が開いた列にする。
- 範囲の具体化: `typeck/scoped_calls.rs` と `TypeckOutput.call_ranges`（`typeck/mod.rs`）、実行の読み手 `vm/dispatch/tasks/io.rs`。

### 5.2 設計

- 名前解決: `allow_range` を、所有者がトップレベルの関数・型の別名・型クラスのメソッド・`implement` のメソッド・エフェクトの操作のどれかであるときに真にする。`implement` と `trait` の頭、data・record、外部の宣言では E0473 のままとする。E0473 の説明の文（"only functions and type aliases take range parameters"）を、新しい集合に合わせて改める。
- 型検査（宣言）: 利用者の範囲パラメータの種類の表（`range_signatures`。R10a.21 で関数を載せる）に、型クラスのメソッド・`implement` のメソッド・操作を載せる。実装の照合（`typeck/traits/impls.rs`）に範囲パラメータの数・種類・順の一致を加え、範囲の変数を位置で揃えてから引数・結果・エフェクトを照合する（違えば E0711）。操作の宣言では、範囲の変数を `uses` に置けない（操作は `uses` を持たない。`resolve/walk.rs` の `Item::Effect` の腕は `uses` に `None` を渡す）ことを確かめ、結果型と引数の型の中の位置は関数と同じ規則で受ける。
- 型検査（呼び出し）: メソッドの呼び出しと操作の呼び出し（値として使う位置を含む）で、関数と同じ経路（R10a.27・.27a）で範囲の変数を新しい変数にして具体化し、`call_ranges` に開いた列を置く。範囲パラメータを持つ関数の本体での許容の全ての具体化の検査（R10a.27b）を、メソッドと操作の呼び出しにも当てる。
- 型検査（ハンドラの節）: 範囲パラメータを持つ操作の節では、節の操作の型パラメータの `Ty::Rigid` と同じく、節の範囲パラメータを節に固有の剛な範囲の変数として読み、節の本体を検査する（Lean の「全ての具体化について型付ける」に当たる。剛な変数の表し方は R10a.07 の不変条件のコメントに加える）。節の本体のエフェクトが `handle` の式のエフェクトへ流れるとき、節の範囲の変数を含む原子は Top の同名の原子でだけ覆える（第3.3節の実用への影響）。
- IR: `MethodCall` に範囲の列（開いた列。R10a.29a と同じ型）を足す。操作の値と `Clause` に範囲の列と範囲の束縛の個数を足す。書き出し（`desugar_export`）の形は R50 で Lean の新しい欄と照合する。
- 実行（R30）: メソッドの呼び出しは実装の本体へ、操作の捕捉は節の本体へ、呼び出しの範囲の列を渡す。関数の参照の範囲を閉じる表現（R30 の J-R10a-5 の案 A の作業）と同じ表現を使う。

### 5.3 単位の案

テストの完全名の接頭辞は、名前解決では `resolve::tests::`、型検査では `typeck::tests::refinement::` とする。

| ID | 目的 | 触るファイル | 手順 | 完了条件 | 依存 | 見込み |
|---|---|---|---|---|---|---|
| R10a.15m | メソッドと操作の範囲パラメータの名前解決 | `src/resolve/walk.rs`、`src/diag/codes.rs`（E0473 の説明の行だけ）、名前解決のテスト | 5.2 の `allow_range`。`implement`・`trait` の頭と data・record では拒否のまま | `range_parameter_resolves_in_trait_method`・`range_parameter_resolves_in_impl_method`・`range_parameter_resolves_in_effect_operation`・`range_parameter_is_rejected_on_impl_head`。`range_parameter_is_rejected_on_data` が通るまま | LMR の受け入れ、R10a.16 | 30〜45 分 |
| R10a.21m | メソッドと操作の範囲の表と実装の照合 | `src/typeck/decls.rs`、`src/typeck/traits/impls.rs`、`src/typeck/effects/declarations.rs`、`src/typeck/tests/refinement.rs` | `range_signatures` にメソッドと操作を載せる。実装の照合に範囲パラメータの数・種類・順の一致 | `trait_method_range_parameters_are_numbered_in_order`・`impl_method_range_parameter_count_mismatch_is_e0711`・`impl_method_range_parameter_kind_mismatch_is_e0711`・`impl_method_effect_with_range_variable_is_subset_of_declaration` | .21・.15m | 45〜60 分 |
| R10a.21n | 利用者の型の範囲の位置と範囲パラメータの種類の照合（2026-11-14 に取りまとめが足した。R10a.21m の申し送り 3） | `src/typeck/`（範囲の位置を形成する経路。関数・型の別名・メソッド・実装のメソッド・操作の署名と、本体の型の注釈）、`src/typeck/tests/refinement.rs` | 範囲の位置（`Scope.PathIn[…]`・`Http.RequestIn[…]` の実引数、範囲付きのエフェクトの範囲）に範囲の変数を置いたとき、その変数の範囲パラメータの種類が位置の求める種類と一致することを確かめ、違えば既存の E0520 で断る。`RangeSignature::signature_valid` の組み込みに固有の制限（引数の範囲変数を最上位の不透明な値型に限る、操作の戻り値に置けない）は利用者の署名に掛けない | `range_variable_kind_must_match_scope_position`（表の形。関数の引数の `Scope.PathIn[R]` に `R: endpoint`、関数の `uses File.Read[R]` に `R: endpoint`、型クラスのメソッド・実装のメソッド・操作の引数、型の別名の本体、本体の `let` の型の注釈の各行で E0520。種類の合う同じ形は受理）。既存の範囲パラメータのテストが通るまま | .21m | 30〜45 分 |
| R10a.27m | メソッドと操作の呼び出しの範囲の具体化 | `src/typeck/scoped_calls.rs`、`src/typeck/traits/`（呼び出しの経路だけ）、`src/typeck/effects/`（操作の呼び出しの経路だけ）、`src/typeck/tests/refinement.rs` | .27・.27a の経路をメソッドと操作へ。値として使う位置の具体化 | `trait_method_range_parameter_is_instantiated_per_call`（第1節の `Store.load` の例）・`effect_operation_range_parameter_is_instantiated_per_call`・`range_parameter_method_as_value_is_instantiated_at_reference`。`cargo test -p benitoite --test scoped_calls --test scope_annotations` の失敗が 0 | .27b・.21n | 45〜60 分 |
| R10a.27n | ハンドラの節の範囲パラメータ | `src/typeck/effects/handle.rs`、`src/typeck/tests/refinement.rs` | 5.2 の節の剛な範囲の変数。範囲パラメータを持つ関数の本体の中の節（入れ子の範囲文脈）。許容の全ての具体化の検査を節の文脈にも | `clause_range_parameter_is_rigid_in_clause_body`・`clause_range_effect_is_covered_only_by_top`・`clause_inside_range_function_keeps_both_contexts`・`clause_resume_type_uses_operation_range_parameter` | .27m | 60〜90 分（超える理由: 節の検査と入れ子の範囲文脈の番号を一度に変えないと既存の節のテストが通らない） |
| R10a.29m | IR のメソッドの呼び出し・操作の値・節の範囲 | `src/ir/core_ir.rs`、`src/ir/desugar/exprs.rs`、`src/ir/desugar/effects.rs`、`src/ir/desugar/dicts.rs`（呼び出しの経路だけ） | 5.2 の IR。実行の段に開いた列が届いたら処理系の不具合で止める（R10a.29a と同じ扱い） | `ir::desugar::tests::method_call_carries_range_arguments`・`ir::desugar::tests::clause_binds_operation_range_parameters`。`cargo test -p benitoite --test desugar_export --test coverage_export --test verify` の失敗が 0 | .29a・.27n | 45〜60 分 |

R10a.31（Lean との対応表）には、LMR が足す Lean の名前（`MethSig.rkinds`・`OpDecl.rkinds`・`Comp.meth` と `Val.op` の範囲の列・`Clause.mk` の `nranges`・`C_Meth`・`V_Op`・`ImplDecl.WellTyped`）と上のテストの行を加える（15 分程度増える）。

**R10a への追加の計**: 5 単位と .31 の増分で **4時間〜5時間30分**。J-R10a-5 の案 A の 34 単位・23時間45分〜33時間に加えると、39 単位・27時間45分〜38時間30分になる。

### 5.4 後の段に足すもの（見込みは確かめていない）

| 段 | 足すもの | 見込み |
|---|---|---|
| R10b | メソッドと操作の呼び出しの Flow と依存する引数（R10a.26 の経路）を、範囲を具体化した署名で読む。推論への接続の詳細化で単位にする | 1〜2時間 |
| R30 | VM のメソッドの振り分けと、操作の捕捉から節の本体へ範囲の列を渡す実行の表現（`bytecode/`・`vm/handler.rs`・`vm/dispatch/`）。関数の参照の範囲を閉じる表現（J-R10a-5 の案 A の R30 の 6〜12 時間）と同じ表現を使う | 3〜6時間 |
| R50 | 交換の書き出しにメソッドの呼び出しと操作の値の範囲の列、節の範囲の束縛の個数を加え、F-CONN で照合する | 1〜2時間 |
| R60 | `fmt` と診断の表示（E0473 の説明、E0711 の期待する署名に範囲パラメータを示す）。`fmt` が型パラメータの並びを一般に書き出すなら変更は要らない（確かめていない） | 30分〜1時間 |
| 各段 | 設計書の改訂: 01-02（宣言の構文）、01-06（型クラスの実装の照合、ハンドラの節）、01-07（範囲パラメータを書ける宣言）、02-04（名前の引き方）、02-05（型とエフェクトの表現）、用語集の「範囲変数」の行。構文の章を変えたら同梱の Skill の参照の文書を `gen_skill` で作り直す | 各単位の内数 |

**後の段の計**: 5時間30分〜11時間（確かめていない。各段の詳細化で積み上げる）。

## 6. 順序と、群 D を先に進めてよい単位

07-04「01-12 との対応」の 1512 行目の決定（構文・型の規則・脱糖を変える改造は、形式化した範囲の内側なら処理系より先に Lean の定義を変え、性質 1 の証明を直し、01-12 の写しと 07-04 の表を同じ変更で直してレビューを受ける）に従う。型クラス・エフェクトの操作・ハンドラは形式化した範囲の内側にあるので、**LMR.01〜.07 と RV-LMR の受け入れを、R10a.15m・.21m・.27m・.27n・.29m の起動の前に終える**。

| 単位 | LMR を待つか | 理由 |
|---|---|---|
| R10a.17〜.20（述語の写し・sort・篩の型式） | 待たない | メソッドと操作の範囲パラメータに触れない |
| R10a.21（関数の範囲の表と `@proofSteps`） | 待たない | 関数の範囲パラメータは L70 で形式化済み。.21m がこの表を広げられるよう、表の鍵を「宣言の束縛」にしておくことを依頼文に書く |
| R10a.22〜.24（別名・捕獲・record） | 待たない | 触れない |
| R10a.25・.26・.27・.27a・.27b・.28 | 待たない | 関数の範囲の経路だけ。.27m が同じ経路をメソッドと操作へ広げる |
| R10a.29・.29a・.30 | 待たない | 同上 |
| R10a.15m・.21m・.27m・.27n・.29m | **待つ** | 第5.3節 |
| R10a.31 | 待つ（最後） | 対応表に LMR の名前を含める |
| 群 D〜F のレビュー | 待たない | 新しい単位は、群 F の後にまとめて一つの群（群 G: メソッドと操作の範囲パラメータ）として本レビュー1回を受け、R10a の段末の独立レビューに含める |

LMR を R10a の群 D〜F と並行して進める。LMR は 14時間30分〜23時間、群 D〜F の残りは 12時間30分〜17時間15分（J-R10a-5 の案 A の 3 単位を含む）なので、両方の見込みの端の組み合わせでは、群 F を終えた後に処理系が最大で約10時間30分 LMR を待つ。待つ間は R10a.31 の関数の行と群 D〜F のレビューの処置を進める。LMR は Lean だけを触るので、R10a の単位と同じファイルを触らない。ただし、Lean の build と処理系の build を同じ機械で同時に走らせるとメモリが重なるので、置き場所は取りまとめが決める。

その間の処理系の振る舞い: 名前解決が E0473 で断り続けるので、メソッドと操作の範囲パラメータを誤って受理する経路はない。

**2026-11-10 の設計者の決定（R10a 段末レビュー RV-R10a-stage の所見 14 の処置）**: 群 G（R10a.15m・.21m・.27m・.27n・.29m）を R10a から外し、LMR の受け入れに依る別の段 **R10a-G** とする。R10a は群 A〜F で閉じ、R10b は R10a-G を待たずに始めてよい。R10a.31 の対応表の LMR の名前の行と、群 G の本レビュー1回は R10a-G で行う。上の表の「群 F の後にまとめて一つの群（群 G）として本レビュー1回を受け、R10a の段末の独立レビューに含める」は R10a-G の段末レビューに読み替える。公開の版でメソッドと操作にも範囲パラメータを書けるようにする方針（2026-11-09 の設計者の決定）は変えない。R10a-G を終えるまで、名前解決がメソッドと操作の範囲パラメータを断り続ける。

## 7. 未確定の点

| 記号 | 内容 | 扱いの案 |
|---|---|---|
| U-1 | `implement` の頭の範囲パラメータ（`implement[range R: path] Show[Scope.PathIn[R]]`）。決定の対象に含まれていない | 対象外のまま（E0473）。要るなら設計者が別に決める |
| U-2 | 範囲パラメータを持つ関数の本体で、型クラスの引数 τ が呼出し元の範囲の変数を含む呼び出し（第3.2節の末） | この変更と独立の既存の論点。今の処理系と Lean の扱いを LMR.07 の担当が確かめ、受理の差があれば docs/todo に登録する |
| U-3 | 利用者のエフェクトに範囲を持たせる形（第3.3節の代替案 C） | 今回は扱わない。要るなら docs/todo に登録する |
| U-4 | LMR の受け入れの前に `scripts/check-formal.sh` の全比較をやり直すか。L70 は全比較 F-REG の成功を受け入れの条件にした。LMR は核の構成子に欄を足すので、書き出しの形が変わる | 推す案: LMR の受け入れでは既定 build と公理の確認だけにし、全比較は R50 の F-CONN（Rust 側の書き出しを足した後）で一度行う。所要時間は確かめていない。**設計者に問う（Q4）** |
| U-5 | パイプの右辺に範囲パラメータを持つメソッドを置く形が、直接の呼び出しとして読まれるか値として読まれるか | R10a.27m の担当が処理系の今の扱いを確かめ、関数と同じにする |
| U-6 | 節の範囲の変数の番号の置き方（束縛として扱うか、外の変数の後の通し番号か。第4.1節） | LMR.01 の担当が両案を Lean で確かめて報告し、取りまとめが決める |
| U-7 | 第3.0節の Haskell・Scala・OCaml・Lean 4 の記述が未確認 | 設計者に諮る前に取りまとめが URL の該当節で確かめる |
| U-8 | 型クラスのメソッドの既定の本体が Benitoite にあるか（あれば、既定の本体も全ての具体化で型付ける） | 確かめていない。R10a.21m の担当が確かめる |
| U-9 | タスクが引き継いだハンドラの節（末尾で再開する節に限る。用語集）に範囲パラメータを持つ操作が来る形 | 変える点はない見込みだが確かめていない。R10a.27n の担当が確かめる |

### 設計者に問う点のまとめ

- **Q1**（第3.3節）: 範囲パラメータを持つ操作のハンドラの節を、全ての具体化について型付ける（案 A、推す）か、Top に広げる（案 B。範囲の変数を結果型と入れ子の位置に置けず、書ける形を狭める）か。
- **Q2**（第3.1節）: `implement` のメソッドに、宣言と同じ個数・種類・順の範囲パラメータを求める（推す）。実用への影響: 実装ごとに範囲を固定する書き方はできない（呼出し側が選ぶ範囲の外を読む実装を許さないため）。
- **Q3**（第3.4節）: 範囲パラメータを持つメソッドと操作を値として使う形を、関数と同じく許す（推す）か、断る（高階関数へ渡せない）か。
- **Q4**（U-4）: LMR の受け入れで `check-formal.sh` の全比較をやり直すか、R50 の F-CONN へ回すか。

## 8. 段 R10a-G の結果（2026-11-14）

| 単位・処置 | 内容 | 実装の外側の時間 | 記録 |
|---|---|---:|---|
| R10a.15m | メソッドと操作の範囲パラメータの名前解決 | 598 秒 | `r10a/r10a.15m/results.md` |
| R10a.21m | メソッドと操作の範囲の表と実装の照合 | 818 秒 | `r10a/r10a.21m/results.md` |
| R10a.21n | 範囲変数の種類と範囲の位置の照合（取りまとめが足した単位） | 1,170 秒 | `r10a/r10a.21n/results.md` |
| R10a.27m | メソッドと操作の呼び出しの範囲の具体化 | 1,448 秒 | `r10a/r10a.27m/results.md` |
| R10a.27n | ハンドラの節の剛な範囲の変数（処置を含む） | 2,076＋2,269 秒 | `r10a/r10a.27n/results.md` |
| R10a.29m | IR のメソッドの呼び出し・操作の値・節の範囲 | 2,024 秒 | `r10a/r10a.29m/results.md` |
| 段末の処置その1〜その4 | RV-R10a.G、RV-R10a.G-chatgpt、二回の確認の所見 | 2,247＋2,295＋2,058＋1,703 秒 | `r10a/r10a-g-fix/`〜`r10a-g-fix4/` |

- 進め方: 途中の単位の後は型検査が範囲パラメータを持つメソッドと操作を検査し終えていない中間の状態になるので、5 単位と処置を統合の枝 `m014/r10a-g` に積み、段末のレビューと処置を終えてから san_benito へ取り込んだ（設計者の不在中の委任により取りまとめが決めた）。
- レビュー: 単位 R10a.27n の早い独立レビュー [RV-R10a.27n](../reviews/RV-R10a.27n.md)（不可。重 F-1 節の剛な範囲の変数の漏れ、中 F-2 は LMR 段18 で Lean の開いた表層に被覆を足して閉じた）。段末は設計者の決定により Opus [RV-R10a.G](../reviews/RV-R10a.G.md)（条件付き可）と ChatGPT Pro [RV-R10a.G-chatgpt](../reviews/RV-R10a.G-chatgpt.md)（不可。重 1: 効果の推論変数を経た漏れ、重〔IR〕2〜4、中 5。最初の依頼文はサイバーセキュリティの疑いで表示されず、設計者の指示で中立な言葉の依頼文で再依頼した）。処置の確認 [RV-R10a.G-chatgpt-confirm](../reviews/RV-R10a.G-chatgpt-confirm.md)（処置が要る: 重 N-1 名前付きの原子の漏れ、重 N-2）と [RV-R10a.G-fix3-confirm](../reviews/RV-R10a.G-fix3-confirm.md)（処置が要る: 中 P-1 正しい形を断る。逃げ道は約 20 の経路で見つからなかった）。処置その4 は確認者が写しで試した修正案のとおりで、取りまとめが受理と逃げ出しの退行テスト・新旧の `.bnt` 2,243 件の比較（違い 0）・検査で確かめて閉じた。
- 取り込みの検査: san_benito（`b3f61f641`。R20 を閉じた後）に統合の枝を取り込んだ版で `scripts/check.sh --level work --base b3f61f641856f35d7611ee0a8dbb6dc34e9c41c0 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally,release_stack,tests_related --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify`。`selected checks passed`、外側の時間 614 秒。lib 1746 件成功・32 件 ignored、統合テスト 7 本は全て成功、release_stack 10 件成功。
- 取りまとめの主な判断（設計者の不在中の委任により推す案で決めた）: R10a.21n を足した（範囲変数の種類と位置の照合。種類の合わない形を受理していた）。第3.1節の「宣言の範囲変数の原子は Top の同名の原子に含まれる」の括弧は Lean の `Atom.Covers` と合わない誤りで、実装（覆わない）を正とする。節の剛な範囲の変数を外へ逃がす形は Top に丸めて受理せず断る（関数型の効果の変性を Lean と照らす必要が出るため）。
- 段末に回した点（D10・R10b・R30・R50・R60 で扱う）:
  - 括弧で囲んだ呼び出しの頭は、段末の処置で直接の頭として扱うようになった。範囲パラメータを持つ利用者の関数を値として使う形と名前だけのパイプは、処理系の不具合の報告（終了状態 3）のままで、R10b・R30 の担当（RV-R10a.G-fix3-confirm の I-1。R10b の後に、この経路でも節の範囲の変数が外へ出ないかを確かめる）。
  - メソッドの宣言の範囲の添字の検査（`check_range_signatures`）は `traits::collect` の前に走るので、メソッドの署名に掛かっていない（R10a.27m の第7節 7）。名前解決が番号を宣言の順に振るので範囲の外の添字は作られないが、防御の検査の順を見直す。
  - 設計書の改訂（D10）: R10a.15m・.21m・.21n・.27m・.27n・.29m の各 results.md の第8節の一覧。第3.1節の括弧の誤り、第5.1節の E0510 の見落とし、E0520 の説明への範囲変数の種類の食い違いの書き足し、E0514 の表示で節の変数が `rvar 0` と出る点（R60 の候補）、宣言の範囲変数の効果を Top で覆えない形（E0519）は Lean より狭い点。
  - LMR 段18 の残る差（RV-LMR-s18 の軽 F-1）: 節の本体の中の他の比較では、Lean の開いた表層は節の変数を Top で覆わないが、処理系の `RangeIndex::covers` は全ての被覆の比較で覆う（核とは一致）。R10a.31 の対応表と R50 の F-CONN・F-REG、D10 の 07-04 の節に記録する。
