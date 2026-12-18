//! 型検査（設計書 02-05）。
//! infer.rs: 推論の型と制約、patterns.rs: パターンの検査。
//! 制約の生成、制約の解決、宣言の検査、定数の評価を子のモジュールに分ける。
//!
//! フックの呼ぶ位置と入出力を次の表に示す。Decls は宣言の情報、Body は本体の可変の文脈である。
//! 表の入力の Decls と Body はいずれも可変の参照で、戻り値の — は () を表す。
//!
//! | 番号・関数 | 呼ぶ位置 | 入力 | 戻り値 |
//! |---|---|---|---|
//! | T1 traits::collect | 宣言の収集の後 | Decls | — |
//! | T2 traits::check_parameters | 型パラメータを移すとき | Decls、宣言の並び、Scope、Scheme、制約を書けるか | — |
//! | T3 traits::check_impls | 宣言の要約の後 | Decls | — |
//! | T4 traits::instantiate | クラスの制約を持つ名前の具体化 | Body、NodeId、Span、Scheme、型引数 IArg の並び、IEffect の並び | — |
//! | T5 traits::method | メソッドの名前 | Body、NameExpr | ITy |
//! | T6 traits::solve_classes | エフェクトの解決の後 | Body（constraints の Class） | — |
//! | T7 traits::check_bound | Param に対する組み込みの制約 | Body、パラメータの番号、区分（0: 集まり、1: 等値、2: 鍵）、Option<TySet>、Reason | — |
//! | E1 effects::check_uses | uses を移すとき | Decls、UsesList、Scope | — |
//! | E2 effects::check_entries | main と @test の署名の検査の後 | Decls | — |
//! | E3 effects::expr | lazy、with、try、handle、resume | Body、Expr | ITy |
//! | E4 effects::name | 名前を使うとき | Body、NameExpr、with の束縛の直接の呼び出しか | — |
//! | E5 effects::solve_special | 型の制約の解決の後、エフェクトの解決の前 | Body（constraints の Try と Resource） | — |
//! | E6 effects::check_body | 本体の後の検査 | Body（owner、scheme、actual_effects を参照） | — |
//! | E7 effects::effect_failure | LazyBody のエフェクトの失敗 | Body、Reason、示すエフェクトの文字列、呼び出しの Span | Diagnostic |
//! | P1 pattern_ext::pattern | 範囲・リストのパターン | Body、Pattern | ITy |
//! | P2 pattern_ext::alternatives | 二つ以上の選択肢を辿った後 | Body、MatchArm | — |
//! | P3 pattern_ext::guard | ガード | Body、Expr | — |
//! | P4 pattern_ext::check_body | 本体の後の検査 | Body（matches と bindings） | — |
//! | P5 pattern_ext::effect_failure | MatchGuard のエフェクトの失敗 | Body、Reason、示すエフェクトの文字列、呼び出しの Span | Diagnostic |
//!
//! Body::expr_in、block_in は E と R を差し替え、終了後に元へ戻す。
//! Body::unify はフックが生成した型の一致を解き、失敗を通常の診断にする。
//! E5 は決まる必要のある型を Body::require_type で登録し、Solver::zonk で判定する。
//! constraints の Class は T6 が、Try と Resource は E5 が取り出す。
//! 含まれる制約は Body::add で加え、E5 の後に共通の Solver が解く。
//! 出力の表は本体の文脈に記録し、Body::finish で型を確定してから TypeckOutput へ移す。

mod check_plan_view;
pub use reachable::StdlibBodies;
pub mod infer;
pub mod patterns;
pub mod refine_check;
mod refine_ctx;
mod refine_lower;
pub mod refine_query;
mod refine_value;
mod variance;

use crate::base::{BindingId, BindingMap, NodeId, NodeMap, Span};
use crate::typeck::infer::Reason;
use crate::types::{
    AdtTable, ConstValue, DictExpr, EffectDef, EffectSet, ImplDef, Scheme, TraitDef, Ty, TypeArgs,
    refine,
};

/// 葉の問い合わせに使った前提の選び方。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConditionAttempt {
    Narrowed,
    Full,
    Reduced,
}

/// 篩の義務のうち、葉の問い合わせを実行した経路。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConditionRoute {
    Value,
    Type,
}

/// 実行した問い合わせ一つの前提・経路・会計。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ConditionQuery {
    pub attempt: ConditionAttempt,
    pub route: ConditionRoute,
    pub leaf: refine_check::LeafRecord,
    /// 開発用の計測だけが読む、試行の文脈にあった根でない事実の節の数。
    /// 根の `True` の事実と、`True` へ置き換わった事実は数えない。
    pub branch_facts: u32,
    /// 開発用の計測だけが読む、義務の記録する文脈にあった照合する値のスロットの数。
    pub matched_slots: u32,
    /// 候補の述語で行った照会（結合の候補と推論の反復）か。
    pub candidate_query: bool,
}

/// 採らなかった試行も含む、一つの義務の問い合わせの会計
/// （設計書 02-05「Decision limits and steps accounting」）。
#[derive(Clone, PartialEq, Debug)]
pub struct ConditionWork {
    pub obligation: u32,
    pub total_used: u64,
    pub queries: u64,
    /// 明示の要求がある場合だけ、問い合わせを実行順に持つ。
    pub attempts: Option<Vec<ConditionQuery>>,
    /// 候補の述語で行った照会の会計なら、その本体の束縛と位置。
    /// 結合の候補は結合ごと、推論は本体の推論の回ごとに一つ作る。
    pub(crate) candidate_binding: Option<BindingId>,
    pub(crate) candidate_location: Option<Span>,
}

/// `main` の情報（01-07「Program entry point」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MainInfo {
    pub binding: BindingId,
    /// 戻り値の型が `Result[Unit, String]` か（そうでなければ `Unit`）
    pub returns_result: bool,
}

/// `try` の対象の種類（01-09）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TryKind {
    Result,
    Option,
}

/// `try` の型検査の結果（02-05「Output」の「`try` の種類」）。
#[derive(Clone, PartialEq, Debug)]
pub struct TryInfo {
    pub kind: TryKind,
    pub action: TryActionInfo,
}

/// 失敗時の処置に必要な、確定済みの戻り値または標準の辞書と操作。
#[derive(Clone, PartialEq, Debug)]
pub enum TryActionInfo {
    Return {
        ret: Ty,
    },
    Die {
        show: Option<crate::types::DictExpr>,
        exit: BindingId,
    },
}

/// `handle` の節一つの型検査の結果。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ClauseInfo {
    /// 非再開の Fail 節で固定したエラー型。
    pub failure_type: Option<Ty>,
    /// 節の操作の束縛の番号（`Op` の束縛。組み込みのエフェクトの操作は、名前解決の `builtin_ops` で組み込みの関数の項目を引ける）
    pub op: BindingId,
    /// 末尾で再開する節か（02-05「Position checks」）
    pub tail_resumptive: bool,
}

/// `handle` の型検査の結果（02-05「Output」の「ハンドラの節」）。
#[derive(Clone, PartialEq, Debug)]
pub struct HandleInfo {
    /// 節の順
    pub clauses: Vec<ClauseInfo>,
    /// handled(H): すべての操作の節を持つエフェクトの集合
    pub handled: EffectSet,
}

/// 明示引数のソース順から宣言の位置への対応（02-05「Output」）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CallPlan {
    /// ソースが名前の直接呼び出しなら、その解決済み束縛。パイプ・穴・間接呼び出しは `None`。
    pub direct_callee: Option<BindingId>,
    /// 呼ぶ関数のパラメータの個数。
    pub arity: u32,
    /// 明示引数ごとの宣言位置。挿入引数は含めない。
    pub source_to_param: Vec<u32>,
    /// パイプの左辺を位置 0 に補ったか。
    pub inserted_first: bool,
    /// 穴のソース順の契約名。
    pub hole_names: Vec<String>,
}

/// 第二級の値である構築器の種類。通常の型構成子ではない。
#[derive(Clone, PartialEq, Debug)]
pub enum BuilderKind {
    String,
    List(Ty),
    Bytes,
}

/// 型付きの構築器宣言。通常の型や値の表とは別に保持する。
#[derive(Clone, Debug)]
pub struct BuilderDecl {
    pub id: crate::resolve::builders::BuilderId,
    pub kind: BuilderKind,
    pub span: crate::base::Span,
}

/// 直接操作と、対象・通常引数のソース順。
#[derive(Clone, Debug)]
pub struct BuilderOperation {
    pub builder: crate::resolve::builders::BuilderId,
    pub kind: BuilderKind,
    pub op: crate::resolve::builders::BuilderOp,
    pub args: Vec<crate::base::NodeId>,
}

/// 型検査が残した篩の義務の一つ（02-05「Output」）。
///
/// `TypeckOutput` の「表に書く型は型変数を含まない」という不変条件を保つため、
/// 推論の中の義務（`infer::RefineObligation`）の型は確定してからここへ写す。
#[derive(Clone, PartialEq, Debug)]
pub struct RefineOutcome {
    /// 義務を持つ定義の束縛。
    pub def: BindingId,
    /// 確定した値の型。
    pub from: Ty,
    /// 求める型。
    pub to: Ty,
    /// 義務が生じた事情。型を持たないので、推論の中の理由をそのまま写せる。
    pub reason: Reason,
    /// 義務の位置から祖先へ辿った値の文脈の節（内側が先）。
    pub ctx: Vec<OutCtxEntry>,
    /// 推論の中の義務の `value` を写す。整数と浮動小数点のリテラルは、生成の時点で
    /// 決まっている式の型の幅で項にする（`typeck::refine_value::value_term`）。
    pub value: Option<refine::Term>,
}

/// 篩の義務の値の文脈の一節（02-05「Output」）。型は確定してから持つ（`infer::ValueCtxEntry` の出力の形）。
#[derive(Clone, PartialEq, Debug)]
pub enum OutCtxEntry {
    /// 本体の中の局所の束縛と、その確定した型。
    Binding { binding: BindingId, ty: Ty },
    /// 呼び出しの評価済みの引数と、その確定した型。
    Arg { call: NodeId, index: u32, ty: Ty },
    /// 値の事実。この段は作らず、篩の判定を受け持つ段が作る。
    /// `append` は `infer::ValueCtxEntry::Fact` の種類と同じである
    /// （真なら `Φ ++ [pred]`、偽なら `pred :: Φ`）。
    Fact { pred: refine::Pred, append: bool },
}

/// 関数に宣言された `@proofSteps(n)` の値と元位置（02-05「Output」）。
/// 手数は型付けの意味を変えないので、義務の判定とは別の表に置く。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ProofSteps {
    /// 宣言された証明の手数の上限。
    pub value: u64,
    /// 属性の元位置。診断で指す。
    pub span: Span,
}

/// データ型の生成判定関数 `isC` の情報（02-05「Output」）。
/// 本体のソースを持たず、中間表現の上の構成子の判定として作る。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TesterInfo {
    /// 判定するデータ型の束縛。
    pub data: BindingId,
    /// 判定する構成子の束縛。
    pub constructor: BindingId,
}

/// record の宣言した欄の型と、前の欄を参照する欄の位置。
#[derive(Clone, Debug, Default)]
pub struct RecordFieldTypes {
    /// 宣言した欄の型（篩を含む。宣言の順）。
    pub types: Vec<Ty>,
    /// 前の欄を参照する欄の宣言の位置。この欄の型は依存する引数の型になる。
    pub dependent: Vec<u32>,
}

/// 型の別名の検査済みの値引数と本体（02-05「Output」）。
#[derive(Clone, Debug)]
pub struct AliasDeclTypes {
    /// 値引数の名前と宣言した型。宣言の順に並ぶ。
    pub value_params: Vec<(String, Ty)>,
    /// 展開済みの本体。型・値・範囲パラメータは宣言の番号で保持する。
    pub body: Ty,
}

/// 型検査の出力（02-05「Output」）。表に書く型は型変数を含まない。各段へ渡す表は設計書 02-05「Output」で定める。
#[derive(Debug, Default)]
pub struct TypeckOutput {
    /// 測定の観測用。通常の処理系と交換の出力には含めない。
    #[cfg(test)]
    pub(crate) handler_reinferences: u64,
    pub interval: interval::Report,
    /// 型確定前に収集した Scope の構造入力と先行順番号。
    pub scope_inputs: ScopeInputs,
    /// 呼び出しごとに具体化した範囲の列。呼出し元の範囲パラメータは
    /// `RangeIndex::var` のまま残し、閉じた範囲は `RangeIndex::fixed` にする。
    /// 鍵は、組み込みでは名前の式のノード、利用者の関数と単一対象の組み込みの
    /// 直接の呼び出しでは呼び出しの式のノードである。二つの鍵を一つに揃えるのは
    /// 実行の表現を決める段で行う。
    pub call_ranges: NodeMap<Vec<crate::types::builtin::RangeIndex>>,
    /// 第二級の値である構築器と直接操作。通常の Ty の表へ構築器を載せない。
    pub builders: NodeMap<BuilderDecl>,
    pub builder_ops: NodeMap<BuilderOperation>,
    pub call_plans: NodeMap<CallPlan>,
    pub expr_types: NodeMap<Ty>,
    /// 候補の結合で選んだ `.ite`・`.elseIf` の結合の型（交換の `join` の欄に書く）。
    pub join_guides: NodeMap<Ty>,
    /// 本体ごとの、最終の検査で固定する結合の案内。
    pub(crate) join_guides_by_definition: std::collections::BTreeMap<
        crate::base::BindingId,
        std::collections::HashMap<crate::base::NodeId, Ty>,
    >,
    /// 本体ごとの、推論の型を当てない最初の探査の回で選んだ結合の案内。
    pub(crate) base_join_guides_by_definition: std::collections::BTreeMap<
        crate::base::BindingId,
        std::collections::HashMap<crate::base::NodeId, Ty>,
    >,
    /// else の無い if の真の枝が `return` で終わり、後ろの文へ偽の枝の事実 q を渡すときの、
    /// その `return` の交換の型 `Unit{u | q}`（Lean の `E_IfOnlyFacts`・`B_SeqFacts`）。
    pub exit_return_types: NodeMap<Ty>,
    /// 式の型とは別に、右辺との関係を新たに加えた束縛型を束縛文のノードで持つ。
    pub(crate) related_binding_types: crate::base::NodeMap<crate::types::Ty>,
    pub type_args: NodeMap<TypeArgs>,
    /// 推論で決めた型（次の本体の検査へ渡すための内部の記録）。
    pub(crate) fixed_inference: inference::FixedInference,
    /// 本体ごとの、推論で固定する型。
    pub(crate) fixed_inference_by_definition:
        std::collections::BTreeMap<crate::base::BindingId, inference::FixedInference>,
    /// 推論を試した本体の診断の案内の材料。
    pub(crate) inference_guidance: inference::InferenceGuidance,
    /// 推論を固定した検査で、誤りが残って受理に届かなかった本体。
    pub(crate) inference_failed_definitions: std::collections::BTreeSet<crate::base::BindingId>,
    pub operand_types: NodeMap<Ty>,
    /// 書式の有無によらず、補間の各値の具体化した型。書式と元位置はASTに残す。
    pub interp_types: NodeMap<Ty>,
    pub lambda_effects: NodeMap<EffectSet>,
    pub dicts: NodeMap<Vec<DictExpr>>,
    pub try_kinds: NodeMap<TryInfo>,
    pub handlers: NodeMap<HandleInfo>,
    pub lit_values: NodeMap<ConstValue>,
    pub range_bounds: NodeMap<(ConstValue, ConstValue)>,
    pub decl_types: BindingMap<Scheme>,
    /// 宣言だけの収集で残す、別名の束縛ごとの展開済みの型。
    /// 在庫が未使用の別名の篩も読めるよう、宣言の検査で作ったキャッシュを移す。
    /// 型引数・値引数の束縛は宣言の番号のまま保持し、使用箇所への置換は行わない。
    pub alias_types: BindingMap<Ty>,
    /// 別名の束縛ごとの検査済みの宣言。通常の型検査の出力にも残す。
    pub alias_declarations: BindingMap<AliasDeclTypes>,
    /// 認定した標準宣言の範囲の個数・種類・許容条件。呼び出しごとの列は保持しない。
    pub range_signatures: BindingMap<crate::types::signature::RangeSignature>,
    /// 型検査が残した篩の義務。表に書く型と同じく、確定した型だけを持つ。
    pub refine_obligations: Vec<RefineOutcome>,
    /// `refine_obligations` と同じ番号で並ぶ判定の結果。
    pub refine_results: Vec<refine_check::RefineResult>,
    /// 判定の結果を決めた葉の問い合わせの会計。義務の番号の順に、義務の中は判定の順に並ぶ。
    /// 検査報告の `proofSteps` が読む（設計書 06-01「Non-executing inspection report for main」）。
    pub refine_leaves: Vec<refine_check::LeafRecord>,
    /// 義務の番号の順に並ぶ、選択とは別の会計。
    pub condition_work: Vec<ConditionWork>,
    /// 関数と実装メソッドの束縛ごとの `@proofSteps(n)` の値と元位置。
    pub proof_steps: BindingMap<ProofSteps>,
    /// 問い合わせの有無にかかわらず、本体の検査で選んだ証明の上限と出どころ。
    pub selected_body_proof_steps: BindingMap<crate::proof::query::StepLimit>,
    /// 定数の初期値の検査で選んだ証明の上限と出どころ。
    pub selected_constant_proof_steps: BindingMap<crate::proof::query::StepLimit>,
    used_proof_limit_table: bool,
    /// データ型の束縛ごとの生成判定関数 `isC` の情報。
    pub testers: BindingMap<TesterInfo>,
    /// record の型の束縛ごとの、欄の篩を全体の値の観測へ移した述語。
    pub record_refinements: BindingMap<refine::Pred>,
    /// record の型の束縛ごとの、宣言した欄の型（篩を含む。宣言の順）と、前の欄を
    /// 参照する欄の位置。構成子を値として使う形の依存する引数の型と、構築の欄の
    /// 依存する引数の検査に使う。
    pub record_field_types: BindingMap<RecordFieldTypes>,
    /// トップレベル関数の合併済みの効果と元位置。元の AST の編集範囲とは別に保持する。
    pub effective_effects: BindingMap<crate::types::EffectiveEffects>,
    pub consts: BindingMap<ConstValue>,
    /// 型の表。data・record の定義と構成子の欄を持ち、変性の推論が欄を読む。
    pub adts: AdtTable,
    /// data・record の型引数ごとの変性（Lean の `DataVarianceDecl` の `variances`）。
    /// 標準ライブラリを含む全ての宣言について、推論した列を持つ。
    pub data_variances: BindingMap<Vec<crate::types::variance::Variance>>,
    pub traits: BindingMap<TraitDef>,
    pub impls: NodeMap<ImplDef>,
    /// 届く範囲だけを検査したときに、検査しなかった標準の本体（関数の `FnDecl::id` と実装の
    /// `ImplDecl::id`）。脱糖はこれらの定義を作らない（`reachable` のモジュールの説明）。
    pub skipped_bodies: std::collections::BTreeSet<crate::base::NodeId>,
    pub effects: BindingMap<EffectDef>,
    /// 篩で網羅と判定した `match` の式と `bind` の文の位置。判定の木への変換で、
    /// 値の届かない枝を許す対象を決める（初期の領域が `Plain` でないもの）。
    pub narrowed: std::collections::HashSet<Span>,
    /// `require_main` が真で誤りがなければ `Some`
    pub main: Option<MainInfo>,
}

impl TypeckOutput {
    /// 束縛文の局所の型に関係を新たに加えた場合に、その型を返す
    /// （設計書 02-05「Value terms and binding relations」）。
    pub fn related_binding_type(&self, node: crate::base::NodeId) -> Option<&crate::types::Ty> {
        self.related_binding_types.get(node)
    }

    /// 本体の型検査へ証明の上限の設定表を渡したかを返す。属性が継承値に勝つ場合でも、
    /// 交換の書き出しでは設定表を持たない検査を区別する（設計書 02-05「Decision limits and steps accounting」）。
    pub fn used_proof_limit_table(&self) -> bool {
        self.used_proof_limit_table
    }

    /// 関数または実装メソッドの本体の検査で選んだ証明の上限を返す。
    /// 検査していない本体には値を返さない（設計書 02-05「Decision limits and steps accounting」）。
    pub fn selected_body_proof_steps(
        &self,
        body: crate::base::BindingId,
    ) -> Option<crate::proof::query::StepLimit> {
        self.selected_body_proof_steps.get(body).copied()
    }

    /// 定数の初期値の検査で選んだ証明の上限を返す
    /// （設計書 02-05「Decision limits and steps accounting」）。
    pub fn selected_constant_proof_steps(
        &self,
        constant: crate::base::BindingId,
    ) -> Option<crate::proof::query::StepLimit> {
        self.selected_constant_proof_steps.get(constant).copied()
    }

    /// program の生成や警告の昇格より前に、区間解析の範囲と実消費を集計する。
    pub fn interval_analysis(&self) -> IntervalAnalysis {
        self.interval.summary()
    }
}

use crate::base::SourceTable;
use crate::diag::Diagnostic;
use crate::modules::ModuleTable;
use crate::resolve::ResolveOutput;
use crate::syntax::ast::Module;

/// プログラム全体の型を検査する（02-05「Checking unit and procedure」の手順 1〜5）。`asts` の添字はモジュールの ID の値。
/// `require_main` は `check` と `run` の経路で真、`test` の経路で偽（02-05「Declaration checks」の `main`）。
/// 誤りと警告を診断として返す。誤りがあっても出力を返す。
/// `sources` は読み込みの段のソースの表（`LoadOutput::sources`）。診断に型注釈の綴りを示すのに使う。
/// 呼び出し側は、診断に誤りが一つでもあれば出力を使わない（02-01「Stage progression when errors are found」）。
pub fn typecheck(
    modules: &ModuleTable,
    asts: &[Module],
    sources: &SourceTable,
    resolved: &ResolveOutput,
    require_main: bool,
) -> (TypeckOutput, Vec<Diagnostic>) {
    let mut base = decls::check_recorded(
        modules,
        asts,
        sources,
        resolved,
        require_main,
        decls::BodyCheckOptions {
            bodies: StdlibBodies::All,
            limits: None,
            record_attempts: false,
            candidate_bindings: Vec::new(),
            candidate_probe: false,
            fixed_join_guides: crate::base::NodeMap::new(),
            fixed_inference: Default::default(),
            inference_guidance: Default::default(),
            inference_relation_definitions: std::collections::HashSet::new(),
            #[cfg(feature = "formal-exchange")]
            observations: None,
        },
    );
    let failing = failing_candidate_bindings(&base.0);
    if failing.is_empty() {
        return base;
    }
    let probe = decls::check_recorded(
        modules,
        asts,
        sources,
        resolved,
        require_main,
        decls::BodyCheckOptions {
            bodies: StdlibBodies::All,
            limits: None,
            record_attempts: false,
            candidate_bindings: failing,
            candidate_probe: true,
            fixed_join_guides: crate::base::NodeMap::new(),
            fixed_inference: Default::default(),
            inference_guidance: Default::default(),
            inference_relation_definitions: std::collections::HashSet::new(),
            #[cfg(feature = "formal-exchange")]
            observations: None,
        },
    );
    if probe.0.join_guides.iter().next().is_none()
        && probe.0.fixed_inference.types.is_empty()
        && probe.0.inference_guidance.by_definition.is_empty()
    {
        merge_candidate_work(&probe.0, &mut base.0, false);
        base.1.extend(probe_internal_diagnostics(&probe.1));
        return base;
    }
    let mut checked = decls::check_recorded(
        modules,
        asts,
        sources,
        resolved,
        require_main,
        decls::BodyCheckOptions {
            bodies: StdlibBodies::All,
            limits: None,
            record_attempts: false,
            candidate_bindings: Vec::new(),
            candidate_probe: false,
            fixed_join_guides: probe.0.join_guides.clone(),
            fixed_inference: probe.0.fixed_inference.clone(),
            inference_guidance: probe.0.inference_guidance.clone(),
            inference_relation_definitions: probe
                .0
                .fixed_inference_by_definition
                .keys()
                .copied()
                .collect(),
            #[cfg(feature = "formal-exchange")]
            observations: None,
        },
    );
    if checked.0.inference_failed_definitions.is_empty() {
        merge_candidate_work(&probe.0, &mut checked.0, true);
        checked.1.extend(probe_internal_diagnostics(&probe.1));
        return checked;
    }
    let fixed_inference = successful_inference(&probe.0, &checked.0);
    let inference_guidance = failed_inference_guidance(&probe.0, &checked.0);
    let fixed_join_guides = successful_join_guides(&probe.0, &checked.0);
    let inference_relation_definitions = probe
        .0
        .fixed_inference_by_definition
        .keys()
        .filter(|definition| !checked.0.inference_failed_definitions.contains(definition))
        .copied()
        .collect();
    let failed_definitions = checked.0.inference_failed_definitions.clone();
    let (mut output, mut diagnostics) = decls::check_recorded(
        modules,
        asts,
        sources,
        resolved,
        require_main,
        decls::BodyCheckOptions {
            bodies: StdlibBodies::All,
            limits: None,
            record_attempts: false,
            candidate_bindings: Vec::new(),
            candidate_probe: false,
            fixed_join_guides,
            fixed_inference,
            inference_guidance,
            inference_relation_definitions,
            #[cfg(feature = "formal-exchange")]
            observations: None,
        },
    );
    merge_candidate_work(&probe.0, &mut output, true);
    diagnostics.extend(probe_internal_diagnostics(&probe.1));
    output
        .inference_failed_definitions
        .extend(failed_definitions);
    (output, diagnostics)
}

/// 探査の回の候補の照会を、最終の検査の会計へ本体の順に移す。
fn merge_candidate_work(probe: &TypeckOutput, output: &mut TypeckOutput, before_normal: bool) {
    let mut candidates: std::collections::BTreeMap<crate::base::BindingId, Vec<ConditionWork>> =
        std::collections::BTreeMap::new();
    for work in &probe.condition_work {
        if let Some(binding) = work.candidate_binding {
            candidates.entry(binding).or_default().push(work.clone());
        }
    }
    if candidates.is_empty() {
        return;
    }
    let normal = std::mem::take(&mut output.condition_work);
    let mut merged = Vec::with_capacity(normal.len());
    let binding_of =
        |work: &ConditionWork, output: &TypeckOutput| -> Option<crate::base::BindingId> {
            usize::try_from(work.obligation)
                .ok()
                .and_then(|index| output.refine_obligations.get(index))
                .map(|outcome| outcome.def)
        };
    let mut index = 0;
    while index < normal.len() {
        let binding = binding_of(&normal[index], output);
        let start = index;
        index += 1;
        while index < normal.len() && binding_of(&normal[index], output) == binding {
            index += 1;
        }
        if let Some(binding) = binding
            && let Some(works) = candidates.remove(&binding)
        {
            if before_normal {
                merged.extend(works);
                merged.extend(normal[start..index].iter().cloned());
            } else {
                merged.extend(normal[start..index].iter().cloned());
                merged.extend(works);
            }
        } else {
            merged.extend(normal[start..index].iter().cloned());
        }
    }
    for works in candidates.into_values() {
        merged.extend(works);
    }
    output.condition_work = merged;
}

fn probe_internal_diagnostics(probe: &[crate::diag::Diagnostic]) -> Vec<crate::diag::Diagnostic> {
    probe
        .iter()
        .filter(|diagnostic| diagnostic.kind == crate::diag::ReportKind::Internal)
        .cloned()
        .collect()
}

/// 推論を固定した検査で受理に届かなかった本体を除き、残りにだけ推論の型を適用する。
fn successful_inference(probe: &TypeckOutput, out: &TypeckOutput) -> inference::FixedInference {
    let mut fixed = inference::FixedInference::default();
    for (definition, selection) in &probe.fixed_inference_by_definition {
        if out.inference_failed_definitions.contains(definition) {
            continue;
        }
        fixed
            .types
            .extend(selection.types.iter().map(|(key, ty)| (*key, ty.clone())));
    }
    fixed
}

/// 推論を捨てる本体には、推論の型を当てない最初の探査で選んだ結合の案内を、
/// 残りの本体には推論の型の下で最後に選んだ案内を使う。
fn successful_join_guides(probe: &TypeckOutput, out: &TypeckOutput) -> crate::base::NodeMap<Ty> {
    let mut replaced = std::collections::HashSet::new();
    for definition in &out.inference_failed_definitions {
        if let Some(map) = probe.join_guides_by_definition.get(definition) {
            replaced.extend(map.keys().copied());
        }
    }
    let mut guides = crate::base::NodeMap::new();
    for (node, ty) in probe.join_guides.iter() {
        if !replaced.contains(&node) {
            guides.insert(node, ty.clone());
        }
    }
    for definition in &out.inference_failed_definitions {
        if let Some(map) = probe.base_join_guides_by_definition.get(definition) {
            for (node, ty) in map {
                guides.insert(*node, ty.clone());
            }
        }
    }
    guides
}

/// 推論を捨てる本体の案内では、試した位置のすべてを「示せなかった位置」に含める。
fn failed_inference_guidance(
    probe: &TypeckOutput,
    out: &TypeckOutput,
) -> inference::InferenceGuidance {
    let mut guidance = probe.inference_guidance.clone();
    for definition in &out.inference_failed_definitions {
        if let Some(info) = guidance.by_definition.get_mut(definition) {
            for position in &info.positions {
                if !info.failed_positions.contains(position) {
                    info.failed_positions.push(position.clone());
                }
            }
        }
    }
    guidance
}

fn failing_candidate_bindings(out: &TypeckOutput) -> Vec<crate::base::BindingId> {
    let mut bindings = std::collections::BTreeSet::new();
    for result in &out.refine_results {
        if matches!(result.verdict, refine_check::RefineVerdict::Accepted { .. }) {
            continue;
        }
        if let Some(obligation) = out.refine_obligations.get(result.obligation as usize) {
            bindings.insert(obligation.def);
        }
    }
    bindings.into_iter().collect()
}

/// 本体の所属から引く予算と、判定の試行を記録するかどうか。
pub(crate) struct ProofCheckOptions<'a> {
    pub limits: &'a crate::pipeline::ProofLimits,
    pub(crate) record_attempts: bool,
}

/// `typecheck` と同じだが、標準のモジュールの本体を `bodies` の範囲だけ検査する。
pub(crate) fn typecheck_with(
    modules: &ModuleTable,
    asts: &[Module],
    sources: &SourceTable,
    resolved: &ResolveOutput,
    require_main: bool,
    bodies: StdlibBodies,
    proofs: ProofCheckOptions<'_>,
) -> (TypeckOutput, Vec<Diagnostic>) {
    let ProofCheckOptions {
        limits,
        record_attempts,
    } = proofs;
    let mut base = decls::check_recorded(
        modules,
        asts,
        sources,
        resolved,
        require_main,
        decls::BodyCheckOptions {
            bodies,
            limits: Some(limits),
            record_attempts,
            candidate_bindings: Vec::new(),
            candidate_probe: false,
            fixed_join_guides: crate::base::NodeMap::new(),
            fixed_inference: Default::default(),
            inference_guidance: Default::default(),
            inference_relation_definitions: std::collections::HashSet::new(),
            #[cfg(feature = "formal-exchange")]
            observations: None,
        },
    );
    let failing = failing_candidate_bindings(&base.0);
    if failing.is_empty() {
        return base;
    }
    let probe = decls::check_recorded(
        modules,
        asts,
        sources,
        resolved,
        require_main,
        decls::BodyCheckOptions {
            bodies,
            limits: Some(limits),
            record_attempts,
            candidate_bindings: failing,
            candidate_probe: true,
            fixed_join_guides: crate::base::NodeMap::new(),
            fixed_inference: Default::default(),
            inference_guidance: Default::default(),
            inference_relation_definitions: std::collections::HashSet::new(),
            #[cfg(feature = "formal-exchange")]
            observations: None,
        },
    );
    if probe.0.join_guides.iter().next().is_none()
        && probe.0.fixed_inference.types.is_empty()
        && probe.0.inference_guidance.by_definition.is_empty()
    {
        merge_candidate_work(&probe.0, &mut base.0, false);
        base.1.extend(probe_internal_diagnostics(&probe.1));
        return base;
    }
    let mut checked = decls::check_recorded(
        modules,
        asts,
        sources,
        resolved,
        require_main,
        decls::BodyCheckOptions {
            bodies,
            limits: Some(limits),
            record_attempts,
            candidate_bindings: Vec::new(),
            candidate_probe: false,
            fixed_join_guides: probe.0.join_guides.clone(),
            fixed_inference: probe.0.fixed_inference.clone(),
            inference_guidance: probe.0.inference_guidance.clone(),
            inference_relation_definitions: probe
                .0
                .fixed_inference_by_definition
                .keys()
                .copied()
                .collect(),
            #[cfg(feature = "formal-exchange")]
            observations: None,
        },
    );
    if checked.0.inference_failed_definitions.is_empty() {
        merge_candidate_work(&probe.0, &mut checked.0, true);
        checked.1.extend(probe_internal_diagnostics(&probe.1));
        return checked;
    }
    let fixed_inference = successful_inference(&probe.0, &checked.0);
    let inference_guidance = failed_inference_guidance(&probe.0, &checked.0);
    let fixed_join_guides = successful_join_guides(&probe.0, &checked.0);
    let inference_relation_definitions = probe
        .0
        .fixed_inference_by_definition
        .keys()
        .filter(|definition| !checked.0.inference_failed_definitions.contains(definition))
        .copied()
        .collect();
    let failed_definitions = checked.0.inference_failed_definitions.clone();
    let (mut output, mut diagnostics) = decls::check_recorded(
        modules,
        asts,
        sources,
        resolved,
        require_main,
        decls::BodyCheckOptions {
            bodies,
            limits: Some(limits),
            record_attempts,
            candidate_bindings: Vec::new(),
            candidate_probe: false,
            fixed_join_guides,
            fixed_inference,
            inference_guidance,
            inference_relation_definitions,
            #[cfg(feature = "formal-exchange")]
            observations: None,
        },
    );
    merge_candidate_work(&probe.0, &mut output, true);
    diagnostics.extend(probe_internal_diagnostics(&probe.1));
    output
        .inference_failed_definitions
        .extend(failed_definitions);
    (output, diagnostics)
}

/// 独立交換の照合用に、呼び出しごとの区間解析の記録も返す内部用入口。
/// 通常の型検査と同じ処理を使い、記録先がない呼び出しの確保と予算を増やさない。
#[cfg(feature = "formal-exchange")]
#[doc(hidden)]
pub fn typecheck_with_interval_observations(
    modules: &ModuleTable,
    asts: &[Module],
    sources: &SourceTable,
    resolved: &ResolveOutput,
    require_main: bool,
) -> (TypeckOutput, Vec<Diagnostic>, Vec<serde_json::Value>) {
    typecheck_observed(modules, asts, sources, resolved, require_main, None)
}

/// project の観測でも、通常の検査と同じ予算を使う。
#[cfg(feature = "formal-exchange")]
#[doc(hidden)]
pub fn typecheck_observed(
    modules: &ModuleTable,
    asts: &[Module],
    sources: &SourceTable,
    resolved: &ResolveOutput,
    require_main: bool,
    limits: Option<&crate::pipeline::ProofLimits>,
) -> (TypeckOutput, Vec<Diagnostic>, Vec<serde_json::Value>) {
    let mut observations = Vec::new();
    let mut base = decls::check_recorded(
        modules,
        asts,
        sources,
        resolved,
        require_main,
        decls::BodyCheckOptions {
            bodies: StdlibBodies::All,
            limits,
            record_attempts: false,
            candidate_bindings: Vec::new(),
            candidate_probe: false,
            fixed_join_guides: crate::base::NodeMap::new(),
            fixed_inference: Default::default(),
            inference_guidance: Default::default(),
            inference_relation_definitions: std::collections::HashSet::new(),
            observations: Some(&mut observations),
        },
    );
    let failing = failing_candidate_bindings(&base.0);
    if failing.is_empty() {
        return (base.0, base.1, observations);
    }
    let mut probe_observations = Vec::new();
    let probe = decls::check_recorded(
        modules,
        asts,
        sources,
        resolved,
        require_main,
        decls::BodyCheckOptions {
            bodies: StdlibBodies::All,
            limits,
            record_attempts: false,
            candidate_bindings: failing,
            candidate_probe: true,
            fixed_join_guides: crate::base::NodeMap::new(),
            fixed_inference: Default::default(),
            inference_guidance: Default::default(),
            inference_relation_definitions: std::collections::HashSet::new(),
            observations: Some(&mut probe_observations),
        },
    );
    if probe.0.join_guides.iter().next().is_none()
        && probe.0.fixed_inference.types.is_empty()
        && probe.0.inference_guidance.by_definition.is_empty()
    {
        merge_candidate_work(&probe.0, &mut base.0, false);
        base.1.extend(probe_internal_diagnostics(&probe.1));
        return (base.0, base.1, observations);
    }
    observations.clear();
    let (mut output, mut diagnostics) = decls::check_recorded(
        modules,
        asts,
        sources,
        resolved,
        require_main,
        decls::BodyCheckOptions {
            bodies: StdlibBodies::All,
            limits,
            record_attempts: false,
            candidate_bindings: Vec::new(),
            candidate_probe: false,
            fixed_join_guides: probe.0.join_guides.clone(),
            fixed_inference: probe.0.fixed_inference.clone(),
            inference_guidance: probe.0.inference_guidance.clone(),
            inference_relation_definitions: probe
                .0
                .fixed_inference_by_definition
                .keys()
                .copied()
                .collect(),
            observations: Some(&mut observations),
        },
    );
    if output.inference_failed_definitions.is_empty() {
        merge_candidate_work(&probe.0, &mut output, true);
        diagnostics.extend(probe_internal_diagnostics(&probe.1));
        return (output, diagnostics, observations);
    }
    let fixed_inference = successful_inference(&probe.0, &output);
    let inference_guidance = failed_inference_guidance(&probe.0, &output);
    let fixed_join_guides = successful_join_guides(&probe.0, &output);
    let inference_relation_definitions = probe
        .0
        .fixed_inference_by_definition
        .keys()
        .filter(|definition| !output.inference_failed_definitions.contains(definition))
        .copied()
        .collect();
    let failed_definitions = output.inference_failed_definitions.clone();
    observations.clear();
    let (mut output, mut diagnostics) = decls::check_recorded(
        modules,
        asts,
        sources,
        resolved,
        require_main,
        decls::BodyCheckOptions {
            bodies: StdlibBodies::All,
            limits,
            record_attempts: false,
            candidate_bindings: Vec::new(),
            candidate_probe: false,
            fixed_join_guides,
            fixed_inference,
            inference_guidance,
            inference_relation_definitions,
            observations: Some(&mut observations),
        },
    );
    merge_candidate_work(&probe.0, &mut output, true);
    diagnostics.extend(probe_internal_diagnostics(&probe.1));
    output
        .inference_failed_definitions
        .extend(failed_definitions);
    (output, diagnostics, observations)
}

mod body_map;
mod builders;
mod calls;
mod checked_args;
mod consts;
mod context;
mod decls;
pub(crate) use decls::declarations as collect_declarations;
mod effects;
mod external;
mod generate;
mod inference;
mod interval;

pub use interval::{
    IntervalAnalysis, IntervalBudgetStops, IntervalCoverage, IntervalPhaseStops, IntervalUsage,
};
mod limits;
/// 展開・推論した型の深さの上限（設計書 02-03「Nesting depth」）。比較の道具が、交換の文書の
/// 入れ子の上限を導くために読む。
#[doc(hidden)]
pub const MAX_TYPE_DEPTH: usize = limits::MAX_TYPE_DEPTH;
mod pattern_ext;
mod reachable;
mod records;
mod refinement_check;
mod resolved_index;
mod scope;
// 名前解決も範囲の角括弧の警告を同じ判定で出す（設計書 02-10「Handling warnings」）。
mod scoped_calls;
#[cfg(test)]
mod scoped_calls_tests;
mod source_input;
pub use scope::{
    DEFAULT_NUMBERING_OPERATIONS, DEFAULT_SCOPE_LIMITS, ScopeAcceptError, ScopeAnalysis,
    ScopeArgument, ScopeArgumentSource, ScopeBodyInput, ScopeBound, ScopeBudgetResource,
    ScopeBudgetScope, ScopeCall, ScopeCallFacts, ScopeCap, ScopeCoverFailure, ScopeDeclaration,
    ScopeEntry, ScopeFact, ScopeInputStop, ScopeInputs, ScopeKey, ScopeLimits, ScopeLocal,
    ScopeMetrics, ScopeNumberedInput, ScopeNumberingBudget, ScopeOccurrence, ScopeOrigin,
    ScopeRecord, ScopeRejection, ScopeRequired, ScopeRunKind, ScopeRunSummary, ScopeState,
    ScopeStatement, ScopeValueOrigin,
};
mod solve;
#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub mod test_support;
#[cfg(test)]
mod tests;
mod text;
mod traits;
