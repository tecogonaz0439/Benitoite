//! 推論の中の型と制約（設計書 02-05「Representation of types and effects」「Kinds of constraints」）。
//! 型変数と制約は本体の検査ごとに作って捨てる（02-05「Checking unit and procedure」）。

use crate::base::{BindingId, NodeId, Span};
use crate::syntax::ast::{BinOp, UnOp};
use crate::types::{EffectSet, TyCon, TySet, refine};

/// 型変数。union-find の要素の番号。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TyVar(pub u32);

/// まだ決まっていないエフェクトの変数。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EffInfer(pub u32);

/// 推論の中の型構成子の頭（`F[A]` の F）。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IHead {
    /// 型構成子を表す型パラメータ
    Param(u32),
    /// 型構成子の変数（型構成子を表す型パラメータを置き換えた変数）
    Var(TyVar),
}

#[derive(Clone, PartialEq, Debug)]
pub enum ITy {
    /// 値の型の変数
    Var(TyVar),
    Con(TyCon, Vec<ITy>, crate::types::builtin::RangeIndex),
    Fn(Box<IFnTy>),
    /// 検査している定義の型パラメータ。ほかの何とも等しくない
    Param(u32),
    /// 型構成子の適用 `F[A]`（02-05「Representation of types and effects」の単一化の規則）
    App(IHead, Vec<ITy>),
    /// `handle` の節の中の操作の型パラメータ
    Rigid {
        clause: NodeId,
        index: u32,
    },
    /// 誤りの型。どの型とも等しいものとして扱う（02-05「Representation of types and effects」）
    Error,
    /// 篩型 `refinement(x: T) where p`。確定した型と同じく基は篩型にならない。
    Refined(Box<IRefinedTy>),
}

/// 推論の中の篩型の基・束縛名・述語。基は確定した型と同じく篩型にならない。
#[derive(Clone, PartialEq, Debug)]
pub struct IRefinedTy {
    pub base: ITy,
    pub binder: refine::BinderName,
    /// 共有の述語（`refine::SharedPred`）。型の複製と解放で述語の木を写さない。
    pub pred: refine::SharedPred,
}

#[derive(Clone, PartialEq, Debug)]
pub struct IFnTy {
    pub contract: IContract,
    pub params: Vec<ITy>,
    pub ret: ITy,
    pub effect: IEffect,
}

/// 名前と宣言した行の集合、推論中の失敗型、高々一つの未確定の行の組。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct IEffect {
    pub failures: Vec<ITy>,
    /// 名前と閉じた範囲の組を、確定型と同じ構造で保持する。
    pub fixed: EffectSet,
    pub var: Option<EffInfer>,
}

/// 型クラスの制約の引数（値の型、または型構成子）。
#[derive(Clone, PartialEq, Debug)]
pub enum IClassArg {
    Ty(ITy),
    /// 型構成子。`Con` の型引数は空
    Con(TyCon),
    Head(IHead),
}

/// 型クラスの制約を解いた結果を書く先（02-05「Output」の「辞書の解決」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DictSite {
    /// 名前を使う箇所のノードと、その名前の宣言の型の制約の番号
    Use { node: NodeId, constraint: u32 },
    /// 実装の宣言のノードと、型クラスの上位の型クラスの番号（`TraitDef::supers` の位置）
    ImplSuper { impl_decl: NodeId, index: u32 },
    /// die の失敗値を表示する標準 Show の辞書。
    DieShow { node: NodeId },
}

/// 演算子の名前。診断の `{op}` に使う。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OpName {
    Bin(BinOp),
    Un(UnOp),
}

/// 制約が生じた事情（02-05「Kinds of constraints」の「理由」）。
#[derive(Clone, PartialEq, Debug)]
pub enum ReasonKind {
    /// 呼び出しの i 番目（1 から数える）の引数
    CallArg {
        index: u32,
    },
    /// Scope の検査の成功型、または拡大の戻り型の具体化。
    ScopeResult,
    /// 呼び出される式が関数の型であること
    Call,
    IfCondition,
    IfBranches,
    IfNoElse,
    MatchArms,
    MatchGuard,
    Pattern,
    /// 一つの分岐の選択肢が同じ名前で束縛する変数の型
    Alternatives,
    ListElement,
    /// リストリテラルの展開の要素
    ListSpread,
    /// 束縛の文の型注釈
    BindAnnotation,
    LambdaReturn,
    /// ラムダの `uses`（含まれる制約）
    LambdaUses,
    /// `return` の式と戻り値の型
    Return,
    /// 関数の本体と宣言した戻り値の型
    FnBody,
    /// 関数の本体のエフェクトと宣言した `uses`（含まれる制約）
    FnUses,
    /// 最後でない式文は `Unit`
    ExprStmt,
    /// 二項演算の二つのオペランドの型が等しいこと、単項演算のオペランド
    Operands {
        op: OpName,
    },
    /// `and`・`or`・`not` のオペランドが `Boolean` であること
    Logic {
        op: OpName,
    },
    /// 演算子の集まりの制約と等値の制約
    Operator {
        op: OpName,
    },
    /// 文字列補間の集まりの制約
    Interp,
    /// 書式付き補間。span は値、related は書式の元位置。
    InterpFormat,
    /// 呼び出しのエフェクトが本体のエフェクトに含まれること
    CallEffect,
    /// 標準ライブラリの関数の型パラメータの組み込みの制約（`equality`・`key`・`ordered`）。
    /// `name` は修飾した名前
    BuiltinParam {
        name: String,
    },
    /// 型パラメータの組み込みの制約を持つ利用者の関数の呼び出し
    ParamBound {
        name: String,
    },
    /// レコードの構築と更新のフィールドの式
    RecordField {
        field: BindingId,
    },
    /// レコードの更新の元の式
    RecordBase,
    /// 型クラスの制約（メソッドか制約を持つ関数を使った）
    ClassUse {
        class: BindingId,
    },
    /// 実装の上位の型クラスの制約
    ImplSuper {
        class: BindingId,
    },
    /// `try` の対象と戻り値の型
    Try,
    /// `with` の束縛の式がリソースの型であること
    WithResource,
    /// `with` の解放のエフェクト `State`
    WithState,
    /// `lazy` の本体が純粋であること
    LazyBody,
    /// die の説明の純粋性。
    DieMessage,
    /// `handle` の本体の型とエフェクト
    HandleBody,
    /// `handle` の節の本体
    HandleClause,
    /// `resume` の引数と節の操作の戻り値の型
    Resume,
    /// 定数式と宣言の型
    ConstValue,
    /// Fail のエラー型の不変な一致。
    FailureType,
}

/// 解く順序の区分（02-05「Constraint solving」の手順 1 と 2）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Priority {
    /// 宣言と型注釈から生じた流れ込む制約。先に解く
    Declared,
    Normal,
}

/// 制約の理由。
#[derive(Clone, PartialEq, Debug)]
pub struct Reason {
    /// 主な位置（型を求められた式、呼び出しなど）
    pub span: Span,
    pub kind: ReasonKind,
    /// 関連する位置（引数の型を宣言した箇所、`uses` を書いた箇所など）
    pub related: Option<Span>,
    pub priority: Priority,
    /// 型を求められた式が整数リテラルのとき、その字面（`Float` の位置の修正案に使う）
    pub int_literal: Option<String>,
    /// 部分適用・パイプ・関数値の呼び出しの失敗の型の食い違いに、その呼び出し向けの
    /// 案内（`call_value`）を付けるか。
    pub call_value_help: bool,
    /// この理由を生んだ式の節点。候補の由来を節点の番号で引くために使う。
    pub node: Option<NodeId>,
}

/// 効果の包含に使う関係。型の等号と推論の集合は常に構造を使う。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EffectRelation {
    /// 名前・範囲・行の構造上の包含。
    Structural,
    /// 各原子を同じ名前の一原子で覆う包含。
    Cover,
}

/// 制約（02-05「Kinds of constraints」）。
#[derive(Clone, PartialEq, Debug)]
pub enum Constraint {
    /// 等しい(A, B)。`expected` が期待した型、`found` が実際の型として診断に示す
    Equal {
        expected: ITy,
        found: ITy,
        reason: Reason,
    },
    /// 流れ込む(A, B)。値の型 `from` を、型 `to` が求められる位置に使う。
    /// 利用者のモジュールでは、行き先が後に篩型と決まる場合に備えて、
    /// 生成の時点の行き先 `to` を持つ義務も同じ理由で記録する。
    Flow { from: ITy, to: ITy, reason: Reason },
    /// 値の基の型だけを `to` へ渡す。
    Base { from: ITy, to: ITy, reason: Reason },
    /// 集まり(A, S)
    OneOf { ty: ITy, set: TySet, reason: Reason },
    /// 等値(A)
    Equality { ty: ITy, reason: Reason },
    /// 鍵(A)
    Key { ty: ITy, reason: Reason },
    /// 型クラス(C, τ)。解いた辞書の求め方を `site` に記録する
    Class {
        class: BindingId,
        arg: IClassArg,
        site: DictSite,
        reason: Reason,
    },
    /// `target` が入力の型、`action` が Return の戻り値または Die の標準 exit と表示制約の位置、
    /// `result` が `try` の式の型。判定の結果を `node`（`TryExpr`）の「`try` の種類」に記録する
    Try {
        target: ITy,
        action: TryConstraintAction,
        result: ITy,
        node: NodeId,
        reason: Reason,
    },
    /// リソース(A)
    Resource { ty: ITy, reason: Reason },
    /// 指定した関係で含まれる(X, Y)
    EffSub {
        relation: EffectRelation,
        sub: IEffect,
        sup: IEffect,
        reason: Reason,
    },
    /// 値の文脈 `ctx` の下で、`from` の値を `to` の型として使えること。
    /// この段では作らず、解くときに捨てずに残す（判定は後に集めて行う）。
    Refine(Box<RefineObligation>),
}

/// 値の文脈の下で満たすべき篩の義務。
#[derive(Clone, PartialEq, Debug)]
pub struct RefineObligation {
    pub ctx: ValueCtxId,
    pub from: ITy,
    pub to: ITy,
    pub reason: Reason,
    /// 流れる値の項。Lean の推論が元の式の値の項で篩を導入する位置（`S/CheckInfer.lean` の
    /// `coerceExpr` の `E_Refine`）で、元の式が値の式のときだけ Some。値を新しい変数へ
    /// 束縛する位置（呼び出しの引数・リストの要素・record の欄・演算子の被演算子・文字列補間）
    /// では None。
    pub value: Option<refine::Term>,
}

/// 値の文脈の節の番号。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ValueCtxId(pub u32);

/// 値の文脈の一節。親を辿ると、義務の位置から外側の束縛と事実が並ぶ。
#[derive(Clone, PartialEq, Debug)]
pub struct ValueCtx {
    pub parent: Option<ValueCtxId>,
    pub entry: ValueCtxEntry,
}

/// 値の文脈の一節。束縛・呼び出しの引数・事実のいずれか。
#[derive(Clone, PartialEq, Debug)]
pub enum ValueCtxEntry {
    Binding {
        binding: BindingId,
        ty: ITy,
    },
    Arg {
        call: NodeId,
        index: u32,
        ty: ITy,
    },
    /// 文脈に溜めた事実。この段では作らず、後の段が作る。
    /// `append` が真なら Lean の `Φ ++ [pred]`（if・`and`・`or` の枝の事実）、
    /// 偽なら `pred :: Φ`（match の腕・guard・除外の事実）である。問い合わせの
    /// 前提を作るときの事実どうしの順（Φ の順）に使う。
    Fact {
        pred: refine::Pred,
        append: bool,
    },
}

/// 型とエフェクトの変数から独立した関数の契約の変数。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ContractId(pub u32);

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum IContract {
    Known(Vec<String>),
    Var(ContractId),
}

/// 試行の推論で、戻り値の制約を終了の処置へ混ぜないための区別。
#[derive(Clone, PartialEq, Debug)]
pub enum TryConstraintAction {
    Return { ret: ITy },
    Die { exit: BindingId, span: Span },
}

impl ITy {
    /// 型に篩か依存が一つでもあるか。
    pub fn has_refinement(&self) -> bool {
        match self {
            ITy::Refined(_) => true,
            ITy::Fn(function) => {
                function.params.iter().any(ITy::has_refinement)
                    || function.ret.has_refinement()
                    || function.effect.failures.iter().any(ITy::has_refinement)
            }
            ITy::Con(_, args, _) | ITy::App(_, args) => args.iter().any(ITy::has_refinement),
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => false,
        }
    }
    /// 最上位の篩か、その基の篩の述語が正規表現のパターンを読むか。
    pub(crate) fn reads_pattern(&self) -> bool {
        match self {
            ITy::Refined(refined) => {
                crate::proof::regex::pred_mentions_regex(&refined.pred)
                    || refined.base.reads_pattern()
            }
            ITy::Var(_)
            | ITy::Con(..)
            | ITy::Fn(_)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error => false,
        }
    }
}
