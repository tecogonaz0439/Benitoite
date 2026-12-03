# R10b の完全署名（下書き、再開3）

2026-11-14。[detail.md](detail.md) 第3節を、大きさのためにこのファイルへ分けた。基準は B_WORK `35f7b097bb7558431b2318bb09d61988b30e250f`（san_benito。R10a・R10a-G・R20・LMR を取り込み済み）。再開3で、Opus の確認 [RV-R10b-plan-check](../reviews/RV-R10b-plan-check.md) の所見 N1〜N6 を反映した（節の境界の比較を解く段の外の二箇所にも当てる、未接続の義務の二つの原因、record の欄のスロットを作る単位、変性の表の網羅の方法）。再開2で、処置の確認（ChatGPT Pro、条件付き可）の所見 R1〜R5・R7・R8 を反映した（`@opaque` の初期固定、変性の型と組み込みの表の提供順、未接続の義務の結果、節の境界の被覆の所属の条件、引数のスロットと義務の型、Character の欄の関係、件数）。再開1で、独立レビュー [RV-R10b-plan](../reviews/RV-R10b-plan.md)（ChatGPT Pro、不可）の所見 1〜5・7〜9 を反映した（値の項の位置、基の型への適合、束縛の番号、流れの分担、変性の材料と推論、照合の対象のスロット、欄の関係）。Rust の型と関数は、ここに書いた欄・構成子・引数のまま実装する。変える必要が生じたら、実装を進めずに取りまとめへ報告する（共通依頼文「実装の条件」）。非公開の補助の関数と型は自由に足してよい。`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `formal/Benitoite/Release/Refinement/Surface/`、`src/` は `crates/benitoite/src/` を指す。単位の番号は units.md の再開1の番号である（再開2で先行の単位 .00 を足した）。

各項の「確度」は、**確かめた**（Lean か処理系のソースを読んで形を照らした）と、**未確定**（第16節の単位で確かめる）の二つで示す。この下書きの間に `<tmp>` の写しでのコンパイルは行っていない（detail.md 第5.2節）。

## 0. 守る既存の不変条件

| 既存の不変条件 | 出どころ | R10b の扱い |
|---|---|---|
| `TypeckOutput` の表に書く型は型変数を含まない | `typeck/mod.rs` の `TypeckOutput` の文書コメント | 保つ。新しい欄 `refine_results`・`data_variances` も確定した型と値だけを持つ |
| `crate::proof` は `crate::base`・`types::refine`・`types::scope` だけを使う | r20/signatures.md 第0節・第1.1節 | 保つ。型を読む写しと構造の分解は `typeck` の側に置く。`proof` から `typeck` を読まない |
| 検査器が受理したときだけ `Proved`、`Proved` だけが受理の根拠 | r20/detail.md 第6.1節・第6.2節 | 保つ。`RefineVerdict::Accepted` は、その義務の全ての葉（値の項の経路では基の型への適合の葉と頂上の述語の葉の両方）が `Decision::Proved` のときだけ作る |
| 標準ライブラリの本体の値の流れは義務にしない | `typeck/generate.rs` の `add_refine_obligation` | 保つ（R40 の受け持ち） |
| コア IR へ篩型を届けない（`Ty::erase_refinements`） | plan の 2026-11-10 の判断 (1) | 保つ。R10b は型検査の受理を変え、脱糖の出力の型と独立の IR 検査の入力は変えない |
| 大域の可変状態を持たない、`unwrap`・`expect`・添字を使わない | AGENTS.md「実装の規約」 | 保つ |
| 交換の書き出しは R50 まで旧い版 | plan の 2026-11-10 の判断 (3) | 保つ |

## 1. モジュールの配置

### 1.1 新しいファイルと、宣言を足す単位

| ファイル | 内容 | 宣言を足す単位と行 |
|---|---|---|
| `src/typeck/refine_ctx.rs` | 引数の移し（bindParams）・呼び出しの結果の閉じ方・合流・事実 | .02（`typeck/mod.rs` に `mod refine_ctx;`） |
| `src/typeck/refine_value.rs` | 値の項 | .01（`typeck/mod.rs` に `mod refine_value;`） |
| `src/typeck/refine_check.rs` | 構造の分解・判定の接続 | .03（`typeck/mod.rs` に `pub mod refine_check;`） |
| `src/typeck/tests/refine_check.rs` | 試験 | .03（`typeck/tests.rs` に `mod refine_check;`） |
| `src/types/variance.rs` | `Variance`・`Polarity` とその三つの関数（第9節） | .03（`types/mod.rs` に `pub mod variance;`）。.05 の `check_outcome` と .07 の `decompose` の引数の型が使うので、その前に置く（R3） |
| `src/typeck/variance.rs` | 変性の材料の収集・推論・検証 | .09（`typeck/mod.rs` に `mod variance;`） |
| `src/typeck/tests/variance.rs` | 試験 | .09（`typeck/tests.rs` に `mod variance;`） |
| `crates/benitoite/tests/refinement_domains.rs` | 領域ごとの表の統合試験 | .36 |

依存の規則: `typeck::refine_check` は `crate::proof`（`decide`・`query`・`outcome`・`steps`）と `types` を使う。`crate::proof` は `typeck` を使わない（`grep -rn 'crate::typeck' src/proof` が 0）。確度: 確かめた。

## 2. 義務と出力の型の変更（単位 .01・.05・.10・.15）

```rust
// src/typeck/infer.rs（変更）
pub struct RefineObligation {
    pub ctx: ValueCtxId,
    pub from: ITy,
    pub to: ITy,
    pub reason: Reason,
    /// 流れる値の項。Lean の推論が元の式の値の項で篩を導入する位置（第3節の表）で、
    /// 元の式が値の式のときだけ Some。値を新しい変数へ束縛する位置（呼び出しの引数・
    /// リストの要素・record の欄・演算子の被演算子）では None（.01）。
    pub value: Option<refine::Term>,
}

// src/typeck/mod.rs（変更）
pub struct RefineOutcome {
    pub def: BindingId,
    pub from: Ty,
    pub to: Ty,
    pub reason: Reason,
    pub ctx: Vec<OutCtxEntry>,
    /// 推論の中の義務の `value` を写す（整数のリテラルは確定した型の幅で作る）。
    pub value: Option<refine::Term>,
}

// src/typeck/mod.rs（TypeckOutput に二つの欄を足す）
pub struct TypeckOutput {
    // ……既存の欄……
    /// `refine_obligations` と同じ番号で並ぶ判定の結果（.05）。
    pub refine_results: Vec<RefineResult>,
    /// 全ての data・record の型引数の変性（.10）。arity と同じ長さ。
    pub data_variances: BindingMap<Vec<crate::types::variance::Variance>>,
}
```

`OutCtxEntry` と `ValueCtxEntry` の構成子は変えない。次の二つの使い方を足す。

- 照合の対象の値（.31）: `ValueCtxEntry::Arg { call: <match の式のノード>, index: 0, ty: <対象の型> }` を積み、対象の値を `TermVar::ArgSlot { call: <match のノード>, index: 0 }` で指す。`Arg` は「その式のノードで評価済みの値」を表す節として使い、呼び出しに限らない（文書コメントを直す）。Lean の `.matchE` が対象を新しい変数へ束縛することに当たる。
- 引数の値との関係（.15、J-R10b-1a の案 A。R2）: 値の式の引数 i（呼び出しの引数・パイプの左辺・リストの要素・record の欄）について、`finish_refine_obligations` で、確定した引数の型 a から関係の型 `R(a, t) = Ty.refineNorm a rel` を作り（t は値の項。`rel = field_relation(sort, cs, None, var 0, lift t)` で、Rust は `proof::builtin::field::field_relation` を measure=None で再利用する。関係を作る sort・`cs` の順・対象の値の式は Lean の計画（`r10b/lean/plan.md`） 第7.2.2節）、**そのスロットの `OutCtxEntry::Arg` の型と、そのスロットの値の義務の `from` の両方を同じ `R(a, t)` に置き換える**。義務の `value` は `None` のまま（群 A の契約を保つ）。この型は値自身の項だけを参照し、行き先の述語を出どころへ移さない。（RV-L-R10b.a の所見1 の処置で、L-R10b.a の名前と形に直した。）記録は次の非公開の型で持つ。

```rust
// src/typeck/context.rs（非公開。.15）
/// 値の式の引数のスロット。finish_refine_obligations で関係の型を作る。
pub(super) struct SlotValue {
    /// スロット（呼び出し・リスト・record の式のノードと位置）。
    pub call: NodeId,
    pub index: u32,
    pub candidate: ValueCandidate,
    /// そのスロットの値の義務の refine_obligations の番号（流れが義務を作らなければ None）。
    pub obligation: Option<usize>,
}
// Body に足す欄
pub(super) slot_values: Vec<SlotValue>,
```

リストの要素は、要素ごとに `Arg { call: <リストの式のノード>, index: <要素の位置> }` を積み（Lean の `E_List` の `bindParams`）、要素の義務の `from` と同じ関係の型をそのスロットに置く。record の欄のスロット（`Arg { call: <record の式のノード>, index: <欄の位置> }`）は .15 が最初に作る（構成子の呼び出しの引数と同じく、欄の値を書いた順に積み、欄ごとの義務をその文脈で作る。N5）。.26 はこのスロットを全体の篩の義務に使う。全体の篩の項 `dataValue c slots` はこのスロットを指すので、欄の値の関係がそのまま全体の篩の問い合わせの前提になる。

確度: 確かめた（`RefineObligation` を作る箇所は `generate::add_refine_obligation` と `calls::argument_flow` の二つ。`RefineOutcome` を作る箇所は `context::finish_refine_obligations` の一つ。`grep -rn 'RefineObligation {\|RefineOutcome {' src` で数え直す）。

## 3. 値の項（`typeck/refine_value.rs`、単位 .01）

```rust
/// Lean の `Expr.valueOf?` と `Val.toTerm?` を合わせた写しの候補。値の式でなければ None。
/// 局所の名前は TermVar::Local、リテラルと符号付きリテラルは幅の決まらない候補、Unit は Term::Unit、
/// 引数の無い構成子は Term::DataValue（欄なし）。括弧は剥がす。
pub(super) fn value_candidate(ctx: &Body<'_, '_>, e: &Expr) -> Option<ValueCandidate>;
/// 候補を確定した型の幅で項にする。幅が決まらない・幅に収まらないなら None。
pub(super) fn value_term(candidate: &ValueCandidate, ty: &Ty) -> Option<refine::Term>;
pub(super) enum ValueCandidate { Term(refine::Term), Integer(i128), NegInteger(u128), Float(u64), Decimal { mantissa: i128, scale: u32 } }
```

値の項を持たせる流れは、Lean の推論が `coerceExpr` で元の式の値の項から `E_Refine` を作る位置に限る（`S/CheckInfer.lean` の `coerceExpr` を呼ぶ箇所を読んで確かめた）。

| Lean の位置（`S/CheckInfer.lean`） | 処理系の流れ | 値の項 |
|---|---|---|
| 束縛の注釈（`B_Bind`・`B_BindPat`・`B_LastBind`・`B_LastPat`） | `bind_stmt` の注釈 | 持つ |
| ブロックの末尾（`B_Last` と `blockAs`。関数の本体・ラムダの本体・if と match の枝の末尾） | 本体の末尾の値・合流の出どころ | 持つ |
| `return`（`E_ReturnTail`・`E_ReturnOther`） | `return_expr` | 持つ |
| `resume` | `resume_expr` | 持つ |
| 定数の本体（`E_Const`） | 定数の値 | 持つ |
| 括弧（`E_Paren` の `exprAs`） | 中の式の位置に従う | 中の式と同じ |
| 呼び出しの引数・パイプの左辺・リストの要素・record の欄・演算子の被演算子・文字列補間の式 | `calls::argument_flow`・`generate::list` など | 持たない（Lean は新しい変数へ束縛し、その変数の型で検査する） |

確度: 位置の表は確かめた。`ValueCandidate` の欄の型は未確定（第16節の 1）。

## 4. 引数の移しと呼び出しの結果（`typeck/refine_ctx.rs`、単位 .02・.16・.20）

```rust
/// Lean の `bindParams` に当たる。署名の k 番目の引数の型の中の Bound(o)（1 ≦ o ≦ k）を、
/// 引数 k−o の本体の局所の束縛 Local(locals[k−o]) へ置き換える。Bound(0)（篩の自己）は残す。
pub(super) fn bind_param_locals(index: usize, param: &ITy, locals: &[BindingId]) -> ITy;
/// 結果型の Bound(o)（1 ≦ o ≦ arity）を Local(locals[arity−o]) へ置き換える。
pub(super) fn bind_result_locals(ret: &ITy, locals: &[BindingId]) -> ITy;
/// 呼び出しの結果型を外の文脈の型にする（Lean の `S.CheckOuterValues.outerTypeWithValues`。
/// Lean の計画 第7.2.5節）。頂上の各層を元の形のまま全スロットへ `retainableLayer` で判定して
/// 満たさない層を除き、残す層は slot_terms の像（n+1 持ち上げ）で一度だけ同時に置き換えて
/// 外側の番号へ戻す。slot_types はスロットの sort と所有元の構成子の列を引くために渡す。
pub(super) fn close_call_result(call: NodeId, ty: &ITy, slot_types: &[ITy], slot_terms: &[Option<refine::Term>]) -> ITy;
/// 合流の型（Lean の `joinType`。J-R10b-3、Lean の計画 第7.2.6節）。a ≤ b が Proved なら b、
/// b ≤ a が Proved なら a、どちらでもなく核が構造で等しければ篩を除いた a の核。含意の判定に
/// 要る文脈と予算の渡し方（引数の追加）は .20 の実装で決めてよい（非公開の関数）。
pub(super) fn join_type(solver: &Solver, sources: &[ITy]) -> Option<ITy>;
```

`Body` に足す欄（非公開、`typeck/context.rs`）:

```rust
/// 呼び出しのノードごとの、全引数を積んだ後の値の文脈（.14・.16 の期待型の下の検査）。
pub(super) call_contexts: NodeMap<ValueCtxId>,
/// 合流の結果の変数と出どころ（if・match・ハンドラ。.20）。
pub(super) joins: Vec<JoinRecord>,
```

```rust
pub(super) struct JoinRecord { pub var: TyVar, pub sources: Vec<JoinSource> }
pub(super) struct JoinSource { pub ty: ITy, pub ctx: ValueCtxId, pub value: Option<ValueCandidate>, pub reason: Reason }
```

確度: `bind_param_locals`・`bind_result_locals` は確かめた（`calls::bind_parameter`・`bind_result` の像の作り方を読んだ）。`close_call_result` と `join_type` は、L-R10b.a の受け入れで Lean の計画 第7.2.5・7.2.6 節に確定した（第16節の 3・4 を閉じた。RV-L-R10b.a の所見1 の処置）。

## 5. 構造の分解（`typeck/refine_check.rs`、単位 .03・.07・.08・.11・.12）

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeafKind { Introduce, Refine }

/// 分解した葉の位置。
#[derive(Clone, PartialEq, Debug)]
pub struct SubtypeSite {
    /// 関数型の分解で文脈へ足した引数の型。外側が先。binders[i] の型は、その引数を
    /// 束縛する前の深さ i の文脈で読む（型の中の Bound(o)、o ≧ 1 は binders[i−o] を指す）。
    pub binders: Vec<Ty>,
    pub kind: LeafKind,
    /// 葉の値の側の型と求める篩型。深さ binders.len() の文脈で読む。
    pub from: Ty,
    pub to: Ty,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Mismatch { Shape, Invariant, Names, Effect }

/// Lean の `leFuel`（S/CheckInferCertificates.lean）と同じ順で from ≤ to を葉へ分ける。
pub fn decompose(
    from: &Ty,
    to: &Ty,
    variances: &BindingMap<Vec<crate::types::variance::Variance>>,
) -> Result<Vec<SubtypeSite>, Mismatch>;

/// 組み込みの型構成子の型引数の変性（D14・DET-L12）。`BuiltinTypeId` は列挙型でなく `u16` の newtype なので、
/// 共変にする構成子だけを名指しし、既定の腕を不変にする（N4）。全ての定数を列挙する試験で網羅を確かめる。.07 で全ての組み込みの型構成子の表を完成させる
/// （List・Lazy・Map の値は共変、Map の鍵・Reference・Set・辞書・Fail・継続・外部型・表に無い構成子は不変）。
/// .10 の変性の推論はこの完成した表を読む（R3）。Option・Result・Pair が AdtTable の data なら推論の側で
/// 共変になり、組み込みの構成子なら表で共変にする（第16節の 10）。
pub fn builtin_variances(con: &TyCon, arity: usize) -> Vec<crate::types::variance::Variance>;
```

番号の規約（所見3。`L/Context.lean` の `Ctx.extend` は新しい束縛を先頭へ置き、`S/CheckInferCertificates.lean` の `telescopeFuel` は外側の引数から順に extend する。引数の葉は extend の前の文脈で検査する）: 束縛が n 個の葉の問い合わせでは、自己を `Bound(0)`、`binders[i]` の値を `Bound(n − i)` とする（最も内側の引数が `Bound(1)`、最も外側が `Bound(n)`）。深さ d（d 個の束縛の下）で読む型の中の `Bound(o)`（o ≧ 1）は、最終の文脈では `Bound(o + n − d)` へ移す（Lean の `shiftV (n − d)`）。`binders[i]` の型は深さ i、葉の型は深さ n で読む。外の文脈の `Fact` の述語の中の `Bound` は自己の分と合わせて n + 1 だけ持ち上げる。確度: 確かめた（Lean の定義を読んだ）。

## 6. 問い合わせ（`typeck/refine_query.rs` に足す、単位 .03）

```rust
/// SubtypeSite を葉の問い合わせへ写す（第5節の番号の規約）。Introduce は assumptions、
/// Refine は p :: assumptions を前提にする。binders が空なら leaf_query の Leaf と同じ。
pub fn site_query(outcome: &RefineOutcome, site: &SubtypeSite) -> Result<LogicQuery, QueryError>;
/// 値の項の頂上の述語の問い合わせ（Lean の E_Refine の論理の前提）。to の頂上の篩 q について、
/// 前提を Γ.facts ++ Φ（自己を含めない）、結論を q.open(value) にする。
/// to の頂上が篩でない、又は outcome.value が None なら Ok(None)。
/// この問い合わせだけでは受理しない（第7節。基の型への適合の葉と合わせる）。
pub fn value_query(outcome: &RefineOutcome) -> Result<Option<LogicQuery>, QueryError>;
```

確度: 未確定（第16節の 7）。

## 7. 判定の接続（`typeck/refine_check.rs`、単位 .05・.13）

```rust
#[derive(Clone, PartialEq, Debug)]
pub enum RefineVerdict {
    /// その義務の全ての葉が Proved。
    Accepted { usage: Vec<crate::proof::steps::StepUsage> },
    Mismatch(Mismatch),
    /// 葉 site の判定が Proved でない。site は値の項の経路では u32::MAX を頂上の述語の葉に使う。
    NotProved { site: u32, outcome: crate::proof::outcome::ProofOutcome },
    QueryFailed(crate::proof::query::QueryError),
    /// .05〜.13 の間だけの未接続の状態（R4・N6）。次の二つの原因のどちらかに当たる義務。必ず E0473 に対応させる。
    /// (a) 構造の分解が要るが、まだ分解を判定へつないでいない（.13 で原因 (a) の経路を無くす）。
    /// (b) 義務の型か Fact が、義務の文脈に Arg の節の無い ArgSlot を参照する（名前付きの引数の並べ替え。
    ///     R10a の申し送り N-5。.14 で全引数を先に積むので無くなる）。問い合わせの失敗（処理系の不具合）にしない。
    /// .14 でこの構成子と E0473 の発行を撤去し、到達 0 件をコンパイルで確かめる。
    PendingDecomposition,
}

#[derive(Clone, PartialEq, Debug)]
pub struct RefineResult { pub obligation: u32, pub verdict: RefineVerdict }

/// 一つの義務を判定する。次の二つの経路のどちらかで全ての葉が Proved なら受理する。
/// (1) 値の項の経路（Lean の coerceExpr の E_Sub と E_Refine）: outcome.value が Some で to の頂上が
///     篩 {b | q} のとき、decompose(from, b) の全ての葉と value_query の葉。
/// (2) 型の経路: decompose(from, to) の全ての葉。
/// 経路 (1) を先に試し、Proved でなければ (2) を試す。どちらも駄目なら (2) の最初の Proved でない葉を返す
/// （(2) が分解で失敗すれば (1) の結果を返す）。
pub fn check_outcome(
    outcome: &RefineOutcome,
    variances: &BindingMap<Vec<crate::types::variance::Variance>>,
    limit: crate::proof::query::StepLimit,
) -> RefineVerdict;
```

.05 の時点の `check_outcome` は `decompose` が無いので、(1) の基の型への適合は「`from` と `b` が構造で等しい」場合だけ、(2) は `leaf_query` の `Leaf` だけを扱う。どちらにも当たらない義務と、文脈に無いスロットを参照する義務（第7節の原因 (b)）は `RefineVerdict::PendingDecomposition` を返し、E0473 を出す（原因 (a) は .13、原因 (b) と構成子は .14 で無くす）。`refine_results` は全ての義務に一つずつ、番号の対応を保って置く。.05〜.12 の `check_outcome` に渡す `variances` は空の `BindingMap`（`data_variances` は .10 で作り、.13 から渡す）。

診断（J-R10b-2。文言は R60）:

| 判定 | 符号（仮） | 主な位置 |
|---|---|---|
| `NotProved` の `Refuted`・`Unproved` | E0474 | 義務の `reason.span` |
| `NotProved` の `Unknown` の二理由 | E0475 | 同上 |
| `NotProved` の `Rejected(Malformation)`・`QueryFailed` | 処理系の不具合（終了状態 3） | — |
| `Mismatch` | 既存の E0401 / E0402。型の流れの検査が同じ位置に出していれば重ねない | 同上 |
| `PendingDecomposition`（.05〜.13 だけ） | E0473（定義の位置。今と同じ） | 定義の位置 |

## 8. 流れの分担（`typeck/solve.rs`・`typeck/context.rs`、単位 .13）

所見2 に従い、形の検査と義務の役割を次の一体の規則に固定する。署名は変えない（非公開の関数の振る舞いの変更）。

| 箇所 | 今 | .13 の後 |
|---|---|---|
| `Solver::flow_pair` | 行き先に篩が届けば両側の篩を消す | 行き先に篩が届く、又は出どころに篩が届き行き先が束縛の無い変数でない、なら両側の篩を消す。行き先が束縛の無い変数なら今のまま（変数へ出どころの型を結ぶ） |
| `Solver::flow_inner` の `(Fn, Fn)` | 引数と結果を `equal`（篩は構造の等号） | `flow_pair` が篩を消した形で届くので、引数と結果の `equal` は形だけを結ぶ。逆変・共変・効果の被覆は義務の `decompose` が検査する |
| `Solver::flow_inner` の `(Refined, 非篩)` | 篩を忘れて基の型を `equal` | 今のまま（`flow_pair` が届けば消した形で来る） |
| `finish_refine_obligations` の選別 | 行き先が篩を持たない義務を除く | 出どころと行き先のどちらにも篩が無い義務だけを除く |

この規則で、篩を消した形の検査が省く条件（不変の位置・引数の逆変・効果）は必ず `decompose` を通る。確度: 確かめた（`flow_pair`・`flow_inner`・`finish_refine_obligations` を読んだ）。

## 9. 変性（`types/variance.rs` は単位 .03、`typeck/variance.rs` は単位 .09・.10）

```rust
// src/types/variance.rs（Lean の L/VarianceSyntax.lean）
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Variance { Covariant, Contravariant, Invariant }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Polarity { Positive, Negative, Both }
impl Polarity {
    pub fn flip(self) -> Polarity;
    pub fn compose(self, v: Variance) -> Polarity;
}
impl Variance {
    /// Lean の Variance.accepts。
    pub fn accepts(self, p: Polarity) -> bool;
}

// src/typeck/variance.rs
/// 一つの data・record の変性の材料（Lean の DataVarianceDecl に構成子の欄を加えたもの）。
#[derive(Clone, PartialEq, Debug)]
pub(super) struct DataVarianceDecl {
    pub arity: usize,
    /// 全ての構成子の全ての欄の型（宣言の型パラメータを Ty::Param で表す。AdtDef::ctors の fields）。
    pub fields: Vec<Ty>,
    /// 辞書制約を持つ型パラメータ i ごとに Ty::Param(i)（Lean の requirements。極性は Both）。
    pub requirements: Vec<Ty>,
    /// 公開境界（Lean の publicBoundary）。J-R10b-12 の案 A では常に空で、opaque が真なら全不変にする。
    pub public_boundary: Vec<(Polarity, Ty)>,
    /// 宣言に @opaque がある（ResolveOutput の束縛の opaque）。
    pub opaque: bool,
}

/// 全ての data・record（標準ライブラリを含む AdtTable の全件）の材料を集める。
/// 欄は AdtTable、辞書制約は宣言の AST の TypeParamDecl::constraints、@opaque は ResolveOutput から読む。
pub(super) fn collect_variance_decls(d: &Decls<'_>) -> BindingMap<DataVarianceDecl>;
/// 変性を推論する（下の規則）。
pub(super) fn infer_data_variances(decls: &BindingMap<DataVarianceDecl>) -> BindingMap<Vec<Variance>>;
/// 推論した列を Lean の CheckVariance.metadata と constructor の条件で検査し直す。失敗は処理系の不具合。
pub(super) fn verify_data_variances(decls: &BindingMap<DataVarianceDecl>, v: &BindingMap<Vec<Variance>>) -> Result<(), BindingId>;
```

推論の規則（所見7。反変を作れる有限の推論）:

1. 型パラメータごとに出現の極性 `occ ∈ {なし, 正, 負, 両方}` を持つ。順序は なし < 正・負 < 両方 で、合流は上限（正と負の上限は両方）。
2. 最初の反復の前に、次の型パラメータを不変に固定する。(a) 構文上の出現（Lean の `occursInFields`。欄の型の中の `Ty::Param(i)` の出現。入れ子の data の型引数の中を含む）が無い型パラメータ（Lean の `unusedParameters`）。(b) `opaque` が真の data の全ての型パラメータ（J-R10b-12 の案 A。R1）。固定した型パラメータは反復で変えず、相手の data の変性を読む全ての箇所（規則 3・5）でこの固定を優先する。
3. 他の型パラメータの `occ` を全て「なし」から始め、全ての data について欄の型を極性 `正` で辿って出現を足す反復を、変化が無くなるまで繰り返す。辿り方は Lean の `Ty.VarianceOK` と同じ: 関数の引数は極性を反転し、結果と効果の Fail は既定の扱い（Fail の型・Reference・Set・Map の鍵・辞書の対象・継続・外部型の引数・型構成子の適用 `App` は `両方`）。組み込みの型構成子の引数は `builtin_variances`、data の型引数 j は相手の data の現在の変性（`occ` から規則 5 で読む。相手の j が規則 2 で不変なら `両方`）で `compose` する。
4. `requirements` の型は極性 `両方`、`public_boundary` の各項はその極性で同じく辿る。
5. 反復の途中で、相手の data の型引数 j の `occ` が「なし」なら、その出現は何も足さない（Rust の変性推論の bivariant と同じ扱い）。収束した後、構文上は出現するのに「なし」のまま残った型パラメータ（相互再帰の閉路だけを通る出現）は不変に固定し、その固定の下で規則 3・4 の反復をもう一度行う。不変に固定した型引数を通る出現は `両方` を足すので、二度目の反復の後に「なし」は残らない。
6. 収束した `occ` を変性へ写す: 正 → 共変、負 → 反変、両方 → 不変。規則 2 で固定した型パラメータは不変のまま。固定は最初の反復の前に置き、反復の中で相手の変性として読まれるので、`opaque` の data を包む data（例: `W[T]` の欄が `O[T]`、`O` が `opaque`）の型パラメータには、`O` の不変な位置を通る出現として `両方` が足される。この写しでは、全ての出現の極性を各型パラメータの変性が受けるので、`verify_data_variances` は推論の結果について必ず成功する（失敗は推論の実装の不具合）。
7. 反復の回数は、各 `occ` が高々 2 回しか上がらないので、一度の反復ごとに型パラメータの総数の 2 倍に 1 を足した回数以下である（二度の反復で、その 2 倍）。定数の上限で止めない。

確度: 規則は Lean の `S/CheckVariance.lean`・`L/VarianceSyntax.lean`・`L/StandardVariance.lean`（例: `Test.Property.Shrinker` は関数の引数と結果の両方に出て不変、相互再帰の `A`・`B` は共変、`Phantom` は不変）を読んで確かめた。`Decls` の欄の名前は未確定（第16節の 9）。

## 10. 事実（単位 .29・.31）

```rust
// src/typeck/refine_ctx.rs
/// Lean の branchFacts。条件の型が {Bool | p} のとき、p を値 value で開いた述語を返す。
pub(super) fn branch_fact(cond: &ITy, value: bool) -> Option<refine::Pred>;
/// match の腕の事実（Lean の pathFacts・fieldFacts・excludedTests、FieldLink.Valid）。
/// 対象は常に照合の対象のスロット（第2節）。欄の関係は Lean の fieldRelation（L/FieldRelationSyntax.lean）
/// を sort ごとに写す（第16節の 11）。
pub(super) fn arm_facts(ctx: &Body<'_, '_>, scrutinee: &refine::Term, pattern: &Pattern, excluded: &[Pattern]) -> Vec<refine::Pred>;
```

欄の関係（所見9。`L/FieldRelationSyntax.lean` の `fieldRelation`）:

| 欄の sort | 関係 |
|---|---|
| 整数・Byte | 等号 |
| Character | 比較の等号と、`characterCode` の測度の等号の連言（R7） |
| Boolean・Unit・Decimal | 比較の等号 |
| Float・Float32 | 比較の等号又は両辺 NaN、加えて有限・NaN・±∞・±0 の分類の一致（比較の等号だけを前提に足さない） |
| String | 等号と、byte 数・文字数の一致 |
| List・Bytes・Map・Set | 長さ・大きさの一致 |
| data | 構成子の判定の同値 |
| sort を持たない型 | 関係を作らない |

確度: 表は Lean を読んで確かめた。写しの関数の形は未確定。

## 11. 部分適用（単位 .18）

既存の `IFnTy` を使う。穴に依存する結果型・効果は、結果型の中で穴の引数を `Bound` で指す依存する関数型として作る（Lean の `holeTel`）。脱糖は変えない。確度: 確かめた。

## 12. 反例の実現（`proof/realize.rs`、単位 .06。TODO-335）

署名は変えない。`build_value` の `Realized::StringLengths { characters, bytes }` の腕で、片方だけが `Some(n)` のときは、もう片方を同じ `n` で補い、`build_string(n, n, meter)`（`a` を n 個並べた ASCII の文字列）を作る。作った値は既存の `realize` の流れのまま閉じた評価で前提と結論を確かめ直す。両方 `None` は今と同じ `UnsupportedKey`。確度: 確かめた。

## 13. 診断の符号（`diag/codes.rs`、単位 .05・.27・.38）

| 符号 | 章 | 文言（仮。R60 で見直す） | 単位 |
|---|---|---|---|
| E0474 | Check | "the refinement condition is not satisfied" | .05 |
| E0475 | Check | "the refinement condition could not be decided within the proof steps" | .05 |
| E0476 | Check | "an implementation target cannot have a refinement type"（J-R10b-7 の案 A のときだけ） | .27 |
| E0473 | — | 撤去する（J-R10a-1） | .38 |

E0474〜E0476 は型の章の空き番号である（`grep -o 'E04[6-9][0-9]' src/diag/codes.rs` で E0460〜E0473 だけが使われていることを確かめた）。

## 14. 節の境界の被覆（`types/builtin.rs`・`types/mod.rs`・`typeck/solve.rs`、単位 .00。J-R10b-13 の案 A。R5・R6）

Lean の `ClauseCoverage.AtomCovers n outer inner`（`S/ClauseCoverage.lean`）は、通常の `Atom.Covers` に加え、同名の Top が番号 `i < n`、すなわち**今閉じる節が新しく束縛した**範囲変数だけを覆う。処理系も、境界の比較に今閉じる節の集合を渡す。

```rust
// src/types/builtin.rs
impl RangeIndex {
    /// 通常の被覆（Lean の Atom.Covers）。.00 で (Top, 節の剛な範囲の変数) の腕を false にする。
    pub fn covers(&self, inner: &Self) -> bool;
    /// 節の境界の被覆（Lean の ClauseCoverage.AtomCovers）。covers に加え、self が Top で、inner が
    /// closing に含まれる節の剛な範囲の変数（Index::Clause { clause, .. } の clause ∈ closing）なら真。
    /// closing の外の節（外側のハンドラの節）の範囲変数と、宣言の範囲変数（Index::Var）は覆わない。
    pub fn covers_at_clause_boundary(&self, inner: &Self, closing: &[NodeId]) -> bool;
}
// src/types/mod.rs
impl EffectName {
    /// 同じ名前どうしで RangeIndex::covers_at_clause_boundary を使う被覆。
    pub fn covers_at_clause_boundary(&self, other: &Self, closing: &[NodeId]) -> bool;
}
// src/typeck/solve.rs（非公開の関数の引数を足す）
/// closing が Some なら節の境界の比較（EffectName::covers_at_clause_boundary）、None なら通常の被覆。
fn effect_accepts(relation: EffectRelation, set: &EffectSet, elem: &Elem, closing: Option<&[NodeId]>) -> bool;
```

節の境界の比較は、解く段の一箇所だけでなく、生成の段の開いた範囲の呼び出しの検査と、独立の IR 検査器にもある（Opus の確認の所見 N1。写しで試して確かめた）。三箇所とも境界の被覆を使う。

```rust
// src/types/mod.rs（N1）
impl EffectSet {
    /// EffectSet::covers の節の境界の版。各原子を EffectName::covers_at_clause_boundary で覆い、
    /// 行の変数と Fail の型は covers と同じ構造の所属で比べる。
    pub fn covers_at_clause_boundary(&self, other: &EffectSet, closing: &[NodeId]) -> bool;
}
// src/typeck/scoped_calls.rs（N1）
/// open_effects_covered の節の境界の版。呼出し元の宣言の効果の原子が、呼ばれる側の開いた範囲の
/// 効果の各原子を EffectName::covers_at_clause_boundary で覆うか。
pub(super) fn open_effects_covered_at(caller: &EffectSet, callee: &EffectSet, closing: &[NodeId]) -> bool;
```

所属の情報を保つ場所と使う比較:

| 段 | 場所 | 扱い |
|---|---|---|
| 制約の生成（節） | `typeck/effects/handle.rs` の節の型付け（`has_rigid` の枝） | 今と同じく `Solver::widen_clause_effects(&rigid_clause_effect, rigid_clause_ids)` で、節の本体の効果の変数から**今閉じる節の `NodeId` の列**（その `handle` の式が束縛する剛な節だけ。外側のハンドラの節を含まない）への対応を `Solver.widen` に保ち、`EffSub { relation: Cover }` を積む |
| 解く段（境界） | `typeck/solve.rs` の効果の包含の検査（`effect_accepts` を呼ぶ二箇所。`propagate_effects` の中と、固定の効果との比較） | `sub.var` の `widen` の項目を `closing` として渡す。`widen` の項目が無い比較は `closing = None`（通常の被覆）。精密な境界の判定はここが受け持つ |
| 生成の段（境界） | `typeck/scoped_calls.rs` の `signature_at_call` の中の、開いた範囲の呼び出しの効果が呼出し元の宣言の効果に覆われるかの検査（今の `open_effects_covered(&self.scheme.effects, …)`） | `open_effects_covered_at(&self.scheme.effects, &scheme.effects, self.solver.clause_context())` にする。節の本体は後回しで型付けられ（`pending_handlers`）、比べる相手は関数の宣言の効果なので、ここで Top が今の節の文脈（`clause_context()`）の範囲変数を覆うことを認める。この比較は Lean の境界より広くなりうるが、受理の可否の精密な判定は解く段の境界の比較が受け持つ（RV-R10b-plan-check の探り P1〜P4 の結果: P1・P4 は解く段が E0519 で拒否、P2・P3 は受理） |
| IR 検査器（境界） | `ir/check.rs` の `fn clause`（`self.effects(clause.body.origin, &clause.body.eff, &comp.eff)`） | 節の本体の効果を `comp.eff.covers_at_clause_boundary(&clause.body.eff, &[clause.node])`（外の効果が節の本体の効果を覆うか）で比べ、覆われないときだけ今の誤りの報告（`self.effects`）を使う。脱糖が handle の効果へ Top に丸めて渡した原子（`ir/desugar/effects.rs`）を節の本体の効果と比べるので、境界の被覆が要る |
| 通常（境界でない） | `generate.rs` の `lambda_result` の保留した開いた範囲（`open_effects_covered`）、`scoped_calls.rs` の `index_covers_all`・他の `open_effects_covered`、`EffectSet::covers`、`types/signature.rs`、`scope/accept.rs`、`ir/check.rs` の他の効果の比較 | 通常の `covers`（Top は節の範囲変数を覆わない）。`lambda_result` の経路は、節の本体がラムダの外で後回しに検査されるので節の範囲変数に届かない（RV-R10b-plan-check の N1 の補足） |

.00 は `grep -rn '\.covers(\|open_effects_covered' src` の全ての呼び出し元をこの表の分類で results.md に写す。表に無い呼び出し元が見つかれば、分類を決めずに報告する。

`widen_clause_atom`（節の範囲変数の原子を外の効果の変数へ流すときに Top へ丸める処理）は、今と同じく `widen` の節の集合に含まれる節の原子だけに当てる。

## 15. 件数の集計

| 区分 | 新規 | 変更 |
|---|---:|---:|
| 公開の型 | 7（`Variance`・`Polarity`・`LeafKind`・`SubtypeSite`・`Mismatch`・`RefineVerdict`・`RefineResult`） | 3（`RefineObligation` と `RefineOutcome` に `value`、`TypeckOutput` に二欄） |
| 公開の型の構成子 | 1（`RefineVerdict::PendingDecomposition`。.05 で足し .14 で除く） | — |
| 非公開の型 | 5（`ValueCandidate`・`JoinRecord`・`JoinSource`・`DataVarianceDecl`・`SlotValue`） | 1（`Body` に三欄: `call_contexts`・`joins`・`slot_values`） |
| 公開の関数 | 11（`decompose`・`builtin_variances`・`site_query`・`value_query`・`check_outcome`・`Polarity::flip`・`Polarity::compose`・`Variance::accepts`・`RangeIndex::covers_at_clause_boundary`・`EffectName::covers_at_clause_boundary`・`EffectSet::covers_at_clause_boundary`） | 1（`RangeIndex::covers` の振る舞い） |
| 振る舞いや引数を変える非公開の関数 | — | 6（`flow_pair`・`flow_inner` の `(Fn, Fn)`・`finish_refine_obligations`・`effect_accepts`・`scoped_calls.rs` の `signature_at_call`・`ir/check.rs` の `fn clause`） |
| `pub(super)` の関数 | 12（`value_candidate`・`value_term`・`bind_param_locals`・`bind_result_locals`・`close_call_result`・`join_type`・`branch_fact`・`arm_facts`・`collect_variance_decls`・`infer_data_variances`・`verify_data_variances`・`open_effects_covered_at`） | — |
| 診断の符号 | 2（E0474・E0475）＋J-R10b-7 の案 A で 1（E0476） | 1（E0473 の撤去） |

## 16. 未確定の点

| # | 点 | 確かめる単位 |
|---:|---|---|
| 1 | `ValueCandidate` の欄の型（符号付きリテラル・Float の二幅・Decimal） | .01 |
| 2 | `bind_ity_values` が入れ子の関数型の束縛を越えるときの番号の移し | .02 |
| 3 | `close_call_result` の入れ子の位置（`List[Integer{v \| v < n}]` の n がスロット）の扱い。Lean の `dropBound` は頂上の層だけを見て、残りは `renameValues (unshiftValue n 0)` で番号を戻す | .16 |
| 4 | 合流の変数を記録する箇所と、解く段の二つの Flow→Equal の後戻りで `join_type` を使う形 | .20 |
| 5 | `decompose` の `convert` の正規化と Lean の `Ty.norm` の一致 | .07・.12 |
| 6 | 依存する関数型の引数の名前の比較と、`IContract` の未確定の扱い | .08 |
| 7 | `site_query` の `Bound(1..)` を `decide` が受けること | .03 |
| 8 | `RefineVerdict::Accepted` の `usage` の持ち方 | .05（R60 の詳細化で照らす） |
| 9 | `collect_variance_decls` が読む `Decls` の欄（AST の宣言・`ResolveOutput`・`AdtTable` への参照） | .09 |
| 10 | 標準の Option・Result・Pair が AdtTable の data か組み込みの構成子か（どちらでも D14 の共変になることを .10・.11 の試験で確かめる） | .10・.11 |
| 11 | `fieldRelation` の各 sort の述語を処理系の `Pred` で同じに書けること（Float の分類の原子） | .31 |
