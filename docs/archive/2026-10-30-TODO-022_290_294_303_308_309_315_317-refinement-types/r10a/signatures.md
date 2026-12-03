# R10a の完全署名（下書き、再開1。群 A の実装に合わせて取りまとめが改めた）

2026-11-09。[detail.md](detail.md) 第3節を、大きさのためにこのファイルへ分けた。基準は `75bae762c2af183357b9fb5da6429120068c0338`。再開1で [RV-R10a-plan](../reviews/RV-R10a-plan.md) の所見（重1・中1〜中8・軽5）を反映した。Rust の型と関数は、ここに書いた欄・構成子・引数のまま実装する。変える必要が生じたら、実装を進めずに取りまとめへ報告する（共通依頼文「実装の条件」）。非公開の補助の関数と型は自由に足してよい。

各項の「確度」は、**確かめた**（Lean か処理系のソースを読んで形を照らした。下書きの間のビルドは `<tmp>` の小さなクレートだけ）と、**未確定**（第11節の単位で確かめる。合わなければ取りまとめが改める）の二つで示す。件数は `src/` の中の `grep` の出現であり、直す箇所の上限の目安である（コマンドは [results.md](results.md) の再開1の節）。単位の番号は detail.md 第4節の再開1の番号である。

## 0. 守る既存の不変条件の棚卸し（中2・中3・中8）

| 既存の不変条件 | 出どころ | R10a の扱い |
|---|---|---|
| 型検査の出力の表に書く型は型変数を含まない | `typeck/mod.rs` の `TypeckOutput` の文書コメント（02-05「出力」） | 保つ。義務は推論の中の型（`RefineObligation`、`ITy`）と出力の型（`RefineOutcome`、確定した `Ty`）を分け、R10a.28 で確定（zonk）してから出力へ写す（第5節） |
| 制約の理由 `Reason` は型を持たない | `typeck/infer.rs` の `Reason`（`span`・`kind`・`related`・`priority`・`int_literal`）と `ReasonKind` の各構成子（`u32`・`String`・`BindingId`・`OpName` だけを持つ） | そのまま出力へ写せる（確かめた） |
| 範囲の変数は標準署名の内部だけで使う。確定したプログラムの添字に範囲変数は置かない。具体化の後は `vars_in(0)` を検査する | `types/builtin.rs` の `RangeIndex` の文書コメントと `vars_in` の注記、`types/mod.rs` の `Ty::indices_valid(range_count)` の注記「範囲変数を許すのは標準署名の宣言した個数の内側だけ」、02-05「型とエフェクトの表現」 | **変える必要がある**（R5・S8 で利用者の範囲パラメータを受けるため）。範囲パラメータを宣言した利用者の関数の本体の型は範囲変数を含む。変え方は分岐する判断 J-R10a-5（detail.md 第7節）。推す案は第4節 |
| 標準署名の範囲の個数・種類・対象の位置は `RangeSignature` に置き、呼び出しごとの具体化の結果は `TypeckOutput.call_ranges` に置く | `types/signature.rs` の `RangeSignature`（`kinds`・`admission`・`shape`）、`TypeckOutput.range_signatures`・`call_ranges` | 利用者の範囲パラメータも同じ表へ載せる（第4節、推す案） |
| `Ty` は `PartialEq, Eq, Hash, PartialOrd, Ord` を導出し、構造の等号を表の鍵・集合・`==` に使う | `types/mod.rs` の `Ty` | 構造の等号が D07 の等号と一致するように、篩型は正規化する構築の関数 `Ty::refined` だけで作る（第2節）。`==` の箇所の棚卸しは要らなくなる |

## 1. 篩の述語と項: 新しいモジュール `crates/benitoite/src/types/refine.rs`

`crate::types` の子のモジュールとし、`crate::base` と `crate::types`（`scope` を含む）だけを使う（[u07.md](u07.md) 第3節）。全ての型は `Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord` を導出する（`BinderName` は手で書く）。単体テストは同じファイルの `#[cfg(test)] mod tests` に置く（完全名 `types::refine::tests::<名前>`）。

| Rust の型 | 構成子・欄 | Lean の対応 | 確度 |
|---|---|---|---|
| `pub enum Sort` | `Integer, Character, Float64, Float32, Decimal, Boolean, Unit, String, List, Bytes, Map, Set, Data, Target(scope::Kind)` | `«Sort»`（`Refinement/ScopeSyntax.lean`） | 確かめた |
| `pub enum Measure` | `StringBytes, StringCharacters, ListLength, BytesLength, MapSize, SetSize, CharacterCode` | `Measure` | 確かめた |
| `pub struct FieldRef` | `pub owner: BindingId`, `pub constructor: BindingId`, `pub position: u32`, `pub result: Sort` | `FieldRef` | 確かめた |
| `pub enum Comparison` | `Eq, Ne, Lt, Le, Gt, Ge` | `Comparison` | 確かめた |
| `pub enum FloatWidth` | `Binary32, Binary64` | `FloatWidth` | 確かめた |
| `pub enum FloatClass` | `Finite, Nan, PositiveInfinity, NegativeInfinity, PositiveZero, NegativeZero` | `FloatClass` | 確かめた |
| `pub enum TermVar` | `Bound(u32)`（型の中の値の束縛の de Bruijn 番号。第2節の番号の付け方）, `Local(BindingId)`（本体の中の局所の束縛）, `ArgSlot { call: NodeId, index: u32 }`（呼び出しの評価済みの i 番目の引数） | `Term.var (index : Nat)`。`Local`・`ArgSlot` は推論の中と出力だけの形で、交換の書き出し（R50）が Γ の順の番号へ写す | 未確定（第11節の 1） |
| `pub enum Term` | `Var(TermVar)`, `Integer(i128)`, `Character(char)`, `Float64(u64)`, `Float32(u32)`, `Decimal { coefficient: i128, scale: u32 }`, `Boolean(bool)`, `Unit`, `String(std::sync::Arc<str>)`, `ListValue(Vec<Option<Term>>)`, `BytesValue(std::sync::Arc<[u8]>)`, `MapValue { keys: Vec<Option<Term>>, values: Vec<Option<Term>> }`, `SetValue(Vec<Option<Term>>)`, `DataValue { constructor: BindingId, fields: Vec<Option<Term>> }`, `TargetValue(scope::Target)`, `Field(FieldRef, Box<Term>)`, `Measure(Measure, Box<Term>)`, `Add(Box<Term>, Box<Term>)`, `Neg(Box<Term>)`, `Scale(i128, Box<Term>)` | `Term`（`Refinement/TermSyntax.lean`） | `TargetValue` 以外は確かめた。`TargetValue` は Lean の欄 `bases : Option PathEnv` を持たず、R30 が σ の表現と同時に見直す（第11節の 2） |
| `pub enum Pred` | `True`, `False`, `Eq(Term, Term)`, `Le(Term, Term)`, `Lt(Term, Term)`, `Compare { sort: Sort, op: Comparison, left: Term, right: Term }`, `FloatClass { width: FloatWidth, class: FloatClass, value: Term }`, `DecimalRepresented(Term)`, `CharactersIn { text: Term, lo: char, hi: char }`, `Member { kind: scope::Kind, value: Term, range: scope::Range }`, `ConstructorIs { value: Term, constructor: BindingId }`, `And(Box<Pred>, Box<Pred>)`, `Or(Box<Pred>, Box<Pred>)`, `Not(Box<Pred>)` | `Pred`（同） | `Member` 以外は確かめた。`Member` の範囲は、Lean が `RangeExpr`（`absolute`・`based`・`secrets`）、R10a は閉じた絶対形の `scope::Range` だけを持つ（J70-10 で相対形を断るので R10a では足りる）。R30 で基準付きの範囲が要れば欄を見直す（第11節の 3） |
| `pub struct BinderName(pub String)` | 表示だけに使う束縛名。`PartialEq` は常に真、`Hash` は何も足さず、`Ord` は常に `Equal` を手で実装する | Lean は束縛名を持たない（`Ty.refined (a : Ty) (p : Pred)`） | 確かめた（`<tmp>` の小さなクレートで clippy と test。[results.md](results.md) 第1節 #5・#6） |

整数の定数を `i128` で持つのは、UnsignedInteger64 の上端と Integer64 の下端を一つの型で表すためである（区間解析の `typeck/interval/domain.rs` の `Interval` と同じ幅）。

公開の射影（R11）は、Lean の `Projection.route : List FieldRef` に当たる欄の経路を `Term::Field` の入れ子で表す（`Field(r2, Box::new(Field(r1, x)))`）。これは measure の入れ子（DET-L31 が断るもの）ではない（軽5）。

関数（すべて `pub`。括弧は Lean の対応）:

```rust
impl Term {
    /// 値の変数の番号を、cutoff 以上のものだけ k 増やす（Ty.shiftV の項の場合）。
    pub fn shift(&self, k: u32, cutoff: u32) -> Option<Term>;
    /// 束縛の番号を像へ置き換える（termBind）。images の範囲の番号は像へ、明示の None の番号は最上位と `Field`・`Measure`・`Add` などの子の位置では整数の 0 へ（termBind の getD）、範囲の外の番号 i は Bound(i - images.len() + shift_rest) へ置き換える。列・対応・集合・データの値の位置の中では、像の無い変数は位置を `None` にする（slotBind）。
    pub fn bind(&self, env: &ValueEnv) -> Term;
    /// 項の sort。sort を持たなければ None（Term.HasSort）。
    pub fn sort(&self, ctx: &dyn SortCtx) -> Option<Sort>;
}
impl Pred {
    pub fn shift(&self, k: u32, cutoff: u32) -> Option<Pred>;   // liftRef・Ty.shiftV
    pub fn bind(&self, env: &ValueEnv) -> Pred;                  // predBind
    /// True を消す連言（Pred.and の正規形）。
    pub fn and(left: Pred, right: Pred) -> Pred;
    /// sort の検査（Pred.Sorted）。誤りは最初の一つを返す。
    pub fn check_sorts(&self, ctx: &dyn SortCtx) -> Result<(), SortError>;
}
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct ValueEnv { pub images: Vec<Option<Term>>, pub shift_rest: u32 }
pub trait SortCtx { fn bound(&self, index: u32) -> Option<Sort>; fn local(&self, id: BindingId) -> Option<Sort>; }
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SortError { Mismatch { expected: Sort, found: Sort }, NoSort, UnboundVar(TermVar), ComparisonNotAllowed { sort: Sort, op: Comparison } }
```

`shift` が `Option` を返すのは、負の方向の移動で番号が 0 未満になる場合を処理系の不具合として呼び出し側へ返すためである（AGENTS.md「失敗を panic で表さない」）。`Pred` の `And`・`Or` の同じ演算子の連なりは、長さで積み重なる形なので、`shift`・`bind`・`check_sorts` はこの連なりをループで下りる（AGENTS.md「再帰の深さ」。軽4）。他の構成子は再帰でよい。確度: 署名は確かめた（Lean の `Ty.shiftV`・`termBind`・`predBind`・`SubstEnv.valuesOnly` の引数と照らした）。

## 2. 確定した型 `Ty` の変更（`crates/benitoite/src/types/mod.rs`）

```rust
pub enum Ty {
    Con(TyCon, Vec<Ty>, builtin::RangeIndex),
    Fn(Box<FnTy>),
    Param(u32),
    App(u32, Vec<Ty>),
    Rigid { clause: NodeId, index: u32 },
    /// 篩型 `T{x | p}`。必ず Ty::refined で作る（正規形の不変条件）。
    Refined(Box<RefinedTy>),
}
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct RefinedTy { base: Ty, binder: refine::BinderName, pred: refine::Pred }
impl RefinedTy {
    pub fn base(&self) -> &Ty;
    pub fn binder(&self) -> &refine::BinderName;
    pub fn pred(&self) -> &refine::Pred;
}
impl Ty {
    /// 正規化して篩型を作る唯一の入口（D07）。pred が True なら base を返す。
    /// base が篩型なら一つの篩へ平坦化する（内側の述語を先、外側を後の And。Lean の refineNorm）。
    pub fn refined(base: Ty, binder: refine::BinderName, pred: refine::Pred) -> Ty;
}
```

`RefinedTy` の欄を非公開にし、外から構造体の式で作れないようにする（中8）。これで `Ty` の導出の等号・`Hash`・`Ord` が D07 の等号（正規化の後の構造の一致、束縛名を無視）と一致し、既存の `==`・表の鍵・集合の箇所を棚卸しせずに済む。完了条件は `grep -rn 'RefinedTy {' crates/benitoite/src` が型の定義・`impl RefinedTy`・`Ty::refined` の本体の 3 行だけであること（R10a.04。群 A の取りまとめが 2 行から改めた）。欄を書き換える関数は置かない。持ち主ごと取り出す非公開の `into_parts` だけを置き、作り直しは `Ty::refined` を通す。

| 項目 | 内容 | Lean | 確度 |
|---|---|---|---|
| `Ty::Refined` を足す | 篩を型の子のどこにでも置ける。`Ty::Con` の欄に足す案は構築 310 箇所・54 ファイルを直すので退けた | `Ty.refined` | 確かめた |
| 依存する関数型 | 新しい構成子を足さず、`FnTy` の `params`・`ret`・`effects` の中の `TermVar::Bound` が前の引数を指す形で表す。前の引数を指さない `FnTy` が Lean の `.fn`、指す `FnTy` が `.dependentFn` に当たる | `Ty.norm` が `.dependentFn t` を `Ty.foldFn` で畳み、依存の無い `Tel` を `.fn` にする（`Normalize.lean`・`FunctionNormalForm.lean`）。F3 の規則 `Ty.LeQ.dependentFn` は `convert` を通じて `.fn` にも使える（`Le.lean`） | 確かめた |

### 2.1 番号の付け方（中6）

`TermVar::Bound(i)` は、その項が置かれた位置から外へ数えた値の束縛の深さの de Bruijn 番号である（Lean の `Tel.param (name) (argument) (rest)`。`rest` の中で番号 0 がこの引数。`Surface/Syntax.lean` の `FunDecl` の注記「最後の引数が番号 0」）。値の束縛は、関数型の引数（前から順に一つずつ）と、篩の束縛（`{x | …}` を一つ越えるごとに一つ）の二種類である。

- 引数 i の型の中で、篩の外の位置では、番号 0 が引数 i−1、番号 1 が引数 i−2、… である。
- 篩 `{x | p}` の中では、番号 0 が `x`、外の番号は全て 1 ずれる。入れ子の篩の中では、入れ子の深さだけずれる。
- 結果型と `uses` の中では、篩の外で番号 0 が最後の引数である。

例: `function f(xs: List[Integer], n: Integer{k | k <= List.length(xs)}, p: Bounded(n), q: List[Integer{y | y <= n}]) -> List[Integer]{ys | List.length(ys) = n}`、ただし `type Bounded(m: Integer) = Integer{i | 0 <= i and i < m}`。

| 位置 | 項 | 番号 |
|---|---|---|
| `n` の型の篩の中の `xs` | `Var(Bound(1))`（0 は `k`） | 篩の中 |
| `p` の型 `Bounded(n)` の値引数 `n`（篩の外） | `Var(Bound(0))`（0 は直前の引数 `n`、1 は `xs`） | 篩の外 |
| 別名の展開の後の `p` の型 `Integer{i \| 0 <= i and i < n}` の `n` | 別名の本体の `m`（篩の中の番号 1）へ `Bound(0)` を篩の束縛一つ分ずらした `Bound(1)` を置く | 篩の中 |
| `q` の型の入れ子の篩の中の `n` | `Var(Bound(2))`（0 は `y`、1 は `p`、2 は `n`） | 入れ子の篩の中 |
| 結果型の篩の中の `n` | `Var(Bound(3))`（0 は `ys`、1 は `q`、2 は `p`、3 は `n`） | 結果型の篩の中 |

確度: 確かめた（Lean の注記と `bindParams` を読んだ）。単体テストは R10a.20 の三つ（`typeck::tests::refinement::dependent_parameter_index_outside_refinement`・`dependent_parameter_index_inside_nested_refinement`・`result_type_index_counts_all_parameters`）で、上の表の行を確かめる。

### 2.2 足す関数（`impl Ty`）

`Ty` を作り直す全ての関数（型パラメータの置換・`bind_values`・確定）は `Ty::refined` を通る。置換で基が篩型になった場合も平坦化する（テスト `substitution_flattens_nested_refinements`）。値の引数の番号は辞書の引数を含まない（Lean の `FunDecl.tel` は辞書の引数を先に束縛する。R50 の書き出しで辞書の数だけずらす。第11節の 1。新情1）。

```rust
/// D07 の正規形を子へ再帰して作り直す（Ty.norm）。Ty::refined で作った型は既に正規形である。
pub fn norm(&self) -> Ty;
/// 一番外側の篩を除いた基の型（fieldBase）。
pub fn base(&self) -> &Ty;
/// 値の変数の移動と置換（Ty.shiftV・Ty.bind valuesOnly）。
pub fn shift_values(&self, k: u32, cutoff: u32) -> Option<Ty>;
pub fn bind_values(&self, env: &refine::ValueEnv) -> Ty;
/// 型に篩か依存が一つでもあるか。
pub fn has_refinement(&self) -> bool;
impl FnTy { pub fn is_dependent(&self) -> bool; }
```

`Ty` の全ての場合を `match` で扱う箇所は、`ITy` を除いた `Ty::Rigid {`（`grep -rnE '(^|[^I])Ty::Rigid \{'`）で数えて 61 箇所・23 ファイル（`typeck` 9、`ir` 7、`types` 2、`external` 2、`builtins`・`bytecode`・`runtime` 各 1）である（中1）。各箇所の腕の振り分け（「基の型へ委ねる」「処理系の不具合」「篩を保って写す」）は R10a.03 の表で決める（未確定。第11節の 12）。`ITy` の箇所は第5節。

## 3. 型の表示・鍵

| 関数 | 変更 | 確度 |
|---|---|---|
| `types::TyNames`（`types/mod.rs`）の表示 | `Integer{p \| 1 <= p}` の形。述語は内部の形（`List.length(xs)`・`and`・`or`・`not`）だけを作り、診断の文言は R60 | 未確定（R10a.04 で表示の関数の場所を確かめる。第11節の 12 に含める） |
| 等値・鍵の制約（`Constraint::Equality`・`Key`） | 篩型は基の型の等値・鍵に従う | 確かめた（01-06 の組み込みの制約は値の集合の性質であり、部分集合でも成り立つ） |

## 4. 範囲パラメータの置き場所（中3）

（再開2）J-R10a-5 は開いた範囲の表現の段の選択に書き直した（detail.md 第7節）。案 A を選ぶと、本節に加えて `call_ranges: NodeMap<Vec<RangeIndex>>`（開いた列）、`ValKind::Builtin.ranges` と関数の参照の範囲引数の開いた列、全ての具体化の許容の検査を R10a で作る。下の「具体化の後の `vars_in(0)` を保つ」は、実行の段（R30）へ渡す時点の条件に読み替える。

範囲の種類の表の置き場所: `Scheme` を変えず、利用者の関数の範囲パラメータを既存の `TypeckOutput.range_signatures: BindingMap<RangeSignature>` に載せる。`RangeSignature { kinds, admission: RangeAdmission::Any, shape: IoShape::Untargeted }` とし、種類の表を一つに保つ。呼び出しごとの具体化は既存の `call_ranges` と `typeck/scoped_calls.rs` の経路を使い、具体化の後の `vars_in(0)` の検査を保つ。変えるのは「範囲の変数を置いてよい場所」の不変条件だけで、次の三つの文書コメントと 02-05「型とエフェクトの表現」の該当の記述を、「範囲変数は、標準署名と、範囲パラメータを宣言した利用者の関数・型の別名の内側に置く。呼び出しの具体化の後には置かない」に改める（設計書は D10 で反映し、R10a ではコメントだけ）。

- `types/builtin.rs` の `RangeIndex` の文書コメントと `vars_in` の注記
- `types/mod.rs` の `Ty` の文書コメントと `Ty::indices_valid` の注記（範囲パラメータを宣言した関数の本体の型を、宣言した個数で検査する呼び出しを足す）
- `types/signature.rs` の冒頭（「利用者の型／行パラメータとは別に扱う」に範囲パラメータの例外を足す）

影響: 構築の箇所は `range_signatures` の読み書きの 10 ファイル（`ir/decision.rs`・`ir/check.rs`・`ir/core_ir.rs`・`ir/desugar/decls.rs`・`typeck/scoped_calls.rs`・`typeck/mod.rs`・`typeck/decls.rs`・`typeck/scoped_calls_tests.rs`・`typeck/effects/handle.rs`・`typeck/context.rs`）のうち、利用者の関数を表へ入れる `typeck/decls.rs` と、表を読んで具体化する `typeck/scoped_calls.rs`。`Scheme {` の 21 箇所は直さない。範囲パラメータの名前（表示用）は `RangeSignature` に欄を足さず、名前解決の束縛の名前から引く。確度: 未確定（第11節の 5。R10a.07 と R10a.21・.27 で確かめる）。

`@proofSteps(n)` の値は `TypeckOutput` の `pub proof_steps: BindingMap<ProofSteps>` に置く（`#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub struct ProofSteps { pub value: u64, pub span: Span }`）。理由: steps は型付けの意味を変えない（candidates S10）。確度: 未確定（第11節の 6。R20 の入力の形と照らす。L70 の `FunDecl.proofSteps : Option Nat` と同じ情報）。

## 5. 推論の型と制約、出力の型（`typeck/infer.rs`・`typeck/mod.rs`）

推論の中（型変数を含みうる）:

```rust
pub enum ITy { /* 既存の 7 構成子 */ Refined(Box<IRefinedTy>) }
#[derive(Clone, PartialEq, Debug)]
pub struct IRefinedTy { pub base: ITy, pub binder: refine::BinderName, pub pred: refine::Pred }

pub enum Constraint { /* 既存の 10 構成子 */ Refine(Box<RefineObligation>) }
#[derive(Clone, PartialEq, Debug)]
pub struct RefineObligation { pub ctx: ValueCtxId, pub from: ITy, pub to: ITy, pub reason: Reason }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ValueCtxId(pub u32);
#[derive(Clone, PartialEq, Debug)]
pub struct ValueCtx { pub parent: Option<ValueCtxId>, pub entry: ValueCtxEntry }
#[derive(Clone, PartialEq, Debug)]
pub enum ValueCtxEntry {
    Binding { binding: BindingId, ty: ITy },
    Arg { call: NodeId, index: u32, ty: ITy },
    /// R10a は作らず、R10b が作る（D16）。
    Fact(refine::Pred),
}
```

R10a は、関数の本体の始めに根の節 `Fact(Pred::True)` を一つだけ積み、全ての義務の文脈をこの根から始める（群 E の処置で決めた。取りまとめ、2026-11-10）。真の事実からは何も示せないので、義務の判定を広げない。`ctx` を任意にせずに「束縛の無い文脈」を表すためであり、R10b が事実の節を作るときに見直す。

出力（確定した `Ty` だけ。中2）:

```rust
#[derive(Clone, PartialEq, Debug)]
pub struct RefineOutcome {
    pub def: BindingId,
    /// 確定した値の型と求める型。
    pub from: Ty,
    pub to: Ty,
    pub reason: Reason,
    /// 義務の位置から祖先へ辿った文脈の節（内側が先）。
    pub ctx: Vec<OutCtxEntry>,
}
#[derive(Clone, PartialEq, Debug)]
pub enum OutCtxEntry {
    Binding { binding: BindingId, ty: Ty },
    Arg { call: NodeId, index: u32, ty: Ty },
    Fact(refine::Pred),
}
// TypeckOutput に足す欄
pub refine_obligations: Vec<RefineOutcome>,
pub proof_steps: BindingMap<ProofSteps>,
pub testers: BindingMap<TesterInfo>,
pub record_refinements: BindingMap<refine::Pred>,
```

| 項目 | 内容 | Lean | 確度 |
|---|---|---|---|
| Equal の篩型 | 基の型を単一化し、述語は正規化の後の構造の一致を求める（D07・DET-L19） | `Ty.LeQ.convert` | 確かめた |
| Flow の篩型 | 基の型は既存の規則に従い、`from` か `to` が篩を持つときに同じ `Reason` の `Refine` を一つ足す。`to` に篩が無ければ足さない | `Ty.LeQ.forget`・`introduce`・`refine` | 確かめた |
| 未解決の Flow を Equal へ戻す二箇所 | `typeck/solve.rs` の `Solver::solve` の中の、保留したハンドラがあるときに残りの Flow を使い切る箇所（「節の結果との接続を加える前に…」のコメントの直後）と、ループの末に残りの Flow を Equal にする箇所。R10a は変えない。Flow に添えた `Refine` はそのまま残り、Equal に戻った後も判定の対象になる | — | 確かめた（箇所を読んだ。軽6） |
| 依存する引数 | 呼び出しの引数 i の期待型は、`params[i]` の前の引数の番号を `TermVar::ArgSlot { call, index }` で置き換えた型 | `bindParams`・名前付き引数の同時代入（R10b） | 未確定（第11節の 7） |
| 出力への写し | R10a.28 で、各 `RefineObligation` の `from`・`to`・文脈の型を確定し、型変数が残れば処理系の不具合とする。`Reason` は型を持たないのでそのまま写す | — | 確かめた（`Reason` の欄） |
| `Refine` の扱い（R10a の間） | J-R10a-1 の答えに従う | — | 未確定（第11節の 8） |

`ITy` の全ての場合を扱う箇所は `ITy::Rigid` の出現で 49 箇所・10 ファイル（中1）。`Constraint` を全て扱う `match` の箇所は R10a.03 で数える。

## 6. AST と構文（`crates/benitoite/src/syntax/ast.rs`）

| 変更 | 完全な形 | 影響 | 確度 |
|---|---|---|---|
| 篩の型式 | `TypeExpr::Refined(RefinedType)`、`pub struct RefinedType { pub id: NodeId, pub span: Span, pub base: Box<TypeExpr>, pub binder: Name, pub pred: Box<Expr> }` | `TypeExpr::` の全ての場合を扱う箇所（`TypeExpr::Paren` の 12 箇所が目安） | 確かめた |
| 値引数の適用 | `NamedType` に `pub value_args: Option<Vec<Arg>>` を足す（`Placeholder` は構文で拒否） | `NamedType {` 2 箇所 | 確かめた |
| 値引数の宣言 | `AliasDecl` に `pub value_params: Vec<Param>` を足す | `AliasDecl {` 2 箇所 | 確かめた |
| 範囲パラメータ | `TypeParamKind::Range(scope::Kind)` を足す | `TypeParamKind::` 25 箇所・10 ファイル | 確かめた |
| `@proofSteps(n)` | `Attribute` に `pub integer: Option<IntArg>`、`pub struct IntArg { pub span: Span, pub digits: String }` | `Attribute {` 2 箇所 | 確かめた |
| record の欄の依存 | AST は変えない | — | 確かめた |

構文解析の場所: 篩は `syntax/parser/types.rs`（`parse_named`・`parse_paren`・`parse_fn` の後）、型パラメータは同ファイルの `push_type_param`、属性は `syntax/parser/items.rs` の `parse_attributes`、範囲の角括弧の字句は `syntax/parser/scope.rs`（R10a.11 で範囲の要素に大文字の名前を受けるかを確かめる）。

## 7. 名前解決（`crates/benitoite/src/resolve/`）

| 変更 | 内容 | 確度 |
|---|---|---|
| 型の中の値の名前 | 束縛名・前の引数（DET-L06）・全引数（結果型と `uses`）・別名の値引数・前の欄（record）・定数・関数の順で解く。新しい束縛の種類 `BindingKind::RefinementBinder` | 未確定（第11節の 9。R10a.13） |
| R1 束縛名と引数名の同名 | 拒否する | 確かめた |
| 範囲パラメータ | 範囲の名前空間に置く（D17）。`Scope.PathIn[R]`・`File.Read[R]` の R を範囲の変数へ解く | 確かめた（S9）。字句の受け方は R10a.11 |
| 生成判定関数（R9(a)） | 構成子ごとに `isC` の束縛（`BindingKind::Tester { constructor }`）。同名の関数・取り出しの関数は誤り。引く順は通常の定義・取り出しの関数・判定の関数 | 確かめた（`Surface/Basic.lean` の `testerDecl`・`Program.lookupFun`） |

`TesterInfo`: `#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub struct TesterInfo { pub data: BindingId, pub constructor: BindingId }`。スキームの結果型は Lean の `testerPred`（番号 0 が結果、1 が引数）。本体はソースを持たず、IR の上の構成子の判定として作る（未確定。第11節の 10。R10a.29）。J70-9 の `if` の枝の事実は R10b。

## 8. 別名の展開と record の全体の篩（`typeck/decls.rs`）

| 変更 | 内容 | Lean | 確度 |
|---|---|---|---|
| 別名の展開（重1） | `named` の `BindingKind::Alias` の枝で、Lean の `AliasDecl.expandOpen` の順に、型引数の置換、範囲の写像（`aliasRangeEnv`。別名の範囲変数 i を実引数 i へ同時に置き換える）、値引数の置換（`Ty::bind_values`）を行う | `AliasDecl.expandOpen`（`Surface/RangeAliases.lean`）: `(a.body.subst ts []).mapRanges (aliasRangeEnv xs)` の後に値の置換。健全性は `AliasDecl.expandOpen_annotation` | 確かめた |
| 別名の範囲の実引数（重1） | 閉じた範囲（整形式・正規形・種類が合う）か、呼出し元が宣言した同じ種類の範囲パラメータ。数は宣言と同じ | `RangeArgument`・`RangeArguments`（同）。例 `pathAlias_expandOpen_annotation` と `pathAlias.expandOpen [] [] [.rvar 0] = .scoped "Scope.PathIn" .path (.rvar 0)` | 確かめた |
| 型引数の捕獲（義務 #2） | J-R10a-3 の答えに従う | `AliasDecl.expandOpen_annotation` の前提の値の像の条件 | 未確定（J-R10a-3） |
| 別名の本体のキャッシュ | 今の `alias_types` と同じく、本体（型引数・範囲・値引数を番号で持つ形）を一度作り、適用ごとに置換する | — | 確かめた（`cache_alias`） |
| record の全体の篩 | 欄の型の篩を全て除いた基の型を `CtorDef.fields` に、欄の篩を全体の値の欄の観測へ移した述語を `record_refinements` に置く | `RecordDecl.refinement`・`conDecl`・`fieldEnv`・`fieldBase`・`fieldPreds`（`Surface/Basic.lean`） | 確かめた |

## 9. 中間表現（`crates/benitoite/src/ir/`）

コア IR は `types::Ty` をそのまま持つ。R10a は新しい IR の構成子を足さない。

| 項目 | 内容 | 確度 |
|---|---|---|
| 脱糖 | 型を写すだけの箇所は変えない。`Ty` の全ての場合を扱う `ir` の 7 ファイルに腕を足す（R10a.04） | 確かめた |
| 独立のコア検査（`ir/check.rs`） | 型の等号は `Ty` の構造の等号のままでよい（第2節の不変条件で D07 と一致する）。篩の含意は検査せず R10b | 確かめた（第2節） |
| 交換の書き出し（`desugar_export`・`coverage_export` の読む書き出し） | `Ty::Refined` と依存する `FnTy` の腕で、処理系の不具合（交換の版の外）を返す。黙って篩を落とさない。新しい版の書き出しは R50 | 確かめた |
| 生成判定関数の IR | 第7節 | 未確定 |

## 10. 件数の集計

| 区分 | 新規 | 変更 |
|---|---:|---:|
| 型（enum・struct） | 24（`Sort`・`Measure`・`FieldRef`・`Comparison`・`FloatWidth`・`FloatClass`・`TermVar`・`Term`・`Pred`・`BinderName`・`ValueEnv`・`SortError`・`RefinedTy`・`ProofSteps`・`IRefinedTy`・`RefineObligation`・`ValueCtxId`・`ValueCtx`・`ValueCtxEntry`・`RefineOutcome`・`OutCtxEntry`・`TesterInfo`・`RefinedType`・`IntArg`。再開1で `RangeParamInfo` を除き `OutCtxEntry` を足した） | 10（`Ty`・`ITy`・`Constraint`・`TypeckOutput`・`TypeExpr`・`NamedType`・`AliasDecl`・`TypeParamKind`・`Attribute`・`BindingKind`。再開1で `Scheme` を除いた） |
| 公開の関数とトレイト | 18（`Term` の 3、`Pred` の 4、`Ty` の 6（`refined` を足した）、`RefinedTy` の読み出し 3、`FnTy::is_dependent`、トレイト `SortCtx`） | 0 |
## 11. 未確定の点（再開1で一つの一覧にした。中4）

| # | 点 | 確かめる単位 |
|---:|---|---|
| 1 | `TermVar` の三つの形で R10b の同時代入と R50 の書き出しが足りること（群 A で型を置いた。`ArgSlot` の sort は `SortCtx` から引かず、呼び出しの具体化の前に通常の変数へ置き換える前提で `UnboundVar` を返す） | R10a.26 と R10b の詳細化 |
| 2 | `Term::TargetValue` の基準の表 | R30 の詳細化 |
| 3 | `Pred::Member` の範囲の欄（基準付きの範囲） | R30 の詳細化 |
| 4 | （再開1で確かめた。番号の付け方は第2.1節） | — |
| 5 | 開いた範囲の表現と許容の検査（J-R10a-5 は設計者が案 A を選んだ。範囲変数を置いてよい場所のコメントは R10a.07 で改めた。開いた列の型と IR の表現と許容の検査は R10a.21・.27・.29） | R10a.21・.27・.29 |
| 6 | `ProofSteps` の置き場所が R20 の入力に足りること | R20 の詳細化 |
| 7 | 依存する引数の `ArgSlot` | R10a.26 と R10b の詳細化 |
| 8 | R10a の間の `Refine` の扱い（J-R10a-1） | R10a.28 |
| 9 | 名前解決の束縛の順が既存の局所の扱いと衝突しないこと | R10a.13 |
| 10 | 生成判定関数を取り出しの関数と同じ IR の経路で作れること | R10a.29 |
| 11 | （再開1で確かめた。`ir/check.rs` は構造の等号のままでよい） | — |
| 12 | （群 A で確かめた。振り分けと表示の関数の場所は [r10a.03/arms.md](r10a.03/arms.md)。迷う2行の判断は r10a.03/results.md） | — |

残る未確定は 9 点（#1〜#3・#5〜#10）である。群 A の終わりに #12 を閉じ、#1 と #5 は型を置いたうえで後の単位へ送った。
