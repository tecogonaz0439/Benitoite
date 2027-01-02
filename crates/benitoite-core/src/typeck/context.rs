//! 本体ごとに作って捨てる推論の文脈（設計書 02-05「Checking unit and procedure」）。
mod annotation_inputs;
mod chain;
mod match_slots;
mod resolved_locals;

use super::ConditionAttempt;
use super::body_map::{BodyBindingMap, BodyNodeMap};
use super::candidate_flow::{Candidate, CandidateFlow, FlowNode, add_candidate};
use super::decls::{Decls, Scope, ValueContext};
use super::infer::*;
use super::limits::{BRANCH_FACT_BUILD_LIMIT, FIELD_RELATION_BUILD_LIMIT};
use super::refine_check::{
    ConditionRecorder, LeafRecord, RefineResult, RefineVerdict, WorkFailure,
};
use super::solve::Solver;
use super::{HandleInfo, TryKind};
use super::{OutCtxEntry, RefineOutcome};
use crate::base::{BindingId, ModuleId, NodeId, Span};
use crate::diag::Diagnostic;
use crate::diag::internal::{FaultThread, internal_diagnostic};
use crate::ir::InternalError;
use crate::modules::ModuleKind;
use crate::proof::query::StepLimit;
use crate::syntax::ast::{Block, Expr, Pattern};
use crate::types::refine::{BinderName, ConName, Pred, Sort, Term, TermVar};
use crate::types::variance::{Polarity, Variance};
use crate::types::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// `try` が抜ける関数の境界。診断まで保持して、外側の関数との混同を防ぐ。
#[derive(Clone, Copy)]
pub(super) enum ReturnOwner {
    Function,
    Lambda,
    Placeholder(Span),
}

/// 本体の最後の式の修正案に使う戻り値の情報。
pub(super) struct BodyReturn {
    pub annotated: bool,
    pub ty: ITy,
    pub owner: ReturnOwner,
}

/// 網羅性の後検査に要るパターンとガードの有無だけを保存する。
pub(super) struct MatchInfo {
    pub arms: Vec<MatchArmInfo>,
    pub scrutinee: Span,
    /// 照合する式の位置。判定の木への変換でコア IR の `match` の由来と照合し、
    /// 篩で網羅と判定した `match` を見分ける。
    pub span: Span,
    /// `match` の結果の型。網羅しない診断の機械向けの値に、足す腕の本体の型として示すだけに使う
    pub result: ITy,
}
/// 後検査には分岐の本体やガードの式を保存する必要がない。
pub(super) struct MatchArmInfo {
    pub patterns: Vec<Pattern>,
    pub guarded: bool,
}

/// 型構成子の引数も値の型と区別して覚え、finalize の後にだけ出力へ移す。
#[derive(Clone)]
pub(super) enum IArg {
    Ty(ITy),
    Head(IHead),
}
/// 囲むハンドラの節の情報。
#[derive(Clone)]
pub(super) struct ClauseContext {
    pub failure: bool,
    pub op_ret: ITy,
    pub handle_ty: ITy,
    /// 操作が範囲パラメータを持ち、節の本体を全ての閉じた範囲の具体化について
    /// 検査しているか。範囲の位置の呼び出しを開いた列で扱うかの判断に使う。
    pub rigid_ranges: bool,
}
/// ラムダの中で開いた範囲の組み込みを呼んだ位置。ラムダの宣言した潜在
/// エフェクトが決まってから、そのエフェクトに覆われるかを比べる。
pub(super) struct PendingLambdaOpen {
    pub lambda: NodeId,
    pub callee: EffectSet,
    pub effect_name: String,
    pub span: Span,
}

/// 値の式の引数のスロット。`finish_refine_obligations` で確定した型と値の項から
/// 関係の型 `R(a, t)` を作り、スロットの `Arg` の型と義務の `from` を同じ型にする
/// （設計書 02-05「Value terms and binding relations」）。
pub(super) struct SlotValue {
    /// スロット（呼び出し・リスト・record の式のノードと位置）。
    pub call: NodeId,
    pub index: u32,
    pub candidate: super::refine_value::ValueCandidate,
    /// そのスロットの値の義務の `refine_obligations` の番号（流れが義務を作らなければ None）。
    pub obligation: Option<usize>,
    /// 直接の頭の呼び出しで、値でない構成子の呼出し・record の構成を束縛した関係か。
    /// 真のときだけ、照会がそのスロットを読まなくても関係の節を判定の前提に残す
    /// （Lean の related の候補は束縛した全引数の関係を前提に入れる）。
    pub bound: bool,
}

/// 注釈の無い通常名の束縛。`finish_refine_obligations` で確定した右辺の型 `a` と
/// 値の項 `u` から関係の型 `R(a, u)` を作り、局所の `Binding`、続きの義務と
/// 交換の束縛型で使う（Lean の `S.LetBindingSource.completeLetType`、
/// 設計書 02-05「Value terms and binding relations」）。
pub(super) struct BindingValue {
    /// 左辺や右辺のノードではなく、交換で型を書く束縛文のノード。
    pub(super) node: crate::base::NodeId,
    /// 左辺の変数の束縛。
    pub binding: BindingId,
    /// 型が決まらない場合、参照した位置ではなく右辺の値を診断する。
    pub span: Span,
    /// 右辺の値の式の候補。値の式でなければ記録しない。
    pub candidate: super::refine_value::ValueCandidate,
    /// 右辺の型（関係を導入する前の seed）。
    pub seed: ITy,
    /// 生成の時点で局所の型として使った型（続きの義務の `from` をこれで見分ける）。
    pub local: ITy,
    /// 左辺の変数の `Binding` の値の文脈の節。
    pub context: Option<ValueCtxId>,
}

/// 呼び出しの結果型を外へ閉じるための記録（設計書 02-05「Closing call result types」）。
///
/// 結果型がこの呼び出しの引数のスロット（`ArgSlot`）を参照するとき、期待型の
/// 位置以外では `close_call_result` で閉じた型を外へ出し、期待型の位置では
/// 閉じる前の型を全引数の文脈の下で検査する（Lean の `exprAs`）。
pub(super) struct CallResult {
    /// 閉じる前の結果型（Lean の `valTelInfo` の結果）。
    pub open: ITy,
    /// 署名の位置ごとの、引数の値の式の候補（値の式でなければ None）。
    pub candidates: Vec<Option<super::refine_value::ValueCandidate>>,
}

/// 合流の結果の変数と出どころ（設計書 02-05「Joining types with refinements」。if・match・ハンドラ）。
///
/// 解く段の二つの後戻りの箇所で、出どころを `zonk` して `join_type` の型へ結ぶ
/// （Lean の `joinType`、設計書 02-05「Joining types with refinements」）。
#[derive(Clone)]
pub(super) struct JoinRecord {
    pub var: TyVar,
    pub sources: Vec<JoinSource>,
    /// リストの要素型の合流か。篩を持たない要素でも必ず決める。
    pub list: bool,
    /// リストの式の節点。要素の義務から共通の要素型を引く。
    pub list_node: Option<NodeId>,
    /// 候補の結合を試すか（`.ite`・`.elseIf`・`match`）。ハンドラとリストは試さない。
    pub candidates: bool,
    /// 案内の型を書く `.ite`・`.elseIf`・`match` の節点。
    pub guide_node: Option<NodeId>,
    /// 合流の案内が `match` の結果型として書かれるか。
    pub match_guide: bool,
}

/// 合流の一つの出どころ。値の項は出どころの式の値の候補として持ち、注釈の位置へ
/// 直接流す義務を分けるときに `R(a, t)` の項にする（Lean の `blockAs`・`exprAs`）。
#[derive(Clone)]
pub(super) struct JoinSource {
    pub ty: ITy,
    pub ctx: ValueCtxId,
    /// 出どころの枝の値の文脈（事実を含む）。候補の照会と最後の照会に使う。
    pub branch_ctx: ValueCtxId,
    /// この枝が戻らない（`return`・`Failure.raise`）。候補の照会の対象にしない。
    pub never_returns: bool,
    pub value: Option<super::refine_value::ValueCandidate>,
    pub reason: Reason,
}

/// 閉じる前の呼び出しの結果型と、その閉じた型・全引数の文脈。
struct Closing {
    /// 呼び出しのノード。
    node: NodeId,
    /// 閉じる前の結果型。
    open: Ty,
    /// 閉じた結果型。
    closed: ITy,
    /// 全引数を積んだ後の値の文脈。
    context: ValueCtxId,
    /// 呼び出しの式の位置。直接の流れを、型の一致ではなく出どころの式の
    /// ノードで見分けるために持つ。
    span: Option<Span>,
    /// 結果型の一部（関数の結果・型引数）の対応か。行き先の型（引数の宣言の型など）は
    /// 部分の対応で書き換えない（引数の宣言の型は呼び出しの結果ではない）。
    part: bool,
}

#[derive(Clone, Copy)]
struct BodyProof {
    definition: BindingId,
    limit: StepLimit,
}

/// `or` の条件の木の節（括弧を剥がした形）。`Or` は左右の子の番号を持つ。
#[derive(Clone, Copy, Debug)]
pub enum OrNode {
    /// `or` でない式（その式のノード）。
    Leaf(NodeId),
    /// `lhs or rhs`。
    Or(usize, usize),
}

/// `or` の条件の早い `return` の後へ偽の枝の事実を渡す if の材料。Lean は条件の位置の
/// 篩付きの `or` の版（`CheckInfer` の `.or` の `orType`）を構造的な証明書で作り、偽の枝の
/// 事実から q を示す `.ifOnly` の照会だけを作り、示せなければ事実を渡さない（`E_IfOnly`）。
/// 処理系も q の照会を同じ前提と結論で作り、本体の上限で判定する（`check_exit_or_versions`）。
#[derive(Clone, Debug)]
pub struct ExitOrPlan {
    /// 後ろの文へ渡す事実 q の節。
    pub fact: ValueCtxId,
    /// if の文脈（Lean の `.ifOnly` の Γ・Φ）。
    pub context: ValueCtxId,
    /// 条件の木。子は親より前に積む。
    pub nodes: Vec<OrNode>,
    /// 根の番号。
    pub root: usize,
    /// 条件の位置。
    pub span: Span,
}

/// `check_exit_or_versions` が一つの if の照会を作るときの材料。
struct ExitOrCheck<'a> {
    plan: &'a ExitOrPlan,
    closings: &'a [Closing],
    links: &'a [u32],
    def: BindingId,
    limit: StepLimit,
}

/// `or` の木を辿る深さの上限。木の深さは条件の葉の数で決まり、これを超える条件は
/// 照会を作らずに事実を渡さない（Rust の再帰の深さを抑える。受理を広げない側）。
const EXIT_OR_DEPTH_LIMIT: usize = 256;

/// 照合で束縛した局所の型変数が、照合する値の型のどの型引数かを残す。
#[derive(Clone)]
pub(super) struct PatternSource {
    /// 照合する値の型。
    pub(super) expected: ITy,
    /// 構成子の型。
    pub(super) con: TyCon,
    /// 型引数の番号。
    pub(super) index: usize,
}

/// 一つの本体の推論と後検査の記録。子の走査はエフェクトと戻り値を差し替えられる。
pub(super) struct Body<'a, 'd> {
    pub owner: Option<NodeId>,
    /// 定義の型パラメータの並びを、交換の書き出しの並びへ写す表。実装のメソッドで
    /// だけ並べ替え、それ以外は空（先頭から同じ番号）。
    pub type_order: Vec<usize>,
    /// 定数でも義務が生じるため、区間解析の `owner` とは別に定義と予算を保持する。
    proof: Option<BodyProof>,
    pub scoped_calls: super::scoped_calls::ScopedCalls,
    pub active_scope_call: Option<NodeId>,
    /// いま検査中の呼び出しの直接の頭の名前の式。この名前の式だけが、呼び出しごとの
    /// 範囲の具体化を受ける直接の頭であり、それ以外の位置の値は参照の位置として
    /// 一つの閉じた列に決める（設計書 01-06「Scoped opaque standard types」）。
    pub active_scope_head: Option<NodeId>,
    /// 宣言側の所属。lambda・guard・lazy は同じ Body を使うため、この所属を保つ。
    pub module: ModuleId,
    pub decls: &'a mut Decls<'d>,
    pub scope: Scope,
    pub scheme: Scheme,
    pub solver: Solver,
    pub constraints: Vec<Constraint>,
    /// 義務の位置で見える値の文脈。親を辿ると外側の節になる。
    pub value_contexts: Vec<ValueCtx>,
    pub value_context: Option<ValueCtxId>,
    /// 最後に型付けたブロックの本体で有効だった値の文脈。
    pub last_block_context: Option<ValueCtxId>,
    /// 最後に型付けたブロックの末尾の値を比べる文脈。末尾が束縛の文なら、その束縛を入れる
    /// 直前の文脈であり、末尾が式か空のブロックなら、本体の終わりの文脈である（Lean の
    /// `B_Last`・`B_LastBind`・`.lastPat`）。
    pub last_tail_context: Option<ValueCtxId>,
    /// 結果型を期待型と比べるときに、兄弟の引数のスロットも引けるよう、
    /// 全引数を積んだ後の値の文脈を呼び出しごとに保持する（設計書 02-05「Closing call result types」）。
    pub call_contexts: BodyNodeMap<ValueCtxId>,
    /// 呼び出しのノードごとの、閉じる前の結果型と引数の値の候補（設計書 02-05「Closing call result types」）。
    pub call_results: BodyNodeMap<CallResult>,
    /// 合流の結果の変数と出どころ（if・match・ハンドラ。設計書 02-05「Joining types with refinements」）。
    pub joins: Vec<JoinRecord>,
    /// 合流の変数から `joins` の位置を引く表。後戻りのたびに合流の列を線形に
    /// 探さないために持つ。
    pub join_index: HashMap<u32, usize>,
    /// 今の規則で本体が通る合流に書く案内（呼び出し先の閉じた篩型から作る）。
    pub auto_join_guides: HashMap<NodeId, IRefinedTy>,
    /// まだ型を決めていない合流のうち、最も内側のものの `joins` の位置。
    /// 合流は内側から一巡で決め、決まったものを後戻りのたびに回さない。
    pub join_cursor: usize,
    /// 結果型のスロットを外へ出せず、利用者向けの誤りで断った呼び出しと、その注記。
    /// この呼び出しのスロットを読む義務は、既に断りを出しているので判定しない。
    pub rejected_slot_calls: HashMap<NodeId, &'static str>,
    /// 断りの診断を出した呼び出し。位置が引けないときは、最初に飛ばす義務の位置で出す。
    pub rejected_slot_reported: HashSet<NodeId>,
    /// 呼び出しの引数の義務の行き先の位置（引数の位置と 1 から数えた番号で引く）。
    /// 篩の判定の拒否（E0474）の注記が、呼ばれる関数と引数の名前を示すために使う
    /// （設計書 02-10「Diagnostic codes」）。
    pub refine_arg_positions: HashMap<(Span, u32), super::text::RefinePosition>,
    /// record の構築の全体の篩の葉が読む欄の位置（その欄の値の式の位置で引く）。
    pub refine_field_positions: HashMap<Span, super::text::RefinePosition>,
    /// 結果型を閉じる呼び出しの、名前の頭の束縛（パイプの呼び出しを含む）。結果型の
    /// スロットを外へ出せない呼び出しの注記が、呼ばれる関数の名前を示すために使う。
    pub refine_call_callees: HashMap<NodeId, BindingId>,
    /// 期待型の位置で型付けられる呼び出しのノード（束縛の右辺・`return` の値）。
    /// この位置の呼び出しは、結果型の内側のスロットを Lean の `exprAs` と同じく
    /// 期待型への部分型で検査する（推論の位置では断る）。
    pub expected_calls: HashSet<NodeId>,
    /// 期待型の位置の呼び出しの、期待する型。構成子の型引数を行き先から
    /// 選ぶ既存の規則の材料として、第二相まで保つ（Lean の `E_ConCall`）。
    pub expected_destinations: BodyNodeMap<ITy>,
    /// 生成の時点で解決した位置引数の呼び出しの、篩を持ちうる結果の変数。期待型の
    /// 位置の流れを、この結果の制約の後へ回す（`solve` の `awaiting_calls`。
    /// 設計書 02-05「Closing call result types」）。
    pub eager_refined_results: BTreeSet<u32>,
    /// この本体で作った篩の義務。解く段がまだ無いので、観測と報告に使う。
    pub refine_obligations: Vec<RefineObligation>,
    /// この本体の署名・注釈・義務のいずれかに篩の型が現れたか。
    pub refined_context: bool,
    /// 局所をそのまま返す式とブロックの位置から、参照した束縛を引く。
    pub(super) refine_value_sources: HashMap<Span, BindingId>,
    /// 値の流れの義務ごとの、出どころの束縛。証明に渡す値の項とは別に保つ。
    refine_obligation_sources: HashMap<usize, BindingId>,
    /// 条件の型が解けるまで述語を決めない事実の節（if・else if・guard・and・or）。
    /// 条件の型の変数は生成の時点で決まらないことがあるので、確定した型から
    /// `finish_refine_obligations` で述語を作る（設計書 01-12「Surface checking and acceptance with refinements」）。
    pub pending_facts: Vec<super::refine_ctx::PendingFact>,
    /// 本体の注釈の中で、その場では正しさを決められなかったパターンと、
    /// その位置の値の文脈。義務の判定の前に、事実のそろった文脈で確かめる。
    pub(super) pattern_checks: Vec<(ValueCtxId, super::decls::PendingPattern)>,
    /// 照合で束縛した局所の型変数から、照合する値の型の型引数を引く表。
    #[expect(
        clippy::box_collection,
        reason = "本体の枠を大きくせず必要時にだけ確保する"
    )]
    pub(super) pattern_sources: Option<Box<HashMap<TyVar, PatternSource>>>,
    /// match の腕の事実を、解いた後の型から作るための材料（Lean の `HasArmsQ`）。
    /// 構文の入れ子の `handle` の節の並び（節のノードと型パラメータの数）。交換の書き出しの
    /// `clause_types` と同じ並びで、`erased_ty` の型変数のずれを数える。意味の検査で
    /// 節の範囲を外す処理（guard・部分適用の引数・`try ... die` のメッセージ）は
    /// `clauses` だけを空にするので、この並びは構文字どおりに残す。
    pub syntactic_clauses: Vec<(NodeId, usize)>,
    pub pending_arm_facts: Vec<super::refine_ctx::PendingArmFact>,
    /// 直前に型付けた else の無い if の、ノードと条件の型（`block` が後ろの文の事実に使う）。
    pub last_if_only_condition: Option<(NodeId, ITy, Option<ValueCtxId>)>,
    /// `or` の条件の早い `return` の後へ事実を渡す if の、`or` の版の照会の材料。
    pub exit_or_plans: Vec<ExitOrPlan>,
    /// 腕の事実を後ろの文へ渡す形の match（`exit_match_shape`）の候補と、その事実 q。
    /// 文の並びが候補を置き、`match_expr` がスロットを作れたときに q を残す。
    pub exit_matches: HashMap<NodeId, Pred>,
    /// 結果の型を `refinement(u: Unit) where q` にした match の q と、その型。match のノードを鍵にし、文の
    /// 並びがその match の文の後で取り出す（腕の中の match の文が外の match の q を取らない）。
    pub exit_match_fact: HashMap<NodeId, (Pred, ITy)>,
    /// 結果の型を `refinement(u: Unit) where q` にし、後ろの文へ q を置いた match と、q の節と、その型。
    /// 照合する値のスロットの関係を作れないときに、この形をやめる（`revert_unrelated_exit_matches`）。
    pub exit_match_forms: Vec<(NodeId, ValueCtxId, ITy)>,
    /// 入れ子のラムダごとの、結果型の注釈の型（`return` の期待型として枝へ渡す）。注釈の無い
    /// ラムダは `None` を積む。
    pub lambda_return_expected: Vec<Option<ITy>>,
    /// 後ろの文へ渡した偽の枝の事実の節と、真の枝の終わりの `return` のノード。
    pub exit_facts: Vec<(NodeId, ValueCtxId)>,
    /// 照合する値が（括弧を剥がした後で）局所の変数の match と、その値の候補。
    /// 照合する値のスロットの型に元の変数との関係を付ける（Lean の `.matchE` の `bindValue .related`）。
    pub match_slot_values: Vec<(NodeId, super::refine_value::ValueCandidate)>,
    /// 値の式の引数・リストの要素・record の欄のスロット（設計書 02-05「Value terms and binding relations」）。
    pub slot_values: Vec<SlotValue>,
    /// 束縛した呼び出しの引数の関係を実際に作ったスロット。照会が読まないときも
    /// 前提に残す対象を、直接の値の関係と区別するための印。
    pub bound_slot_relations: HashSet<(NodeId, u32)>,
    /// 直接の頭の呼び出しの評価する引数（Lean の `argPlan` の evaluate）と、
    /// その引数の義務の番号。束縛の関係を作れた呼び出しでは、読まなくても
    /// 前提へ残す集合（`kept_call_slots`）と、義務の主語の表を作る材料にする。
    pub evaluated_slots: Vec<(NodeId, u32, Option<usize>)>,
    /// 束縛の関係を作れた呼び出しについて、照会が読まなくても残すスロット。
    /// 束縛した引数（`bound_slot_relations`）と、その呼び出しの評価する
    /// 引数を含む（Lean の related の候補は評価する全引数を束縛する）。
    pub kept_call_slots: HashSet<(NodeId, u32)>,
    /// 義務の番号から、その義務の主語であるスロット。主語のスロット自身の
    /// `Arg` の節は、その照会へ残さない（関係が二度入るのを防ぐ）。
    pub own_slot_obligations: HashMap<usize, (NodeId, u32)>,
    /// 期待型の下の枝の義務の位置から、枝の末尾の呼び出し。
    /// `mark_expected_call`・`mark_expected_if` が記録する。
    pub branch_tail_calls: HashMap<Span, NodeId>,
    /// 照合する値のスロット（`Arg` の節の `call`）を持つ match の式。
    /// 開発用の試行の記録で、そのスロットを持つ照会を区別するために使う。
    pub match_slot_calls: HashSet<NodeId>,
    /// 展開 `..e` を含むリストの式。要素型を行き先の要素型へ置き換えると、展開の
    /// 側の要素を検査せずにリスト全体を受理してしまうので、要素型を変えない。
    pub spread_lists: HashSet<NodeId>,
    /// リストの式ごとの、明示の要素の義務の番号（値の式でない要素も含む。書いた順）。
    /// 要素の義務を一つでも作れなかったリストは、行き先の要素型へ向け直さない。
    pub list_elements: BTreeMap<NodeId, Vec<Option<usize>>>,
    /// 関係の型を足した義務の、足す前の出どころの型。診断には `R` ではなくこの型を出す。
    pub slot_bases: HashMap<usize, Ty>,
    /// 注釈の無い通常名の束縛。確定した右辺の型と値の項から関係の型を作るための
    /// 記録（設計書 02-05「Value terms and binding relations」）。
    pub binding_values: Vec<BindingValue>,
    pub locals: BodyBindingMap<ITy>,
    pub expr_types: BodyNodeMap<ITy>,
    pub candidate_joins: bool,
    pub candidate_probe: bool,
    /// 囲む関数の署名と本体の注釈から集めた候補の型と由来（型の内側の篩も含む）。
    pub annotation_candidates: Vec<Candidate>,
    /// レコードの構築・更新で実際に書いた欄の宣言の型から集めた候補の型と由来
    /// （型の内側の篩も含む）。構成子の引数の行き先として候補に使う。
    pub constructor_argument_types: Vec<Candidate>,
    /// 集めた候補と由来。結合と推論の位置ごとに流れで絞る。
    pub join_candidates: Vec<Candidate>,
    /// 候補を試す本体でだけ作る、値の流れのグラフ。
    pub candidate_flow: Option<Box<CandidateFlow>>,
    pub fixed_joins: std::sync::Arc<HashMap<NodeId, ITy>>,
    pub source_effects: BodyNodeMap<IEffect>,
    pub expr_spans: HashMap<NodeId, Span>,
    pub call_plans: BodyNodeMap<super::CallPlan>,
    pub named_calls: Vec<super::calls::PendingCall>,
    /// 即座に解決した呼び出しの、注釈の形成に使う結果の外形。制約の解ではない。
    /// まれな読み出しのために本体の枠を増やさない。
    #[expect(
        clippy::box_collection,
        reason = "再帰の枠を増やさず必要時にだけ確保する"
    )]
    pub(super) annotation_results: Option<Box<Vec<(ITy, ITy)>>>,
    /// 位置呼び出しでも、未知の契約を出力前に拒否するための呼ぶ値と位置。
    pub call_contracts: Vec<(ITy, Span, Span)>,
    pub type_args: BodyNodeMap<(Vec<IArg>, Vec<IEffect>)>,
    /// 候補の探査の回で集める推論の材料。本体の枠を大きくしないよう箱に置く。
    pub inference_probe: Option<Box<super::inference::InferenceProbe>>,
    /// 推論の反復の判定の状態。
    pub inference_check: Option<Box<super::inference::InferenceCheckState>>,
    pub operand_types: BodyNodeMap<ITy>,
    pub interp_types: BodyNodeMap<ITy>,
    pub lambda_effects: BodyNodeMap<IEffect>,
    /// コードの探索の検査だけ: `uses` を書いたラムダのノード → 本体のエフェクトの行。`uses` を書いた
    /// ラムダの `lambda_effects` は宣言した固定の集合で行の変数を持たないので、出どころの表はこの行から辿る。
    /// ほかの検査では空のままで、確保しない
    pub ide_lambda_rows: BTreeMap<NodeId, IEffect>,
    pub try_kinds: BodyNodeMap<(TryKind, TryConstraintAction)>,
    pub die_shows: BodyNodeMap<DictExpr>,
    pub die_message_boundary: bool,
    pub handlers: BodyNodeMap<HandleInfo>,
    pub pending_handlers: std::collections::VecDeque<super::effects::PendingHandle<'d>>,
    pub checked_handlers: Vec<super::effects::CheckedHandle<'d>>,
    pub handler_overrides: BTreeMap<NodeId, super::effects::Selection>,
    pub handler_revisions: BTreeMap<NodeId, super::effects::Selection>,
    pub failure_handles: Vec<(NodeId, ITy, Span)>,
    pub clauses: Vec<ClauseContext>,
    /// プレースホルダの展開が継続を隠している間の E0509 の補助。
    pub placeholder_boundary: bool,
    /// 現在の `return` が抜ける境界。診断で戻り値の持ち主を示す。
    pub return_owner: ReturnOwner,
    /// 制約を解く時点で、各 `try` の戻り先の境界を引く。
    pub try_owners: BodyNodeMap<ReturnOwner>,
    /// 節を辿り終えた後の制約の解決でも、操作が宣言した組み込みの制約を引く
    /// （設計書 02-05「Representation of types and effects」）。
    pub clause_params: BodyNodeMap<Vec<TypeParamInfo>>,
    /// 操作の書いた名前と節の位置。剛な型の脱出の診断で出どころを示す。
    pub clause_ops: BodyNodeMap<(String, Span)>,
    /// 節が束縛した範囲パラメータの、宣言の順の名前。剛な範囲変数の脱出の
    /// 診断で、位置の番号ではなく宣言の名前を示す。
    pub clause_range_params: BodyNodeMap<Vec<String>>,
    pub matches: Vec<(MatchInfo, ITy)>,
    pub lambda_returns: Vec<(Block, ITy)>,
    /// `if`・ブロックが全ての経路で戻らないかの、本体の中の一度だけの計算結果。
    pub never_returns_cache: std::cell::RefCell<HashMap<NodeId, bool>>,
    /// いま本体を検査しているラムダのノード（外側から内側の順）。
    /// 開いた範囲の組み込みの呼び出しを、宣言した潜在エフェクトと比べる。
    pub lambda_stack: Vec<NodeId>,
    /// ラムダの宣言した潜在エフェクトが決まってから比べる、開いた範囲の検査。
    pub pending_lambda_opens: Vec<PendingLambdaOpen>,
    /// 分解するパターンの束縛（`Var`・`Wildcard` は必ず照合するので積まない）。
    /// 束縛の文の位置は、判定の木への変換でコア IR の `match` の由来と照合し、
    /// 篩で網羅と判定した束縛を見分けるために持つ。
    pub bindings: Vec<(Pattern, ITy, Span)>,
    pub effect: IEffect,
    pub ret: Option<ITy>,
    pub body_effect: IEffect,
    /// 明示の `uses` を持つラムダの本体で、`Failure.raise` のエラー型引数を
    /// 宣言した失敗の型に結ぶ（Lean の `E_Lam` が本体を宣言した効果の下で型付ける形）。
    pub expected_raise_failures: Option<ITy>,
    pub diagnostics: Vec<Diagnostic>,
    pub return_annotation: Option<Span>,
    /// E0416 の再代入の修正案に使う、比較の文の位置から左辺の名前・右辺の位置への表。
    pub expr_stmts: HashMap<Span, (Span, Span)>,
    /// 最後の式の位置で、本体が要求する戻り値を引く。
    pub body_returns: HashMap<Span, BodyReturn>,
    /// E0416 を報告済みの本体の最後の位置。同じ原因の後検査を抑える。
    pub reported_body_values: HashSet<Span>,
    /// LambdaReturn の理由のブロックの位置から、最後の式の位置への対応。
    pub lambda_body_ends: HashMap<Span, Span>,
    /// 明示の `block` 式の出口。位置・出口の型・入る前の値の文脈。
    /// 出口で文脈に無い局所を負・両方の位置で読む型は、この値が使われなくても断る
    /// （Lean のブロックの出口の閉じ方、設計書 02-05「Closing call result types」）。
    pub(super) block_exits: Vec<(Span, ITy, Option<ValueCtxId>)>,
    /// 文脈に無い局所を示す E0474 を出し済みの局所。ブロックの出口の診断を重ねないために持つ。
    pub(super) absent_locals_reported: HashSet<BindingId>,
}
impl<'a, 'd> Body<'a, 'd> {
    /// 宣言の本体を持たない制約検査の文脈。篩の判定の予算は与えない。
    pub fn new(decls: &'a mut Decls<'d>, module: ModuleId, scope: Scope, scheme: Scheme) -> Self {
        Self::with_proof(decls, module, scope, scheme, None)
    }

    /// 呼び出しやラムダから別の予算を選ばないよう、本体の初期化時に選ぶ
    /// （設計書 02-05「Decision limits and steps accounting」）。
    pub(super) fn for_definition(
        decls: &'a mut Decls<'d>,
        definition: BindingId,
        scope: Scope,
        scheme: Scheme,
    ) -> Result<Self, InternalError> {
        let module = decls
            .resolved
            .bindings
            .get(definition)
            .ok_or_else(|| InternalError {
                stage: "check",
                message: format!("proof budget definition {definition:?} is not a declaration"),
            })?
            .module;
        let type_order = if let Some(crate::resolve::BindingKind::ImplFn { impl_decl }) =
            decls.resolved.bindings.get(definition).map(|b| &b.kind)
            && let Some(implementation) = decls.out.impls.get(*impl_decl)
        {
            let b = implementation.type_params.len();
            let n = scheme.type_params.len();
            match n.checked_sub(b) {
                Some(g) if b > 0 => (g..n).chain(0..g).collect(),
                _ => Vec::new(),
            }
        } else {
            Vec::new()
        };
        let inherited = match decls.proof_limits {
            Some(limits) => crate::pipeline::proof_limit_for_module(limits, decls.modules, module)?,
            // 公開の低水準入口には読み込みの設定表を受け取る引数がない。所属が正しい本体は
            // 従来どおり既定で検査する。設定表を受け取った経路の欠落をここでは補わない。
            None => match decls.modules.get(module).map(|info| info.kind) {
                Some(
                    ModuleKind::Entry
                    | ModuleKind::User
                    | ModuleKind::Package
                    | ModuleKind::Prelude
                    | ModuleKind::Stdlib,
                ) => StepLimit::default_limit(),
                Some(ModuleKind::Config | ModuleKind::PackageConfig) | None => {
                    return Err(InternalError {
                        stage: "check",
                        message: format!("module {module:?} cannot own a body"),
                    });
                }
            },
        };
        let limit =
            super::refine_query::function_limit(&decls.out.proof_steps, definition, inherited)
                .map_err(|error| InternalError {
                    stage: "check",
                    message: format!(
                        "invalid proof step limit for definition {definition:?}: {error:?}"
                    ),
                })?;
        let mut body = Self::with_proof(
            decls,
            module,
            scope,
            scheme,
            Some(BodyProof { definition, limit }),
        );
        body.type_order = type_order;
        Ok(body)
    }

    pub(super) fn refine_owner(&self) -> Option<BindingId> {
        self.proof.map(|proof| proof.definition)
    }

    /// この本体が、推論の型を持つ定義の検査か。
    pub(super) fn has_inference_relation_owner(&self) -> bool {
        self.refine_owner()
            .is_some_and(|id| self.decls.inference_relation_definitions.contains(&id))
    }

    /// 本体の候補の述語を、解く前に制約と文脈の型から集める。
    pub(super) fn inference_probe_mut(&mut self) -> &mut super::inference::InferenceProbe {
        self.inference_probe
            .get_or_insert_with(|| Box::new(super::inference::InferenceProbe::default()))
    }

    /// 期待の型の無いラムダの注釈の無い引数を、探査の回で記録する。
    pub(super) fn note_inference_lambda_param(
        &mut self,
        lambda: NodeId,
        index: usize,
        binding: BindingId,
        ty: &ITy,
        expected_is_none: bool,
        annotated: bool,
    ) {
        if !self.candidate_probe || !expected_is_none || annotated {
            return;
        }
        let Ok(index) = u32::try_from(index) else {
            return;
        };
        let context = self.value_context;
        let ty = ty.clone();
        self.inference_probe_mut()
            .lambda_params
            .push(super::inference::LambdaParamRecord {
                lambda,
                index,
                binding,
                ty,
                context,
            });
    }

    /// 利用者が書いた型（囲む関数の署名と本体の注釈）から、候補の型を由来付きで内側まで集める。
    pub(super) fn record_user_annotation_type(&mut self, ty: &ITy, origin: FlowNode) {
        let mut found = Vec::new();
        collect_join_candidate_ty(ty, &mut found);
        for candidate in found {
            add_candidate(&mut self.annotation_candidates, candidate, origin);
        }
    }

    /// レコードの構築・更新で書いた欄の宣言の型から、構成子の引数の候補を由来付きで内側まで集める。
    pub(super) fn record_constructor_argument_type(&mut self, ty: &ITy, origin: FlowNode) {
        let mut found = Vec::new();
        collect_join_candidate_ty(ty, &mut found);
        for candidate in found {
            add_candidate(&mut self.constructor_argument_types, candidate, origin);
        }
    }

    pub(super) fn collect_join_candidates(&mut self) {
        if !self.candidate_joins {
            return;
        }
        let mut candidates: Vec<Candidate> = Vec::new();
        for candidate in self
            .annotation_candidates
            .iter()
            .chain(&self.constructor_argument_types)
        {
            for origin in &candidate.origins {
                add_candidate(&mut candidates, candidate.ty.clone(), *origin);
            }
        }
        let mut missing_origins = 0usize;
        // 呼ぶ関数の引数の型: 呼び出しの引数の行き先（constraints と refine_obligations）。
        for constraint in &self.constraints {
            let (ty, reason) = match constraint {
                Constraint::Equal {
                    expected, reason, ..
                } => {
                    if matches!(reason.kind, super::infer::ReasonKind::CallArg { index } if index >= 1)
                    {
                        (expected, reason)
                    } else {
                        continue;
                    }
                }
                Constraint::Flow { to, reason, .. } => {
                    if matches!(reason.kind, super::infer::ReasonKind::CallArg { index } if index >= 1)
                    {
                        (to, reason)
                    } else {
                        continue;
                    }
                }
                Constraint::Refine(obligation) => {
                    if matches!(obligation.reason.kind, super::infer::ReasonKind::CallArg { index } if index >= 1)
                    {
                        (&obligation.to, &obligation.reason)
                    } else {
                        continue;
                    }
                }
                Constraint::Base { .. }
                | Constraint::OneOf { .. }
                | Constraint::Equality { .. }
                | Constraint::Key { .. }
                | Constraint::Resource { .. }
                | Constraint::Class { .. }
                | Constraint::Try { .. }
                | Constraint::EffSub { .. } => continue,
            };
            let mut found = Vec::new();
            collect_join_candidate_ty(ty, &mut found);
            if found.is_empty() {
                continue;
            }
            match reason.node {
                Some(node) => {
                    for candidate in found {
                        add_candidate(&mut candidates, candidate, FlowNode::Expr(node));
                    }
                }
                None => missing_origins = missing_origins.saturating_add(1),
            }
        }
        for obligation in &self.refine_obligations {
            if !matches!(obligation.reason.kind, super::infer::ReasonKind::CallArg { index } if index >= 1)
            {
                continue;
            }
            let mut found = Vec::new();
            collect_join_candidate_ty(&obligation.to, &mut found);
            if found.is_empty() {
                continue;
            }
            match obligation.reason.node {
                Some(node) => {
                    for candidate in found {
                        add_candidate(&mut candidates, candidate, FlowNode::Expr(node));
                    }
                }
                None => missing_origins = missing_origins.saturating_add(1),
            }
        }
        // 呼ぶ関数の引数の型: 直接の呼び出しの頭の関数型の引数の型。
        if let Some(probe) = self.inference_probe.as_deref() {
            for (node, ty) in self.expr_types.iter() {
                if !probe.call_head_nodes.contains(&node) {
                    continue;
                }
                if let ITy::Fn(function) = self.solver.zonk(ty) {
                    let names = self.solver.contract_names(&function.contract);
                    for (index, param) in function.params.iter().enumerate() {
                        let mut found = Vec::new();
                        collect_join_candidate_ty(param, &mut found);
                        if found.is_empty() {
                            continue;
                        }
                        let name = names
                            .as_ref()
                            .and_then(|names| names.get(index))
                            .map(String::as_str);
                        match self
                            .candidate_flow
                            .as_deref()
                            .and_then(|flow| flow.call_argument_origin(node, index, name))
                        {
                            Some(argument) => {
                                for candidate in found {
                                    add_candidate(
                                        &mut candidates,
                                        candidate,
                                        FlowNode::Expr(argument),
                                    );
                                }
                            }
                            None => missing_origins = missing_origins.saturating_add(1),
                        }
                    }
                }
            }
        }
        if missing_origins != 0 {
            self.diagnostics.push(internal_diagnostic(
                "check",
                &format!("inference candidate has no origin node at {missing_origins} source(s)"),
                None,
                FaultThread::Stage,
            ));
        }
        if self.candidate_probe {
            self.inference_probe_mut().candidates = candidates.clone();
        }
        self.join_candidates = candidates
            .into_iter()
            .filter(|candidate| match &candidate.ty {
                ITy::Refined(refined) => !refined.pred.has_unbindable_free_value(),
                ITy::Var(_)
                | ITy::Con(..)
                | ITy::Fn(_)
                | ITy::Param(_)
                | ITy::App(..)
                | ITy::Rigid { .. }
                | ITy::Error => false,
            })
            .collect();
    }

    /// 直接の呼出しで、宣言の引数の型が同じ型引数を含む二つの引数について、
    /// 片方の式の型の内側の篩が既存の候補と同じ述語で、その候補の由来が片方の
    /// 式へ流れ込む元か流れる先にあるなら、もう片方の式をその候補の由来に足す。
    /// 新しい候補は作らない。由来は反復の初めに写したものを使い、増える限り
    /// 反復して順によらない結果にする。
    pub(super) fn add_shared_argument_origins(&mut self) {
        if !self.candidate_probe {
            return;
        }
        let mut transfers: Vec<(ITy, NodeId, NodeId)> = Vec::new();
        let mut related_by_argument: BTreeMap<NodeId, BTreeSet<FlowNode>> = BTreeMap::new();
        {
            let Some(probe) = self.inference_probe.as_deref() else {
                return;
            };
            let Some(flow) = self.candidate_flow.as_deref() else {
                return;
            };
            for (node, head_ty) in self.expr_types.iter() {
                if !probe.call_head_nodes.contains(&node) {
                    continue;
                }
                let Some(binding) = self.decls.reference(node) else {
                    continue;
                };
                let scheme = self.decls.out.decl_types.get(binding);
                if scheme.is_some_and(|scheme| scheme.type_params.is_empty()) {
                    continue;
                }
                let head_zonked = self.solver.zonk(head_ty);
                let ITy::Fn(function) = &head_zonked else {
                    continue;
                };
                let names = self.solver.contract_names(&function.contract);
                let param_sets: Vec<BTreeSet<u32>> = if let Some(scheme) = scheme {
                    if scheme.params.len() < 2 {
                        continue;
                    }
                    scheme
                        .params
                        .iter()
                        .map(|ty| {
                            let mut params = BTreeSet::new();
                            collect_ty_type_params(ty, &mut params);
                            params
                        })
                        .collect()
                } else {
                    if function.params.len() < 2 {
                        continue;
                    }
                    function
                        .params
                        .iter()
                        .map(|ty| {
                            let mut params = BTreeSet::new();
                            collect_ity_type_params(ty, &mut params);
                            params
                        })
                        .collect()
                };
                let origin_at = |index: usize| {
                    flow.call_argument_origin(
                        node,
                        index,
                        names
                            .as_ref()
                            .and_then(|names| names.get(index))
                            .map(String::as_str),
                    )
                };
                for (i, params_i) in param_sets.iter().enumerate() {
                    let shares_any = param_sets.iter().enumerate().any(|(j, params_j)| {
                        j != i && params_i.iter().any(|param| params_j.contains(param))
                    });
                    if !shares_any {
                        continue;
                    }
                    let Some(argument_i) = origin_at(i) else {
                        continue;
                    };
                    let Some(type_i) = self.expr_types.get(argument_i) else {
                        continue;
                    };
                    let mut found = Vec::new();
                    collect_join_candidate_ty(&self.solver.zonk(type_i), &mut found);
                    if found.is_empty() {
                        continue;
                    }
                    related_by_argument
                        .entry(argument_i)
                        .or_insert_with(|| flow.related(&[FlowNode::Expr(argument_i)]));
                    for (j, params_j) in param_sets.iter().enumerate() {
                        if i == j || !params_i.iter().any(|param| params_j.contains(param)) {
                            continue;
                        }
                        let Some(argument_j) = origin_at(j) else {
                            continue;
                        };
                        for refined in &found {
                            transfers.push((refined.clone(), argument_i, argument_j));
                        }
                    }
                }
            }
        }
        if transfers.is_empty() {
            return;
        }
        let mut changed = true;
        while changed {
            changed = false;
            let join_snapshot: Vec<Vec<FlowNode>> = self
                .join_candidates
                .iter()
                .map(|candidate| candidate.origins.clone())
                .collect();
            let probe_snapshot: Vec<Vec<FlowNode>> = self
                .inference_probe
                .as_deref()
                .map(|probe| {
                    probe
                        .candidates
                        .iter()
                        .map(|candidate| candidate.origins.clone())
                        .collect()
                })
                .unwrap_or_default();
            let mut join_pending: BTreeMap<usize, Vec<FlowNode>> = BTreeMap::new();
            let mut probe_pending: BTreeMap<usize, Vec<FlowNode>> = BTreeMap::new();
            for (ty, argument_i, argument_j) in &transfers {
                let Some(related) = related_by_argument.get(argument_i) else {
                    continue;
                };
                let origin = FlowNode::Expr(*argument_j);
                for (index, candidate) in self.join_candidates.iter().enumerate() {
                    if same_refinement_predicate(&candidate.ty, ty)
                        && join_snapshot
                            .get(index)
                            .is_some_and(|origins| origins.iter().any(|o| related.contains(o)))
                        && !candidate.origins.contains(&origin)
                    {
                        join_pending.entry(index).or_default().push(origin);
                    }
                }
                if let Some(probe) = self.inference_probe.as_deref() {
                    for (index, candidate) in probe.candidates.iter().enumerate() {
                        if same_refinement_predicate(&candidate.ty, ty)
                            && probe_snapshot
                                .get(index)
                                .is_some_and(|origins| origins.iter().any(|o| related.contains(o)))
                            && !candidate.origins.contains(&origin)
                        {
                            probe_pending.entry(index).or_default().push(origin);
                        }
                    }
                }
            }
            if join_pending.is_empty() && probe_pending.is_empty() {
                break;
            }
            for (index, candidate) in self.join_candidates.iter_mut().enumerate() {
                if let Some(additions) = join_pending.remove(&index) {
                    for origin in additions {
                        if !candidate.origins.contains(&origin) {
                            candidate.origins.push(origin);
                            changed = true;
                        }
                    }
                }
            }
            if let Some(probe) = self.inference_probe.as_mut() {
                for (index, candidate) in probe.candidates.iter_mut().enumerate() {
                    if let Some(additions) = probe_pending.remove(&index) {
                        for origin in additions {
                            if !candidate.origins.contains(&origin) {
                                candidate.origins.push(origin);
                                changed = true;
                            }
                        }
                    }
                }
            }
        }
    }

    /// 本体の推論の位置（呼び出しの型引数と、期待の型の無いラムダの注釈の無い引数）と、
    /// それぞれの位置に当てられる候補の項を集める。
    pub(super) fn collect_inference_positions(
        &mut self,
    ) -> Vec<super::inference::InferencePosition> {
        let mut flow_errors = 0usize;
        let positions = {
            let Some(probe) = self.inference_probe.as_deref() else {
                return Vec::new();
            };
            let mut positions: Vec<super::inference::InferencePosition> = Vec::new();
            let mut push_position = |key: super::inference::InferenceKey,
                                     label: String,
                                     core: ITy,
                                     core_ty: crate::types::Ty,
                                     context: Option<ValueCtxId>,
                                     span: Option<Span>| {
                let line = span.and_then(|span| {
                    self.decls
                        .sources
                        .get(span.file)
                        .map(|source| source.line_col(span.start).line)
                });
                let label = match line {
                    Some(line) => format!("{label} on line {line}"),
                    None => label,
                };
                let (at, missing) = match key {
                    super::inference::InferenceKey::TypeArg { node, .. } => match self
                        .candidate_flow
                        .as_deref()
                        .and_then(|flow| flow.type_arg_position(node).map(|at| (flow, at)))
                    {
                        Some((flow, at)) => (Some(flow.related(&at)), false),
                        None => (None, true),
                    },
                    super::inference::InferenceKey::LambdaParam { lambda, index } => {
                        match self.candidate_flow.as_deref().and_then(|flow| {
                            flow.lambda_param_position(lambda, index)
                                .map(|node| (flow, node))
                        }) {
                            Some((flow, node)) => (Some(flow.related(&[node])), false),
                            None => (None, true),
                        }
                    }
                };
                if missing {
                    flow_errors = flow_errors.saturating_add(1);
                }
                let related = at.unwrap_or_default();
                let local_sorts = self.guide_local_sorts(context);
                let mut terms: Vec<super::inference::InferenceTerm> = Vec::new();
                for candidate in &probe.candidates {
                    if !candidate
                        .origins
                        .iter()
                        .any(|origin| related.contains(origin))
                    {
                        continue;
                    }
                    let ITy::Refined(refined) = &candidate.ty else {
                        continue;
                    };
                    let base = self.solver.zonk(&refined.base);
                    if base.has_refinement()
                        || base != core
                        || !super::refine_ctx::auto_guide_formation_ok(
                            &self.decls.out.adts,
                            &core_ty,
                            refined.as_ref(),
                            &local_sorts,
                        )
                    {
                        continue;
                    }
                    let mut leaves = Vec::new();
                    crate::types::refine::extend_conjuncts(&mut leaves, &refined.pred);
                    for leaf in leaves {
                        if leaf == crate::types::refine::Pred::True
                            || terms.iter().any(|term| term.predicate == leaf)
                        {
                            continue;
                        }
                        let display = self.with_refine_names(|names| {
                            crate::types::show_refinement_pred_in(
                                &leaf,
                                &refined.binder.0,
                                names,
                                &[],
                            )
                            .unwrap_or_else(|| format!("{leaf:?}"))
                        });
                        terms.push(super::inference::InferenceTerm {
                            predicate: leaf,
                            binder: refined.binder.clone(),
                            display,
                            active: true,
                        });
                    }
                }
                if terms.is_empty() {
                    return;
                }
                let probe_binder = crate::types::refine::BinderName(format!(
                    "__infer_position_{}",
                    positions.len()
                ));
                positions.push(super::inference::InferencePosition {
                    key,
                    label,
                    core_ty,
                    probe_binder,
                    terms,
                    span,
                });
            };
            for (node, (args, _)) in self.type_args.iter() {
                if !probe.call_head_nodes.contains(&node) {
                    continue;
                }
                let Some(binding) = self.decls.reference(node) else {
                    continue;
                };
                let Some(scheme) = self.decls.out.decl_types.get(binding) else {
                    continue;
                };
                if self.decls.resolved.externals.get(binding).is_some()
                    || self.decls.index.failure_raise() == Some(binding)
                {
                    continue;
                }
                let Some(binding_name) = self
                    .decls
                    .resolved
                    .bindings
                    .get(binding)
                    .map(|info| info.name.clone())
                else {
                    continue;
                };
                let context = probe.type_arg_contexts.get(&node).copied().flatten();
                for (index, argument) in args.iter().enumerate() {
                    let super::context::IArg::Ty(ty) = argument else {
                        continue;
                    };
                    let Some(param) = scheme.type_params.get(index) else {
                        continue;
                    };
                    if param.builtin.is_some()
                        || scheme
                            .class_constraints
                            .iter()
                            .any(|constraint| usize::try_from(constraint.param).ok() == Some(index))
                    {
                        continue;
                    }
                    if let Some(variable) = super::inference::variable_of(ty)
                        && self.solver.layer_excluded_vars.contains(&variable)
                    {
                        continue;
                    }
                    let zonked = self.solver.zonk(ty);
                    if matches!(zonked, ITy::Refined(_))
                        || self.solver.unresolved_type(&zonked)
                        || self.solver.contains_error(&zonked)
                    {
                        continue;
                    }
                    let core_ty = self.solver.finalize(&zonked, self.decls.resolved);
                    if core_ty.has_refinement() || super::decls::sort_of_ty(&core_ty).is_none() {
                        continue;
                    }
                    let Some(index_u32) = u32::try_from(index).ok() else {
                        continue;
                    };
                    let span = self.expr_spans.get(&node).copied().or_else(|| {
                        self.decls
                            .resolved
                            .bindings
                            .get(binding)
                            .and_then(|info| info.span)
                    });
                    push_position(
                        super::inference::InferenceKey::TypeArg {
                            node,
                            index: index_u32,
                        },
                        format!(
                            "type argument {} of `{binding_name}`",
                            index.saturating_add(1)
                        ),
                        zonked,
                        core_ty,
                        context,
                        span,
                    );
                }
            }
            for record in &probe.lambda_params {
                let zonked = self.solver.zonk(&record.ty);
                if matches!(zonked, ITy::Refined(_))
                    || self.solver.unresolved_type(&zonked)
                    || self.solver.contains_error(&zonked)
                {
                    continue;
                }
                let core_ty = self.solver.finalize(&zonked, self.decls.resolved);
                if core_ty.has_refinement() || super::decls::sort_of_ty(&core_ty).is_none() {
                    continue;
                }
                let name = self
                    .decls
                    .resolved
                    .bindings
                    .get(record.binding)
                    .map_or_else(|| "parameter".to_owned(), |info| format!("`{}`", info.name));
                let span = self
                    .decls
                    .resolved
                    .bindings
                    .get(record.binding)
                    .and_then(|info| info.span)
                    .or_else(|| self.expr_spans.get(&record.lambda).copied());
                push_position(
                    super::inference::InferenceKey::LambdaParam {
                        lambda: record.lambda,
                        index: record.index,
                    },
                    format!("parameter {name} of lambda"),
                    zonked,
                    core_ty,
                    record.context,
                    span,
                );
            }
            positions
        };
        if flow_errors != 0 {
            self.diagnostics.push(internal_diagnostic(
                "check",
                &format!("inference position has no flow node at {flow_errors} position(s)"),
                None,
                FaultThread::Stage,
            ));
        }
        positions
    }

    /// 推論の反復の一回分の義務を、推論に関わるものだけ・一つの上限を分け合って
    /// 判定し、失敗した結論の候補を位置ごとに除く。
    pub(super) fn evaluate_inference(
        &mut self,
        state: &mut super::inference::InferenceLoop,
    ) -> super::inference::InferenceStepResult {
        use super::inference::InferenceStepResult;
        let results_start = self.decls.out.refine_results.len();
        let diagnostics_before = self.diagnostics.len();
        state.round_start_active = state
            .positions
            .iter()
            .map(|position| position.terms.iter().map(|term| term.active).collect())
            .collect();
        let binders = state.probe_binders();
        self.inference_check = Some(Box::new(super::inference::InferenceCheckState {
            binders: binders.clone(),
            remaining: state.remaining,
            exhausted: false,
        }));
        let condition_work_start = self.decls.out.condition_work.len();
        if let Some((def, limit, closings)) = self.prepare_refine_obligations() {
            self.check_refine_obligations(def, limit, &closings);
        }
        let inference_work = self
            .decls
            .out
            .condition_work
            .split_off(condition_work_start);
        let mut leaf_recorder =
            super::refine_check::ConditionRecorder::new(self.decls.record_attempts, true);
        let inference_diagnostics = self.diagnostics.split_off(diagnostics_before);
        for diagnostic in inference_diagnostics {
            if diagnostic.kind == crate::diag::ReportKind::Internal {
                self.decls.diagnostics.push(diagnostic);
            }
        }
        let Some(mode) = self.inference_check.take() else {
            self.finish_inference_work(inference_work, leaf_recorder);
            return InferenceStepResult::Stopped;
        };
        state.remaining = mode.remaining;
        if mode.exhausted {
            self.finish_inference_work(inference_work, leaf_recorder);
            state.exhausted = true;
            return InferenceStepResult::Exhausted;
        }
        let results: Vec<_> = self
            .decls
            .out
            .refine_results
            .get(results_start..)
            .unwrap_or(&[])
            .to_vec();
        let mut newly_removed = false;
        let mut stopped = false;
        let mut exhausted = state.remaining.value == 0
            && results
                .iter()
                .any(|result| Self::inference_query_cut_off(&result.verdict));
        if !exhausted {
            for result in results {
                if matches!(result.verdict, RefineVerdict::Accepted { .. }) {
                    continue;
                }
                let Some(outcome) = usize::try_from(result.obligation)
                    .ok()
                    .and_then(|index| self.decls.out.refine_obligations.get(index))
                    .cloned()
                else {
                    stopped = true;
                    break;
                };
                let active_before = state.active_count();
                let outcome_kind = self.attribute_inference_failure(
                    &outcome,
                    &result.verdict,
                    state,
                    &mut leaf_recorder,
                );
                if matches!(
                    outcome_kind,
                    super::inference::InferenceFailureOutcome::Removed
                ) && state.active_count() < active_before
                {
                    newly_removed = true;
                }
                match outcome_kind {
                    super::inference::InferenceFailureOutcome::Removed => {}
                    super::inference::InferenceFailureOutcome::Stop => {
                        stopped = true;
                        break;
                    }
                    super::inference::InferenceFailureOutcome::Exhausted => {
                        exhausted = true;
                        break;
                    }
                }
            }
        }
        let work_failed = self.finish_inference_work(inference_work, leaf_recorder);
        if work_failed {
            return InferenceStepResult::Stopped;
        }
        if exhausted {
            state.exhausted = true;
            return InferenceStepResult::Exhausted;
        }
        if stopped {
            return InferenceStepResult::Stopped;
        }
        if newly_removed {
            InferenceStepResult::Continue
        } else {
            InferenceStepResult::Converged
        }
    }

    fn finish_inference_work(
        &mut self,
        mut works: Vec<super::ConditionWork>,
        recorder: super::refine_check::ConditionRecorder,
    ) -> bool {
        let mut failed = false;
        match recorder.finish(0) {
            Ok(work) if work.queries > 0 => works.push(work),
            Ok(_) => {}
            Err(failure) => {
                let reason = match failure {
                    super::refine_check::WorkFailure::Overflow => {
                        "candidate inference leaf work exceeds u64"
                    }
                    super::refine_check::WorkFailure::Rejected(_) => {
                        "candidate inference leaf proof was rejected"
                    }
                };
                self.decls.diagnostics.push(internal_diagnostic(
                    "check",
                    reason,
                    None,
                    FaultThread::Stage,
                ));
                failed = true;
            }
        }
        self.record_inference_candidate_work(works);
        failed
    }

    fn record_inference_candidate_work(&mut self, works: Vec<super::ConditionWork>) {
        let Some(binding) = self.refine_owner() else {
            // 候補の探査は proof のある本体にだけ走るので、ここへ来ることは無い。
            self.decls.diagnostics.push(internal_diagnostic(
                "check",
                "inference candidate work has no owner",
                None,
                FaultThread::Stage,
            ));
            return;
        };
        let queries = works
            .iter()
            .fold(0u64, |total, work| total.saturating_add(work.queries));
        if queries == 0 {
            return;
        }
        let total_used = works
            .iter()
            .fold(0u64, |total, work| total.saturating_add(work.total_used));
        let attempts = if self.decls.record_attempts {
            Some(
                works
                    .iter()
                    .filter_map(|work| work.attempts.as_ref())
                    .flat_map(|attempts| attempts.iter().cloned())
                    .collect(),
            )
        } else {
            None
        };
        let location = self
            .decls
            .resolved
            .bindings
            .get(binding)
            .and_then(|info| info.span)
            .or_else(|| {
                works.iter().find_map(|work| {
                    usize::try_from(work.obligation)
                        .ok()
                        .and_then(|index| self.decls.out.refine_obligations.get(index))
                        .map(|outcome| outcome.reason.span)
                })
            });
        let Some(location) = location else {
            self.decls.diagnostics.push(internal_diagnostic(
                "check",
                "inference candidate work has no source location",
                None,
                FaultThread::Stage,
            ));
            return;
        };
        self.decls.out.condition_work.push(super::ConditionWork {
            obligation: 0,
            total_used,
            queries,
            attempts,
            candidate_binding: Some(binding),
            candidate_location: Some(location),
        });
    }

    /// 証明の照会そのものが手数の上限で打ち切られたか。
    fn inference_query_cut_off(verdict: &RefineVerdict) -> bool {
        matches!(
            verdict,
            RefineVerdict::NotProved { outcome, .. }
                if matches!(
                    outcome.decision,
                    crate::proof::outcome::Decision::Unknown(
                        crate::proof::outcome::UnknownReason::StepsExhausted
                    )
                )
        )
    }

    /// 推論の失敗した義務から、結論に現れる候補の項を特定して除く。
    fn attribute_inference_failure(
        &mut self,
        outcome: &RefineOutcome,
        verdict: &RefineVerdict,
        state: &mut super::inference::InferenceLoop,
        recorder: &mut super::refine_check::ConditionRecorder,
    ) -> super::inference::InferenceFailureOutcome {
        use super::inference::InferenceFailureOutcome;
        match verdict {
            RefineVerdict::NotProved { site, .. } => {
                let failing_site = if *site == u32::MAX {
                    None
                } else {
                    super::refine_check::failing_site(
                        outcome,
                        &self.decls.out.data_variances,
                        *site,
                    )
                };
                let target = match &failing_site {
                    Some(site) => match &site.to {
                        Ty::Refined(refined) => Some((
                            refined.binder().clone(),
                            refined.pred().clone(),
                            refined.base().clone(),
                        )),
                        Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => {
                            None
                        }
                    },
                    None => match &outcome.to {
                        Ty::Refined(refined) => Some((
                            refined.binder().clone(),
                            refined.pred().clone(),
                            refined.base().clone(),
                        )),
                        Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => {
                            None
                        }
                    },
                };
                let Some((binder, predicate, base)) = target else {
                    return InferenceFailureOutcome::Stop;
                };
                let Some(position) = state.position_index_by_binder(&binder.0) else {
                    return InferenceFailureOutcome::Stop;
                };
                let mut leaves = Vec::new();
                crate::types::refine::extend_conjuncts(&mut leaves, &predicate);
                if leaves.is_empty() {
                    return InferenceFailureOutcome::Stop;
                }
                let counterexample = match verdict {
                    RefineVerdict::NotProved { outcome: proof, .. } => match &proof.decision {
                        crate::proof::outcome::Decision::Refuted(counterexample) => {
                            Some(counterexample.clone())
                        }
                        crate::proof::outcome::Decision::Proved { .. }
                        | crate::proof::outcome::Decision::Unproved(_)
                        | crate::proof::outcome::Decision::Unknown(_)
                        | crate::proof::outcome::Decision::Rejected(_) => None,
                    },
                    RefineVerdict::Mismatch(_)
                    | RefineVerdict::QueryFailed(_)
                    | RefineVerdict::Accepted { .. } => None,
                };
                let mut failed_leaves = Vec::new();
                if leaves.len() == 1 {
                    let Some(leaf) = leaves.first().cloned() else {
                        return InferenceFailureOutcome::Stop;
                    };
                    if state.positions.get(position).is_some_and(|entry| {
                        entry.terms.iter().enumerate().any(|(index, term)| {
                            term.predicate == leaf && state.active_at_round_start(position, index)
                        })
                    }) {
                        failed_leaves.push(leaf);
                    } else {
                        return InferenceFailureOutcome::Stop;
                    }
                } else {
                    for leaf in leaves {
                        let already_removed = state.positions.get(position).is_some_and(|entry| {
                            entry
                                .terms
                                .iter()
                                .any(|term| term.predicate == leaf && !term.active)
                        });
                        if already_removed {
                            failed_leaves.push(leaf);
                            continue;
                        }
                        let mut evaluated = None;
                        if let Some(counterexample) = &counterexample {
                            // 型の葉の照会は自己を Bound(0) として割り当てに含めるため、
                            // そのまま評価できる。値の経路の頂上の葉（u32::MAX）は自己を
                            // 値の項に開いた照会なので、反例の値で自己を束ねてから評価する。
                            let eval_leaf = if *site == u32::MAX
                                && let Some(value) = outcome.value.as_ref()
                            {
                                leaf.bind(&crate::types::refine::ValueEnv {
                                    images: vec![Some(value.clone())],
                                    shift_rest: 0,
                                })
                            } else {
                                leaf.clone()
                            };
                            let eval_limit = state.limit.value.min(state.remaining.value);
                            if eval_limit == 0 {
                                state.exhausted = true;
                                return InferenceFailureOutcome::Exhausted;
                            }
                            let (result, usage, _) = crate::proof::steps::with_meter(
                                eval_limit,
                                crate::proof::steps::NoRecord,
                                |meter| {
                                    crate::proof::closed::eval_pred_realized(
                                        &eval_leaf,
                                        &counterexample.assignment,
                                        crate::proof::steps::Phase::Realize,
                                        meter,
                                    )
                                },
                            );
                            state.remaining.value =
                                state.remaining.value.saturating_sub(usage.used);
                            match result {
                                Ok(value) => evaluated = value,
                                Err(crate::proof::steps::ProofStop::StepsExhausted) => {
                                    state.exhausted = true;
                                    return InferenceFailureOutcome::Exhausted;
                                }
                                Err(
                                    crate::proof::steps::ProofStop::Malformed
                                    | crate::proof::steps::ProofStop::CoefficientRepresentation,
                                ) => {}
                            }
                        }
                        let proved = match evaluated {
                            Some(proved) => proved,
                            None => {
                                let limit = StepLimit {
                                    value: state.limit.value.min(state.remaining.value),
                                    source: state.limit.source,
                                };
                                if limit.value == 0 {
                                    state.exhausted = true;
                                    return InferenceFailureOutcome::Exhausted;
                                }
                                let before_used = recorder.total_used();
                                let mut leaf_cut_off = false;
                                let proved = if let Some(site) = &failing_site {
                                    let leaf_site = super::refine_check::SubtypeSite {
                                        binders: site.binders.clone(),
                                        kind: site.kind,
                                        from: site.from.clone(),
                                        to: Ty::refined(base.clone(), binder.clone(), leaf.clone()),
                                    };
                                    recorder.begin_attempt(
                                        outcome,
                                        &outcome.ctx,
                                        &self.match_slot_calls,
                                    );
                                    match super::refine_check::decide_site_query_recorded(
                                        outcome,
                                        &leaf_site,
                                        &self.decls.out.adts,
                                        limit,
                                        recorder,
                                    ) {
                                        Ok(result) => {
                                            leaf_cut_off = matches!(
                                                result.decision,
                                                crate::proof::outcome::Decision::Unknown(
                                                    crate::proof::outcome::UnknownReason::StepsExhausted
                                                )
                                            );
                                            matches!(
                                                result.decision,
                                                crate::proof::outcome::Decision::Proved { .. }
                                            )
                                        }
                                        Err(error) => {
                                            self.decls.diagnostics.push(internal_diagnostic(
                                                "check",
                                                &format!("inference leaf query failed: {error:?}"),
                                                None,
                                                FaultThread::Stage,
                                            ));
                                            return InferenceFailureOutcome::Stop;
                                        }
                                    }
                                } else {
                                    let leaf_outcome = RefineOutcome {
                                        to: Ty::refined(base.clone(), binder.clone(), leaf.clone()),
                                        ..outcome.clone()
                                    };
                                    recorder.begin_attempt(
                                        &leaf_outcome,
                                        &leaf_outcome.ctx,
                                        &self.match_slot_calls,
                                    );
                                    let (verdict, _) = super::refine_check::check_outcome_recorded(
                                        &leaf_outcome,
                                        &self.decls.out.data_variances,
                                        &self.decls.out.adts,
                                        limit,
                                        super::ConditionAttempt::Full,
                                        recorder,
                                    );
                                    match &verdict {
                                        RefineVerdict::Accepted { .. } => true,
                                        RefineVerdict::NotProved { outcome, .. } => {
                                            leaf_cut_off = matches!(
                                                outcome.decision,
                                                crate::proof::outcome::Decision::Unknown(
                                                    crate::proof::outcome::UnknownReason::StepsExhausted
                                                )
                                            );
                                            false
                                        }
                                        RefineVerdict::Mismatch(_) => false,
                                        RefineVerdict::QueryFailed(error) => {
                                            self.decls.diagnostics.push(internal_diagnostic(
                                                "check",
                                                &format!("inference leaf query failed: {error:?}"),
                                                None,
                                                FaultThread::Stage,
                                            ));
                                            return InferenceFailureOutcome::Stop;
                                        }
                                    }
                                };
                                let used = recorder.total_used().saturating_sub(before_used);
                                state.remaining.value = state.remaining.value.saturating_sub(used);
                                if leaf_cut_off && state.remaining.value == 0 {
                                    state.exhausted = true;
                                    return InferenceFailureOutcome::Exhausted;
                                }
                                proved
                            }
                        };
                        if !proved {
                            failed_leaves.push(leaf);
                        }
                    }
                }
                let start_active = state
                    .round_start_active
                    .get(position)
                    .cloned()
                    .unwrap_or_default();
                let mut any = false;
                for leaf in failed_leaves {
                    if let Some(entry) = state.positions.get_mut(position) {
                        for (index, term) in entry.terms.iter_mut().enumerate() {
                            if term.predicate == leaf
                                && start_active.get(index).copied().unwrap_or(false)
                            {
                                term.active = false;
                                any = true;
                            }
                        }
                    }
                }
                if any {
                    InferenceFailureOutcome::Removed
                } else {
                    InferenceFailureOutcome::Stop
                }
            }
            RefineVerdict::Mismatch(_) => {
                if remove_mismatch_candidates(outcome, &self.decls.out.data_variances, state) {
                    InferenceFailureOutcome::Removed
                } else {
                    InferenceFailureOutcome::Stop
                }
            }
            RefineVerdict::QueryFailed(_) | RefineVerdict::Accepted { .. } => {
                InferenceFailureOutcome::Stop
            }
        }
    }

    /// 固定する型引数の型が、利用者の注釈として書ける形（全ての篩の層の sort と記号が
    /// 正しく、自由な局所がその位置の文脈に見える）かを確かめる。
    fn presolved_type_formation_ok(&self, ty: &ITy, context: Option<ValueCtxId>) -> bool {
        let local_sorts = self.guide_local_sorts(context);
        let mut pending = vec![self.solver.zonk(ty)];
        while let Some(ty) = pending.pop() {
            match ty {
                ITy::Refined(refined) => {
                    let base = self.solver.finalize(&refined.base, self.decls.resolved);
                    if !super::refine_ctx::auto_guide_formation_ok(
                        &self.decls.out.adts,
                        &base,
                        &refined,
                        &local_sorts,
                    ) {
                        return false;
                    }
                    pending.push(self.solver.zonk(&refined.base));
                }
                ITy::Con(_, args, _) | ITy::App(_, args) => {
                    for argument in &args {
                        pending.push(self.solver.zonk(argument));
                    }
                }
                ITy::Fn(function) => {
                    for parameter in &function.params {
                        pending.push(self.solver.zonk(parameter));
                    }
                    pending.push(self.solver.zonk(&function.ret));
                    for failure in &function.effect.failures {
                        pending.push(self.solver.zonk(failure));
                    }
                }
                ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
            }
        }
        true
    }

    /// 推論の位置とは別に、最初の解で決まった型引数を集める。推論の位置の型だけを
    /// 推論で変え、それ以外の型引数は最初の解の型（篩型ならその型、そうでなければ核心）で
    /// 固定する。既定化の印・制約・既にある層の決定を推論で動かさないためである。
    /// 注釈として形成できない型・その位置に見えない局所を読む型は固定しない。
    pub(super) fn collect_presolved_type_args(
        &self,
    ) -> Vec<(super::inference::InferenceKey, crate::types::Ty)> {
        let Some(probe) = self.inference_probe.as_deref() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (node, (args, _)) in self.type_args.iter() {
            if !probe.call_head_nodes.contains(&node) {
                continue;
            }
            let Some(binding) = self.decls.reference(node) else {
                continue;
            };
            let Some(scheme) = self.decls.out.decl_types.get(binding) else {
                continue;
            };
            if self.decls.resolved.externals.get(binding).is_some()
                || self.decls.index.failure_raise() == Some(binding)
            {
                continue;
            }
            let context = probe.type_arg_contexts.get(&node).copied().flatten();
            for (index, argument) in args.iter().enumerate() {
                let super::context::IArg::Ty(ty) = argument else {
                    continue;
                };
                let Some(param) = scheme.type_params.get(index) else {
                    continue;
                };
                if param.builtin.is_some()
                    || scheme
                        .class_constraints
                        .iter()
                        .any(|constraint| usize::try_from(constraint.param).ok() == Some(index))
                {
                    continue;
                }
                let zonked = self.solver.zonk(ty);
                if self.solver.unresolved_type(&zonked) || self.solver.contains_error(&zonked) {
                    continue;
                }
                if !self.presolved_type_formation_ok(&zonked, context) {
                    continue;
                }
                let Some(index) = u32::try_from(index).ok() else {
                    continue;
                };
                let ty = self.solver.finalize(&zonked, self.decls.resolved);
                out.push((super::inference::InferenceKey::TypeArg { node, index }, ty));
            }
        }
        out
    }

    /// 型が推論の位置の一意の束縛子を持つ篩型を含むか。
    fn ty_mentions_inference(&self, ty: &ITy, binders: &HashSet<String>) -> bool {
        fn visit(solver: &Solver, ty: &ITy, binders: &HashSet<String>) -> bool {
            let ty = solver.zonk(ty);
            match ty {
                ITy::Refined(refined) => {
                    binders.contains(&refined.binder.0) || visit(solver, &refined.base, binders)
                }
                ITy::Con(_, args, _) | ITy::App(_, args) => {
                    args.iter().any(|arg| visit(solver, arg, binders))
                }
                ITy::Fn(function) => {
                    function
                        .params
                        .iter()
                        .any(|arg| visit(solver, arg, binders))
                        || visit(solver, &function.ret, binders)
                        || function
                            .effect
                            .failures
                            .iter()
                            .any(|arg| visit(solver, arg, binders))
                }
                ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => false,
            }
        }
        visit(&self.solver, ty, binders)
    }

    /// 義務の型と値が、推論の位置の束縛子を持つ型を参照するか。
    /// 文脈の鎖のうち、義務が読む局所とその局所の型が読む局所だけを辿る。
    fn obligation_mentions_inference(
        &self,
        obligation: &RefineObligation,
        binders: &HashSet<String>,
    ) -> bool {
        if self.ty_mentions_inference(&obligation.from, binders)
            || self.ty_mentions_inference(&obligation.to, binders)
        {
            return true;
        }
        let mut pending_locals = Vec::new();
        collect_ty_locals(&obligation.from, &mut pending_locals);
        collect_ty_locals(&obligation.to, &mut pending_locals);
        let mut pending_slots = Vec::new();
        collect_ty_slots(&obligation.from, &mut pending_slots);
        collect_ty_slots(&obligation.to, &mut pending_slots);
        if let Some(value) = &obligation.value {
            collect_term_locals(value, &mut pending_locals);
            collect_term_slots(value, &mut pending_slots);
        }
        let chain = self.value_context_chain_refs(obligation.ctx);
        let mut binding_types: HashMap<BindingId, &ITy> = HashMap::new();
        let mut arg_types: HashMap<(NodeId, u32), &ITy> = HashMap::new();
        for entry in chain {
            match entry {
                ValueCtxEntry::Binding { binding, ty } => {
                    binding_types.entry(*binding).or_insert(ty);
                }
                ValueCtxEntry::Arg {
                    call, index, ty, ..
                } => {
                    arg_types.entry((*call, *index)).or_insert(ty);
                }
                ValueCtxEntry::Fact { .. } => {}
            }
        }
        let mut seen_locals = HashSet::new();
        let mut seen_slots = HashSet::new();
        loop {
            let mut progressed = false;
            while let Some(binding) = pending_locals.pop() {
                if !seen_locals.insert(binding) {
                    continue;
                }
                let Some(ty) = binding_types.get(&binding).copied() else {
                    continue;
                };
                if self.ty_mentions_inference(ty, binders) {
                    return true;
                }
                collect_ty_locals(ty, &mut pending_locals);
                collect_ty_slots(ty, &mut pending_slots);
                progressed = true;
            }
            while let Some(slot) = pending_slots.pop() {
                if !seen_slots.insert(slot) {
                    continue;
                }
                let Some(ty) = arg_types.get(&slot).copied() else {
                    continue;
                };
                if self.ty_mentions_inference(ty, binders) {
                    return true;
                }
                collect_ty_locals(ty, &mut pending_locals);
                collect_ty_slots(ty, &mut pending_slots);
                progressed = true;
            }
            if !progressed {
                return false;
            }
        }
    }

    /// 候補の結合を、枝の事実・腕の事実・束縛の関係を実体化した後の型と文脈で選ぶ。
    pub(super) fn select_candidate_joins(&mut self) -> HashMap<NodeId, Ty> {
        if !self.candidate_joins || self.joins.is_empty() {
            return HashMap::new();
        }
        let closings = self.close_call_results();
        self.resolve_pending_facts(&closings, BRANCH_FACT_BUILD_LIMIT);
        self.finish_match_slot_values(FIELD_RELATION_BUILD_LIMIT);
        self.resolve_pending_arm_facts();
        self.finish_slot_values(FIELD_RELATION_BUILD_LIMIT);
        self.finish_binding_values(FIELD_RELATION_BUILD_LIMIT);
        let Some(limit) = self.solver.join_limit(self) else {
            return HashMap::new();
        };
        let Some(binding) = self.refine_owner() else {
            // 候補の探査は proof のある本体にだけ走るので、ここへ来ることは無い。
            self.decls.diagnostics.push(internal_diagnostic(
                "check",
                "candidate join work has no owner",
                None,
                FaultThread::Stage,
            ));
            return HashMap::new();
        };
        let mut fixed = HashMap::new();
        let mut chosen = HashMap::new();
        let record_attempts = self.decls.record_attempts;
        let mut candidate_work = Vec::new();
        let mut work_errors = Vec::new();
        let joins = self.joins.clone();
        for record in &joins {
            if !record.candidates {
                continue;
            }
            // 今の規則の結合の型が頂上に篩を持てば、候補で置き換えない
            // （置き換えると今の篩を落とす）。
            if matches!(self.solver.zonk(&ITy::Var(record.var)), ITy::Refined(_)) {
                continue;
            }
            let node = record.guide_node;
            let mut recorder = ConditionRecorder::new(record_attempts, true);
            let candidate =
                super::refine_ctx::candidate_join_type(self, record, limit, &chosen, &mut recorder);
            match recorder.finish(0) {
                Ok(work) if work.queries > 0 => {
                    let location = node
                        .and_then(|node| self.expr_spans.get(&node).copied())
                        .or_else(|| record.sources.first().map(|source| source.reason.span));
                    match location {
                        Some(location) => {
                            candidate_work.push(super::ConditionWork {
                                candidate_binding: Some(binding),
                                candidate_location: Some(location),
                                ..work
                            });
                        }
                        None => work_errors
                            .push(String::from("candidate join work has no source location")),
                    }
                }
                Ok(_) => {}
                Err(failure) => {
                    let message = match failure {
                        WorkFailure::Overflow => "candidate join work exceeds u64".to_owned(),
                        WorkFailure::Rejected(reason) => {
                            format!(
                                "candidate join proof rejected on a discarded query: {reason:?}"
                            )
                        }
                    };
                    work_errors.push(message);
                }
            }
            if let Some(candidate) = candidate {
                let ty = self.solver.finalize(&candidate, self.decls.resolved);
                let it = lift(&ty);
                chosen.insert(record.var.0, it.clone());
                if let Some(node) = node {
                    fixed.insert(node, ty);
                }
            }
        }
        for message in work_errors {
            self.decls.diagnostics.push(internal_diagnostic(
                "check",
                &message,
                None,
                FaultThread::Stage,
            ));
        }
        self.decls.out.condition_work.extend(candidate_work);
        fixed
    }

    pub(super) fn proof_limit(&self) -> Option<StepLimit> {
        self.proof.map(|proof| proof.limit)
    }

    fn with_proof(
        decls: &'a mut Decls<'d>,
        module: ModuleId,
        scope: Scope,
        scheme: Scheme,
        proof: Option<BodyProof>,
    ) -> Self {
        let mut solver = Solver::default();
        if decls.ide {
            solver.keep_effect_constraints();
        }
        // 標準ライブラリの本体も、利用者の本体と同じく三段に分けて解き、由来を記録する
        // （設計書 02-05「Constraint solving」）。本体を持たない設定ファイルの種類だけを除く。
        solver.skip_provenance = !decls
            .modules
            .get(module)
            .is_some_and(|info| super::generate::decides_refinements(info.kind));
        let effect = solver.fresh_effect();
        let ret = Some(lift(&scheme.ret));
        let refined_context =
            scheme.params.iter().any(|t| t.has_refinement()) || scheme.ret.has_refinement();
        let fixed_joins = std::sync::Arc::clone(&decls.fixed_join_guides);
        let candidate_joins =
            proof.is_some_and(|proof| decls.candidate_bindings.contains(&proof.definition));
        let candidate_probe = candidate_joins && decls.candidate_probe;
        Self {
            owner: None,
            type_order: Vec::new(),
            proof,
            scoped_calls: super::scoped_calls::ScopedCalls::default(),
            active_scope_call: None,
            active_scope_head: None,
            module,
            decls,
            scope,
            scheme,
            solver,
            constraints: vec![],
            value_contexts: vec![],
            value_context: None,
            last_block_context: None,
            last_tail_context: None,
            call_contexts: BodyNodeMap::default(),
            call_results: BodyNodeMap::default(),
            joins: vec![],
            join_index: HashMap::new(),
            auto_join_guides: HashMap::new(),
            join_cursor: 0,
            rejected_slot_calls: HashMap::new(),
            rejected_slot_reported: HashSet::new(),
            refine_arg_positions: HashMap::new(),
            refine_field_positions: HashMap::new(),
            refine_call_callees: HashMap::new(),
            expected_calls: HashSet::new(),
            expected_destinations: BodyNodeMap::default(),
            eager_refined_results: BTreeSet::new(),
            refine_obligations: vec![],
            refined_context,
            refine_value_sources: HashMap::new(),
            refine_obligation_sources: HashMap::new(),
            pending_facts: vec![],
            pattern_checks: Vec::new(),
            pattern_sources: None,
            syntactic_clauses: Vec::new(),
            pending_arm_facts: Vec::new(),
            last_if_only_condition: None,
            exit_or_plans: Vec::new(),
            exit_matches: HashMap::new(),
            exit_match_fact: HashMap::new(),
            exit_match_forms: Vec::new(),
            lambda_return_expected: Vec::new(),
            exit_facts: Vec::new(),
            match_slot_values: Vec::new(),
            slot_values: vec![],
            bound_slot_relations: HashSet::new(),
            evaluated_slots: Vec::new(),
            kept_call_slots: HashSet::new(),
            own_slot_obligations: HashMap::new(),
            branch_tail_calls: HashMap::new(),
            match_slot_calls: HashSet::new(),
            spread_lists: HashSet::new(),
            list_elements: BTreeMap::new(),
            slot_bases: HashMap::new(),
            binding_values: vec![],
            locals: BodyBindingMap::default(),
            expr_types: BodyNodeMap::default(),
            candidate_joins,
            candidate_probe,
            annotation_candidates: vec![],
            constructor_argument_types: vec![],
            join_candidates: vec![],
            candidate_flow: None,
            fixed_joins,
            source_effects: BodyNodeMap::default(),
            expr_spans: HashMap::new(),
            call_plans: BodyNodeMap::default(),
            named_calls: vec![],
            annotation_results: None,
            call_contracts: vec![],
            type_args: BodyNodeMap::default(),
            inference_probe: None,
            inference_check: None,
            operand_types: BodyNodeMap::default(),
            interp_types: BodyNodeMap::default(),
            lambda_effects: BodyNodeMap::default(),
            ide_lambda_rows: BTreeMap::new(),
            try_kinds: BodyNodeMap::default(),
            die_shows: BodyNodeMap::default(),
            die_message_boundary: false,
            handlers: BodyNodeMap::default(),
            pending_handlers: std::collections::VecDeque::new(),
            checked_handlers: vec![],
            handler_overrides: BTreeMap::new(),
            handler_revisions: BTreeMap::new(),
            failure_handles: vec![],
            clauses: vec![],
            placeholder_boundary: false,
            return_owner: ReturnOwner::Function,
            try_owners: BodyNodeMap::default(),
            clause_params: BodyNodeMap::default(),
            clause_ops: BodyNodeMap::default(),
            clause_range_params: BodyNodeMap::default(),
            matches: vec![],
            lambda_returns: vec![],
            lambda_stack: vec![],
            pending_lambda_opens: vec![],
            bindings: vec![],
            body_effect: effect.clone(),
            effect,
            expected_raise_failures: None,
            ret,
            diagnostics: vec![],
            return_annotation: None,
            expr_stmts: HashMap::new(),
            body_returns: HashMap::new(),
            never_returns_cache: std::cell::RefCell::new(HashMap::new()),
            reported_body_values: HashSet::new(),
            lambda_body_ends: HashMap::new(),
            block_exits: vec![],
            absent_locals_reported: HashSet::new(),
        }
    }
    /// 本体の診断では、剛な型の名前と未確定の型の表示を全経路で揃える。
    pub fn show_type(&self, ty: &ITy) -> String {
        self.show_type_with(&self.solver, ty)
    }
    /// 一つの診断に現れる複数の型には、同じ剛な型の表示名を使う。
    pub fn show_types<const N: usize>(&self, tys: [&ITy; N]) -> [String; N] {
        let mut names = self.type_param_names();
        let mut indices = BTreeMap::new();
        let qualified = self.qualified_type_names(&self.solver, &tys);
        tys.map(|ty| {
            self.show_type_qualified(&self.solver, ty, &mut names, &mut indices, &qualified)
        })
    }
    /// 解決中には solver が本体から取り出されているため、その状態で表示する。
    pub(super) fn show_type_with(&self, solver: &Solver, ty: &ITy) -> String {
        self.show_type_named(
            solver,
            ty,
            &mut self.type_param_names(),
            &mut BTreeMap::new(),
        )
    }
    /// 外側の型パラメータの名前を、本文と注記の共通の表の先頭に置く。
    pub(super) fn type_param_names(&self) -> Vec<String> {
        self.scheme
            .type_params
            .iter()
            .map(|p| p.name.clone())
            .collect()
    }
    /// 範囲の添字を、本体の宣言の名前で表示する。節が束縛した剛な範囲の
    /// 変数は、節の操作が宣言した範囲パラメータの名前で示す。
    pub(super) fn range_index_suffix(&self, index: &crate::types::builtin::RangeIndex) -> String {
        index.suffix_in(&self.range_param_names(), &self.clause_range_names())
    }

    /// 機械向けの範囲変数の名前にも、型の表示と同じ名前の表を使う（設計書 02-10「Displaying types」）。
    pub(super) fn diagnostic_scope_variable(
        &self,
        index: &crate::types::builtin::RangeIndex,
    ) -> crate::types::RangeVariableName {
        index.range_variable_name(&self.range_param_names(), &self.clause_range_names())
    }

    /// この本体の剛な節が束縛した範囲パラメータの名前と節の操作の名前。型の表示が
    /// 節の範囲変数を宣言の名前で示し、外の関数の範囲変数と区別するために使う。
    pub(super) fn clause_range_names(&self) -> Vec<crate::types::ClauseRangeNames> {
        self.clause_range_params
            .iter()
            .map(|(clause, params)| crate::types::ClauseRangeNames {
                clause,
                operation: self
                    .clause_ops
                    .get(clause)
                    .map_or_else(|| "_".to_owned(), |(name, _)| name.clone()),
                params: params.clone(),
            })
            .collect()
    }

    /// この本体を宣言した関数・操作の範囲パラメータの名前（宣言の順）。
    ///
    /// 範囲変数の番号は宣言ごとに振るので、表示する本体の宣言から名前を引く。
    /// 名前の無い範囲変数（ほかの宣言のもの・節の剛な範囲の変数）は内部表示のまま
    /// にする（設計書 02-05「Diagnostic codes for refinement checking」）。
    pub(super) fn range_param_names(&self) -> Vec<String> {
        let Some(owner) = self.owner else {
            return Vec::new();
        };
        self.decls.resolved.range_param_names(owner)
    }
    /// 注記と本文の型に、呼び出し側が保持する共通の名前の表を使う。
    pub(super) fn show_type_named(
        &self,
        solver: &Solver,
        t: &ITy,
        names: &mut Vec<String>,
        indices: &mut BTreeMap<(NodeId, u32), u32>,
    ) -> String {
        self.show_type_qualified(
            solver,
            t,
            names,
            indices,
            &self.qualified_type_names(solver, &[t]),
        )
    }
    pub(super) fn show_type_qualified(
        &self,
        solver: &Solver,
        t: &ITy,
        names: &mut Vec<String>,
        indices: &mut BTreeMap<(NodeId, u32), u32>,
        qualified: &BTreeMap<crate::types::TyCon, String>,
    ) -> String {
        self.show_type_qualified_with_bounds(solver, t, names, indices, qualified, &[])
    }
    /// 関数の引数を指す `Bound` を引数の名前にして型を描く。部分適用の失敗の型が
    /// 固定の引数を読むことを、利用者の書いた名前で示すために使う。
    pub(super) fn show_type_with_bounds(
        &self,
        solver: &Solver,
        t: &ITy,
        bounds: &[&str],
    ) -> String {
        let mut names = self.type_param_names();
        let mut indices = BTreeMap::new();
        let qualified = self.qualified_type_names(solver, &[t]);
        self.show_type_qualified_with_bounds(
            solver,
            t,
            &mut names,
            &mut indices,
            &qualified,
            bounds,
        )
    }
    fn show_type_qualified_with_bounds(
        &self,
        solver: &Solver,
        t: &ITy,
        names: &mut Vec<String>,
        indices: &mut BTreeMap<(NodeId, u32), u32>,
        qualified: &BTreeMap<crate::types::TyCon, String>,
        bounds: &[&str],
    ) -> String {
        let mut ty = solver.diagnostic_type(t);
        self.name_rigid_types(&mut ty, names, indices);
        let range_params = self.range_param_names();
        let clause_ranges = self.clause_range_names();
        ty.show_qualified_with_bounds(
            &TyNames {
                bindings: &self.decls.resolved.bindings,
                adts: &self.decls.out.adts,
                effects: &self.decls.out.effects,
                type_params: names,
                effect_params: &self.scheme.effect_params,
                range_params: &range_params,
                clause_ranges: &clause_ranges,
            },
            qualified,
            bounds,
        )
    }

    /// 本文・注記を作る前に全型を集め、同じ短名の異なる宣言だけを修飾する
    /// （設計書 02-10「Displaying types」）。型の同一性と prelude の判定には使わない。
    pub(super) fn qualified_type_names(
        &self,
        solver: &Solver,
        tys: &[&ITy],
    ) -> BTreeMap<crate::types::TyCon, String> {
        use crate::types::TyCon;
        let mut by_name: BTreeMap<String, std::collections::BTreeSet<TyCon>> = BTreeMap::new();
        let mut pending = tys
            .iter()
            .map(|t| solver.diagnostic_type(t))
            .collect::<Vec<_>>();
        while let Some(ty) = pending.pop() {
            match ty {
                Ty::Con(con, args, _) => {
                    let name = Ty::Con(con, vec![], crate::types::builtin::RangeIndex::TOP).show(
                        &TyNames {
                            bindings: &self.decls.resolved.bindings,
                            adts: &self.decls.out.adts,
                            effects: &self.decls.out.effects,
                            type_params: &[],
                            effect_params: &[],
                            range_params: &[],
                            clause_ranges: &[],
                        },
                    );
                    by_name.entry(name).or_default().insert(con);
                    pending.extend(args);
                }
                Ty::Fn(f) => {
                    pending.extend(f.params);
                    pending.push(f.ret);
                    pending.extend(f.effects.failures);
                }
                Ty::App(_, args) => pending.extend(args),
                // 型の頭は基で決まり、述語に型構成子は現れない。
                Ty::Refined(r) => pending.push(r.base().clone()),
                Ty::Param(_) | Ty::Rigid { .. } => {}
            }
        }
        let mut result = BTreeMap::new();
        for (short, cons) in by_name.into_iter().filter(|(_, cons)| cons.len() > 1) {
            for con in cons {
                let module = match con {
                    TyCon::Adt(id) | TyCon::External(id) => {
                        self.decls.resolved.bindings.get(id).map(|b| b.module)
                    }
                    TyCon::Builtin(_) => None,
                };
                let prefix = module
                    .and_then(|m| self.decls.modules.get(m))
                    .map(|m| {
                        let mut aliases = self
                            .decls
                            .modules
                            .get(self.module)
                            .into_iter()
                            .flat_map(|m| &m.imports)
                            .filter(|link| link.target == Some(m.id))
                            .filter_map(|link| {
                                self.decls
                                    .asts
                                    .iter()
                                    .flat_map(|a| &a.imports)
                                    .find(|i| i.id == link.decl)
                            })
                            .filter_map(|i| i.alias.as_ref().map(|a| a.text.clone()))
                            .collect::<Vec<_>>();
                        aliases.sort_by(|a, b| {
                            a.chars().count().cmp(&b.chars().count()).then(a.cmp(b))
                        });
                        aliases.into_iter().next().unwrap_or_else(|| {
                            if m.kind == crate::modules::ModuleKind::Entry {
                                super::text::MAIN_MODULE.into()
                            } else if m.kind == crate::modules::ModuleKind::Prelude
                                && m.name.0.last() == Some(&short)
                            {
                                super::text::STANDARD_PACKAGE.into()
                            } else {
                                m.name.dotted()
                            }
                        })
                    })
                    .unwrap_or_else(|| super::text::STANDARD_PACKAGE.into());
                result.insert(con, format!("{prefix}.{short}"));
            }
        }
        result
    }

    pub(super) fn type_declaration_notes(
        &self,
        diagnostic: &mut Diagnostic,
        qualified: &BTreeMap<crate::types::TyCon, String>,
    ) {
        use crate::types::TyCon;
        for (con, name) in qualified {
            if qualified.values().filter(|other| *other == name).count() < 2 {
                continue;
            }
            let (TyCon::Adt(id) | TyCon::External(id)) = con else {
                continue;
            };
            if let Some(span) = self.decls.resolved.bindings.get(*id).and_then(|b| b.span)
                && let Some(source) = self.decls.sources.get(span.file)
            {
                let pos = source.line_col(span.start);
                diagnostic.notes.push(super::text::type_declaration(
                    name,
                    source.name(),
                    pos.line,
                    pos.column,
                ));
            }
        }
    }
    /// 型の深さは検査の上限で抑えられる。同じ節の同じ型パラメータには同じ番号を使い、
    /// 外側の関数の型パラメータと区別する（設計書 02-05「Error reporting and continuing checking」）。
    pub(super) fn name_rigid_types(
        &self,
        ty: &mut Ty,
        names: &mut Vec<String>,
        indices: &mut BTreeMap<(NodeId, u32), u32>,
    ) {
        match ty {
            Ty::Rigid { clause, index } => {
                let key = (*clause, *index);
                let n = if let Some(n) = indices.get(&key) {
                    *n
                } else if let Some(p) = self
                    .clause_params
                    .get(*clause)
                    .and_then(|ps| usize::try_from(*index).ok().and_then(|i| ps.get(i)))
                    && let Ok(n) = u32::try_from(names.len())
                {
                    let mut name = p.name.clone();
                    if names.contains(&name) {
                        let op = self
                            .clause_ops
                            .get(*clause)
                            .map_or("_", |(op, _)| op.as_str());
                        name = format!("{op}.{}", p.name);
                        // 同名の操作の別の節が一つの診断に現れても区別する。
                        let base = name.clone();
                        let mut suffix = 2_u32;
                        while names.contains(&name) {
                            name = format!("{base}#{suffix}");
                            suffix = suffix.saturating_add(1);
                        }
                    }
                    names.push(name);
                    indices.insert(key, n);
                    n
                } else {
                    u32::MAX
                };
                *ty = Ty::Param(n);
            }
            // 述語に剛な型は現れないので、基の型だけを名前付けし直す。正規形を保つため、
            // 基を持ち主ごと取り出して `Ty::refined` で作り直す。
            Ty::Refined(_) => {
                let replaced = std::mem::replace(ty, Ty::Param(u32::MAX));
                let Ty::Refined(refined) = replaced else {
                    *ty = replaced;
                    return;
                };
                let (mut base, binder, pred) = (*refined).into_parts();
                self.name_rigid_types(&mut base, names, indices);
                *ty = Ty::refined_shared(base, binder, pred);
            }
            Ty::Con(_, args, _) | Ty::App(_, args) => {
                for t in args {
                    self.name_rigid_types(t, names, indices);
                }
            }
            Ty::Fn(f) => {
                for t in &mut f.params {
                    self.name_rigid_types(t, names, indices);
                }
                self.name_rigid_types(&mut f.ret, names, indices);
                for t in &mut f.effects.failures {
                    self.name_rigid_types(t, names, indices);
                }
            }
            Ty::Param(_) => {}
        }
    }
    pub fn fresh_ty(&mut self) -> ITy {
        self.solver.fresh_ty()
    }
    pub fn fresh_head(&mut self) -> IHead {
        self.solver.fresh_head()
    }
    pub fn fresh_effect(&mut self) -> IEffect {
        self.solver.fresh_effect()
    }
    pub(super) fn push_value_context(&mut self, entry: ValueCtxEntry) -> ValueCtxId {
        // 本体ごとの文脈は空か数節のことが多い。最初の確保を一節にし、一節だけを
        // 作る本体（定数の値など）で四節分を確保しない。受理は変えない。
        if self.value_contexts.is_empty() {
            self.value_contexts.reserve_exact(1);
        }
        let Ok(id) = u32::try_from(self.value_contexts.len()) else {
            self.diagnostics.push(internal_diagnostic(
                "check",
                "value context table exceeded its id space",
                None,
                FaultThread::Stage,
            ));
            return ValueCtxId(u32::MAX);
        };
        let id = ValueCtxId(id);
        self.value_contexts.push(ValueCtx {
            parent: self.value_context,
            entry,
        });
        self.value_context = Some(id);
        id
    }

    /// 引数の式を型付ける前に置いた `Arg` の節の型を、型が決まった後に書き換える。
    pub(super) fn set_arg_type(&mut self, id: ValueCtxId, ty: ITy) {
        let Some(entry) = usize::try_from(id.0)
            .ok()
            .and_then(|index| self.value_contexts.get_mut(index))
        else {
            return;
        };
        let ValueCtxEntry::Arg { call, index, .. } = entry.entry else {
            return;
        };
        entry.entry = ValueCtxEntry::Arg { call, index, ty };
    }

    /// 理由の位置が流す式かブロックを指す義務を積む。合成した義務には使わない。
    pub(super) fn push_refine_flow(&mut self, obligation: RefineObligation) -> usize {
        if obligation.from.has_refinement() || obligation.to.has_refinement() {
            self.refined_context = true;
        }
        let index = self.refine_obligations.len();
        let source = match &obligation.value {
            Some(Term::Var(TermVar::Local(binding))) => Some(*binding),
            _ => self
                .refine_value_sources
                .get(&obligation.reason.span)
                .copied(),
        };
        if let Some(binding) = source {
            self.refine_obligation_sources.insert(index, binding);
        }
        self.refine_obligations.push(obligation);
        index
    }

    pub(super) fn push_slot_value(
        &mut self,
        call: NodeId,
        index: u32,
        candidate: super::refine_value::ValueCandidate,
        obligation: Option<usize>,
        bound: bool,
    ) {
        if let Some(obligation) = obligation
            && let super::refine_value::ValueCandidate::Term(Term::Var(TermVar::Local(binding))) =
                &candidate
        {
            self.refine_obligation_sources
                .entry(obligation)
                .or_insert(*binding);
        }
        self.slot_values.push(SlotValue {
            call,
            index,
            candidate,
            obligation,
            bound,
        });
    }

    pub(super) fn push_binding_value(&mut self, value: BindingValue) {
        self.binding_values.push(value);
    }

    pub(super) fn require_value_context(&mut self) -> Option<ValueCtxId> {
        if self.value_context.is_some() {
            self.value_context
        } else {
            self.diagnostics.push(internal_diagnostic(
                "check",
                "value context is missing at an obligation",
                None,
                FaultThread::Stage,
            ));
            None
        }
    }

    /// 値の文脈の鎖を、節を写さずに参照の列として辿る（合流の含意の問い合わせ用）。
    /// 問い合わせごとに鎖の全体を写すと、鎖の長さに比例する確保と写しが問い合わせの
    /// 数だけ重なる。
    pub(super) fn value_context_chain_refs(&self, id: ValueCtxId) -> Vec<&ValueCtxEntry> {
        let mut chain = vec![];
        let mut current = Some(id);
        while let Some(id) = current {
            let Some(context) = usize::try_from(id.0)
                .ok()
                .and_then(|index| self.value_contexts.get(index))
            else {
                break;
            };
            chain.push(&context.entry);
            current = context.parent;
        }
        chain
    }

    pub fn add(&mut self, c: Constraint) {
        // 制約の一つの大きさは数百バイトである。空の表へ最初の一つを積むときに
        // 四つ分を確保せず、一つだけを確保する。本体ごとに一つ二つの制約しか
        // 作らない形（定数の値など）で、残りの三つ分を確保しない。受理は変えない。
        if self.constraints.is_empty() {
            self.constraints.reserve_exact(1);
        }
        self.constraints.push(c);
    }
    pub fn diagnostic(&mut self, d: Diagnostic) {
        self.diagnostics.push(d);
    }
    pub fn expr(&mut self, e: &Expr) -> ITy {
        super::generate::expr(self, e)
    }
    pub fn block(&mut self, b: &Block) -> ITy {
        self.block_into(b, |_, ty| ty)
    }
    /// ブロックを型付け、末尾の型を `into` で末尾の文脈（`last_tail_context`。末尾が束縛の文
    /// なら、その束縛を入れる前）の下で写してから外へ返す。
    /// 枝の末尾を期待の型と比べるときは、`into` の中で流れを作る。ブロックの局所を読む層は
    /// その文脈では範囲の中にあり、外へ返す型だけを範囲で確かめる（Lean の `coerceBlock` が
    /// 枝のブロックの文脈で末尾を期待の型へ写す形）。
    pub fn block_into(&mut self, b: &Block, into: impl FnOnce(&mut Self, ITy) -> ITy) -> ITy {
        let saved = self.value_context;
        let ty = super::generate::block(self, b);
        let final_context = self.value_context;
        // 末尾が束縛の文なら、Lean の `B_LastBind` と同じく、その束縛を入れる前の文脈で比べる。
        // 先に置いた束縛は残す。
        self.value_context = self.last_tail_context;
        let ty = into(self, ty);
        self.value_context = final_context;
        if final_context != saved {
            // 遅れて作る演算子の層も、ブロックの局所を入れ子の型へ残さない。
            // 層の相で範囲を確かめ、書き戻しと義務を同じ選択にする（設計書 02-05「Determining refinement layers」）。
            self.solver.layer_scope(&ty, saved);
        }
        self.value_context = saved;
        self.last_block_context = final_context;
        ty
    }
    pub fn pattern(&mut self, p: &Pattern) -> ITy {
        super::generate::pattern(self, p)
    }
    pub fn expr_in(&mut self, e: &Expr, effect: IEffect, ret: Option<ITy>) -> ITy {
        let old_e = std::mem::replace(&mut self.effect, effect);
        let old_r = std::mem::replace(&mut self.ret, ret);
        let ty = self.expr(e);
        self.effect = old_e;
        self.ret = old_r;
        ty
    }
    pub fn block_in(&mut self, b: &Block, effect: IEffect, ret: Option<ITy>) -> ITy {
        let old_e = std::mem::replace(&mut self.effect, effect);
        let old_r = std::mem::replace(&mut self.ret, ret);
        let ty = self.block(b);
        self.effect = old_e;
        self.ret = old_r;
        ty
    }
    /// フックが確定した型どうしを単一化し、失敗には通常の診断を付ける。
    pub fn unify(&mut self, expected: &ITy, found: &ITy, r: &Reason) -> bool {
        let mut solver = std::mem::take(&mut self.solver);
        let result = solver.equal(expected, found, r);
        if let Err(code) = result {
            solver.pair_failure(self, code, expected, found, r);
        }
        self.solver = solver;
        result.is_ok()
    }
    /// 試行・リソースの型変数を本体の後の E0407 の検査に含める（フック E5）。
    pub fn require_type(&mut self, ty: ITy, r: Reason) {
        self.solver.require_type(ty, r);
    }
    pub fn record_type(&mut self, node: NodeId, ty: ITy) {
        self.expr_types.insert(node, ty);
    }
    /// 本体の位置で見える局所を `ValueContext` にする（注釈と lambda の `uses` の型を、
    /// 局所を `Local` のまま篩から読めるようにする）。
    pub(super) fn annotation_values(&self) -> ValueContext {
        let entries = self
            .locals
            .iter()
            .map(|(binding, ty)| self.annotation_entry(binding, ty));
        ValueContext::from_outer(entries.collect::<Vec<_>>())
    }

    /// 注釈や `uses` の型を変換した直後に、その場では決められなかった
    /// パターンの検査を、今の値の文脈と組にして本体へ移す。
    pub(super) fn take_pending_patterns(&mut self) {
        let pending = std::mem::take(&mut self.decls.pending_patterns);
        if pending.is_empty() {
            return;
        }
        let context = self.value_context.unwrap_or(ValueCtxId(u32::MAX));
        for pattern in pending {
            self.pattern_checks.push((context, pattern));
        }
    }

    pub fn annotation(&mut self, t: &crate::syntax::ast::TypeExpr) -> ITy {
        let before = self.decls.diagnostics.len();
        let before_aliases = self.decls.invalid_alias_uses;
        // 本体の注釈は、その位置で見える局所の値を篩から読める。値の文脈を
        // 読まない注釈では局所を集めない。本体の局所の数に対して二乗になる。
        // sort を持たない局所も、述語が観測したときに署名と同じ E0469 にするため、
        // 束縛として値の文脈へ入れる。sort が引けないことと、束縛が無いことを混ぜない。
        let values = if type_expr_reads_values(t) {
            self.integer_annotation_values(t)
                .unwrap_or_else(|| self.annotation_values())
        } else {
            ValueContext::default()
        };
        let ty = self.decls.ty_with_values(t, &self.scope, Some(&values));
        self.take_pending_patterns();
        // 値が純粋でも、受け入れる注釈の潜在効果には署名由来の条件が要る
        // （設計書 01-12「Surface checking of typed failure」）。
        if !ty.failure_rows_valid(&self.scheme.no_fail) {
            self.diagnostic(
                crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0515)
                    .primary(t.span())
                    .help("signature")
                    .build(),
            );
            return ITy::Error;
        }
        if before != self.decls.diagnostics.len() || before_aliases != self.decls.invalid_alias_uses
        {
            ITy::Error
        } else {
            let lifted = lift(&ty);
            if lifted.has_refinement() {
                self.refined_context = true;
            }
            lifted
        }
    }
    /// 名前付きの呼び出しの解決を待つ局所も、既知の署名の結果の外形を読める。
    /// 実際の型の制約は変えず、述語の形成に使う sort と整数幅だけを先に渡す。
    /// 型引数の不明な data の欄を既定の型で観測させないため、その外形は使わない
    /// （Lean の `Ctx.Readable`・`Term.Shape`、設計書 02-05「Declaration checks」）。
    #[inline(never)]
    fn annotation_source_type(&self, ty: &ITy) -> ITy {
        self.annotation_type_with_seen(ty, &mut HashSet::new())
    }

    fn annotation_type_with_seen(&self, ty: &ITy, seen: &mut HashSet<TyVar>) -> ITy {
        let source = self.solver.source_signature(&self.solver.value_shape(ty));
        let ty = self.annotation_call_type(ty, seen);
        if self.solver.unresolved_type(&ty)
            && !matches!(&ty, ITy::Var(_) | ITy::Con(TyCon::Builtin(_), ..))
        {
            source
        } else {
            ty
        }
    }

    // 入れ子の呼び出しでも、実引数から読んだ型を結果の型引数へ渡す。
    // 再帰の経路だけを印し、同じ型変数を二つの引数が読むことは許す。
    #[inline(never)]
    fn annotation_call_type(&self, ty: &ITy, seen: &mut HashSet<TyVar>) -> ITy {
        let mut ty = self.solver.source_signature(&self.solver.value_shape(ty));
        let mut visited = Vec::new();
        loop {
            if let ITy::Var(var) = &ty {
                if !seen.insert(*var) {
                    break;
                }
                visited.push(*var);
            }
            let Some(result) = self
                .annotation_results
                .as_ref()
                .and_then(|results| results.iter().find(|(key, _)| key == &ty))
                .map(|(_, result)| result.clone())
                .or_else(|| {
                    let ITy::Var(var) = &ty else {
                        return None;
                    };
                    self.named_calls
                        .iter()
                        .find(|call| call.result_var() == Some(*var))
                        .and_then(|call| {
                            call.annotation_result(&self.solver, &mut |arg| {
                                self.annotation_call_type(arg, seen)
                            })
                            .map(|(_, result)| result)
                        })
                })
                .or_else(|| {
                    let ITy::Var(var) = &ty else {
                        return None;
                    };
                    let key = self.solver.representative(*var);
                    let source = self.pattern_sources.as_ref()?.get(&key)?.clone();
                    let expected = self.annotation_type_with_seen(&source.expected, seen);
                    let mut expected = expected;
                    while let ITy::Refined(refined) = expected {
                        expected = refined.base;
                    }
                    let ITy::Con(con, args, _) = expected else {
                        return None;
                    };
                    if con != source.con {
                        return None;
                    }
                    args.get(source.index).cloned()
                })
            else {
                break;
            };
            if result == ty {
                break;
            }
            ty = result;
        }
        for var in visited {
            seen.remove(&var);
        }
        ty
    }

    /// `try` の成功の値の型変数を、`Result`・`Option` の 0 番の型引数として残す。
    pub(super) fn remember_try_pattern(&mut self, result: &ITy, target: &ITy) {
        if !super::generate::decides_refinements_in(self) {
            return;
        }
        let ITy::Var(variable) = result else {
            return;
        };
        let resolved = self.annotation_source_type(target);
        let mut core = resolved;
        while let ITy::Refined(refined) = core {
            core = refined.base;
        }
        let ITy::Con(con, _, range) = core else {
            return;
        };
        let is_try_type = match con {
            TyCon::Adt(id) => {
                Some(id) == self.decls.resolved.stdlib("Benitoite.Result.Result")
                    || Some(id) == self.decls.resolved.stdlib("Benitoite.Option.Option")
            }
            TyCon::Builtin(_) | TyCon::External(_) => false,
        };
        if !is_try_type {
            return;
        }
        let pattern_ty = ITy::Con(con, vec![ITy::Var(*variable)], range);
        super::generate::remember_pattern_type(self, &pattern_ty, target);
    }

    #[inline(never)]
    pub(super) fn call_annotation_result(
        &self,
        call: &super::calls::PendingCall,
    ) -> Option<(ITy, ITy)> {
        call.annotation_result(&self.solver, &mut |arg| {
            self.annotation_call_type(arg, &mut HashSet::new())
        })
    }
    pub fn solve(&mut self) {
        let mut solver = std::mem::take(&mut self.solver);
        let constraints = std::mem::take(&mut self.constraints);
        solver.solve(self, constraints);
        self.solver = solver;
        self.check_pending_lambda_opens();
        super::effects::recheck_handlers(self);
        self.check_single_failures();
        super::pattern_ext::check_body(self);
        super::effects::check_body(self);
    }
    /// `uses` を書かないラムダの中の開いた範囲の組み込みを、解いた後の潜在エフェクトで
    /// 比べる（設計書 01-12「Lists, lambdas, conditionals, and match」のラムダの潜在エフェクト、
    /// 01-06「Effect subsumption」。Lean の `E_Lam`）。ラムダの潜在エフェクトの変数が
    /// 解けずに残るなら、覆われたとみなさず E0519 で断る（解けない効果を受理しない）。
    /// 宣言を書いたラムダは、宣言が決まった生成の時点で同じ検査を済ませている。
    fn check_pending_lambda_opens(&mut self) {
        for pending in std::mem::take(&mut self.pending_lambda_opens) {
            let exposed = self
                .lambda_effects
                .get(pending.lambda)
                .map(|latent| self.solver.finalize_effect(latent));
            let covered = exposed.as_ref().is_some_and(|exposed| {
                exposed.vars.is_empty()
                    && super::scoped_calls::open_effects_covered(exposed, &pending.callee)
            });
            if !covered {
                self.diagnostic(super::text::scope_admission_diagnostic(
                    &pending.effect_name,
                    pending.span,
                ));
            }
        }
    }
    fn check_single_failures(&mut self) {
        if self
            .decls
            .resolved
            .stdlib("Benitoite.Failure.raise")
            .is_none()
        {
            return;
        }
        if self.diagnostics.iter().any(|d| {
            matches!(
                d.code,
                Some(crate::diag::DiagCode::E0514 | crate::diag::DiagCode::E0515)
            )
        }) {
            return;
        }
        for (node, t) in self.expr_types.iter() {
            let Some(span) = self.expr_spans.get(&node).copied() else {
                continue;
            };
            let ty = self.solver.finalize(t, self.decls.resolved);
            if !ty.failure_rows_valid(&self.scheme.no_fail) {
                self.diagnostics.push(
                    crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0515)
                        .primary(span)
                        .help("signature")
                        .build(),
                );
                return;
            }
            if !ty.single_failure() {
                self.diagnostics.push(
                    crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0514)
                        .primary(span)
                        .arg("expected", self.show_type(t))
                        .arg("found", self.show_type(t))
                        .help("convert")
                        .build(),
                );
                return;
            }
        }
        for (node, e) in self.source_effects.iter() {
            let Some(span) = self.expr_spans.get(&node).copied() else {
                continue;
            };
            let e = self.solver.finalize_effect(e);
            if !e.failures.is_empty() && e.vars.iter().any(|v| !self.scheme.no_fail.contains(v)) {
                self.diagnostics.push(
                    crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0515)
                        .primary(span)
                        .help("signature")
                        .build(),
                );
                return;
            }
        }
    }
    pub fn actual_effects(&self) -> EffectSet {
        self.solver.finalize_effect(&self.body_effect)
    }
    pub fn check_type_limits(&mut self, span: Span) {
        // 後から子の変数が決まると、以前検査した親の型も大きくなる。出力へ
        // 移す全ての型を再検査し、単一化の場で使わなかった親も拒否する（02-03）。
        let types = self
            .expr_types
            .iter()
            .chain(self.operand_types.iter())
            .chain(self.interp_types.iter())
            .chain(
                self.try_kinds
                    .iter()
                    .filter_map(|(node, (_, action))| match action {
                        TryConstraintAction::Return { ret } => Some((node, ret)),
                        TryConstraintAction::Die { .. } => None,
                    }),
            )
            .chain(self.type_args.iter().flat_map(|(node, (args, _))| {
                args.iter().filter_map(move |a| match a {
                    IArg::Ty(t) => Some((node, t)),
                    IArg::Head(_) => None,
                })
            }));
        for (node, ty) in types {
            if let Err(limit) = self.solver.zonk_checked(ty) {
                self.diagnostics.push(limit.diagnostic(span));
                break;
            }
            if !self.diagnostics.iter().any(Diagnostic::is_error)
                && self.solver.invalid_contract(ty)
            {
                self.diagnostics.push(
                    crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0455)
                        .primary(self.expr_spans.get(&node).copied().unwrap_or(span))
                        .help("annotation")
                        .build(),
                );
                break;
            }
        }
    }
    /// 警告と同じ有効条件の下で、finish 前の型を保存する。
    pub fn collect_interval(&mut self, node: NodeId, valid: bool) {
        if let Some(definition) = self.decls.interval.definition(node) {
            // 区間解析は篩の事実を読まず、診断にも基の型だけを渡す（
            // 設計書 02-05「Internal inputs for interval analysis」）。型検査の出力の型は変えない。
            self.solver.interval_input = true;
            let input = super::interval::input::BodyInput::collect(definition, self, valid);
            self.solver.interval_input = false;
            self.decls.interval.collect(node, input);
        }
    }

    /// 型引数は兄弟の値を束縛する前の Γ で形成する（Lean の
    /// CheckArguments.head / CheckFormation.signatureInstance）。値の式は
    /// 引数の期待型を作る時点で代入済みであり、残る兄弟のスロットは表せない。
    #[inline(never)]
    fn type_arguments_formed_outside_call(&mut self) -> bool {
        let mut failures = Vec::new();
        for (node, (args, effects)) in self.type_args.iter() {
            let Some(span) = self.expr_spans.get(&node).copied() else {
                continue;
            };
            let mut slots = Vec::new();
            for ty in args
                .iter()
                .filter_map(|arg| match arg {
                    IArg::Ty(ty) => Some(ty),
                    IArg::Head(_) => None,
                })
                .chain(effects.iter().flat_map(|effect| effect.failures.iter()))
            {
                collect_ty_slots(&self.solver.zonk(ty), &mut slots);
            }
            // 他の呼び出しの結果から持ち越したスロットも、外のΓには無い。
            // 関数値の結果を汎用の関数へ渡す場合も同じ形成条件で検査する
            // （設計書 02-05「Closing call result types」）。
            if slots.iter().any(|(call, _)| {
                self.expr_spans.get(call).is_some_and(|outer| {
                    outer.file == span.file && outer.start <= span.start && span.end <= outer.end
                }) || self
                    .call_results
                    .get(*call)
                    .is_some_and(|record| matches!(self.solver.zonk(&record.open), ITy::Fn(_)))
            }) {
                failures.push(span);
            }
        }
        for span in &failures {
            self.diagnostics.push(
                crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0407)
                    .primary(*span)
                    .help("annotate")
                    .build(),
            );
        }
        failures.is_empty()
    }

    /// 推論を試した本体の E0474 に、位置ごとの候補の注記を足す。
    fn attach_inference_guidance(&mut self) {
        let Some(def) = self.refine_owner() else {
            return;
        };
        let Some(note) = self
            .decls
            .inference_guidance
            .by_definition
            .get(&def)
            .cloned()
        else {
            return;
        };
        let limited = |items: &[String]| -> String {
            if items.is_empty() {
                return "none".to_owned();
            }
            let mut parts: Vec<String> = items
                .iter()
                .take(super::text::KNOWN_FACTS_LIMIT)
                .cloned()
                .collect();
            let more = items.len().saturating_sub(super::text::KNOWN_FACTS_LIMIT);
            if more != 0 {
                parts.push(super::text::and_more(more));
            }
            parts.join(", ")
        };
        let mut texts: Vec<String> = Vec::new();
        for position in note
            .position_notes
            .iter()
            .take(super::text::KNOWN_FACTS_LIMIT)
        {
            let tried = limited(&position.tried);
            let failed = limited(&position.failed);
            if note.exhausted {
                let could_not_show = if position.failed.is_empty() {
                    String::new()
                } else {
                    format!(
                        "{} ",
                        crate::diag::extra_text(
                            crate::diag::DiagCode::E0474,
                            "inference_attempt_could_not_show",
                            &[("failed", failed)],
                        )
                    )
                };
                texts.push(crate::diag::extra_text(
                    crate::diag::DiagCode::E0474,
                    "inference_attempt_exhausted",
                    &[
                        ("position", position.position.clone()),
                        ("candidates", tried),
                        ("could_not_show", could_not_show),
                        ("limit", note.limit_value.to_string()),
                    ],
                ));
                continue;
            }
            let none_shown = position
                .tried
                .iter()
                .all(|candidate| position.failed.contains(candidate));
            let outcome = if none_shown {
                crate::diag::extra_text(
                    crate::diag::DiagCode::E0474,
                    "inference_attempt_none_shown",
                    &[],
                )
            } else if position.failed.is_empty() {
                crate::diag::extra_text(
                    crate::diag::DiagCode::E0474,
                    "inference_attempt_not_used",
                    &[],
                )
            } else {
                crate::diag::extra_text(
                    crate::diag::DiagCode::E0474,
                    "inference_attempt_partial",
                    &[("failed", failed)],
                )
            };
            texts.push(crate::diag::extra_text(
                crate::diag::DiagCode::E0474,
                "inference_attempt",
                &[
                    ("position", position.position.clone()),
                    ("candidates", tried),
                    ("outcome", outcome),
                ],
            ));
        }
        let more_positions = note
            .position_notes
            .len()
            .saturating_sub(super::text::KNOWN_FACTS_LIMIT);
        if more_positions != 0 {
            let key = if more_positions == 1 {
                "inference_attempt_more_one"
            } else {
                "inference_attempt_more"
            };
            texts.push(crate::diag::extra_text(
                crate::diag::DiagCode::E0474,
                key,
                &[("count", more_positions.to_string())],
            ));
        }
        for diagnostic in &mut self.diagnostics {
            if diagnostic.code == Some(crate::diag::DiagCode::E0474) && diagnostic.is_error() {
                for text in &texts {
                    if !diagnostic.notes.contains(text) {
                        diagnostic.notes.push(text.clone());
                    }
                }
            }
        }
    }

    pub fn finish(&mut self) {
        if !self.type_arguments_formed_outside_call() {
            self.ide_unfinished_body();
            self.check_unchecked_patterns();
            self.decls.diagnostics.append(&mut self.diagnostics);
            return;
        }
        super::refinement_check::check(self);
        // 入力の構造は型生成より前に収集済み。番号付けに必要な補間の
        // 変換の有無だけを補い、型確定後の区間解析へ依存させない。
        for (node, ty) in self.interp_types.iter() {
            let mut ty = self.solver.zonk(ty);
            // 変換器の有無は基の型で決める（篩の付いた String も変換しない）。
            while let ITy::Refined(refined) = ty {
                ty = refined.base;
            }
            if !matches!(ty, ITy::Var(_) | ITy::Error) {
                let converter = !matches!(ty, ITy::Con(TyCon::Builtin(b), ref args, _) if b == crate::types::builtin::BuiltinTypeId::STRING && args.is_empty());
                self.decls.scope_inputs.interpolation(node, converter);
            }
        }

        if self
            .diagnostics
            .iter()
            .any(|d| d.code == Some(crate::diag::DiagCode::E0208))
        {
            self.ide_unfinished_body();
            self.check_unchecked_patterns();
            self.decls.diagnostics.append(&mut self.diagnostics);
            return;
        }
        let projection_calls = self.projection_calls();
        for (node, plan) in self.call_plans.take_entries() {
            self.decls.out.call_plans.insert(node, plan);
        }
        self.revert_unrelated_exit_matches();
        self.ide_unknown_types();
        self.ide_effect_origins();
        for (node, t) in self.expr_types.iter() {
            self.decls
                .out
                .expr_types
                .insert(node, self.solver.finalize(t, self.decls.resolved));
        }
        for (node, t) in self.operand_types.iter() {
            self.decls
                .out
                .operand_types
                .insert(node, self.solver.finalize(t, self.decls.resolved));
        }
        for (node, t) in self.interp_types.iter() {
            self.decls
                .out
                .interp_types
                .insert(node, self.solver.finalize(t, self.decls.resolved));
        }
        for (node, e) in self.lambda_effects.iter() {
            self.decls
                .out
                .lambda_effects
                .insert(node, self.solver.finalize_effect(e));
        }
        for (node, (args, effects)) in self.type_args.iter() {
            let tys = args
                .iter()
                .map(|a| match a {
                    IArg::Ty(t) => TypeArg::Ty(self.solver.finalize(t, self.decls.resolved)),
                    IArg::Head(h) => {
                        TypeArg::Head(self.solver.finalize_head(*h, self.decls.resolved))
                    }
                })
                .collect();
            let effects = effects
                .iter()
                .map(|e| self.solver.finalize_effect(e))
                .collect();
            self.decls
                .out
                .type_args
                .insert(node, TypeArgs { tys, effects });
        }
        for (node, (kind, action)) in self.try_kinds.iter() {
            self.decls.out.try_kinds.insert(
                node,
                super::TryInfo {
                    kind: *kind,
                    action: match action {
                        TryConstraintAction::Return { ret } => super::TryActionInfo::Return {
                            ret: self.solver.finalize(ret, self.decls.resolved),
                        },
                        TryConstraintAction::Die { exit, .. } => super::TryActionInfo::Die {
                            show: self.die_shows.get(node).cloned(),
                            exit: *exit,
                        },
                    },
                },
            );
        }
        for (node, error_ty, span) in &self.failure_handles {
            if self.solver.unresolved_type(error_ty) {
                self.diagnostics.push(
                    crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0517)
                        .primary(*span)
                        .help("annotation")
                        .build(),
                );
            }
            if let Some(mut h) = self.handlers.get(*node).cloned() {
                for clause in &mut h.clauses {
                    clause.failure_type = Some(self.solver.finalize(error_ty, self.decls.resolved));
                }
                self.handlers.insert(*node, h);
            }
        }
        for (node, h) in self.handlers.iter() {
            self.decls.out.handlers.insert(node, h.clone());
        }
        self.finish_refine_obligations();
        self.check_unchecked_patterns();
        self.attach_inference_guidance();
        self.attach_projection_guidance(&projection_calls);
        if self.diagnostics.iter().all(|d| !d.is_error()) {
            let auto: Vec<_> = self
                .auto_join_guides
                .iter()
                .map(|(node, refined)| (*node, refined.clone()))
                .collect();
            let match_nodes: HashSet<NodeId> = self
                .joins
                .iter()
                .filter(|record| record.match_guide)
                .filter_map(|record| record.guide_node)
                .collect();
            for (node, refined) in auto {
                let ty = self
                    .solver
                    .finalize(&ITy::Refined(Box::new(refined)), self.decls.resolved);
                if match_nodes.contains(&node) {
                    self.decls.out.expr_types.insert(node, ty.clone());
                }
                self.decls.out.join_guides.insert(node, ty);
            }
        }
        self.decls.diagnostics.append(&mut self.diagnostics);
    }

    /// コードの探索の検査だけ: 型を確定する前に、本体の式の型と型引数のうち、誤りを含むか決まらなかったものを
    /// 控える（[`super::ide_unknown`]）。確定した型の表と診断は変えない。
    fn ide_unknown_types(&mut self) {
        if !self.decls.ide {
            return;
        }
        use super::ide_unknown::{unknown_head, unknown_kind};
        // 同じ本体を検査し直したときに前の検査の項目を残さないよう、決まった型のノードは表から除く
        for table in [&self.expr_types, &self.operand_types, &self.interp_types] {
            for (node, t) in table.iter() {
                match unknown_kind(&self.solver, t) {
                    Some(kind) => self.decls.out.ide_unknown_types.insert(node, kind),
                    None => self.decls.out.ide_unknown_types.remove(node),
                };
            }
        }
        for (node, (args, _)) in self.type_args.iter() {
            let unknown: Vec<u32> = args
                .iter()
                .enumerate()
                .filter(|(_, arg)| match arg {
                    IArg::Ty(t) => unknown_kind(&self.solver, t).is_some(),
                    IArg::Head(h) => unknown_head(&self.solver, *h),
                })
                .filter_map(|(index, _)| u32::try_from(index).ok())
                .collect();
            if unknown.is_empty() {
                self.decls.out.ide_unknown_type_args.remove(node);
            } else {
                self.decls.out.ide_unknown_type_args.insert(node, unknown);
            }
        }
    }

    /// コードの探索の検査だけ: 制約を解き終えた本体と、本体の中のラムダの、エフェクトの出どころの節を控える
    /// （[`super::ide_effects`]）。`Solver` の制約は本体の検査の後に捨てられるので、ここで作る。
    fn ide_effect_origins(&mut self) {
        if !self.decls.ide {
            return;
        }
        if let Some(owner) = self.refine_owner() {
            #[cfg(test)]
            self.decls
                .out
                .ide_effect_state_origins
                .insert(owner, self.solver.effect_state_origins(&self.body_effect));
            let origins = super::ide_effects::origins(&self.solver, &self.body_effect);
            self.decls
                .out
                .ide_effect_origins
                .insert(owner, Some(origins));
        }
        for (node, effect) in self.lambda_effects.iter() {
            // `uses` を書いたラムダは、宣言した集合でなく本体の行から辿る
            let row = self.ide_lambda_rows.get(&node).unwrap_or(effect);
            let origins = super::ide_effects::origins(&self.solver, row);
            self.decls
                .out
                .ide_lambda_effect_origins
                .insert(node, origins);
        }
    }

    /// コードの探索の検査だけ: 型の表を埋めずに検査を終える本体（型引数の形の誤り、E0208）の式は、
    /// 全て型の決まらなかった式として控え、本体のエフェクトの出どころは決まらなかったとする。
    fn ide_unfinished_body(&mut self) {
        if !self.decls.ide {
            return;
        }
        if let Some(owner) = self.refine_owner() {
            self.decls.out.ide_effect_origins.insert(owner, None);
        }
        for (node, _) in self.lambda_effects.iter() {
            self.decls.out.ide_lambda_effect_origins.remove(node);
        }
        for table in [&self.expr_types, &self.operand_types, &self.interp_types] {
            for (node, _) in table.iter() {
                self.decls
                    .out
                    .ide_unknown_types
                    .insert(node, super::ide_unknown::UnknownKind::Unresolved);
            }
        }
    }

    /// 本体の検査が義務の判定まで届かなかった道で、保留のパターンが
    /// 検査されずに残ったまま受理されないようにする。
    fn check_unchecked_patterns(&mut self) {
        if self.pattern_checks.is_empty() {
            return;
        }
        let reported = self.diagnostics.iter().any(Diagnostic::is_error)
            || self.decls.diagnostics.iter().any(Diagnostic::is_error);
        if !reported {
            self.diagnostics.push(internal_diagnostic(
                "check",
                "pattern annotation check was not reached",
                None,
                FaultThread::Stage,
            ));
        }
        self.pattern_checks.clear();
    }

    /// 値の式のスロットに、確定した型 `a` と値の項 `t` から関係の型
    /// `R(a, t) = Ty.refineNorm a rel` を作り、スロットの `Arg` の型と、そのスロットの
    /// 値の義務の `from` を同じ型にする（設計書 02-05「Value terms and binding relations」、Lean の
    /// `S.CheckValueBinding.valueBindingType`）。
    ///
    /// 関係は値自身の項だけを参照し、行き先の述語を出どころへ移さない。sort を持たない
    /// 型・target・構成子の空の data には作らない。関係を作れないとき（step の上限など）は
    /// 元の型と義務をそのまま残し、従来の経路で判定する（設計書 02-05「Value terms and binding relations」）。
    fn finish_slot_values(&mut self, limit: StepLimit) {
        let mut resolved_contexts: HashMap<ValueCtxId, bool> = HashMap::new();
        // 同じスロット (call, index) を指す `Arg` の節は、record の全体の篩の義務の
        // ように一つの義務から複数の鎖で読むことがある。番号を一度だけ集め、同じ
        // スロットの節の型を全て同じ `R` にする（設計書 02-05「Value terms and binding relations」）。
        let mut slot_contexts: HashMap<(NodeId, u32), Vec<usize>> = HashMap::new();
        for (position, context) in self.value_contexts.iter().enumerate() {
            if let ValueCtxEntry::Arg { call, index, .. } = &context.entry {
                slot_contexts
                    .entry((*call, *index))
                    .or_default()
                    .push(position);
            }
        }
        for slot_index in 0..self.slot_values.len() {
            let Some(slot) = self.slot_values.get(slot_index) else {
                continue;
            };
            let (call, index, candidate, obligation_index, bound) = (
                slot.call,
                slot.index,
                slot.candidate.clone(),
                slot.obligation,
                slot.bound,
            );
            let Some(obligation_index) = obligation_index else {
                continue;
            };
            let Some(obligation) = self.refine_obligations.get(obligation_index) else {
                continue;
            };
            let context_id = obligation.ctx;
            let from = obligation.from.clone();
            // 型が未確定の流れは、義務の本体の走査が従来どおり処理系の不具合として扱う。
            if self.solver.unresolved_type(&from) || self.solver.contains_error(&from) {
                continue;
            }
            // リストの要素の行き先が篩を持たないなら、関係を足しても要素型の比較は
            // 基の型への忘却だけになる。要素型の関係を作らず、従来の型の流れに任せる
            // （要素型は一つの型であり、ほかの要素の義務がこの `Arg` を参照しない）。
            if obligation.reason.kind == ReasonKind::ListElement {
                let to = self.solver.zonk(&obligation.to);
                if !self.solver.has_refinement_reachable(&to) {
                    continue;
                }
            }
            // 文脈の型が未確定の流れは、関係を足すと義務の本体の走査が処理系の
            // 不具合として報告する。型の誤りからの回復の途中では未確定の型が残るので、
            // 関係を足さずに従来の型と義務を保つ。
            if !self.context_types_resolved(context_id, &mut resolved_contexts) {
                continue;
            }
            let a = self.solver.finalize(&from, self.decls.resolved);
            // 行き先が既に出どころの基の型と形の上で合わない流れは、解く段で既に
            // 不一致である。誤りからの回復の途中の型に `R` を足すと、基準の版には
            // 無い型の誤りを新しい診断として出す。関係を足さず、従来の型の流れに任せる。
            if self.solver.unresolved_type(&obligation.to) {
                continue;
            }
            let to = self.solver.finalize(&obligation.to, self.decls.resolved);
            if !same_core_shape(&a, &to) {
                continue;
            }
            let Some(term) = super::refine_value::value_term(&candidate, &a) else {
                continue;
            };
            // 関係の項が参照する局所は、義務の文脈に `Binding` の節として無ければ
            // 問い合わせの sort を引けない。その場合は関係を足さず、従来の型と義務を
            // 保つ（例: ハンドラの節の引数のように文脈へ積まれない局所）。
            if !self.term_locals_present(context_id, &term) {
                continue;
            }
            let Some((_, related)) = self.relation_type(&a, &term, limit) else {
                continue;
            };
            // 閉じた型を記録した義務は、その芯の型（利用者が読める形）を上書きしない。
            self.slot_bases
                .entry(obligation_index)
                .or_insert_with(|| a.clone());
            // 同じスロットの `Arg` の型を R にする。義務の文脈は同じ表を辿るので、
            // 後続の引数の義務も更新済みの型を前提にする。同じスロットを読む別の鎖
            // （record の全体の篩の義務の文脈）の節も同じ型にする。
            if let Some(positions) = slot_contexts.get(&(call, index)) {
                for position in positions {
                    if let Some(context) = self.value_contexts.get_mut(*position)
                        && let ValueCtxEntry::Arg { ty, .. } = &mut context.entry
                    {
                        *ty = related.clone();
                    }
                }
            }
            if let Some(obligation) = self.refine_obligations.get_mut(obligation_index) {
                obligation.from = related;
            }
            // 関係を実際に作った束縛の引数だけを印す。作れなかったスロットは
            // `Arg` の型が元のままなので、読まない照会へ残さない。
            if bound {
                self.bound_slot_relations.insert((call, index));
            }
        }
        // 束縛の関係を作れた呼び出しの評価する引数は、照会が読まなくても
        // 前提へ残す。関係を作れなかった束縛の引数も評価する引数なので
        // 同じ呼び出しでは残す（Lean も評価する全てを束縛する）。あわせて、
        // 評価する引数自身の義務は主語のスロットとして記録し、その照会では
        // 自身の `Arg` の節を残さない（関係が主語とスロットに二度入らない）。
        let bound_calls: HashSet<NodeId> = self
            .bound_slot_relations
            .iter()
            .map(|(call, _)| *call)
            .collect();
        self.kept_call_slots = self.bound_slot_relations.clone();
        for (call, index, obligation) in &self.evaluated_slots {
            if !bound_calls.contains(call) {
                continue;
            }
            self.kept_call_slots.insert((*call, *index));
            if let Some(obligation) = obligation {
                self.own_slot_obligations
                    .insert(*obligation, (*call, *index));
            }
        }
    }

    /// 確定した型 `a` と値の項 `t` から関係の型 `R(a, t)` を作る。
    ///
    /// `rel = field_relation(sort, cs, None, var 0, lift t)` であり、sort と data の
    /// 構成子の取り方は、引数・リストの要素・record の欄のスロットと同じであり、
    /// step の上限には問い合わせと別の固定値を渡す（Lean の `S.CheckValueBinding.valueBindingType` と
    /// `S.LetBindingSource.relation?`、設計書 02-05「Value terms and binding relations」）。関係の連言は、
    /// 元の型の篩と重なるかを判定できるように型と分けて返す。
    pub(in crate::typeck) fn relation_type(
        &self,
        a: &Ty,
        term: &Term,
        limit: StepLimit,
    ) -> Option<(Pred, ITy)> {
        let (relation, ty) = self.completed_value_relation(a, term, limit)?;
        Some((relation, lift(&ty)))
    }

    fn completed_value_relation(
        &self,
        a: &Ty,
        term: &Term,
        limit: StepLimit,
    ) -> Option<(Pred, Ty)> {
        let sort = super::decls::sort_of_ty(a)?;
        if matches!(sort, Sort::Target(_)) {
            return None;
        }
        let constructors = if sort == Sort::Data {
            match data_constructors(a, self.decls) {
                Some(constructors) if !constructors.is_empty() => constructors,
                Some(_) | None => return None,
            }
        } else {
            Vec::new()
        };
        let lifted = term.shift(1, 0)?;
        let (relation, _, _) =
            crate::proof::steps::with_meter(limit.value, crate::proof::steps::NoRecord, |meter| {
                crate::proof::builtin::field::field_relation(
                    &sort,
                    &constructors,
                    None,
                    &Term::Var(TermVar::Bound(0)),
                    &lifted,
                    crate::proof::steps::Phase::Normalize,
                    meter,
                )
            });
        let relation = relation.ok()?;
        let binder = match a {
            Ty::Refined(refined) => refined.binder().clone(),
            Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => {
                BinderName("v".to_string())
            }
        };
        let ty = Ty::refined(a.clone(), binder, relation.clone());
        Some((relation, ty))
    }

    /// 注釈の無い通常名の束縛に、確定した右辺の型 `a` と値の項 `u` から関係の型
    /// `R(a, u)` を作り、局所の `Binding`、続きの義務と交換の束縛型を
    /// 同じ型へそろえる（Lean の `S.LetBindingSource.completeLetType`、
    /// 設計書 02-05「Value terms and binding relations」）。
    ///
    /// 関係の全ての連言が既に `a` の篩にあるときは足さない（Lean の
    /// `containsRelation`）。明示の注釈・値でない右辺・パターン・builder・定数は
    /// `bind_stmt` が記録しない。型が未確定の流れと、右辺の型と局所の型の形が
    /// 合わない流れ（誤りからの回復の途中）には足さない。
    fn finish_binding_values(&mut self, limit: StepLimit) {
        for index in 0..self.binding_values.len() {
            let Some(record) = self.binding_values.get(index) else {
                continue;
            };
            let (node, binding, candidate, seed, local, context) = (
                record.node,
                record.binding,
                record.candidate.clone(),
                record.seed.clone(),
                record.local.clone(),
                record.context,
            );
            if self.solver.unresolved_type(&seed) || self.solver.contains_error(&seed) {
                continue;
            }
            let a = self.solver.finalize(&seed, self.decls.resolved);
            if self.solver.unresolved_type(&local) || self.solver.contains_error(&local) {
                continue;
            }
            let local_ty = self.solver.finalize(&local, self.decls.resolved);
            // 右辺の型と局所の型の形が合わない流れは、型の誤りからの回復の途中である。
            // スロットと同じく、関係を足さずに従来の型の流れに任せる。
            if !same_core_shape(&a, &local_ty) {
                continue;
            }
            let Some(term) = super::refine_value::value_term(&candidate, &a) else {
                continue;
            };
            let Some((relation, related)) = self.completed_value_relation(&a, &term, limit) else {
                continue;
            };
            if Self::contains_relation(&a, &relation) {
                continue;
            }
            // 交換の束縛型は局所の検査と同じ型を使う。通常の `expr_types` は
            // 関係を足す前のままにする（設計書 02-05「Value terms and binding relations」）。
            let inferred = lift(&related);
            // コードの探索の検査だけ: 関係を加えた束縛の型も、決まらなかったかを控える
            if self.decls.ide
                && let Some(kind) = super::ide_unknown::unknown_kind(&self.solver, &inferred)
            {
                self.decls.out.ide_unknown_types.insert(node, kind);
            }
            let table = &mut self.decls.out.related_binding_types;
            let recorded = match table.get(node) {
                Some(previous) => previous == &related,
                None => {
                    table.insert(node, related);
                    table.get(node).is_some()
                }
            };
            if !recorded {
                self.diagnostics.push(internal_diagnostic(
                    "check",
                    &format!("cannot record the related binding type at {node:?}"),
                    None,
                    FaultThread::Stage,
                ));
            }
            // 続きの義務の文脈の `Binding` を同じ R にする。
            if let Some(id) = context
                && let Some(context) = usize::try_from(id.0)
                    .ok()
                    .and_then(|index| self.value_contexts.get_mut(index))
                && let ValueCtxEntry::Binding {
                    binding: present,
                    ty,
                } = &mut context.entry
                && *present == binding
            {
                *ty = inferred.clone();
            }
            // この束縛の値を出どころとする義務だけを R にする。型変数は束縛ごとに
            // 作るが、範囲変数を持つ型や呼び出し結果を閉じた型は別の局所とも一致する。
            // 型の一致は、スロットの関係などで既に書き換えた出どころを上書きしない
            // ために確かめる。診断には R を足す前の型を出す
            // （設計書 02-05「Value terms and binding relations」）。
            for (obligation_index, obligation) in self.refine_obligations.iter_mut().enumerate() {
                if obligation.from == local
                    && self
                        .refine_obligation_sources
                        .get(&obligation_index)
                        .map_or(matches!(local, ITy::Var(_)), |source| *source == binding)
                {
                    obligation.from = inferred.clone();
                    self.slot_bases
                        .entry(obligation_index)
                        .or_insert_with(|| a.clone());
                }
            }
        }
    }

    /// 連言の全ての葉が既に型の篩にあるか（Lean の `containsRelation`）。
    fn contains_relation(a: &Ty, relation: &Pred) -> bool {
        let Ty::Refined(refined) = a else {
            return false;
        };
        let mut wanted = Vec::new();
        crate::types::refine::extend_conjuncts(&mut wanted, relation);
        let mut have = Vec::new();
        crate::types::refine::extend_conjuncts(&mut have, refined.pred());
        wanted.iter().all(|q| have.contains(q))
    }

    /// 義務の文脈から、判定に使う節を選ぶ。`narrow` が偽なら記録と同じ全節を
    /// 返し、真なら義務の型と値の項が参照する局所・スロットから辿る閉包に
    /// 含まれる節だけを返す。残す節の型が参照する局所・スロットも閉包で残す。
    /// `None` は、残す節の型が未確定であることを表す。
    ///
    /// 関数の長さに比例して全ての束縛・事実を前提にすると、証明の手数が
    /// 束縛や関係の無い事実の数で打ち切られる。前提を減らすことは受理を
    /// 狭める側にだけ働く（設計書 02-05「Value terms and binding relations」）。
    /// 値の文脈の各節から根の方へ辿って最初に出会う、記録する文脈に常に残す節
    /// （引数・事実・`bind` 以外の束縛）の番号。無ければ `NO_CONTEXT_LINK`。
    ///
    /// 記録する文脈（`obligation_context_refs` の `narrow` でない形）が落とすのは、
    /// 参照されない `bind` の局所だけである。義務ごとに鎖を本体の先頭まで辿ると、
    /// `bind` の数と義務の数の積の手間になる。表は義務の判定の前に一度だけ作る。
    fn always_kept_links(&self) -> Vec<u32> {
        let mut links: Vec<u32> = Vec::with_capacity(self.value_contexts.len());
        for (index, node) in self.value_contexts.iter().enumerate() {
            let kept = match &node.entry {
                ValueCtxEntry::Binding { binding, .. } => !matches!(
                    self.decls
                        .resolved
                        .bindings
                        .get(*binding)
                        .map(|info| info.kind),
                    Some(crate::resolve::BindingKind::Local(
                        crate::resolve::LocalKind::BindVar
                    ))
                ),
                ValueCtxEntry::Arg { .. } | ValueCtxEntry::Fact { .. } => true,
            };
            let link = if kept {
                u32::try_from(index).unwrap_or(NO_CONTEXT_LINK)
            } else {
                // 親は子より先に積まれる（`push_value_context`）。そうでない表は
                // 速い経路を使わない印にする。
                match node.parent {
                    None => NO_CONTEXT_LINK,
                    Some(parent) => usize::try_from(parent.0)
                        .ok()
                        .filter(|parent| *parent < index)
                        .and_then(|parent| links.get(parent).copied())
                        .unwrap_or(UNKNOWN_CONTEXT_LINK),
                }
            };
            links.push(link);
        }
        links
    }

    /// 記録する文脈（全節）を作る。義務の型・値と常に残す節がどの局所も参照
    /// しなければ、`always_kept_links` で `bind` の局所を飛ばして常に残す節だけを
    /// 辿る。このとき `obligation_context_refs` も `bind` の局所を一つも残さないので、
    /// 結果は同じである。局所を参照するときは従来の経路で閉包を作る。
    fn recorded_obligation_context(
        &self,
        links: &[u32],
        context: ValueCtxId,
        from: &Ty,
        to: &Ty,
        value: Option<&Term>,
    ) -> Result<Vec<ValueCtxEntry>, UnresolvedContextType> {
        let mut locals = Vec::new();
        resolved_locals::collect(from, &mut locals);
        resolved_locals::collect(to, &mut locals);
        if let Some(value) = value {
            collect_term_locals(value, &mut locals);
        }
        if locals.is_empty()
            && let Some(Ok(entries)) = self.always_kept_context(links, context)
        {
            return Ok(entries);
        }
        self.obligation_context(
            context,
            from,
            to,
            value,
            false,
            SlotKeep {
                slots: &self.kept_call_slots,
                own: None,
                owner: None,
            },
        )
    }

    /// 外の `None` は速い経路を使えないこと（局所を参照する節がある、表が使えない）、
    /// 内の `Err` は型が未確定な節を表す。
    fn always_kept_context(
        &self,
        links: &[u32],
        context: ValueCtxId,
    ) -> Option<Result<Vec<ValueCtxEntry>, UnresolvedContextType>> {
        let mut entries = Vec::new();
        let mut locals = Vec::new();
        let mut cursor = *links.get(usize::try_from(context.0).ok()?)?;
        while cursor != NO_CONTEXT_LINK {
            if cursor == UNKNOWN_CONTEXT_LINK {
                return None;
            }
            let node = self.value_contexts.get(usize::try_from(cursor).ok()?)?;
            match &node.entry {
                ValueCtxEntry::Binding { binding, ty } => {
                    if self.solver.unresolved_type(ty) {
                        return Some(Err(UnresolvedContextType::Binding(*binding)));
                    }
                    let resolved = lift(&self.solver.finalize(ty, self.decls.resolved));
                    collect_ty_locals(&resolved, &mut locals);
                }
                ValueCtxEntry::Arg { call, ty, .. } => {
                    if self.solver.unresolved_type(ty) && !defaultable_slot_core(&self.solver, ty) {
                        return Some(Err(UnresolvedContextType::Argument(*call)));
                    }
                    let resolved = lift(&self.solver.finalize(ty, self.decls.resolved));
                    collect_ty_locals(&resolved, &mut locals);
                }
                ValueCtxEntry::Fact { pred, .. } => {
                    if pred_mentions_local(pred) {
                        let mut terms = Vec::new();
                        collect_pred_terms(pred, &mut terms);
                        for term in terms {
                            collect_term_locals(term, &mut locals);
                        }
                    }
                }
            }
            if !locals.is_empty() {
                return None;
            }
            entries.push(node.entry.clone());
            cursor = match node.parent {
                None => NO_CONTEXT_LINK,
                Some(parent) => *links.get(usize::try_from(parent.0).ok()?)?,
            };
        }
        Some(Ok(entries))
    }

    /// 自明な義務の文脈を作らずに済むかを確かめる。常に残す節がどれも局所を参照
    /// しなければ、従来の経路も `bind` の局所を残さず、文脈に無い局所を除く処理も
    /// 働かない（E0474 にならない）。このとき、常に残す節に未確定の型があるか
    /// だけで結果が決まる。外の `None` は通常の経路で文脈を作る必要があること、
    /// `Some(Err(_))` は未確定の型があることを表す。
    ///
    /// 節の型は義務の判定の間は変わらないので、節ごとの結果を `seen` に覚える
    /// （同じ呼び出しの引数の節を、欄や引数の義務ごとに具体化し直さない）。
    fn always_kept_resolved(
        &self,
        links: &[u32],
        context: ValueCtxId,
        seen: &mut [KeptEntryState],
        excluded: Option<&HashSet<usize>>,
    ) -> Option<Result<(), UnresolvedContextType>> {
        let mut cursor = *links.get(usize::try_from(context.0).ok()?)?;
        while cursor != NO_CONTEXT_LINK {
            if cursor == UNKNOWN_CONTEXT_LINK {
                return None;
            }
            let index = usize::try_from(cursor).ok()?;
            let node = self.value_contexts.get(index)?;
            if excluded.is_some_and(|excluded| excluded.contains(&index)) {
                cursor = match node.parent {
                    None => NO_CONTEXT_LINK,
                    Some(parent) => *links.get(usize::try_from(parent.0).ok()?)?,
                };
                continue;
            }
            let state = match seen.get(index)? {
                KeptEntryState::Unknown => {
                    let state = self.kept_entry_state(&node.entry);
                    if let Some(slot) = seen.get_mut(index) {
                        *slot = state;
                    }
                    state
                }
                known @ (KeptEntryState::Plain
                | KeptEntryState::Local
                | KeptEntryState::Unresolved(_)) => *known,
            };
            match state {
                KeptEntryState::Unknown | KeptEntryState::Local => return None,
                KeptEntryState::Unresolved(error) => return Some(Err(error)),
                KeptEntryState::Plain => {}
            }
            cursor = match node.parent {
                None => NO_CONTEXT_LINK,
                Some(parent) => *links.get(usize::try_from(parent.0).ok()?)?,
            };
        }
        Some(Ok(()))
    }

    /// 常に残す一つの節を、従来の経路（`obligation_context_refs`）と同じ規則で
    /// 調べる。
    fn kept_entry_state(&self, entry: &ValueCtxEntry) -> KeptEntryState {
        let mut locals = Vec::new();
        match entry {
            ValueCtxEntry::Binding { binding, ty } => {
                if self.solver.unresolved_type(ty) {
                    return KeptEntryState::Unresolved(UnresolvedContextType::Binding(*binding));
                }
                collect_ty_locals(
                    &lift(&self.solver.finalize(ty, self.decls.resolved)),
                    &mut locals,
                );
            }
            ValueCtxEntry::Arg { call, ty, .. } => {
                if self.solver.unresolved_type(ty) && !defaultable_slot_core(&self.solver, ty) {
                    return KeptEntryState::Unresolved(UnresolvedContextType::Argument(*call));
                }
                collect_ty_locals(
                    &lift(&self.solver.finalize(ty, self.decls.resolved)),
                    &mut locals,
                );
            }
            ValueCtxEntry::Fact { pred, .. } => {
                if pred_mentions_local(pred) {
                    return KeptEntryState::Local;
                }
            }
        }
        if locals.is_empty() {
            KeptEntryState::Plain
        } else {
            KeptEntryState::Local
        }
    }

    /// 値の文脈の表の中の、局所ごとの `Binding` の節の位置。同じ局所の節が二つ以上
    /// あれば `None` にする（どの節が文脈の鎖に在るかを位置だけで決められないので、
    /// その局所を読む義務は従来の経路で文脈を作る）。
    fn binding_entry_indices(&self) -> HashMap<BindingId, Option<usize>> {
        let mut entries = HashMap::new();
        for (index, node) in self.value_contexts.iter().enumerate() {
            if let ValueCtxEntry::Binding { binding, .. } = &node.entry {
                entries
                    .entry(*binding)
                    .and_modify(|slot| *slot = None)
                    .or_insert(Some(index));
            }
        }
        entries
    }

    /// 局所を読む自明な義務について、従来の経路（`obligation_context_refs` の `narrow`
    /// でない形と `out_context_entries_checked`）が誤りなく文脈を作れることを、文脈を
    /// 写さずに確かめる。真を返すのは次の全てが成り立つときだけである。
    ///
    /// - 常に残す節（`always_kept_links` で辿る節）と、義務の型・値の項と残す節の型・
    ///   事実が読む局所の節の閉包の、どの節の型も確定している。
    /// - 閉包の各局所の `Binding` の節が値の文脈の表に一つだけあり、義務の文脈の鎖に在る。
    ///
    /// このとき従来の経路が残す節はこの閉包と同じであり、未確定の型の E0407 も、
    /// 文脈に無い局所を除けない E0474 も生じない。どれかが成り立たなければ偽を返し、
    /// 呼び出し側は従来の経路で文脈を作る（診断はそちらが同じ位置に出す）。
    fn trivial_context_closed(
        &self,
        links: &[u32],
        context: ValueCtxId,
        locals: &[BindingId],
        entries: &HashMap<BindingId, Option<usize>>,
        seen: &mut [KeptEntryState],
    ) -> bool {
        let mut pending: Vec<BindingId> = locals.to_vec();
        // 常に残す節を辿り、局所を読む節の局所を閉包へ足す。
        let Some(mut cursor) = usize::try_from(context.0)
            .ok()
            .and_then(|index| links.get(index))
            .copied()
        else {
            return false;
        };
        while cursor != NO_CONTEXT_LINK {
            if cursor == UNKNOWN_CONTEXT_LINK {
                return false;
            }
            let Some(index) = usize::try_from(cursor).ok() else {
                return false;
            };
            match self.entry_state_cached(index, seen) {
                Some(KeptEntryState::Plain) => {}
                Some(KeptEntryState::Local) => {
                    let Some(node) = self.value_contexts.get(index) else {
                        return false;
                    };
                    self.entry_locals(&node.entry, &mut pending);
                }
                Some(KeptEntryState::Unknown | KeptEntryState::Unresolved(_)) | None => {
                    return false;
                }
            }
            let Some(node) = self.value_contexts.get(index) else {
                return false;
            };
            cursor = match node.parent {
                None => NO_CONTEXT_LINK,
                Some(parent) => match usize::try_from(parent.0)
                    .ok()
                    .and_then(|parent| links.get(parent))
                {
                    Some(link) => *link,
                    None => return false,
                },
            };
        }
        // 閉包の局所の節を、それが読む局所まで辿る。
        let mut visited: Vec<BindingId> = Vec::new();
        while let Some(binding) = pending.pop() {
            if visited.contains(&binding) {
                continue;
            }
            visited.push(binding);
            let Some(Some(index)) = entries.get(&binding).copied() else {
                return false;
            };
            if !self.context_has_ancestor(context, index) {
                return false;
            }
            match self.entry_state_cached(index, seen) {
                Some(KeptEntryState::Plain) => {}
                Some(KeptEntryState::Local) => {
                    let Some(node) = self.value_contexts.get(index) else {
                        return false;
                    };
                    self.entry_locals(&node.entry, &mut pending);
                }
                Some(KeptEntryState::Unknown | KeptEntryState::Unresolved(_)) | None => {
                    return false;
                }
            }
        }
        true
    }

    /// 節の状態（`kept_entry_state`）を、位置ごとに覚えて返す。
    fn entry_state_cached(
        &self,
        index: usize,
        seen: &mut [KeptEntryState],
    ) -> Option<KeptEntryState> {
        let node = self.value_contexts.get(index)?;
        match seen.get(index)? {
            KeptEntryState::Unknown => {
                let state = self.kept_entry_state(&node.entry);
                if let Some(slot) = seen.get_mut(index) {
                    *slot = state;
                }
                Some(state)
            }
            known @ (KeptEntryState::Plain
            | KeptEntryState::Local
            | KeptEntryState::Unresolved(_)) => Some(*known),
        }
    }

    /// 節が読む局所を、従来の経路（`obligation_context_refs` の `narrow` でない形）と
    /// 同じ規則で集める。型は確定した形から、事実は述語の項から集める。
    fn entry_locals(&self, entry: &ValueCtxEntry, out: &mut Vec<BindingId>) {
        match entry {
            ValueCtxEntry::Binding { ty, .. } | ValueCtxEntry::Arg { ty, .. } => {
                collect_ty_locals(&lift(&self.solver.finalize(ty, self.decls.resolved)), out);
            }
            ValueCtxEntry::Fact { pred, .. } => {
                if pred_mentions_local(pred) {
                    let mut terms = Vec::new();
                    collect_pred_terms(pred, &mut terms);
                    for term in terms {
                        collect_term_locals(term, out);
                    }
                }
            }
        }
    }

    /// 表の位置 `index` の節が、`context` から根までの鎖に在るか。親は子より先に
    /// 積まれる（`push_value_context`）ので、位置が `index` を下回ったら辿るのを止める。
    /// 順序の崩れた表では偽になり、呼び出し側は従来の経路を使う。
    fn context_has_ancestor(&self, context: ValueCtxId, index: usize) -> bool {
        let mut current = Some(context);
        while let Some(id) = current {
            let Some(position) = usize::try_from(id.0).ok() else {
                return false;
            };
            if position == index {
                return true;
            }
            if position < index {
                return false;
            }
            let Some(node) = self.value_contexts.get(position) else {
                return false;
            };
            current = node.parent;
        }
        false
    }

    /// 文脈の鎖を、表の位置と節への参照の列として内側から根まで辿る。
    fn context_chain_with_indices(&self, context: ValueCtxId) -> Vec<(usize, &ValueCtxEntry)> {
        chain::iter(&self.value_contexts, context).collect()
    }

    /// 型が未確定で、文脈から除く候補にできる節なら、その診断の種類を返す。
    /// 制約の無い値の型変数だけの型に限る（`IHead::Var`・未確定の契約・制約の付いた
    /// 型変数・関数型を含む型は、独立の検査で必ず断られることを確かめていないので除かない）。
    fn prunable_unresolved(&self, entry: &ValueCtxEntry) -> Option<UnresolvedContextType> {
        match entry {
            ValueCtxEntry::Binding { binding, ty } => (self.solver.unresolved_type(ty)
                && self.solver.only_unconstrained_vars(ty))
            .then_some(UnresolvedContextType::Binding(*binding)),
            ValueCtxEntry::Arg { call, ty, .. } => (self.solver.unresolved_type(ty)
                && !defaultable_slot_core(&self.solver, ty)
                && self.solver.only_unconstrained_vars(ty))
            .then_some(UnresolvedContextType::Argument(*call)),
            ValueCtxEntry::Fact { .. } => None,
        }
    }

    /// 節が読む局所と引数のスロットを、型は zonk した形から、事実は述語から集める。
    fn entry_dependencies(
        &self,
        entry: &ValueCtxEntry,
        locals: &mut Vec<BindingId>,
        slots: &mut Vec<(NodeId, u32)>,
    ) {
        match entry {
            ValueCtxEntry::Binding { ty, .. } | ValueCtxEntry::Arg { ty, .. } => {
                let ty = self.solver.zonk(ty);
                collect_ty_locals(&ty, locals);
                collect_ty_slots(&ty, slots);
            }
            ValueCtxEntry::Fact { pred, .. } => {
                pred_free_locals(pred, locals);
                collect_pred_slots(pred, slots);
            }
        }
    }

    /// 未確定の型を持つ節のうち、義務の型・値から参照の閉包 R に入らないものを
    /// 文脈から除く集合を返す。R が未確定の節と交わるときと、除く候補が無いときは
    /// `Err` を返す（今の E0407 のまま断る）。
    fn resolve_unresolved_context(
        &self,
        chain: &[(usize, &ValueCtxEntry)],
        from: &Ty,
        to: &Ty,
        value: Option<&Term>,
        fallback: UnresolvedContextType,
    ) -> Result<HashSet<usize>, UnresolvedContextType> {
        let mut unresolved = Vec::new();
        for &(index, entry) in chain {
            if let Some(error) = self.prunable_unresolved(entry) {
                unresolved.push((index, error));
            }
        }
        if unresolved.is_empty() {
            return Err(fallback);
        }
        // 篩の無いスカラーへ頂上の篩を忘れるだけの流れ（`Ty.LeQ.forget`）では、
        // 出どころの頂の篩は判定に使わない。参照の閉包も基の型から取る。
        let trivial_forget = !to.has_refinement()
            && matches!(to, Ty::Con(_, args, _) if args.is_empty())
            && from.base() == to;
        let r_from = if trivial_forget { from.base() } else { from };
        let mut r_locals = Vec::new();
        let mut r_slots = Vec::new();
        collect_ty_locals(&lift(r_from), &mut r_locals);
        collect_ty_locals(&lift(to), &mut r_locals);
        collect_ty_slots(&lift(r_from), &mut r_slots);
        collect_ty_slots(&lift(to), &mut r_slots);
        if let Some(value) = value {
            collect_term_locals(value, &mut r_locals);
            collect_term_slots(value, &mut r_slots);
        }
        let mut r_entries = HashSet::new();
        loop {
            let mut changed = false;
            for &(index, entry) in chain {
                if r_entries.contains(&index) {
                    continue;
                }
                let needed = match entry {
                    ValueCtxEntry::Binding { binding, .. } => r_locals.contains(binding),
                    ValueCtxEntry::Arg {
                        call, index: slot, ..
                    } => r_slots.contains(&(*call, *slot)),
                    ValueCtxEntry::Fact { pred, .. } => {
                        let mut locals = Vec::new();
                        pred_free_locals(pred, &mut locals);
                        let mut slots = Vec::new();
                        collect_pred_slots(pred, &mut slots);
                        locals.iter().any(|binding| r_locals.contains(binding))
                            || slots.iter().any(|slot| r_slots.contains(slot))
                    }
                };
                if needed {
                    r_entries.insert(index);
                    self.entry_dependencies(entry, &mut r_locals, &mut r_slots);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        for &(index, error) in &unresolved {
            if r_entries.contains(&index) {
                return Err(error);
            }
        }
        let mut excluded = HashSet::new();
        let mut removed_locals: Vec<BindingId> = Vec::new();
        let mut removed_slots: Vec<(NodeId, u32)> = Vec::new();
        fn push_unique<T: PartialEq>(values: &mut Vec<T>, value: T) {
            if !values.contains(&value) {
                values.push(value);
            }
        }
        for &(index, _) in &unresolved {
            excluded.insert(index);
            let Some((_, entry)) = chain.iter().find(|(position, _)| *position == index) else {
                return Err(fallback);
            };
            match entry {
                ValueCtxEntry::Binding { binding, .. } => {
                    push_unique(&mut removed_locals, *binding)
                }
                ValueCtxEntry::Arg {
                    call, index: slot, ..
                } => push_unique(&mut removed_slots, (*call, *slot)),
                ValueCtxEntry::Fact { .. } => {}
            }
        }
        loop {
            let mut changed = false;
            for &(index, entry) in chain {
                if excluded.contains(&index) {
                    continue;
                }
                let mut locals = Vec::new();
                let mut slots = Vec::new();
                self.entry_dependencies(entry, &mut locals, &mut slots);
                if locals
                    .iter()
                    .any(|binding| removed_locals.contains(binding))
                    || slots.iter().any(|slot| removed_slots.contains(slot))
                {
                    excluded.insert(index);
                    match entry {
                        ValueCtxEntry::Binding { binding, .. } => {
                            push_unique(&mut removed_locals, *binding)
                        }
                        ValueCtxEntry::Arg {
                            call, index: slot, ..
                        } => push_unique(&mut removed_slots, (*call, *slot)),
                        ValueCtxEntry::Fact { .. } => {}
                    }
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        for &(index, entry) in chain {
            if excluded.contains(&index) {
                continue;
            }
            let mut locals = Vec::new();
            let mut slots = Vec::new();
            self.entry_dependencies(entry, &mut locals, &mut slots);
            if locals
                .iter()
                .any(|binding| removed_locals.contains(binding))
                || slots.iter().any(|slot| removed_slots.contains(slot))
            {
                return Err(fallback);
            }
        }
        let mut obligation_locals = Vec::new();
        let mut obligation_slots = Vec::new();
        collect_ty_locals(&lift(r_from), &mut obligation_locals);
        collect_ty_locals(&lift(to), &mut obligation_locals);
        collect_ty_slots(&lift(r_from), &mut obligation_slots);
        collect_ty_slots(&lift(to), &mut obligation_slots);
        if let Some(value) = value {
            collect_term_locals(value, &mut obligation_locals);
            collect_term_slots(value, &mut obligation_slots);
        }
        if obligation_locals
            .iter()
            .any(|binding| removed_locals.contains(binding))
            || obligation_slots
                .iter()
                .any(|slot| removed_slots.contains(slot))
        {
            return Err(fallback);
        }
        Ok(excluded)
    }

    fn obligation_context(
        &self,
        context: ValueCtxId,
        from: &Ty,
        to: &Ty,
        value: Option<&Term>,
        narrow: bool,
        keep: SlotKeep<'_>,
    ) -> Result<Vec<ValueCtxEntry>, UnresolvedContextType> {
        self.obligation_context_excluding(
            context,
            from,
            to,
            value,
            narrow,
            ObligationContextFilter {
                keep,
                excluded: None,
            },
        )
    }

    fn obligation_context_excluding(
        &self,
        context: ValueCtxId,
        from: &Ty,
        to: &Ty,
        value: Option<&Term>,
        narrow: bool,
        filter: ObligationContextFilter<'_>,
    ) -> Result<Vec<ValueCtxEntry>, UnresolvedContextType> {
        let ObligationContextFilter { keep, excluded } = filter;
        // 文脈の鎖を節の写しの列にせず、節への参照の列として辿る。鎖の全体を
        // 写すと、本体の長さと義務の数の積になり、長い本体で義務が多いと
        // 二乗の確保になる（設計書 02-05「Post-body checks」）。
        let chain: Vec<&ValueCtxEntry> = chain::iter(&self.value_contexts, context)
            .filter_map(|(index, entry)| {
                (!excluded.is_some_and(|excluded| excluded.contains(&index))).then_some(entry)
            })
            .collect();
        let result = obligation_context_refs(
            &chain,
            &self.solver,
            self.decls.resolved,
            from,
            to,
            value,
            ObligationContextKeep {
                narrow,
                bound_slots: keep,
            },
        );
        match result {
            Ok(entries) => Ok(entries),
            Err(error) if excluded.is_none() => {
                // 未確定の節の除外にだけ、元の添字を含む鎖が要る。
                let all = self.context_chain_with_indices(context);
                let excluded = self.resolve_unresolved_context(&all, from, to, value, error)?;
                self.obligation_context_excluding(
                    context,
                    from,
                    to,
                    value,
                    narrow,
                    ObligationContextFilter {
                        keep,
                        excluded: Some(&excluded),
                    },
                )
            }
            Err(error) => Err(error),
        }
    }

    /// 証明に使う文脈から、義務の型・値が参照しない引数の節を除く。
    ///
    /// Lean の `.call` の腕の `exprAs` は全引数を積んだ `env` の下で比べる。
    /// 処理系は同じ全文脈を記録に残すが、証明の手数が引数の数で打ち切られない
    /// よう、判定には参照されるスロットの閉包だけを渡す。参照されない引数の型は
    /// スロットの事実だけを足すので、落としても証明に要る事実は失わない。
    /// 前提を減らすことは受理を狭める側にだけ働く。
    ///
    /// ただし、直接の頭の呼び出しで束縛した引数の関係（構成子の呼出し・record の
    /// 構成の、`dataEq` を含む関係）は、照会がそのスロットを読まなくても残す。
    /// Lean の related の候補は束縛した全引数の関係を前提に入れるため、落とすと
    /// 処理系の照会が Lean の照会の部分集合になり、一対一に対応しない。束縛でない
    /// 引数の節の絞り込みは従来どおりである。束縛の関係を作れた呼び出しでは、
    /// その評価する引数も同じく残す（Lean は評価する全引数を束縛する）。
    /// ただし、義務の主語であるスロット自身の節は残さず（関係が二度入らない）、
    /// 義務の文脈がその呼び出しの全引数の文脈であるときだけ残す（持ち主の条件。
    /// ラムダの本体のような外側の呼び出しの文脈でない義務へは残さない）。
    ///
    /// 残す `Binding` の型と `Fact` の述語が引数のスロットを読むなら、その
    /// `Arg` の節も残す。残さないと、文脈の型の sort を引けずに問い合わせが
    /// 内部の不具合（`IllSorted`・`OpenContext`）で失敗する（設計書 02-05「Connecting refinement obligations to decision」）。
    /// 依存の閉包を求めるだけで、新しく前提にする節は無い。
    pub(super) fn relevant_out_context(
        ctx: &[OutCtxEntry],
        from: &Ty,
        to: &Ty,
        value: Option<&Term>,
        bound_slots: SlotKeep<'_>,
    ) -> Vec<OutCtxEntry> {
        // Binding と Fact は必ず残す。引数の節が無ければ、スロットの閉包を
        // 作っても同じ列なので、型と述語を写して走査しない（設計書 02-05「Value terms and binding relations」）。
        if !ctx
            .iter()
            .any(|entry| matches!(entry, OutCtxEntry::Arg { .. }))
        {
            return ctx.to_vec();
        }
        let from = lift(from);
        let to = lift(to);
        let mut slots = Vec::new();
        collect_ty_slots(&from, &mut slots);
        collect_ty_slots(&to, &mut slots);
        if let Some(value) = value {
            collect_term_slots(value, &mut slots);
        }
        let mut kept = vec![false; ctx.len()];
        loop {
            let mut changed = false;
            for (index, entry) in ctx.iter().enumerate() {
                if kept.get(index).copied().unwrap_or(false) {
                    continue;
                }
                let needed = match entry {
                    OutCtxEntry::Arg { call, index, .. } => {
                        slots.contains(&(*call, *index)) || bound_slots.keeps((*call, *index))
                    }
                    OutCtxEntry::Binding { .. } | OutCtxEntry::Fact { .. } => true,
                };
                if !needed {
                    continue;
                }
                match entry {
                    OutCtxEntry::Arg { ty, .. } => {
                        let ty = lift(ty);
                        collect_ty_slots(&ty, &mut slots);
                    }
                    // 束縛の型は、ラムダの引数が期待型の前の引数を読む形で
                    // `ArgSlot` を持つ。その `Arg` を落とすと文脈の型の sort を
                    // 引けなくなる。
                    OutCtxEntry::Binding { ty, .. } => {
                        let ty = lift(ty);
                        collect_ty_slots(&ty, &mut slots);
                    }
                    // 分岐の事実と判定の関数の事実も引数のスロットを読む。
                    OutCtxEntry::Fact { pred, .. } => collect_pred_slots(pred, &mut slots),
                }
                if let Some(slot) = kept.get_mut(index) {
                    *slot = true;
                }
                changed = true;
            }
            if !changed {
                break;
            }
        }
        let mut entries = Vec::new();
        for (index, entry) in ctx.iter().enumerate() {
            if kept.get(index).copied().unwrap_or(false) {
                entries.push(entry.clone());
            }
        }
        entries
    }

    /// 文脈の `Binding` と `Arg` の型が全て確定しているか。
    ///
    /// 同じ親を共有する文脈を義務ごとに根まで辿ると、義務の数と文脈の長さの積に
    /// なる。確定したかを文脈の id ごとに覚え、既に辿った接頭辞を再利用する。
    fn context_types_resolved(
        &self,
        context: ValueCtxId,
        cache: &mut HashMap<ValueCtxId, bool>,
    ) -> bool {
        if let Some(resolved) = cache.get(&context) {
            return *resolved;
        }
        let mut pending = Vec::new();
        let mut current = Some(context);
        let resolved = loop {
            let Some(id) = current else {
                break true;
            };
            if let Some(cached) = cache.get(&id) {
                break *cached;
            }
            let Some(entry) = usize::try_from(id.0)
                .ok()
                .and_then(|index| self.value_contexts.get(index))
            else {
                break false;
            };
            pending.push(id);
            match &entry.entry {
                ValueCtxEntry::Binding { ty, .. } | ValueCtxEntry::Arg { ty, .. } => {
                    if self.solver.unresolved_type(ty) {
                        break false;
                    }
                }
                ValueCtxEntry::Fact { .. } => {}
            }
            current = entry.parent;
        };
        for id in pending {
            cache.insert(id, resolved);
        }
        resolved
    }

    /// 型が参照する局所のうち、値の文脈に `Binding` として在るものを `present` へ足す。
    /// 文脈全体の集合は作らず、まだ問うていない局所だけを近い側から探す。
    fn note_type_locals_present(
        &self,
        context: ValueCtxId,
        ty: &ITy,
        present: &mut HashSet<BindingId>,
    ) {
        let mut locals = Vec::new();
        collect_ty_locals(ty, &mut locals);
        for binding in locals {
            if !present.contains(&binding) && self.local_in_context(context, binding) {
                present.insert(binding);
            }
        }
    }

    /// 述語が参照する局所について、`note_type_locals_present` と同じことをする。
    fn note_pred_locals_present(
        &self,
        context: ValueCtxId,
        pred: &Pred,
        present: &mut HashSet<BindingId>,
    ) {
        let mut terms = Vec::new();
        collect_pred_terms(pred, &mut terms);
        let mut locals = Vec::new();
        for term in &terms {
            collect_term_locals(term, &mut locals);
        }
        for binding in locals {
            if !present.contains(&binding) && self.local_in_context(context, binding) {
                present.insert(binding);
            }
        }
    }

    /// 束縛 `binding` が `context` の文脈の `Binding` の節に在るか。
    fn local_in_context(&self, context: ValueCtxId, binding: BindingId) -> bool {
        let mut current = Some(context);
        while let Some(id) = current {
            let Some(entry) = usize::try_from(id.0)
                .ok()
                .and_then(|index| self.value_contexts.get(index))
            else {
                return false;
            };
            if let ValueCtxEntry::Binding {
                binding: present, ..
            } = &entry.entry
                && *present == binding
            {
                return true;
            }
            current = entry.parent;
        }
        false
    }

    /// 局所の束縛が全て `context` の文脈の `Binding` の節に在るか。
    ///
    /// 文脈の鎖を節の写しの列にせず、参照のまま近い側から辿り、全て見つかった時点で
    /// 止める。義務ごとに鎖の全体を写すと、本体の長さと義務の数の積の確保になる
    /// （性能の short の classes-300。値の項を持つ呼び出しの義務ごとに問う）。
    fn locals_present_in(&self, context: ValueCtxId, locals: &[BindingId]) -> bool {
        let mut remaining: Vec<BindingId> = Vec::with_capacity(locals.len());
        for binding in locals {
            if !remaining.contains(binding) {
                remaining.push(*binding);
            }
        }
        let mut current = Some(context);
        while !remaining.is_empty() {
            let Some(entry) = current
                .and_then(|id| usize::try_from(id.0).ok())
                .and_then(|index| self.value_contexts.get(index))
            else {
                return false;
            };
            if let ValueCtxEntry::Binding { binding, .. } = &entry.entry {
                remaining.retain(|wanted| wanted != binding);
            }
            current = entry.parent;
        }
        true
    }

    /// `term` の局所が全て `context` の文脈の `Binding` の節に在るか。
    fn term_locals_present(&self, context: ValueCtxId, term: &Term) -> bool {
        let mut locals = Vec::new();
        collect_term_locals(term, &mut locals);
        self.locals_present_in(context, &locals)
    }

    /// 第二相が選んだリストの要素型が外側の引数を読むなら、要素の検査にも
    /// その引数の文脈を使う。型は第二相のセルを通じて既に全ての義務と共有する
    /// （設計書 02-05「Determining refinement layers」）。ここでは型を選び直さない。
    ///
    /// 付け替えた義務ごとに、元の文脈と付け替えた先の文脈を返す。束縛の値の関係を
    /// 補った後に `restore_list_element_contexts` が付け替えを見直すためである。
    fn prepare_list_destination_contexts(&mut self) -> Vec<ListElementMove> {
        let mut updates = Vec::new();
        for (node, elements) in &self.list_elements {
            let Some(expression) = self.expr_types.get(*node) else {
                continue;
            };
            let resolved = self.solver.zonk(expression);
            let Some(destination) = list_element_raw(&resolved) else {
                continue;
            };
            let calls = arg_slot_calls_in_ty(destination);
            if calls.len() != 1 {
                continue;
            }
            let Some(context) = calls
                .first()
                .and_then(|call| self.call_contexts.get(*call))
                .copied()
            else {
                continue;
            };
            if elements.iter().flatten().all(|index| {
                let Some(obligation) = self.refine_obligations.get(*index) else {
                    return false;
                };
                let mut locals = Vec::new();
                collect_ty_locals(&self.solver.zonk(&obligation.from), &mut locals);
                self.locals_present_in(context, &locals)
            }) {
                updates.extend(elements.iter().flatten().map(|index| (*index, context)));
            }
        }
        let mut moves = Vec::with_capacity(updates.len());
        for (index, context) in updates {
            if let Some(obligation) = self.refine_obligations.get_mut(index) {
                moves.push(ListElementMove {
                    obligation: index,
                    original: obligation.ctx,
                    moved: context,
                });
                obligation.ctx = context;
            }
        }
        moves
    }

    /// 付け替えたリストの要素の義務のうち、束縛の値の関係を補った後の出どころの型が
    /// 付け替えた先の文脈に無い局所を読むものを、要素の位置の文脈へ戻す。
    ///
    /// 付け替えの判定は関係を補う前の型で行う。注釈の無い別名の束縛（`bind b <- a`）
    /// の局所の型には、後で右辺の局所との関係が加わるので、その別名を要素に置くと、
    /// 出どころの型が呼び出しより後の局所を読む。付け替えた先の文脈にその局所が
    /// 無いと、判定の前に出どころの篩が除かれ、受理すべき要素を拒否する。要素の位置の
    /// 文脈は、その位置で見える束縛を全て持つ（設計書 02-05「Destination-driven type arguments and
    /// element types」）。出どころの局所が揃う義務の付け替えは変えない。
    ///
    /// 戻すのは、確定した行き先の型が読む呼び出しの引数のスロットが要素の位置の
    /// 文脈にも全て在るときに限る。行き先に開いたスロットが残るまま戻すと、
    /// 問い合わせでそのスロットの sort を引けず、処理系の不具合になる。戻さなければ
    /// 従来どおりの判定であり、受理は広がらない。
    fn restore_list_element_contexts(&mut self, moves: Vec<ListElementMove>) {
        for movement in moves {
            let Some(obligation) = self.refine_obligations.get(movement.obligation) else {
                continue;
            };
            let mut locals = Vec::new();
            collect_ty_locals(&self.solver.zonk(&obligation.from), &mut locals);
            if self.locals_present_in(movement.moved, &locals) {
                continue;
            }
            let to = self.solver.zonk(&obligation.to);
            if self.solver.unresolved_type(&to) || self.solver.contains_error(&to) {
                continue;
            }
            let mut slots = Vec::new();
            collect_ty_slots(
                &lift(&self.solver.finalize(&to, self.decls.resolved)),
                &mut slots,
            );
            if !self.slots_present_in(movement.original, &slots) {
                continue;
            }
            if let Some(obligation) = self.refine_obligations.get_mut(movement.obligation) {
                obligation.ctx = movement.original;
            }
        }
    }

    /// 引数のスロットが全て `context` の文脈の `Arg` の節に在るか。
    fn slots_present_in(&self, context: ValueCtxId, slots: &[(NodeId, u32)]) -> bool {
        let mut remaining: Vec<(NodeId, u32)> = Vec::with_capacity(slots.len());
        for slot in slots {
            if !remaining.contains(slot) {
                remaining.push(*slot);
            }
        }
        let mut current = Some(context);
        while !remaining.is_empty() {
            let Some(entry) = current
                .and_then(|id| usize::try_from(id.0).ok())
                .and_then(|index| self.value_contexts.get(index))
            else {
                return false;
            };
            if let ValueCtxEntry::Arg { call, index, .. } = &entry.entry {
                remaining.retain(|wanted| *wanted != (*call, *index));
            }
            current = entry.parent;
        }
        true
    }

    /// 義務の型と値の項が参照する局所のうち、値の文脈に `Binding` の節として在るもの。
    ///
    /// 文脈の全体を集合に写さず、参照する局所だけを近い側から探す。関数の本体の
    /// 長さに比例する集合を義務ごとに作ると、義務の数に対して二乗の費用になる。
    /// 見つかった局所が全て揃った時点で辿るのを止める（局所は直近の束縛ほど近い）。
    /// 案内の型に書ける局所と、その値の sort。合流の位置の値の文脈の
    /// `Binding` に在る局所だけを、近い側を優先して集める。
    pub(super) fn guide_local_sorts(
        &self,
        context: Option<ValueCtxId>,
    ) -> HashMap<BindingId, Sort> {
        let mut sorts = HashMap::new();
        let mut current = context;
        while let Some(id) = current {
            let Some(entry) = usize::try_from(id.0)
                .ok()
                .and_then(|index| self.value_contexts.get(index))
            else {
                break;
            };
            if let ValueCtxEntry::Binding { binding, ty } = &entry.entry
                && !sorts.contains_key(binding)
            {
                let finalized = self.solver.finalize(ty, self.decls.resolved);
                if let Some(sort) = super::decls::sort_of_ty(&finalized) {
                    sorts.insert(*binding, sort);
                }
            }
            current = entry.parent;
        }
        sorts
    }

    fn present_locals(&self, context: ValueCtxId, locals: &[BindingId]) -> HashSet<BindingId> {
        let mut present = HashSet::new();
        if locals.is_empty() {
            return present;
        }
        let mut remaining: Vec<BindingId> = locals.to_vec();
        let mut current = Some(context);
        while let Some(id) = current {
            let Some(entry) = usize::try_from(id.0)
                .ok()
                .and_then(|index| self.value_contexts.get(index))
            else {
                break;
            };
            if let ValueCtxEntry::Binding { binding, .. } = &entry.entry
                && let Some(position) = remaining.iter().position(|wanted| wanted == binding)
            {
                remaining.swap_remove(position);
                present.insert(*binding);
                if remaining.is_empty() {
                    break;
                }
            }
            current = entry.parent;
        }
        present
    }

    /// 型が、値の文脈に無い局所を読むか。
    fn has_absent_locals(&self, ty: &ITy, present: &HashSet<BindingId>) -> bool {
        let mut locals = Vec::new();
        collect_ty_locals(ty, &mut locals);
        locals.iter().any(|binding| !present.contains(binding))
    }

    /// 値の項が、値の文脈に無い局所を読むか。
    fn term_has_absent_locals(&self, term: &Term, present: &HashSet<BindingId>) -> bool {
        let mut locals = Vec::new();
        collect_term_locals(term, &mut locals);
        locals.iter().any(|binding| !present.contains(binding))
    }

    /// 型の引数の変性。data は推論した表、組み込みは `builtin_variances` から引く。
    /// 表に無い data と個数の合わない型は不変にする（`decompose_data` と同じ扱い）。
    pub(super) fn con_variances(&self, con: &TyCon, arity: usize) -> Vec<Variance> {
        match con {
            TyCon::Adt(id) => self
                .decls
                .out
                .data_variances
                .get(*id)
                .filter(|declared| declared.len() == arity)
                .cloned()
                .unwrap_or_else(|| vec![Variance::Invariant; arity]),
            TyCon::Builtin(_) | TyCon::External(_) => {
                super::refine_check::builtin_variances(con, arity)
            }
        }
    }

    // 具体化前の型のまま、葉が refl / forget だけになる包含を確かめる。
    // 型引数の位置は通常の分解と同じ変性で辿り、不変の位置の篩は消さない
    // （設計書 01-12「Surface checking and acceptance with refinements」）。
    #[inline(never)]
    fn type_independent_subtyping(&self, from: &ITy, to: &ITy, value: Option<&Term>) -> bool {
        if value.is_some() {
            return from == to;
        }
        let mut pending = vec![(from, to)];
        while let Some((from, to)) = pending.pop() {
            if from != to {
                match (from, to) {
                    (ITy::Refined(refined), to) if !matches!(to, ITy::Refined(_)) => {
                        pending.push((&refined.base, to));
                    }
                    (ITy::Con(left, from_args, from_ix), ITy::Con(right, to_args, to_ix))
                        if left == right
                            && from_ix == to_ix
                            && from_args.len() == to_args.len() =>
                    {
                        let variances = self.con_variances(left, from_args.len());
                        if variances.len() != from_args.len() {
                            return false;
                        }
                        for ((from, to), variance) in from_args.iter().zip(to_args).zip(variances) {
                            match variance {
                                Variance::Covariant => pending.push((from, to)),
                                Variance::Contravariant => pending.push((to, from)),
                                Variance::Invariant => {
                                    if from != to {
                                        return false;
                                    }
                                }
                            }
                        }
                    }
                    _ => return false,
                }
            }
        }
        true
    }

    /// 値の文脈に無い局所を読む層を除く。共変の位置なら層を除き（受理を狭める側）、
    /// 逆変・不変の位置なら `None` を返す。
    fn strip_absent_locals(
        &self,
        ty: &ITy,
        present: &HashSet<BindingId>,
        polarity: Polarity,
    ) -> Option<ITy> {
        match ty {
            ITy::Refined(refined) => {
                let base = self.strip_absent_locals(&refined.base, present, polarity)?;
                if pred_has_absent_locals(&refined.pred, present) {
                    if polarity == Polarity::Positive {
                        Some(base)
                    } else {
                        None
                    }
                } else {
                    Some(ITy::Refined(Box::new(IRefinedTy {
                        base,
                        binder: refined.binder.clone(),
                        pred: crate::types::refine::SharedPred::clone(&refined.pred),
                    })))
                }
            }
            ITy::Fn(function) => {
                let mut params = Vec::with_capacity(function.params.len());
                for param in &function.params {
                    params.push(self.strip_absent_locals(param, present, polarity.flip())?);
                }
                let ret = self.strip_absent_locals(&function.ret, present, polarity)?;
                let mut failures = Vec::with_capacity(function.effect.failures.len());
                for failure in &function.effect.failures {
                    failures.push(self.strip_absent_locals(failure, present, Polarity::Both)?);
                }
                Some(ITy::Fn(Box::new(IFnTy {
                    contract: function.contract.clone(),
                    params,
                    ret,
                    effect: IEffect {
                        failures,
                        fixed: function.effect.fixed.clone(),
                        var: function.effect.var,
                    },
                })))
            }
            ITy::Con(con, args, range) => {
                let variances = self.con_variances(con, args.len());
                let mut out = Vec::with_capacity(args.len());
                for (index, arg) in args.iter().enumerate() {
                    let variance = variances.get(index).copied().unwrap_or(Variance::Invariant);
                    out.push(self.strip_absent_locals(arg, present, polarity.compose(variance))?);
                }
                Some(ITy::Con(*con, out, range.clone()))
            }
            ITy::App(head, args) => {
                let mut out = Vec::with_capacity(args.len());
                for arg in args {
                    out.push(self.strip_absent_locals(
                        arg,
                        present,
                        polarity.compose(Variance::Invariant),
                    )?);
                }
                Some(ITy::App(*head, out))
            }
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => Some(ty.clone()),
        }
    }

    /// 型が、その呼び出しのスロットを逆変・不変の位置で読むか。
    ///
    /// 共変の位置で層を除くのは受理を狭める側である。逆変（関数型の引数）・不変
    /// （`Reference` などの型引数）の位置で層を除くと前提が消えて受理が広がるので、
    /// その形は呼び出しの時点で断る。
    fn slot_reads_non_positive(&self, ty: &ITy, call: NodeId) -> bool {
        self.slot_reads_at(ty, call, Polarity::Positive)
    }

    fn slot_reads_at(&self, ty: &ITy, call: NodeId, polarity: Polarity) -> bool {
        match ty {
            ITy::Refined(refined) => {
                if polarity != Polarity::Positive && pred_uses_call(&refined.pred, call) {
                    return true;
                }
                self.slot_reads_at(&refined.base, call, polarity)
            }
            ITy::Fn(function) => {
                for param in &function.params {
                    if self.slot_reads_at(param, call, polarity.flip()) {
                        return true;
                    }
                }
                if self.slot_reads_at(&function.ret, call, polarity) {
                    return true;
                }
                function
                    .effect
                    .failures
                    .iter()
                    .any(|failure| self.slot_reads_at(failure, call, Polarity::Both))
            }
            ITy::Con(con, args, _) => {
                let variances = self.con_variances(con, args.len());
                args.iter().enumerate().any(|(index, arg)| {
                    let variance = variances.get(index).copied().unwrap_or(Variance::Invariant);
                    self.slot_reads_at(arg, call, polarity.compose(variance))
                })
            }
            ITy::App(_, args) => args
                .iter()
                .any(|arg| self.slot_reads_at(arg, call, polarity.compose(Variance::Invariant))),
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => false,
        }
    }

    /// 篩の判定の拒否の注記に使う名前の表を作り、`show` に渡す。表は誤りの経路でだけ作る。
    pub(super) fn with_refine_names<R>(&self, show: impl FnOnce(&TyNames<'_>) -> R) -> R {
        let type_params = self.type_param_names();
        let range_params = self.range_param_names();
        let clause_ranges = self.clause_range_names();
        let names = TyNames {
            bindings: &self.decls.resolved.bindings,
            adts: &self.decls.out.adts,
            effects: &self.decls.out.effects,
            type_params: &type_params,
            effect_params: &self.scheme.effect_params,
            range_params: &range_params,
            clause_ranges: &clause_ranges,
        };
        show(&names)
    }

    /// 義務の理由から、篩の判定の拒否の行き先の位置を決める（設計書 02-10「Diagnostic
    /// codes」）。理由の種類を全て挙げ、名前で示せない位置は理由の種類の文で示す。
    pub(super) fn refine_site(&self, reason: &Reason) -> super::text::RefineSite {
        use super::text::RefinePosition as P;
        let by_kind = || P::Annotation(reason.kind.clone());
        let position = match &reason.kind {
            ReasonKind::CallArg { index } => self
                .refine_arg_positions
                .get(&(reason.span, *index))
                .cloned()
                .unwrap_or_else(by_kind),
            ReasonKind::RecordField { field } => self
                .refine_field_positions
                .get(&reason.span)
                .cloned()
                .or_else(|| self.record_field_position(*field))
                .unwrap_or_else(by_kind),
            ReasonKind::FnBody => self
                .refine_owner()
                .and_then(|def| self.decls.resolved.bindings.get(def))
                .map(|binding| P::Result {
                    function: binding.name.clone(),
                })
                .unwrap_or_else(by_kind),
            ReasonKind::ScopeResult
            | ReasonKind::Call
            | ReasonKind::IfCondition
            | ReasonKind::IfBranches
            | ReasonKind::IfNoElse
            | ReasonKind::MatchArms
            | ReasonKind::MatchGuard
            | ReasonKind::Pattern
            | ReasonKind::Alternatives
            | ReasonKind::ListElement
            | ReasonKind::ListSpread
            | ReasonKind::BindAnnotation
            | ReasonKind::LambdaReturn
            | ReasonKind::LambdaUses
            | ReasonKind::Return
            | ReasonKind::FnUses
            | ReasonKind::ExprStmt
            | ReasonKind::Operands { .. }
            | ReasonKind::Logic { .. }
            | ReasonKind::Operator { .. }
            | ReasonKind::Interp
            | ReasonKind::InterpFormat
            | ReasonKind::CallEffect
            | ReasonKind::BuiltinParam { .. }
            | ReasonKind::ParamBound { .. }
            | ReasonKind::RecordBase
            | ReasonKind::ClassUse { .. }
            | ReasonKind::ImplSuper { .. }
            | ReasonKind::Try
            | ReasonKind::WithResource
            | ReasonKind::WithState
            | ReasonKind::LazyBody
            | ReasonKind::DieMessage
            | ReasonKind::HandleBody
            | ReasonKind::HandleClause
            | ReasonKind::Resume
            | ReasonKind::ConstValue
            | ReasonKind::FailureType => by_kind(),
        };
        super::text::RefineSite {
            span: reason.span,
            position,
        }
    }

    /// 欄の束縛から欄の位置を決める。束縛が欄でなければ（record 全体の篩など）`None`。
    fn record_field_position(&self, field: BindingId) -> Option<super::text::RefinePosition> {
        let binding = self.decls.resolved.bindings.get(field)?;
        let crate::resolve::BindingKind::Field { record, .. } = binding.kind else {
            return None;
        };
        let record = self.decls.resolved.bindings.get(record)?;
        Some(super::text::RefinePosition::Field {
            record: record.name.clone(),
            field: binding.name.clone(),
        })
    }

    /// 結果型のスロットを外へ出せない呼び出しの行き先の位置。呼び出しに名前の頭が
    /// あればその関数の結果、無ければ呼び出しの結果型の文で示す。
    fn slot_call_site(&self, node: NodeId, span: Span) -> super::text::RefineSite {
        use super::text::RefinePosition as P;
        let position = self
            .refine_call_callees
            .get(&node)
            .copied()
            .or_else(|| {
                self.call_plans
                    .get(node)
                    .and_then(|plan| plan.direct_callee)
            })
            .and_then(|callee| self.decls.resolved.bindings.get(callee))
            .map_or(P::Annotation(ReasonKind::Call), |binding| P::Result {
                function: binding.name.clone(),
            });
        super::text::RefineSite { span, position }
    }

    /// 篩の判定の拒否に示す、求める条件と既知の事実（設計書 02-10「Diagnostic codes」）。
    ///
    /// `goal` は拒否した葉が求める型である。頂上が篩型なら述語を、そうでなければ型を
    /// 示す。`facts` は葉の問い合わせの前提である。描けない事実（引数のスロットや名前の
    /// 無い値を読む事実）は落とさず数で示す。
    ///
    /// `binders` は拒否した葉の依存列の引数の名前（外側が先）である。葉の述語が前の
    /// 引数を読むときは、その名前で述語と反例を示す。
    pub(super) fn refine_condition(
        names: &TyNames<'_>,
        goal: Option<&Ty>,
        facts: Option<&[Pred]>,
        binders: &[String],
    ) -> super::text::RefineCondition {
        use super::text::{KnownFacts, RequiredCondition};
        // 葉の `Bound(k)` は内側から数えるので、内側の引数を先に並べる。
        let bounds: Vec<String> = binders.iter().rev().cloned().collect();
        let bound_names: Vec<&str> = bounds.iter().map(String::as_str).collect();
        let (required, binder) = match goal {
            Some(Ty::Refined(refined)) => {
                let binder = refined.binder().0.clone();
                let required = crate::types::show_refinement_pred_in(
                    refined.pred(),
                    &binder,
                    names,
                    &bound_names,
                )
                .map_or(RequiredCondition::Hidden, RequiredCondition::Predicate);
                (required, binder)
            }
            Some(ty) => (RequiredCondition::Type(ty.show(names)), "_".to_owned()),
            None => (RequiredCondition::Hidden, "_".to_owned()),
        };
        let facts = facts.map(|mut premises| {
            let mut known = KnownFacts::default();
            while let Some((pred, rest)) = premises.split_first() {
                let folded = super::text::float_singleton(premises);
                let pred = if let Some((folded, remaining)) = &folded {
                    premises = remaining;
                    folded
                } else {
                    premises = rest;
                    pred
                };
                if matches!(pred, Pred::True) {
                    continue;
                }
                let shown = if bound_names.is_empty() {
                    crate::types::show_refinement_pred(pred, &binder, names)
                } else {
                    crate::types::show_refinement_pred_in(pred, &binder, names, &bound_names)
                };
                match shown {
                    Some(fact) => {
                        if !known.shown.contains(&fact) {
                            known.shown.push(fact);
                        }
                    }
                    None => known.hidden = known.hidden.saturating_add(1),
                }
            }
            known
        });
        super::text::RefineCondition {
            required,
            binder,
            bounds,
            facts,
        }
    }

    /// 判定の材料を持たない E0474 に、行き先の位置だけを足して組み立てる。
    pub(super) fn refine_site_diagnostic(
        &self,
        builder: crate::diag::DiagBuilder,
        reason: &Reason,
    ) -> Diagnostic {
        let site = self.refine_site(reason);
        self.with_refine_names(|names| {
            super::text::refine_failure(builder, None, &site, names, None).build()
        })
    }

    /// 文脈に無い局所を除けない義務の E0474。求める条件と位置を示し、判定をしていない
    /// ので既知の事実・反例・候補不足を付けない（設計書 02-10「Diagnostic codes」）。
    fn absent_local_diagnostic(&self, reason: &Reason, goal: &Ty) -> Diagnostic {
        let site = self.refine_site(reason);
        self.with_refine_names(|names| {
            let condition = Self::refine_condition(names, Some(goal), None, &[]);
            super::text::refine_failure(
                crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0474).primary(reason.span),
                None,
                &site,
                names,
                Some(&condition),
            )
            .note("absent_local")
            .build()
        })
    }

    /// 明示の `block` 式の出口を記録する（生成側の `Expr::Block` から呼ぶ）。
    pub(super) fn record_block_exit(&mut self, span: Span, ty: ITy, saved: Option<ValueCtxId>) {
        self.block_exits.push((span, ty, saved));
    }

    /// 型が負・両方の位置で文脈に無い局所を読むか。その局所を `out` へ集める。
    /// 正の位置で読む層は出口で除かれるので、断らない（Lean の `outerTypeAt`）。
    fn collect_non_positive_absent(
        &self,
        ty: &ITy,
        present: &HashSet<BindingId>,
        polarity: Polarity,
        out: &mut Vec<BindingId>,
    ) {
        match ty {
            ITy::Refined(refined) => {
                if polarity != Polarity::Positive && pred_has_absent_locals(&refined.pred, present)
                {
                    let mut terms = Vec::new();
                    collect_pred_terms(&refined.pred, &mut terms);
                    let mut locals = Vec::new();
                    for term in &terms {
                        collect_term_locals(term, &mut locals);
                    }
                    for binding in locals {
                        if !present.contains(&binding) && !out.contains(&binding) {
                            out.push(binding);
                        }
                    }
                }
                self.collect_non_positive_absent(&refined.base, present, polarity, out);
            }
            ITy::Fn(function) => {
                for param in &function.params {
                    self.collect_non_positive_absent(param, present, polarity.flip(), out);
                }
                self.collect_non_positive_absent(&function.ret, present, polarity, out);
                for failure in &function.effect.failures {
                    self.collect_non_positive_absent(failure, present, Polarity::Both, out);
                }
            }
            ITy::Con(con, args, _) => {
                let variances = self.con_variances(con, args.len());
                for (index, arg) in args.iter().enumerate() {
                    let variance = variances.get(index).copied().unwrap_or(Variance::Invariant);
                    self.collect_non_positive_absent(arg, present, polarity.compose(variance), out);
                }
            }
            ITy::App(_, args) => {
                for arg in args {
                    self.collect_non_positive_absent(
                        arg,
                        present,
                        polarity.compose(Variance::Invariant),
                        out,
                    );
                }
            }
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
        }
    }

    /// ブロックの出口で文脈に無い局所を読む型の E0474。判定をしていないので既知の
    /// 事実・反例は付けず、行き先の位置と求める型だけを示す（`absent_local` と同じ形）。
    /// 文脈に無い局所が隠れた束縛（`$n`）なら、その層は型の表示から消えるので、
    /// 消えた旨を先頭の注記で示す（設計書 02-10「Diagnostic codes」）。
    fn block_exit_diagnostic(&self, span: Span, goal: &Ty, hidden_absent: bool) -> Diagnostic {
        let site = super::text::RefineSite {
            span,
            position: super::text::RefinePosition::BlockExit,
        };
        let mut diagnostic = self.with_refine_names(|names| {
            let condition = Self::refine_condition(names, Some(goal), None, &[]);
            super::text::refine_failure(
                crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0474).primary(span),
                None,
                &site,
                names,
                Some(&condition),
            )
            .note("absent_local")
            .build()
        });
        if hidden_absent {
            diagnostic
                .notes
                .insert(0, super::text::HIDDEN_REFINEMENT_OMITTED.to_owned());
        }
        diagnostic
    }

    /// 明示の `block` 式の出口を確かめる。出口の型が入る前の文脈に無い局所を
    /// 負・両方の位置で読むなら、その値を使う義務が無くても断る（Lean のブロックの
    /// 出口と同じ判定）。使う義務で既に断った局所は重ねて断らない。
    fn check_block_exits(&mut self, closings: &[Closing]) {
        let exits = std::mem::take(&mut self.block_exits);
        for (span, ty, saved) in exits {
            let zonked = self.solver.zonk(&ty);
            if self.solver.unresolved_type(&zonked) || self.solver.contains_error(&zonked) {
                continue;
            }
            let closed = close_type_in(&self.solver, self.decls.resolved, &zonked, closings, true)
                .unwrap_or(zonked);
            let mut locals = Vec::new();
            collect_ty_locals(&closed, &mut locals);
            let present = match saved {
                Some(context) => self.present_locals(context, &locals),
                None => HashSet::new(),
            };
            let mut absent = Vec::new();
            self.collect_non_positive_absent(&closed, &present, Polarity::Positive, &mut absent);
            if absent.is_empty()
                || absent
                    .iter()
                    .all(|binding| self.absent_locals_reported.contains(binding))
            {
                continue;
            }
            let goal = self.solver.finalize(&closed, self.decls.resolved);
            let hidden_absent = absent.iter().any(|binding| {
                self.decls
                    .resolved
                    .bindings
                    .get(*binding)
                    .is_some_and(|info| {
                        info.name.starts_with(crate::pipeline::hoist::HIDDEN_PREFIX)
                    })
            });
            let diagnostic = self.block_exit_diagnostic(span, &goal, hidden_absent);
            self.diagnostics.push(diagnostic);
            for binding in absent {
                self.absent_locals_reported.insert(binding);
            }
        }
    }

    /// 判定が反例か候補不足を返した義務の E0474。拒否した葉が求める条件、行き先の位置、
    /// 型の値域の事実を除いた前提、確かめた反例か候補不足の理由を示す。前提を引けない
    /// 場合は、その旨を注記する（設計書 02-10「Refinement decision diagnostics」）。
    fn refuted_diagnostic(
        &self,
        outcome: &RefineOutcome,
        site_index: u32,
        proof: &crate::proof::outcome::ProofOutcome,
    ) -> Diagnostic {
        // 外側の文脈だけでは元の篩と依存列の事実が抜けるため、拒否した葉の前提を引き直す
        // （設計書 02-10「Refinement decision diagnostics」）。再判定は行わない。
        let (goal, facts) = if site_index == u32::MAX {
            (
                Some(outcome.to.clone()),
                super::refine_query::value_diagnostic_facts(outcome)
                    .ok()
                    .flatten(),
            )
        } else {
            super::refine_check::failing_site(outcome, &self.decls.out.data_variances, site_index)
                .map_or((None, None), |leaf| {
                    let facts = super::refine_query::site_diagnostic_facts(outcome, &leaf).ok();
                    (Some(leaf.to), facts)
                })
        };
        // 拒否した葉が行き先の型の中にあれば、通った型の位置と比べる向きを示す
        // （設計書 02-05「Diagnostic codes for refinement checking」）。
        let (path, binders) =
            super::refine_check::failing_path(outcome, &self.decls.out.data_variances, site_index);
        let mut site = self.refine_site(&outcome.reason);
        if super::text::path_is_flipped(&path) {
            site.position = super::text::RefinePosition::Contravariant(Box::new(site.position));
        }
        self.with_refine_names(|names| {
            let condition =
                Self::refine_condition(names, goal.as_ref(), facts.as_deref(), &binders);
            super::text::refine_failure_in(
                crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0474)
                    .primary(outcome.reason.span),
                Some(proof),
                &site,
                names,
                Some(&condition),
                &path,
            )
        })
    }

    /// 結果型のスロットを外へ出せない呼び出しを、利用者向けの誤りで断る。
    ///
    /// 位置が引けないときは、この呼び出しのスロットを読む義務を飛ばすときに
    /// その義務の位置で出す（診断を出さずに義務だけを捨てない）。
    fn reject_slot_call(&mut self, node: NodeId, note: &'static str, span: Option<Span>) {
        self.rejected_slot_calls.insert(node, note);
        if let Some(span) = span {
            // 判定をしていないので、既存の注記に行き先の位置だけを足す（設計書 02-10
            // 「Diagnostic codes」）。
            let site = self.slot_call_site(node, span);
            let diagnostic = self.with_refine_names(|names| {
                super::text::refine_failure(
                    crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0474)
                        .note(note)
                        .primary(span),
                    None,
                    &site,
                    names,
                    None,
                )
                .build()
            });
            self.diagnostics.push(diagnostic);
            self.rejected_slot_reported.insert(node);
        }
    }

    /// 呼び出しの結果型を外の文脈の型へ閉じる（設計書 02-05「Closing call result types」）。
    ///
    /// 結果型がその呼び出しの `ArgSlot` を参照する呼び出しについて、署名の位置ごとの
    /// 引数の型と値の項から閉じた型を作る。期待型の位置（`coerceExpr` の `exprAs`）の
    /// 義務は閉じる前の型のまま、全引数を積んだ文脈（`call_contexts`）で検査する。
    /// ほかの位置の義務と、値の文脈・注釈の無い束縛の seed の型は閉じた型にする。
    /// 型検査の外へ出す `expr_types` は閉じる前の型のままにし、交換の書き出しへ
    /// 閉じた型を出さない（設計書 02-05「Determining refinement layers」）。
    /// 呼び出しの文脈から、その呼び出しの `Arg` の節を除いた親の文脈。
    /// 付け替えで前提に加わるのがその呼び出しの `Arg` の節だけであることの
    /// 確かめに使う（親の条件。枝の外や引数の中の事実を持ち込まない）。
    fn call_context_parent(&self, mut id: ValueCtxId, call: NodeId) -> Option<ValueCtxId> {
        loop {
            let entry = self.value_contexts.get(usize::try_from(id.0).ok()?)?;
            match &entry.entry {
                ValueCtxEntry::Arg { call: owner, .. } if *owner == call => id = entry.parent?,
                ValueCtxEntry::Arg { .. }
                | ValueCtxEntry::Binding { .. }
                | ValueCtxEntry::Fact { .. } => {
                    return Some(id);
                }
            }
        }
    }

    fn close_call_results(&mut self) -> Vec<Closing> {
        let mut records = Vec::new();
        for (node, record) in self.call_results.iter() {
            records.push((node, record.open.clone(), record.candidates.clone()));
        }
        let mut closings: Vec<Closing> = Vec::new();
        for (node, open, candidates) in records {
            let Some(context) = self.call_contexts.get(node).copied() else {
                continue;
            };
            let zonked = self.solver.zonk(&open);
            let span = self.expr_spans.get(&node).copied();
            // 全体の極性が負か両方の位置でスロットを読む結果型は、閉じると前提が消えて
            // 受理が広がるので断る。全体が正の位置（頂上・芯の共変の位置・反転を二度通る
            // 位置）だけを読む結果型は、推論の位置でも Lean の極性付きの `outerValues?` と
            // 同じく、値の項で置き換えるか層を除いて閉じる（設計書 02-05「Closing call
            // result types」）。
            if self.slot_reads_non_positive(&zonked, node) {
                self.reject_slot_call(node, "contravariant_slot", span);
            }
            if self.solver.unresolved_type(&zonked) || self.solver.contains_error(&zonked) {
                continue;
            }
            let resolved = self.solver.finalize(&zonked, self.decls.resolved);
            // スロットを参照しない結果型は、従来の型のまま外へ出す。
            if !ty_uses_slot(&resolved, node) {
                continue;
            }
            let Some((slot_types, slot_terms)) = self.call_slots(node, &candidates, context) else {
                continue;
            };
            let closed = super::refine_ctx::close_call_result(
                node,
                &lift(&resolved),
                &slot_types,
                &slot_terms,
                &self.decls.out.adts,
            );
            let span = self.expr_spans.get(&node).copied();
            // 閉じた型の部分（関数の結果・リストの要素など）も、呼び出しの結果から
            // 射影して作った型を閉じられるようにする。局所の型から射影した型が
            // 開いたスロットを持ち越すと、その局所を使う位置で問い合わせが失敗する。
            collect_part_closings(&resolved, &closed, node, context, span, true, &mut closings);
            closings.push(Closing {
                node,
                open: resolved,
                closed,
                context,
                span,
                part: false,
            });
        }
        // 直接の頭の呼び出しで束縛した引数の関係を持つ呼び出しは、結果型が
        // スロットを読まなくても、期待型の位置の義務の文脈をその呼び出しの
        // 文脈へ付ける。結果型の生成が直接の値へ置き換えた形では、閉じる対象の
        // スロットが結果型に残らず、上の閉じた型の列に入らない。Lean の
        // `exprAs` の照会は束縛した全引数の関係を前提に入れるため、文脈を
        // 付け替えなければ関係が前提に届かない。束縛でない引数の `Arg` の節は、
        // 従来どおり判定の閉包で読むときだけ残る（`relevant_out_context` の
        // 束縛の印は、関係を実際に作れたスロットに限る）。
        // 位置から束縛した呼び出しの文脈を引く表。同じ位置に複数の対応が
        // 並ぶときは、先に積んだものを使う（閉じた型の表と同じ）。
        let mut bound_at: HashMap<Span, (NodeId, ValueCtxId)> = HashMap::new();
        let mut bound_calls: std::collections::HashSet<NodeId> = Default::default();
        {
            for slot in &self.slot_values {
                if slot.bound {
                    bound_calls.insert(slot.call);
                }
            }
            for (node, context) in self.call_contexts.iter() {
                if bound_calls.contains(&node)
                    && let Some(span) = self.expr_spans.get(&node).copied()
                {
                    bound_at.entry(span).or_insert((node, *context));
                }
            }
        }
        if closings.is_empty() && bound_at.is_empty() {
            return closings;
        }
        // 直接の流れは、型の一致ではなく出どころの式のノード（その呼び出し自身）で
        // 見分ける。呼び出しの結果を局所に束縛してから流す形は、局所の型が
        // 閉じる前の型と一致しても、呼び出しの引数の文脈には無い。
        // 位置から閉じた型を引く表。同じ位置に複数の対応が並ぶときは、先に積んだ
        // ものを使う（列を先頭から探す `find` と同じ）。義務ごとに閉じた型の列を
        // 線形に探さない。
        let mut closing_at: HashMap<Span, usize> = HashMap::new();
        for (index, closing) in closings.iter().enumerate() {
            if let Some(span) = closing.span {
                closing_at.entry(span).or_insert(index);
            }
        }
        // 診断の芯を持つ直接の付け替え（閉じた型のある呼び出し）と、芯を持たない
        // 付け替え（束縛の関係だけを届ける呼び出し）を区別する。後者では型の
        // 閉じ方は従来のままにし、文脈だけを付け替える。
        let mut directs: Vec<Option<(ValueCtxId, Option<Ty>)>> =
            vec![None; self.refine_obligations.len()];
        for (index, obligation) in self.refine_obligations.iter().enumerate() {
            // 期待型の下の if・match の枝の義務は、枝の末尾の呼び出しの
            // 文脈へ付け替える（設計書 02-05「Closing call result types」）。
            // Lean の `exprAs` は枝の中でも呼び出しの全引数を束縛した `env` の
            // 下で比べる。付け替えは、親の条件（呼び出しの文脈からその
            // 呼び出しの `Arg` の節を除くと元の枝の文脈になる）で限るため、
            // 前提に加わるのはその呼び出しの `Arg` の節だけである。
            let branch = matches!(
                obligation.reason.kind,
                ReasonKind::IfBranches | ReasonKind::MatchArms
            );
            if !direct_refinement_position(&obligation.reason.kind) && !branch {
                continue;
            }
            if branch {
                let Some(call) = self.branch_tail_calls.get(&obligation.reason.span).copied()
                else {
                    continue;
                };
                if !bound_calls.contains(&call) {
                    continue;
                }
                let Some(context) = self.call_contexts.get(call).copied() else {
                    continue;
                };
                if self.call_context_parent(context, call) != Some(obligation.ctx) {
                    continue;
                }
                if let Some(slot) = directs.get_mut(index) {
                    *slot = Some((context, None));
                }
                continue;
            }
            let closing = closing_at
                .get(&obligation.reason.span)
                .and_then(|position| closings.get(*position));
            let (context, base) = if let Some(closing) = closing {
                let from = self.solver.finalize(&obligation.from, self.decls.resolved);
                // 診断には閉じる前の型の芯（利用者が読める形）を出す。
                (closing.context, Some(core_ty(&from).clone()))
            } else if let Some((call, context)) = bound_at.get(&obligation.reason.span).copied() {
                // 親の条件に当たらない付け替えはしない（前提に加わるのは
                // その呼び出しの `Arg` の節だけであることを局所で示す）。
                if self.call_context_parent(context, call) != Some(obligation.ctx) {
                    continue;
                }
                (context, None)
            } else {
                continue;
            };
            // 値の項か流す型が、呼び出しの全引数の文脈に無い局所を読むなら、
            // その文脈では検査できない。元の文脈と閉じた型を使う。
            let value_locals = obligation
                .value
                .as_ref()
                .is_none_or(|value| self.term_locals_present(context, value));
            let mut from_locals = Vec::new();
            collect_ty_locals(&obligation.from, &mut from_locals);
            if value_locals
                && self.locals_present_in(context, &from_locals)
                && let Some(slot) = directs.get_mut(index)
            {
                *slot = Some((context, base));
            }
        }
        for (index, obligation) in self.refine_obligations.iter_mut().enumerate() {
            let from = self.solver.finalize(&obligation.from, self.decls.resolved);
            let direct = direct_refinement_position(&obligation.reason.kind);
            if let Some(Some((context, base))) = directs.get(index).cloned() {
                // 閉じる前の型を、呼び出しの全引数の文脈の下で検査する。
                obligation.ctx = context;
                if let Some(base) = base {
                    self.slot_bases.insert(index, base);
                    continue;
                }
                // 束縛の関係だけの付け替えでは、型の閉じ方は従来どおり下で行う。
            }
            if !closings.is_empty()
                && let Some(closed) = close_type_in(
                    &self.solver,
                    self.decls.resolved,
                    &obligation.from,
                    &closings,
                    true,
                )
            {
                // 診断には閉じる前の型の芯（利用者が読める形）を出す。
                self.slot_bases.insert(index, core_ty(&from).clone());
                obligation.from = closed;
            }
            if !direct
                && !closings.is_empty()
                && let Some(closed) = close_type_in(
                    &self.solver,
                    self.decls.resolved,
                    &obligation.to,
                    &closings,
                    // 推論で決めた型引数は出どころの閉じた型に従う。関数の結果などの
                    // 部分も閉じないと、外へ出した引数のスロットを義務が参照する。
                    // 宣言された期待型には部分の置換を当てない（Lean の
                    // `CheckInfer.closeCallResult` と `CheckOuterValues.outerValues?`）。
                    matches!(obligation.to, ITy::Var(_)),
                )
            {
                obligation.to = closed;
            }
        }
        for context in &mut self.value_contexts {
            if closings.is_empty() {
                break;
            }
            let ty = match &mut context.entry {
                ValueCtxEntry::Binding { ty, .. } | ValueCtxEntry::Arg { ty, .. } => ty,
                ValueCtxEntry::Fact { .. } => continue,
            };
            if let Some(closed) =
                close_type_in(&self.solver, self.decls.resolved, ty, &closings, true)
            {
                *ty = closed;
            }
        }
        for record in &mut self.binding_values {
            if closings.is_empty() {
                break;
            }
            if let Some(closed) = close_type_in(
                &self.solver,
                self.decls.resolved,
                &record.seed,
                &closings,
                true,
            ) {
                record.seed = closed;
            }
            if let Some(closed) = close_type_in(
                &self.solver,
                self.decls.resolved,
                &record.local,
                &closings,
                true,
            ) {
                record.local = closed;
            }
        }
        closings
    }

    /// 呼び出しの署名の位置ごとの、引数の型と値の項（Lean の `slots` の `types`・`terms`）。
    ///
    /// 引数の型は、呼び出しの全引数を積んだ文脈の `Arg` の節から引く。値の項は、
    /// 値の式の引数の候補と確定した型から作る。位置の型が未確定・誤りなら、
    /// 閉じずに従来の型を保つ。
    fn call_slots(
        &self,
        node: NodeId,
        candidates: &[Option<super::refine_value::ValueCandidate>],
        context: ValueCtxId,
    ) -> Option<(Vec<ITy>, Vec<Option<Term>>)> {
        let mut types: Vec<Option<ITy>> = vec![None; candidates.len()];
        let mut current = Some(context);
        while let Some(id) = current {
            let index = usize::try_from(id.0).ok()?;
            let entry = self.value_contexts.get(index)?;
            if let ValueCtxEntry::Arg {
                call,
                index: slot,
                ty,
            } = &entry.entry
                && *call == node
                && let Ok(slot) = usize::try_from(*slot)
                && let Some(present) = types.get_mut(slot)
                && present.is_none()
            {
                *present = Some(ty.clone());
            }
            current = entry.parent;
        }
        let mut slot_types = Vec::with_capacity(types.len());
        let mut slot_terms = Vec::with_capacity(types.len());
        for (position, ty) in types.iter().enumerate() {
            // 型が決まらないスロットも、結果型がそのスロットを読まなければ閉じられる。
            // 読む層は `retainable` が落とす（共変の頂上なので受理を狭める側）。
            let resolved = ty.as_ref().and_then(|ty| {
                if self.solver.contains_error(ty) {
                    return None;
                }
                if !self.solver.unresolved_type(ty) {
                    return Some(self.solver.finalize(ty, self.decls.resolved));
                }
                // 型引数だけが未確定のスロット（`Opt.None` の `Opt[?]` など）は、
                // 影響の無い型引数を既定の型にして閉じる。閉じないと、結果型に
                // 残ったスロットを証明の文脈（未確定の型）が引けず、処理系の不具合
                // になる（設計書 02-05「Branch and matching facts」）。Lean の型変数は未確定のまま検査
                // できるので、既定の型へ落とす方が Lean の受理の中に収まる。
                self.defaultable_slot_type(ty)
                    .then(|| self.solver.finalize(ty, self.decls.resolved))
            });
            let Some(resolved) = resolved else {
                slot_types.push(ITy::Error);
                slot_terms.push(None);
                continue;
            };
            let term = candidates
                .get(position)
                .and_then(Option::as_ref)
                .and_then(|candidate| super::refine_value::value_term(candidate, &resolved));
            slot_types.push(lift(&resolved));
            slot_terms.push(term);
        }
        Some((slot_types, slot_terms))
    }

    /// 型引数だけが未確定で、外側の形（芯）が決まっているスロットの型か。
    /// 芯が型変数の型は、既定の型（`Unit`）へ落とすと値の項の sort を誤るので閉じない。
    fn defaultable_slot_type(&self, ty: &ITy) -> bool {
        let mut core = self.solver.zonk(ty);
        while let ITy::Refined(refined) = core {
            core = refined.base.clone();
        }
        match core {
            ITy::Con(..) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Refined(_) => true,
            // 関数型は署名（契約名）が決まっていれば形が決まっている。
            ITy::Fn(function) => self.solver.contract_names(&function.contract).is_some(),
            // 型構成子が変数の適用は、既定の型へ落とすと芯が変わる。
            ITy::App(..) | ITy::Var(_) | ITy::Error => false,
        }
    }

    /// 今の規則で本体が通る合流のうち、行き先の篩型へ出どころから示せたものに、
    /// その行き先の型を案内として記録する。呼び出しの引数の位置で、Lean が合流の型を
    /// 篩なしにする一方、処理系が出どころごとの義務を展開して受理する形を、Lean の
    /// 実入口でも同じ案内で受理させるためである。
    ///
    /// 案内の型は、行き先の篩型の自由な値を、その合流の位置の値の文脈で見える局所の
    /// 参照へ置き換えたものである。見えない局所・`Bound(1)` 以上・引数のスロットを
    /// 参照する型は案内にしない。現在の結合の型が既に頂上に篩を持つ場合は置き換えない。
    fn note_auto_join_guide(&mut self, var: TyVar, to: &ITy) {
        let Some(&join_position) = self.join_index.get(&var.0) else {
            return;
        };
        let Some(record) = self.joins.get(join_position).cloned() else {
            return;
        };
        if !record.candidates {
            return;
        }
        let Some(node) = record.guide_node else {
            return;
        };
        let ITy::Refined(destination) = self.solver.zonk(to) else {
            return;
        };
        if self.solver.unresolved_type(&destination.base)
            || self.solver.contains_error(&destination.base)
        {
            return;
        }
        let core = super::generate::erase_refinements(&destination.base)
            .unwrap_or_else(|| destination.base.clone());
        if core.has_refinement()
            || self.solver.unresolved_type(&core)
            || self.solver.contains_error(&core)
        {
            return;
        }
        for source in record.sources.iter().filter(|source| !source.never_returns) {
            let ty = self.solver.zonk(&source.ty);
            let source_core = super::generate::erase_refinements(&ty).unwrap_or(ty);
            if source_core != core {
                return;
            }
        }
        let Some(context) = record.sources.first().map(|source| source.ctx) else {
            return;
        };
        let local_sorts = self.guide_local_sorts(Some(context));
        let core_ty = self.solver.finalize(&core, self.decls.resolved);
        if !super::refine_ctx::auto_guide_formation_ok(
            &self.decls.out.adts,
            &core_ty,
            destination.as_ref(),
            &local_sorts,
        ) {
            return;
        }
        // 元の案内（候補で選んだもの、又は今の規則の合流が持つ篩）を残し、
        // 行き先の篩を連言に足す。どちらの型も、合流の位置で書ける形で
        // なければ案内にしない。
        let mut combined = if let Some(existing) = self.auto_join_guides.get(&node).cloned() {
            existing
        } else {
            let fixed = match self.fixed_joins.get(&node) {
                Some(ITy::Refined(fixed)) => Some((**fixed).clone()),
                Some(
                    ITy::Var(_)
                    | ITy::Con(..)
                    | ITy::Fn(_)
                    | ITy::Param(_)
                    | ITy::App(..)
                    | ITy::Rigid { .. }
                    | ITy::Error,
                )
                | None => None,
            };
            let current = match self.solver.zonk(&ITy::Var(record.var)) {
                ITy::Refined(current) => Some(*current),
                ITy::Var(_)
                | ITy::Con(..)
                | ITy::Fn(_)
                | ITy::Param(_)
                | ITy::App(..)
                | ITy::Rigid { .. }
                | ITy::Error => None,
            };
            match fixed.or(current) {
                Some(base) => {
                    let base_core = super::generate::erase_refinements(&base.base)
                        .unwrap_or_else(|| base.base.clone());
                    if base_core != core
                        || !super::refine_ctx::auto_guide_formation_ok(
                            &self.decls.out.adts,
                            &core_ty,
                            &base,
                            &local_sorts,
                        )
                    {
                        return;
                    }
                    base
                }
                None => {
                    self.auto_join_guides
                        .insert(node, destination.as_ref().clone());
                    return;
                }
            }
        };
        let mut leaves = Vec::new();
        crate::types::refine::extend_conjuncts(&mut leaves, &combined.pred);
        let mut added = Vec::new();
        crate::types::refine::extend_conjuncts(&mut added, &destination.pred);
        for leaf in added {
            if !leaves.contains(&leaf) {
                leaves.push(leaf);
            }
        }
        combined.pred =
            crate::types::refine::SharedPred::new(crate::types::refine::and_of_conjuncts(leaves));
        self.auto_join_guides.insert(node, combined);
    }

    /// 合流の案内が推論の位置の型に依存しないか。依存する案内は、候補を
    /// 除いた後の反復に固定しない（最後の検査で改めて選ぶ）。
    pub(super) fn join_guide_independent_of_inference(
        &self,
        node: NodeId,
        ty: &crate::types::Ty,
        binders: &HashSet<String>,
    ) -> bool {
        let lifted = lift(ty);
        if self.ty_mentions_inference(&lifted, binders) {
            return false;
        }
        let Some(record) = self
            .joins
            .iter()
            .find(|record| record.guide_node == Some(node))
        else {
            return true;
        };
        for source in &record.sources {
            if self.ty_mentions_inference(&source.ty, binders) {
                return false;
            }
            if self
                .value_context_chain_refs(source.branch_ctx)
                .iter()
                .any(|entry| match entry {
                    ValueCtxEntry::Binding { ty, .. } | ValueCtxEntry::Arg { ty, .. } => {
                        self.ty_mentions_inference(ty, binders)
                    }
                    ValueCtxEntry::Fact { .. } => false,
                })
            {
                return false;
            }
        }
        true
    }

    /// 合流の変数の内側にある合流の変数を、内側から順に集める。
    fn nested_join_vars(&self, var: TyVar) -> Vec<TyVar> {
        fn visit(ctx: &Body<'_, '_>, var: TyVar, out: &mut Vec<TyVar>, seen: &mut BTreeSet<u32>) {
            let Some(index) = ctx.join_index.get(&var.0).copied() else {
                return;
            };
            let Some(record) = ctx.joins.get(index) else {
                return;
            };
            for source in &record.sources {
                let ITy::Var(inner) = &source.ty else {
                    continue;
                };
                if *inner == record.var || !seen.insert(inner.0) {
                    continue;
                }
                visit(ctx, *inner, out, seen);
                out.push(*inner);
            }
        }
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        visit(self, var, &mut out, &mut seen);
        out
    }

    /// 合流の変数を出どころとする義務を、各出どころから同じ行き先への義務に分ける。
    ///
    /// Lean の `exprAs` は、if・match・ハンドラの結果を期待型の下で検査するとき、
    /// 各枝を同じ行き先へ直接比べる（`coerceBlock`・`coerceExpr`）。合流の型は
    /// 基底の型の比較にだけ使い、篩は出どころごとに確かめる。入れ子の合流も
    /// 同じ規則で展開する（設計書 02-05「Joining types with refinements」）。
    ///
    /// 置き換えは元の義務の番号を保つ。`slot_values`・`binding_values`・
    /// `slot_bases` が義務の番号を持つためである。二つ目以降は末尾へ足す。
    fn expand_join_obligations(&mut self, closings: &[Closing]) {
        if self.joins.is_empty() {
            return;
        }
        // 合流の変数を出どころとし、行き先が合流の変数でない義務だけを展開する。
        // 合流の変数から合流の変数への流れは、腕から合流への内部の流れであり、
        // 合流の型を決める解く段が扱う。ここで展開すると、入れ子の腕の数だけ
        // 義務が増え、else if の連鎖で二乗の義務とメモリになる。
        let mut targets: Vec<(usize, TyVar)> = Vec::new();
        for (index, obligation) in self.refine_obligations.iter().enumerate() {
            let ITy::Var(var) = &obligation.from else {
                continue;
            };
            if !self.join_index.contains_key(&var.0) {
                continue;
            }
            if matches!(&obligation.to, ITy::Var(to) if self.join_index.contains_key(&to.0)) {
                continue;
            }
            // 出どころにも行き先にも篩が届かない流れは、分けても検査する型が無い。
            // 展開せずに元の義務を残す（判定の段で篩の無い流れとして除かれる）。
            if !self.solver.has_refinement_reachable(&obligation.from)
                && !self.solver.has_refinement_reachable(&obligation.to)
            {
                continue;
            }
            targets.push((index, *var));
        }
        if targets.is_empty() {
            return;
        }
        // 合流の変数を行き先とする義務を、合流ごとに引けるようにする。出どころから
        // 合流の変数への義務は、値の項と、リストの要素型などの後段の書き換えを
        // 既に受けている。行き先だけを同じ注釈へ向け直すと、枝を直接検査する Lean の
        // `exprAs` と同じ型・文脈・値の項になる。
        let mut incoming: HashMap<u32, Vec<usize>> = HashMap::new();
        for (index, obligation) in self.refine_obligations.iter().enumerate() {
            if let ITy::Var(var) = &obligation.to
                && self.join_index.contains_key(&var.0)
            {
                incoming.entry(var.0).or_default().push(index);
            }
        }
        // 入れ子の合流の展開は、合流の変数ごとに一度だけ行う（`cache`）。
        let mut expansions: Vec<(usize, TyVar, Vec<JoinLeaf>)> = Vec::new();
        {
            let tables = JoinTables {
                joins: &self.joins,
                index: &self.join_index,
                obligations: &self.refine_obligations,
                incoming: &incoming,
                slot_bases: &self.slot_bases,
                closings,
                solver: &self.solver,
                resolved: self.decls.resolved,
            };
            let mut cache: HashMap<u32, Option<Vec<JoinLeaf>>> = HashMap::new();
            let mut visiting = BTreeSet::new();
            for (index, var) in targets {
                if let Some(leaves) = flatten_join_sources(var, &tables, &mut cache, &mut visiting)
                    && !leaves.is_empty()
                {
                    expansions.push((index, var, leaves));
                }
            }
        }
        let mut appended = Vec::new();
        for (index, var, mut leaves) in expansions {
            let Some(first) = leaves.first().cloned() else {
                continue;
            };
            let Some(to) = self.refine_obligations.get(index).map(|o| o.to.clone()) else {
                continue;
            };
            let mut guide_vars = self.nested_join_vars(var);
            guide_vars.push(var);
            for guide_var in guide_vars {
                self.note_auto_join_guide(guide_var, &to);
            }
            let first_base = first.base.clone();
            if let Some(obligation) = self.refine_obligations.get_mut(index) {
                *obligation = first.into_obligation(to.clone());
            }
            if let Some(base) = first_base {
                self.slot_bases.insert(index, base);
            }
            for leaf in leaves.drain(1..) {
                let base = leaf.base.clone();
                appended.push((leaf.into_obligation(to.clone()), base));
            }
        }
        for (obligation, base) in appended {
            let index = self.refine_obligations.len();
            self.refine_obligations.push(obligation);
            if let Some(base) = base {
                self.slot_bases.insert(index, base);
            }
        }
    }

    /// 条件の型の事実の節を、確定した条件の型から作った述語へ置き換える
    /// （Lean の `branchFacts`。設計書 01-12「Surface checking and acceptance with refinements」）。
    ///
    /// 条件が呼び出しなら、結果型は閉じる前のスロットを持つ。事実に開いた
    /// `ArgSlot` を残すと、枝の義務の問い合わせが sort を引けず処理系の不具合に
    /// なるので、`closeCallResult` と同じ閉じた型から述語を作る。閉じられない
    /// スロットが残る型からは事実を作らない（受理を広げない側）。
    ///
    /// Lean の `branchProofs` は候補の証明書を検査し、`factsHints` は採用した
    /// 証明書を案内に載せる。独立検査で証明できない事実は受理の根拠にしない。
    /// 処理系は事実の原子を、条件の型の原子と同じ（自己を値に
    /// 置き換えても変わらない）か、閉じて真の原子か、比較の同値の層だけに限る。
    /// 使えない原子（判定の関数の形など）を含む条件からは事実を作らない。
    /// その形を事実にすると受理が広がるため、Lean の照会のループでの受理の
    /// 確かめが済むまでは広げない（設計書 01-12「Surface checking and
    /// acceptance with refinements」の原則 P1）。比較の同値の層の事実は
    /// 極性で簡約して作る（`branch_fact`。Lean の `branchFacts` の `openFact`）。guard の事実
    /// （`simplify = false`）は、Lean の腕の規則と同じ開いた選言のまま作る。
    /// 条件の型 `cond` の、値 `value` の枝の事実（`resolve_pending_facts`）。
    fn pending_fact_pred(
        &mut self,
        cond: &ITy,
        value: bool,
        simplify: bool,
        closings: &[Closing],
        limit: StepLimit,
    ) -> Pred {
        let cond = self.solver.zonk(cond);
        let cond =
            close_type_in(&self.solver, self.decls.resolved, &cond, closings, true).unwrap_or(cond);
        if arg_slot_calls_in_ty(&cond).is_empty() {
            let atoms = super::refine_ctx::branch_atoms(&cond).unwrap_or_default();
            let mut usable = 0usize;
            for atom in &atoms {
                // 比較の結果の同値の層は、オペレーターの型付けの規則が
                // 真偽それぞれの側の述語を保証する。Lean も同じ層に外部の
                // 証明書を渡して枝の事実にする（Lean の `integer_true_branch`）。
                let comparison = super::refine_ctx::comparison_branch_atom(atom, value);
                let opened = comparison
                    .clone()
                    .unwrap_or_else(|| super::refine_ctx::open_branch_atom(atom, value));
                // Lean の `logicProof` の直接の `use` と閉じた結論の候補。
                let direct = atoms.contains(&opened);
                let closed = crate::proof::steps::with_meter(
                    limit.value,
                    crate::proof::steps::NoRecord,
                    |meter| {
                        crate::proof::closed::closed_true(
                            &opened,
                            crate::proof::steps::Phase::Input,
                            meter,
                        )
                    },
                )
                .0
                .unwrap_or(false);
                if comparison.is_some() || direct || closed {
                    usable = usable.saturating_add(1);
                }
            }
            let all_usable = usable == atoms.len();
            if all_usable {
                super::refine_ctx::branch_fact(&cond, value, simplify).unwrap_or(Pred::True)
            } else {
                // 証明できない原子を含む事実は、連言の一部だけを残さない
                // （Lean の `factsEntailed` は事実の全体を要求する）。
                Pred::True
            }
        } else {
            Pred::True
        }
    }

    fn resolve_pending_facts(&mut self, closings: &[Closing], limit: StepLimit) {
        let facts = std::mem::take(&mut self.pending_facts);
        for fact in facts {
            let first =
                self.pending_fact_pred(&fact.cond, fact.value, fact.simplify, closings, limit);
            let pred = if fact.more.is_empty() {
                first
            } else {
                // 条件ごとの事実のうち作れたものの連言（Lean は条件ごとに事実を示し、
                // 示せない事実を落とす）。一つも作れなければ `True` にする。
                let mut parts: Vec<Pred> = Vec::new();
                for p in std::iter::once(first).chain(
                    fact.more
                        .iter()
                        .map(|cond| {
                            self.pending_fact_pred(cond, fact.value, fact.simplify, closings, limit)
                        })
                        .collect::<Vec<_>>(),
                ) {
                    if p != Pred::True {
                        parts.push(p);
                    }
                }
                if parts.is_empty() {
                    Pred::True
                } else {
                    crate::types::refine::and_of_conjuncts(parts)
                }
            };
            if let Some(context) = usize::try_from(fact.context.0)
                .ok()
                .and_then(|index| self.value_contexts.get_mut(index))
            {
                context.entry = ValueCtxEntry::Fact {
                    pred,
                    append: fact.append,
                };
            }
        }
    }

    /// 局所の変数を照合する match のスロットの型を、確定した型 `a` と変数の項 `t` の関係の型
    /// `R(a, t)` にする（Lean の `.matchE` が照合する値に付ける `bindValue .related`）。
    /// 関係を作れない型（sort の無い型、範囲の対象など）では元の型のままにする。
    fn finish_match_slot_values(&mut self, limit: StepLimit) {
        if self.match_slot_values.is_empty() {
            return;
        }
        let len = self.value_contexts.len();
        let slots = match_slots::Positions::new(&self.value_contexts, self.match_slot_values.len());
        for (call, candidate) in std::mem::take(&mut self.match_slot_values) {
            let positions = slots.get(&self.value_contexts, call);
            // 同じ match のスロットの節が複数の鎖にあるとき（同じ式を二度型付けるときなど）、
            // 節ごとに型と、関係の項の局所がその節の文脈にあるかを確かめる。
            for &position in positions.iter() {
                let related = self.match_slot_relation(position, &candidate, limit);
                debug_assert_eq!(self.value_contexts.len(), len);
                if let Some(context) = self.value_contexts.get_mut(position)
                    && let ValueCtxEntry::Arg {
                        call: id,
                        index,
                        ty,
                        ..
                    } = &mut context.entry
                {
                    debug_assert_eq!((*id, *index), (call, 0));
                    if let Some(related) = related {
                        *ty = related;
                    }
                }
            }
        }
    }

    /// 照合する値のスロットの節 `position` の型を、元の変数との関係の型にしたもの。型が
    /// 確定していない、関係の項の局所が文脈に無い、関係を作れないときは `None`。
    fn match_slot_relation(
        &self,
        position: usize,
        candidate: &super::refine_value::ValueCandidate,
        limit: StepLimit,
    ) -> Option<ITy> {
        let Some(ValueCtxEntry::Arg { ty, .. }) = self
            .value_contexts
            .get(position)
            .map(|context| &context.entry)
        else {
            return None;
        };
        let ty = self.solver.zonk(ty);
        if self.solver.unresolved_type(&ty) || self.solver.contains_error(&ty) {
            return None;
        }
        let a = self.solver.finalize(&ty, self.decls.resolved);
        let term = super::refine_value::value_term(candidate, &a)?;
        let id = u32::try_from(position).ok()?;
        if !self.term_locals_present(ValueCtxId(id), &term) {
            return None;
        }
        self.relation_type(&a, &term, limit)
            .map(|(_, related)| related)
    }

    /// 結果の型を `refinement(u: Unit) where q` にした match のうち、照合する値のスロットの関係を作れない
    /// もの（照合する値の型が確定しないなど）は、この形をやめて、腕の事実を後ろの文へ渡さない
    /// 形に戻す。関係が無いと終わらない腕で q を示せず、`refinement(u: Unit) where q` への流れが E0474・E0407
    /// になるためである。q の節を `True` にし（交換の `return` の型も書かない）、`refinement(u: Unit) where q`
    /// を行き先・出どころとする義務と式の型を `Unit` にする。Lean の `matchE` の型も `Unit` になる。
    fn revert_unrelated_exit_matches(&mut self) {
        if self.exit_match_forms.is_empty() {
            return;
        }
        let forms = std::mem::take(&mut self.exit_match_forms);
        let unit = super::generate::basic(crate::types::builtin::BuiltinTypeId::UNIT);
        for (call, fact, destination) in forms {
            let Some(candidate) = self
                .match_slot_values
                .iter()
                .find(|(id, _)| *id == call)
                .map(|(_, candidate)| candidate.clone())
            else {
                continue;
            };
            let positions: Vec<usize> = self
                .value_contexts
                .iter()
                .enumerate()
                .filter(|(_, context)| {
                    matches!(&context.entry, ValueCtxEntry::Arg { call: c, index: 0, .. } if *c == call)
                })
                .map(|(position, _)| position)
                .collect();
            let related = !positions.is_empty()
                && positions.iter().all(|position| {
                    self.match_slot_relation(*position, &candidate, FIELD_RELATION_BUILD_LIMIT)
                        .is_some()
                });
            if related {
                continue;
            }
            if let Some(context) = usize::try_from(fact.0)
                .ok()
                .and_then(|index| self.value_contexts.get_mut(index))
                && let ValueCtxEntry::Fact { pred, .. } = &mut context.entry
            {
                *pred = Pred::True;
            }
            for obligation in &mut self.refine_obligations {
                if obligation.to == destination {
                    obligation.to = unit.clone();
                }
                if obligation.from == destination {
                    obligation.from = unit.clone();
                }
            }
            let nodes: Vec<NodeId> = self
                .expr_types
                .iter()
                .filter(|(_, ty)| **ty == destination)
                .map(|(node, _)| node)
                .collect();
            for node in nodes {
                self.expr_types.insert(node, unit.clone());
            }
        }
    }

    /// `or` の条件の早い `return` の後へ渡す事実 q を、Lean の判定と同じく照会で確かめる。
    ///
    /// Lean は条件の位置の篩付きの `or` の版（`CheckInfer` の `.or` の `orType`）を、入れ子の
    /// 各段で作る。版の型は事実ごとの選言の連言 `refinement(v: Boolean) where (v = true or G1) and … and
    /// (v = true or Gn)` であり、版の事実・右辺から版の型への部分型・真の枝の `true` は、
    /// 推論が構造から作る証明書で示し、照会にも本体の上限にも数えない。偽の枝の事実は、
    /// 葉の型の篩を偽で開いた述語を左から右へ並べた列である。`.ifOnly` は、その事実から q
    /// （子の位置 2）を示せなければ、事実を渡さない `E_IfOnly` に戻る。処理系はこの q の照会
    /// だけを同じ前提と結論で作り、本体の上限で判定する。判定は Lean の推論と同じく、自前の
    /// 命題の探索（`proof::propositional`）を先に試し、示せなければ照会の判定に移る。示せなければ、q の節を `True` にする
    /// （交換の `return` の型も書かない）。照会は判定にだけ使い、義務の記録（`--report=json` の
    /// 照会）には加えない。
    fn check_exit_or_versions(&mut self, closings: &[Closing], def: BindingId, limit: StepLimit) {
        if self.exit_or_plans.is_empty() {
            return;
        }
        let plans = std::mem::take(&mut self.exit_or_plans);
        let links = self.always_kept_links();
        for plan in plans {
            let Some(q) = self.fact_entry_pred(plan.fact) else {
                continue;
            };
            if q == Pred::True {
                continue;
            }
            let check = ExitOrCheck {
                plan: &plan,
                closings,
                links: &links,
                def,
                limit,
            };
            if !self.exit_or_fact_holds(&check, &q)
                && let Some(context) = usize::try_from(plan.fact.0)
                    .ok()
                    .and_then(|index| self.value_contexts.get_mut(index))
                && let ValueCtxEntry::Fact { pred, .. } = &mut context.entry
            {
                *pred = Pred::True;
            }
        }
    }

    /// 値の文脈の事実の節の述語。
    fn fact_entry_pred(&self, fact: ValueCtxId) -> Option<Pred> {
        let index = usize::try_from(fact.0).ok()?;
        match &self.value_contexts.get(index)?.entry {
            ValueCtxEntry::Fact { pred, .. } => Some(pred.clone()),
            ValueCtxEntry::Binding { .. } | ValueCtxEntry::Arg { .. } => None,
        }
    }

    /// `.ifOnly` の判定。条件の偽の事実の下で q を示せるか。
    fn exit_or_fact_holds(&self, check: &ExitOrCheck<'_>, q: &Pred) -> bool {
        let Some(facts) = self.or_false_facts(check, check.plan.root, 0) else {
            return false;
        };
        self.exit_or_value_holds(check, &facts, q)
    }

    /// 木の節 `index` の偽の事実。葉は型の篩を偽で開いた述語、`or` の節は左辺と右辺の事実を
    /// この順に並べた列である（Lean の `or` の版の事実 `rn.drop Φ.length ++ rns`）。`None` は
    /// 事実を作れないこと（事実を渡さない側へ倒す）を表す。
    fn or_false_facts(
        &self,
        check: &ExitOrCheck<'_>,
        index: usize,
        depth: usize,
    ) -> Option<Vec<Pred>> {
        // 木の深さは条件の葉の数で決まる。深すぎる木は事実を渡さない側へ倒す。
        if depth > EXIT_OR_DEPTH_LIMIT {
            return None;
        }
        match *check.plan.nodes.get(index)? {
            OrNode::Leaf(_) => self.false_atoms(check, index),
            OrNode::Or(left, right) => {
                let mut facts = self.or_false_facts(check, left, depth.saturating_add(1))?;
                facts.extend(self.or_false_facts(check, right, depth.saturating_add(1))?);
                Some(facts)
            }
        }
    }

    fn or_node_ity(&self, check: &ExitOrCheck<'_>, index: usize) -> Option<ITy> {
        match check.plan.nodes.get(index)? {
            OrNode::Or(..) => Some(super::generate::basic(
                crate::types::builtin::BuiltinTypeId::BOOLEAN,
            )),
            OrNode::Leaf(node) => {
                let ty = self.solver.zonk(self.expr_types.get(*node)?);
                let ty =
                    close_type_in(&self.solver, self.decls.resolved, &ty, check.closings, true)
                        .unwrap_or(ty);
                if self.solver.unresolved_type(&ty)
                    || self.solver.contains_error(&ty)
                    || !arg_slot_calls_in_ty(&ty).is_empty()
                {
                    return None;
                }
                Some(ty)
            }
        }
    }

    /// 節の型の全ての篩を偽で開いた述語（Lean の `refinementPredicates.map (openFact · false)`。
    /// 比較の同値の層は極性で簡約する）。
    fn false_atoms(&self, check: &ExitOrCheck<'_>, index: usize) -> Option<Vec<Pred>> {
        let ty = self.or_node_ity(check, index)?;
        let atoms = super::refine_ctx::branch_atoms(&ty).unwrap_or_default();
        Some(
            atoms
                .iter()
                .map(|atom| super::refine_ctx::open_fact(atom, false))
                .collect(),
        )
    }

    fn refined_boolean(&self, pred: Pred) -> Ty {
        let ty = ITy::Refined(Box::new(IRefinedTy {
            base: super::generate::basic(crate::types::builtin::BuiltinTypeId::BOOLEAN),
            binder: BinderName("value".to_string()),
            pred: crate::types::refine::SharedPred::new(pred),
        }));
        self.solver.finalize(&ty, self.decls.resolved)
    }

    /// 偽の枝の事実の下で q を示す（Lean の `.ifOnly` の `logicProofAt Γ (Γ.facts ++ fn)
    /// (child path 2) 0 u`）。
    fn exit_or_value_holds(&self, check: &ExitOrCheck<'_>, kept: &[Pred], q: &Pred) -> bool {
        let goal = self.refined_boolean(q.clone());
        self.exit_or_value_query_holds(check, &goal, kept)
    }

    /// 前提 `Γ.facts ++ Φ ++ extra`、結論 `p.open true`（`goal` は `refinement(v: Boolean) where p`）の照会。
    fn exit_or_value_query_holds(
        &self,
        check: &ExitOrCheck<'_>,
        goal: &Ty,
        extra: &[Pred],
    ) -> bool {
        let boolean = self.solver.finalize(
            &super::generate::basic(crate::types::builtin::BuiltinTypeId::BOOLEAN),
            self.decls.resolved,
        );
        let Some(context) =
            self.exit_or_context(check, &boolean, goal, extra, Some(&Term::Boolean(true)))
        else {
            return false;
        };
        let outcome = self.exit_or_outcome(
            check,
            boolean,
            goal.clone(),
            context,
            Some(Term::Boolean(true)),
        );
        match super::refine_query::value_query(&outcome) {
            Ok(Some(query)) => super::refine_check::inference_query_proved(
                query,
                &self.decls.out.adts,
                check.limit,
            ),
            Ok(None) | Err(_) => false,
        }
    }

    fn exit_or_outcome(
        &self,
        check: &ExitOrCheck<'_>,
        from: Ty,
        to: Ty,
        ctx: Vec<OutCtxEntry>,
        value: Option<Term>,
    ) -> RefineOutcome {
        RefineOutcome {
            def: check.def,
            from,
            to,
            reason: reason(check.plan.span, ReasonKind::IfCondition),
            ctx,
            value,
        }
    }

    /// if の文脈の記録する節（内側が先）の前に、`extra` の事実を内側から置いた文脈。
    /// 義務と同じ作り方（記録する文脈 `recorded_obligation_context` と、判定に渡す閉包
    /// `relevant_out_context`）で作る。`extra` の事実が読む局所も文脈に残す。
    fn exit_or_context(
        &self,
        check: &ExitOrCheck<'_>,
        from: &Ty,
        to: &Ty,
        extra: &[Pred],
        value: Option<&Term>,
    ) -> Option<Vec<OutCtxEntry>> {
        let context = check.plan.context;
        let reads = if extra.is_empty() {
            to.clone()
        } else {
            let mut shifted = Vec::with_capacity(extra.len());
            for fact in extra {
                shifted.push(fact.shift(1, 0)?);
            }
            Ty::refined(
                to.clone(),
                BinderName("value".to_string()),
                crate::types::refine::and_of_conjuncts(shifted),
            )
        };
        let mut needed = Vec::new();
        collect_ty_locals(&lift(from), &mut needed);
        collect_ty_locals(&lift(&reads), &mut needed);
        if let Some(value) = value {
            collect_term_locals(value, &mut needed);
        }
        let mut present = self.present_locals(context, &needed);
        let entries = self
            .recorded_obligation_context(check.links, context, from, &reads, value)
            .ok()?;
        let mut out = self.out_context_entries_checked(entries, context, &mut present)?;
        let mut ctx: Vec<OutCtxEntry> = extra
            .iter()
            .rev()
            .map(|pred| OutCtxEntry::Fact {
                pred: pred.clone(),
                append: true,
            })
            .collect();
        ctx.append(&mut out);
        Some(Self::relevant_out_context(
            &ctx,
            from,
            &reads,
            value,
            SlotKeep {
                slots: &self.kept_call_slots,
                own: None,
                owner: Some(None),
            },
        ))
    }

    /// 後ろの文へ渡した事実 q を、真の枝の終わりの `return` の交換の型 `refinement(u: Unit) where q` にする。
    /// 事実が `True`（使えない原子を含む条件など）なら書かず、Lean も事実を渡さない形になる。
    fn record_exit_return_types(&mut self) {
        for (node, context) in std::mem::take(&mut self.exit_facts) {
            let pred = usize::try_from(context.0)
                .ok()
                .and_then(|index| self.value_contexts.get(index))
                .and_then(|context| match &context.entry {
                    ValueCtxEntry::Fact { pred, .. } if *pred != Pred::True => Some(pred.clone()),
                    ValueCtxEntry::Fact { .. }
                    | ValueCtxEntry::Binding { .. }
                    | ValueCtxEntry::Arg { .. } => None,
                });
            let Some(pred) = pred else { continue };
            let ty = ITy::Refined(Box::new(super::infer::IRefinedTy {
                base: super::generate::basic(crate::types::builtin::BuiltinTypeId::UNIT),
                binder: BinderName("value".to_string()),
                pred: crate::types::refine::SharedPred::new(pred),
            }));
            let ty = self.solver.finalize(&ty, self.decls.resolved);
            self.decls.out.exit_return_types.insert(node, ty);
        }
    }

    /// match の腕の事実を、確定した照合する値の型とパターンの束縛の型から作る
    /// （Lean の `HasArmsQ` の `pathFacts`・`fieldFacts`・`excludedTests`）。
    ///
    /// 腕に置いた仮の `Fact(True)` を、事実の連言へ置き換える。腕の外側の局所とは
    /// 同一視しない（対象は照合の対象のスロットだけを読む）。
    fn resolve_pending_arm_facts(&mut self) {
        let pending = std::mem::take(&mut self.pending_arm_facts);
        for fact in pending {
            // 腕の事実は、対象のスロットの節に記録した型から作る。解いた後の
            // 型で、Lean の `C_Match` の `Ty.Declared` に当たる確定を確かめる。
            let ty = usize::try_from(fact.scrutinee_context.0)
                .ok()
                .and_then(|index| self.value_contexts.get(index))
                .and_then(|context| match &context.entry {
                    ValueCtxEntry::Arg { ty, .. } => Some(ty.clone()),
                    ValueCtxEntry::Binding { .. } | ValueCtxEntry::Fact { .. } => None,
                });
            // 全値の呼び出しはスロットを閉じる書き換えを経由しないので、節の型が
            // 解決済みの変数のまま残りうる。腕の事実は展開した型の篩で判定する
            // （設計書 01-12「Surface checking and acceptance with refinements」、Lean の HasArmsQ）。
            let resolved = ty
                .map(|ty| self.solver.zonk(&ty))
                .filter(|ty| !self.solver.unresolved_type(ty) && !self.solver.contains_error(ty));
            let top_refined = resolved
                .as_ref()
                .is_some_and(|ty| matches!(ty, ITy::Refined(_)));
            let facts = match (&fact.field_pattern, resolved) {
                // 経路の事実と欄の関係を、確定した型から作る。対象の型に頂上の
                // 篩が無いときは、欄の関係の右辺（対象の欄）を読む義務が無いので
                // 事実にしない（確保を増やさない）。
                (Some(pattern @ (Pattern::Ctor(_) | Pattern::Record(_))), Some(_))
                    if top_refined =>
                {
                    super::refine_ctx::arm_facts(
                        self,
                        &fact.scrutinee,
                        pattern,
                        &[],
                        &fact.syntactic_clauses,
                    )
                }
                (Some(pattern @ Pattern::List(_)), Some(_)) => super::refine_ctx::arm_facts(
                    self,
                    &fact.scrutinee,
                    pattern,
                    &[],
                    &fact.syntactic_clauses,
                ),
                (None, Some(_)) if top_refined => fact.matched_facts,
                (Some(_), Some(_)) | (None, Some(_)) | (Some(_), None) | (None, None) => Vec::new(),
            };
            let pred = if facts.is_empty() {
                Pred::True
            } else {
                crate::types::refine::and_of_conjuncts(facts)
            };
            if let Some(context) = usize::try_from(fact.context.0)
                .ok()
                .and_then(|index| self.value_contexts.get_mut(index))
            {
                // 腕の事実は前に置く種類のままにする（仮の節で付けた種類）。
                context.entry = ValueCtxEntry::Fact {
                    pred,
                    append: false,
                };
            }
        }
    }

    /// 値の文脈の節を出力の節にする。文脈に無い局所を読む型・事実は、
    /// 判定の前提に残さない。引数のスロットの型が外へ出た局所を読むときは
    /// `None` を返す（呼び出し側が E0474 にするか、全節の文脈で試し直す）。
    fn out_context_entries_checked(
        &self,
        entries: Vec<ValueCtxEntry>,
        context: ValueCtxId,
        present: &mut HashSet<BindingId>,
    ) -> Option<Vec<OutCtxEntry>> {
        let mut out = Vec::with_capacity(entries.len());
        for entry in entries {
            match entry {
                ValueCtxEntry::Binding { binding, ty } => {
                    let ty = self.solver.zonk(&ty);
                    self.note_type_locals_present(context, &ty, present);
                    let ty = if self.has_absent_locals(&ty, present) {
                        self.strip_absent_locals(&ty, present, Polarity::Positive)?
                    } else {
                        ty
                    };
                    out.push(OutCtxEntry::Binding {
                        binding,
                        ty: self.solver.finalize(&ty, self.decls.resolved),
                    });
                }
                ValueCtxEntry::Arg { call, index, ty } => {
                    let ty = self.solver.zonk(&ty);
                    self.note_type_locals_present(context, &ty, present);
                    let ty = if self.has_absent_locals(&ty, present) {
                        self.strip_absent_locals(&ty, present, Polarity::Positive)?
                    } else {
                        ty
                    };
                    out.push(OutCtxEntry::Arg {
                        call,
                        index,
                        ty: self.solver.finalize(&ty, self.decls.resolved),
                    });
                }
                // 文脈に無い局所を読む事実は、前提から除く（受理を狭める側）。
                // 局所を読まない事実（対象のスロットだけを読む腕の除外など）は、
                // 走査せずに残す。長い match の腕ごとに事実を写すときの確保を
                // 増やさない（設計書 02-05「Branch and matching facts」）。
                ValueCtxEntry::Fact { pred, append } => {
                    if pred_mentions_local(&pred) {
                        self.note_pred_locals_present(context, &pred, present);
                        if pred_has_absent_locals(&pred, present) {
                            continue;
                        }
                    }
                    out.push(OutCtxEntry::Fact { pred, append });
                }
            }
        }
        Some(out)
    }

    /// 未確定の束縛はその値の位置で断る。未確定の節を除いて受理はしない
    /// （設計書 02-05「Error reporting and continuing checking」）。
    fn unresolved_context_diagnostic(
        &self,
        error: UnresolvedContextType,
        fallback: Span,
    ) -> Diagnostic {
        let span = match error {
            UnresolvedContextType::Binding(binding) => self
                .binding_values
                .iter()
                .find(|value| value.binding == binding)
                .map(|value| value.span)
                .or_else(|| {
                    self.decls
                        .resolved
                        .bindings
                        .get(binding)
                        .and_then(|info| info.span)
                }),
            UnresolvedContextType::Argument(call) => self.expr_spans.get(&call).copied(),
        };
        let span = match span {
            Some(span) => span,
            None => fallback,
        };
        crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0407)
            .primary(span)
            .help("annotate")
            .build()
    }

    fn finish_refine_obligations(&mut self) {
        let Some((def, limit, closings)) = self.prepare_refine_obligations() else {
            return;
        };
        if self.inference_check.is_none() {
            self.check_pattern_annotations(def, limit);
        }
        self.check_refine_obligations(def, limit, &closings);
    }

    /// 本体の注釈の中で保留にしたパターンの正しさを、事実のそろった文脈で確かめる。
    /// 証明の義務・記録器・報告の手数には入れない局所の検査である。
    fn check_pattern_annotations(&mut self, def: BindingId, limit: StepLimit) {
        let checks = std::mem::take(&mut self.pattern_checks);
        if checks.is_empty() {
            return;
        }
        let links = self.always_kept_links();
        let string_ty = self.solver.finalize(
            &super::generate::basic(crate::types::builtin::BuiltinTypeId::STRING),
            self.decls.resolved,
        );
        let to = Ty::refined(
            string_ty.clone(),
            BinderName("value".to_string()),
            Pred::Compare {
                sort: Sort::Boolean,
                op: crate::types::refine::Comparison::Eq,
                left: crate::types::refine::regex_pattern_app(Term::Var(TermVar::Bound(0))),
                right: Term::Boolean(true),
            },
        );
        let mut checked: HashSet<(ValueCtxId, Term)> = HashSet::new();
        for (context, pending) in checks {
            if !checked.insert((context, pending.term.clone())) {
                continue;
            }
            let holds = self
                .pattern_annotation_context(
                    context,
                    &string_ty,
                    &to,
                    &pending.assumed,
                    Some(&pending.term),
                    &links,
                )
                .is_some_and(|ctx| {
                    let outcome = RefineOutcome {
                        def,
                        from: string_ty.clone(),
                        to: to.clone(),
                        reason: reason(pending.span, ReasonKind::BindAnnotation),
                        ctx,
                        value: Some(pending.term.clone()),
                    };
                    match super::refine_query::value_query(&outcome) {
                        Ok(Some(query)) => matches!(
                            crate::proof::decide::decide(&query, limit),
                            Ok(result)
                                if matches!(
                                    result.decision,
                                    crate::proof::outcome::Decision::Proved { .. }
                                )
                        ),
                        Ok(None) | Err(_) => false,
                    }
                });
            if !holds {
                let diagnostic = super::pattern_validity::unproved_pattern_diagnostic(
                    Some(self.decls),
                    pending.span,
                    &BTreeSet::new(),
                    false,
                    pending.order_hint,
                );
                self.diagnostics.push(diagnostic);
            }
        }
    }

    fn pattern_annotation_context(
        &self,
        context: ValueCtxId,
        from: &Ty,
        to: &Ty,
        assumed: &[Pred],
        value: Option<&Term>,
        links: &[u32],
    ) -> Option<Vec<OutCtxEntry>> {
        let reads = if assumed.is_empty() {
            to.clone()
        } else {
            let mut shifted = Vec::with_capacity(assumed.len());
            for fact in assumed {
                shifted.push(fact.shift(1, 0)?);
            }
            Ty::refined(
                to.clone(),
                BinderName("value".to_string()),
                crate::types::refine::and_of_conjuncts(shifted),
            )
        };
        let mut needed = Vec::new();
        collect_ty_locals(&lift(from), &mut needed);
        collect_ty_locals(&lift(&reads), &mut needed);
        if let Some(value) = value {
            collect_term_locals(value, &mut needed);
        }
        let mut present = self.present_locals(context, &needed);
        let entries = self
            .recorded_obligation_context(links, context, from, &reads, value)
            .ok()?;
        let mut out = self.out_context_entries_checked(entries, context, &mut present)?;
        let mut ctx: Vec<OutCtxEntry> = assumed
            .iter()
            .rev()
            .map(|pred| OutCtxEntry::Fact {
                pred: pred.clone(),
                append: true,
            })
            .collect();
        ctx.append(&mut out);
        Some(Self::relevant_out_context(
            &ctx,
            from,
            &reads,
            value,
            SlotKeep {
                slots: &self.kept_call_slots,
                own: None,
                owner: Some(None),
            },
        ))
    }

    /// 義務の判定の前の準備（呼び出し結果の閉じ方、事実・関係の実体化、合流の展開）。
    /// 義務の判定を推論の反復で差し替えられるよう、判定と分けている。
    fn prepare_refine_obligations(&mut self) -> Option<(BindingId, StepLimit, Vec<Closing>)> {
        if self.refine_obligations.is_empty()
            && self.binding_values.is_empty()
            && self.block_exits.is_empty()
            && self.pattern_checks.is_empty()
        {
            return None;
        }
        let Some(BodyProof {
            definition: def,
            limit,
        }) = self.proof
        else {
            self.diagnostics.push(internal_diagnostic(
                "check",
                "refine obligation has no owning definition",
                None,
                FaultThread::Stage,
            ));
            return None;
        };
        // 呼び出しの結果型が引数のスロットを参照するとき、外へ出す型を閉じる
        // （Lean の `closeCallResult`、設計書 02-05「Closing call result types」）。期待型の位置の
        // 義務は閉じる前の型と全引数の文脈を使い、それ以外の位置の型は閉じた型にする。
        // リストの要素型の行き先を決める前に閉じる（閉じた型を要素型へ流す）。
        let closings = self.close_call_results();
        // 条件の型が確定したので、if・else if・guard・and・or の事実の節を述語にする。
        // 条件が呼び出しなら、事実も閉じた結果型から作る（開いたスロットを前提に
        // 残さない）。義務の文脈を写す前に材料をそろえる（設計書 01-12「Surface checking and acceptance with refinements」）。
        self.resolve_pending_facts(&closings, BRANCH_FACT_BUILD_LIMIT);
        // 腕の事実も、確定した照合する値の型とパターンの束縛の型から作る。
        self.finish_match_slot_values(FIELD_RELATION_BUILD_LIMIT);
        self.resolve_pending_arm_facts();
        // リストの要素型は第二相で選び、型引数・要素・リスト全体の義務が共有する。
        // 選んだ型が外側の引数スロットを読むときの文脈だけをここで整える
        // （Lean の `E_List` の `ValsTys` 、設計書 02-05「Destination-driven type arguments and element types」）。
        let list_element_moves = self.prepare_list_destination_contexts();
        // スロットの関係の型は、義務の判定の前に作る。後続の引数の義務が同じ文脈の
        // `Arg` の型を前提にするので、表だけを後に書き換えない（設計書 02-05「Value terms and binding relations」）。
        self.finish_slot_values(FIELD_RELATION_BUILD_LIMIT);
        // 注釈の無い通常名の束縛は、右辺の値の項との関係を局所の型に足す。続きの義務が
        // その局所を前提にするので、義務の判定の前に文脈と出力の型をそろえる
        // （Lean の `S.LetBindingSource.completeLetType`、設計書 02-05「Value terms and binding relations」）。
        self.finish_binding_values(FIELD_RELATION_BUILD_LIMIT);
        // 関係を補った出どころの型が、付け替えた先の文脈に無い局所を読む要素の
        // 義務は、要素の位置の文脈へ戻す（設計書 02-05「Destination-driven type arguments and element types」）。
        self.restore_list_element_contexts(list_element_moves);
        // 合流の結果を出どころとする義務（if・match・ハンドラの結果を注釈の位置へ
        // 直接流す形）は、各出どころから同じ行き先への義務に分ける（Lean の
        // `blockAs`・`exprAs`、設計書 02-05「Joining types with refinements」）。合流の型そのものは
        // 基底の型の検査にだけ使い、篩は出どころごとに確かめる。
        self.expand_join_obligations(&closings);
        // `or` の条件の早い `return` の後へ渡す事実は、Lean と同じ `or` の版の照会を本体の上限で
        // 判定し、示せなければ渡さない形に戻す。文脈の束縛の型（関係の型を含む）がそろった後に
        // 照会を作り、その後で交換の `return` の型を書く。
        if self.inference_check.is_none() {
            self.check_exit_or_versions(&closings, def, limit);
        } else {
            // 推論の反復では、or の版の事実の照会は候補の照会として記録する
            // 経路がまだ無いため、この検証を行わない。反復は候補の割り当てを
            // 試すだけで、事実の採否は最後の検査が同じ上限で決める（設計書
            // 02-05「Branch and matching facts」）。最後の検査で落ちた候補は
            // 推論全体と一緒に捨てるので、受理の根拠に残らない。
        }
        self.record_exit_return_types();
        Some((def, limit, closings))
    }

    /// 準備した義務を判定する。
    fn check_refine_obligations(&mut self, def: BindingId, limit: StepLimit, closings: &[Closing]) {
        // 結果の番号は `refine_obligations` の全体の中の番号である。本体ごとに
        // 義務を書き足すので、この本体の先頭の番号から数える。
        let start = self.decls.out.refine_obligations.len();
        let mut outcomes = Vec::new();
        let mut results = Vec::new();
        let mut leaves = Vec::new();
        let mut condition_work = Vec::new();
        let mut ide_obligations = Vec::new();
        let context_links = self.always_kept_links();
        let mut kept_states = vec![KeptEntryState::Unknown; context_links.len()];
        // 局所ごとの `Binding` の節の位置。局所を読む自明な義務が最初に要るときに作る。
        let mut binding_entries: Option<HashMap<BindingId, Option<usize>>> = None;
        // 束縛した引数の関係を作ったスロット。判定の閉包で読まないときも残す印として写す。
        let kept_slots = self.kept_call_slots.clone();
        let own_slots = self.own_slot_obligations.clone();
        // 義務の文脈から、その文脈を持つ呼び出しを引く表（持ち主の条件）。
        // 同じ文脈を持つ呼び出しが複数あるときは、先のものを所有者にする。
        let mut call_owner: HashMap<ValueCtxId, NodeId> = HashMap::new();
        for (node, context) in self.call_contexts.iter() {
            call_owner.entry(*context).or_insert(node);
        }
        for (obligation_index, obligation) in self.refine_obligations.iter().enumerate() {
            if self
                .inference_check
                .as_deref()
                .is_some_and(|mode| mode.exhausted)
            {
                break;
            }
            if let Some(mode) = self.inference_check.as_deref()
                && !self.obligation_mentions_inference(obligation, &mode.binders)
            {
                continue;
            }

            // 閉じた型が、その義務の文脈に無い局所（ブロックの外へ出た局所）を読む
            // ことがある。共変の位置の層は除き（受理を狭める側）、逆変・不変の
            // 位置なら利用者向けの誤りにする。
            let mut obligation = obligation.clone();
            // 行き先が推論の型変数（総称の型引数の具体化）だった義務か。宣言の型への
            // 引数の義務は、引数ごとの検査の記録として残す（下の自明な流れの省略）。
            let inferred_target = matches!(obligation.to, ITy::Var(_));
            let from = self.solver.zonk(&obligation.from);
            let to = self.solver.zonk(&obligation.to);
            // 値が定数として分かる誤ったパターンは、証明の結果に関わらず断る。
            // 矛盾する事実の下でも受理しないよう、照会の前に確かめる。
            if {
                let to_ty = self.solver.finalize(&to, self.decls.resolved);
                super::pattern_validity::leaf_is_pattern_type(&to_ty)
            } && let Some(expression) = super::pattern_validity::find_value_expr(
                self.decls.asts,
                obligation.reason.span,
                obligation.reason.node,
            ) && let Some(diagnostic) =
                super::pattern_validity::invalid_constant_pattern_diagnostic(
                    self.decls,
                    Some(expression),
                )
            {
                self.diagnostics.push(diagnostic);
                continue;
            }
            // 文脈に在るかを問う局所は、義務の型と値の項が参照するものだけである。
            // 文脈全体の集合を作らず、参照する局所だけを探す。
            let mut needed_locals = Vec::new();
            collect_ty_locals(&from, &mut needed_locals);
            collect_ty_locals(&to, &mut needed_locals);
            if let Some(value) = &obligation.value {
                collect_term_locals(value, &mut needed_locals);
            }
            let mut present = self.present_locals(obligation.ctx, &needed_locals);
            // 断った呼び出しのスロットを読む義務は、その呼び出しの誤りで既に
            // 受理されない。自由なスロットを問い合わせて処理系の不具合にしない。
            if !self.rejected_slot_calls.is_empty() {
                let mut slots = Vec::new();
                collect_ty_slots(&from, &mut slots);
                collect_ty_slots(&to, &mut slots);
                let mut calls: Vec<NodeId> = slots.iter().map(|(call, _)| *call).collect();
                if let Some(value) = &obligation.value {
                    collect_arg_slot_calls_term(value, &mut calls);
                }
                let rejected = calls.iter().find_map(|call| {
                    self.rejected_slot_calls
                        .get(call)
                        .map(|note| (*call, *note))
                });
                if let Some((call, note)) = rejected {
                    // 断りの位置が引けなかった呼び出しは、最初に飛ばす義務の位置で
                    // 診断を出す（診断を出さずに義務だけを捨てない）。
                    if !self.rejected_slot_reported.contains(&call) {
                        let diagnostic = self.refine_site_diagnostic(
                            crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0474)
                                .note(note)
                                .primary(obligation.reason.span),
                            &obligation.reason,
                        );
                        self.diagnostics.push(diagnostic);
                        self.rejected_slot_reported.insert(call);
                    }
                    continue;
                }
            }
            let value_absent = obligation
                .value
                .as_ref()
                .is_some_and(|value| self.term_has_absent_locals(value, &present));
            if self.has_absent_locals(&from, &present)
                || self.has_absent_locals(&to, &present)
                || value_absent
            {
                let (Some(from), Some(to)) = (
                    self.strip_absent_locals(&from, &present, Polarity::Positive),
                    self.strip_absent_locals(&to, &present, Polarity::Both),
                ) else {
                    // 逆変・不変の位置の層は除けない。判定をしていないので候補不足とは
                    // 述べず、局所が見えないことを示す（設計書 02-10「Diagnostic codes」）。
                    let goal = self.solver.finalize(&to, self.decls.resolved);
                    let diagnostic = self.absent_local_diagnostic(&obligation.reason, &goal);
                    self.diagnostics.push(diagnostic);
                    for binding in &needed_locals {
                        if !present.contains(binding) {
                            self.absent_locals_reported.insert(*binding);
                        }
                    }
                    continue;
                };
                obligation.from = from;
                obligation.to = to;
                if value_absent {
                    obligation.value = None;
                }
            }
            // 義務にしないのは、出どころと行き先のどちらにも篩が無い流れだけである。
            // 行き先に篩が無いことだけを理由に除くと、出どころの篩を消した形の検査が
            // 省く条件（不変の位置・引数の逆変・効果）が義務の分解を通らなくなる
            // （設計書 02-05「Structural decomposition of refinement obligations」）。
            if !self.solver.has_refinement_reachable(&obligation.from)
                && !self.solver.has_refinement_reachable(&obligation.to)
            {
                continue;
            }
            // 型引数の位置も含め、refl / forget だけで成り立つ包含は、未確定の
            // 型引数によらない。出力と同じ既定化で具体化し、義務の分解と文脈の検査は
            // 下で通常どおり行う（設計書 01-12「Surface checking and acceptance with refinements」）。
            let unresolved_only_vars = self.solver.only_unconstrained_vars(&obligation.from)
                && self.solver.only_unconstrained_vars(&obligation.to);
            if (self.solver.unresolved_type(&obligation.from)
                || self.solver.unresolved_type(&obligation.to))
                && !unresolved_only_vars
                && !self.type_independent_subtyping(&from, &to, obligation.value.as_ref())
            {
                // 誤りの型を含む流れでは、その誤りを報告した制約が型変数を誤りの型にしない
                // ので、未確定の型変数が残る。同じ本体で誤りを報告済みなら、プログラムは
                // 既に受理されないので、処理系の不具合として重ねて報告しない（設計書 02-05
                // 「Error reporting and continuing checking」）。どちらの場合もこの義務は判定しない。
                let recovered = (self.solver.contains_error(&obligation.from)
                    || self.solver.contains_error(&obligation.to))
                    && self.diagnostics.iter().any(|d| d.is_error());
                if !recovered {
                    self.diagnostics.push(
                        crate::diag::DiagBuilder::new(crate::diag::DiagCode::E0407)
                            .primary(obligation.reason.span)
                            .help("annotate")
                            .build(),
                    );
                }
                continue;
            }
            let from = self.solver.finalize(&obligation.from, self.decls.resolved);
            let to = self.solver.finalize(&obligation.to, self.decls.resolved);
            // 確定した両側が篩を持たない流れは、値の流れだけで受理する。
            if !from.has_refinement() && !to.has_refinement() {
                continue;
            }
            // 推論の型変数への流れで、行き先が出どころの基の型そのもので型引数も関数型も
            // 持たないスカラーなら、流れは頂上の篩を忘れるだけで、どの文脈でも成り立つ
            // （Lean の `Ty.LeQ.forget`）。分解が見る不変・逆変・効果の位置が無いので、
            // 義務にしても必ず受理になる。三相化の後は、引数のリテラルなどが値の層を
            // 持ったまま、型クラスの規則で基の型に決めた型引数へ流れ、篩を書かない本体でも
            // この形の義務が呼び出しの数だけでき、各々が値の文脈の鎖を先頭まで辿っていた
            // （性能の short の classes-300）。値の項を持つ義務は省かない。
            if inferred_target
                && obligation.value.is_none()
                && !to.has_refinement()
                && matches!(&to, Ty::Con(_, args, _) if args.is_empty())
                && from.base() == &to
            {
                continue;
            }
            // 記録する文脈は従来どおり全節（Lean の `env`）にする。判定は、
            // 義務の型と値の項から辿る閉包の節だけで行う。無関係な枝の事実や
            // 前の腕の除外を前提にすると、証明の手数が事実の数で打ち切られる
            // （設計書 02-05「Value terms and binding relations」。前提を減らすことは受理を狭める側にだけ働く）。
            // 篩の無いスカラーへ頂上の篩を忘れるだけの流れは、分解の葉が無く判定が
            // 常に `Accepted { usage: [] }` になる（Lean の `Ty.LeQ.forget`）。値の項が
            // あっても、値の項の経路は行き先の頂上が篩型のときだけ働く
            // （`refine_check::value_route`。Lean の `inferArg` も期待型が篩型のときだけ
            // 値の項を読み、引数の義務は `inferLe` の forget で閉じる）ので、判定は変わらない。
            // 判定と、記録に使わない狭い文脈だけを省く。記録する文脈は従来どおり作る。
            // 作る途中の検査（未確定の型の E0407、文脈に無い局所を除けない E0474）が
            // 結果を決めることがあるためである（設計書 02-05「Determining refinement layers」）。record の欄の
            // 引数のリテラルの値の層が篩の無い欄へ流れる義務が欄の数だけでき、各々を
            // 判定していた（性能の short の interval-http-256）。型クラスのメソッドと
            // 値と lambda を混ぜた呼び出しの引数の義務も、値の項を持ったまま同じ形になる
            // （性能の short の classes-300・higher-0-300）。
            let trivial = !to.has_refinement()
                && matches!(&to, Ty::Con(_, args, _) if args.is_empty())
                && from.base() == &to;
            // 自明な義務で、文脈を作る途中の検査が結果を変えないと確かめられたときは、
            // 文脈を作らず空の文脈で記録する（記録する文脈を読むのは試験だけである）。
            // 未確定の型があれば E0407 で断る。
            // 義務自身の型か値の項が局所を参照すれば、従来の経路はその `bind` の局所も
            // 残して型の確定を確かめるので、文脈を省かない。
            let mut obligation_locals = Vec::new();
            if trivial {
                collect_ty_locals(&lift(&from), &mut obligation_locals);
                collect_ty_locals(&lift(&to), &mut obligation_locals);
                if let Some(value) = &obligation.value {
                    collect_term_locals(value, &mut obligation_locals);
                }
            }
            let skip_context =
                if trivial && obligation_locals.is_empty() {
                    match self.always_kept_resolved(
                        &context_links,
                        obligation.ctx,
                        &mut kept_states,
                        None,
                    ) {
                        Some(Ok(())) => true,
                        Some(Err(error)) => {
                            let chain = self.context_chain_with_indices(obligation.ctx);
                            let excluded = match self.resolve_unresolved_context(
                                &chain,
                                &from,
                                &to,
                                obligation.value.as_ref(),
                                error,
                            ) {
                                Ok(excluded) => excluded,
                                Err(error) => {
                                    self.diagnostics.push(self.unresolved_context_diagnostic(
                                        error,
                                        obligation.reason.span,
                                    ));
                                    continue;
                                }
                            };
                            match self.always_kept_resolved(
                                &context_links,
                                obligation.ctx,
                                &mut kept_states,
                                Some(&excluded),
                            ) {
                                Some(Ok(())) => true,
                                Some(Err(error)) => {
                                    self.diagnostics.push(self.unresolved_context_diagnostic(
                                        error,
                                        obligation.reason.span,
                                    ));
                                    continue;
                                }
                                None => false,
                            }
                        }
                        None => false,
                    }
                } else if trivial {
                    // 義務の型か値の項が局所を読む自明な義務（値と lambda を混ぜた呼び出しの
                    // 値の引数など）。読む局所の節がどれも、確定した型を持ち局所を読まない
                    // 節なら、従来の経路の閉包はその節と常に残す節だけで止まり、未確定の型も
                    // 文脈に無い局所も現れない。このときだけ文脈を省く。そうでなければ従来の
                    // 経路で文脈を作り、同じ診断を同じ位置に出す（性能の short の higher-0-300）。
                    let entries =
                        binding_entries.get_or_insert_with(|| self.binding_entry_indices());
                    self.trivial_context_closed(
                        &context_links,
                        obligation.ctx,
                        &obligation_locals,
                        entries,
                        &mut kept_states,
                    )
                } else {
                    false
                };
            let (entries_len, has_fact, context) = if skip_context {
                (0, false, Vec::new())
            } else {
                let entries = match self.recorded_obligation_context(
                    &context_links,
                    obligation.ctx,
                    &from,
                    &to,
                    obligation.value.as_ref(),
                ) {
                    Ok(entries) => entries,
                    Err(error) => {
                        self.diagnostics.push(
                            self.unresolved_context_diagnostic(error, obligation.reason.span),
                        );
                        continue;
                    }
                };
                // 事実の無い文脈は、絞っても事実を落とせない。値の文脈の既存の絞り方
                // （未参照の `bind` を落とす）だけで判定し、狭い文脈を作り直さない。
                // 長い `bind` の連鎖を持つ本体の確保を増やさないためである。
                let entries_len = entries.len();
                let has_fact = entries
                    .iter()
                    .any(|entry| matches!(entry, ValueCtxEntry::Fact { .. }));
                let Some(context) =
                    self.out_context_entries_checked(entries, obligation.ctx, &mut present)
                else {
                    let diagnostic = self.absent_local_diagnostic(&obligation.reason, &to);
                    self.diagnostics.push(diagnostic);
                    for binding in &needed_locals {
                        if !present.contains(binding) {
                            self.absent_locals_reported.insert(*binding);
                        }
                    }
                    continue;
                };
                (entries_len, has_fact, context)
            };
            let full_outcome = RefineOutcome {
                def,
                from,
                to,
                reason: obligation.reason.clone(),
                ctx: context,
                value: obligation.value.clone(),
            };
            // 判定は、義務の型と値の項から辿る閉包の節だけで行う。記録する文脈は
            // 全引数のまま（Lean の `env`）にする。引数の型や関係の無い事実を全部
            // 前提にすると、義務が証明の手数の上限で打ち切られる（E0475）。
            //
            // 絞った前提で受理できないときは、全節の前提でもう一度だけ試す。矛盾する
            // 事実から受理する形（対象の型の事実と腕の事実が矛盾する腕）は、義務が
            // 局所を参照しないと閉包が空になり、絞った前提だけでは矛盾を引けない。
            // 再試行は絞る前の受理を保つ（設計書 02-05「Connecting refinement obligations to decision」）。
            // 文脈が短いときは、絞っても証明の手数は尽きない。狭い文脈を作り直さず、
            // 全節の文脈で判定する（結果は受理を広げない側で同じ）。
            // 読まなくても残すのは、義務の文脈がその呼び出しの全引数の文脈
            // そのものであるときだけである（持ち主の条件。束縛の関係と
            // 評価する引数の両方に掛ける）。
            let bound_slots = SlotKeep {
                slots: &kept_slots,
                own: own_slots.get(&obligation_index).copied(),
                owner: Some(call_owner.get(&obligation.ctx).copied()),
            };
            let all_relevant = || {
                Self::relevant_out_context(
                    &full_outcome.ctx,
                    &full_outcome.from,
                    &full_outcome.to,
                    full_outcome.value.as_ref(),
                    bound_slots,
                )
            };
            let (attempt, narrowed_ctx) =
                if trivial && full_outcome.ctx.len() <= RECORDED_CONTEXT_LIMIT {
                    (ConditionAttempt::Full, Vec::new())
                } else if has_fact
                    && entries_len > NARROW_CONTEXT_THRESHOLD
                    && let Ok(entries) = self.obligation_context(
                        obligation.ctx,
                        &full_outcome.from,
                        &full_outcome.to,
                        full_outcome.value.as_ref(),
                        true,
                        bound_slots,
                    )
                    && let Some(context) =
                        self.out_context_entries_checked(entries, obligation.ctx, &mut present)
                {
                    (
                        ConditionAttempt::Narrowed,
                        Self::relevant_out_context(
                            &context,
                            &full_outcome.from,
                            &full_outcome.to,
                            full_outcome.value.as_ref(),
                            bound_slots,
                        ),
                    )
                } else {
                    // 絞った文脈を作れないときも、照合済みの文脈から問い合わせを作る
                    // （設計書 02-05「Connecting refinement obligations to decision」）。
                    (ConditionAttempt::Full, all_relevant())
                };
            let narrowed = RefineOutcome {
                ctx: narrowed_ctx,
                ..full_outcome.clone()
            };
            // 手数の打ち切りは、次の照会を始める前に残りが 0 かで決める。
            // 自明な義務は照会しないので、残りが 0 でも打ち切りにしない。
            if !trivial
                && self
                    .inference_check
                    .as_deref()
                    .is_some_and(|mode| mode.exhausted || mode.remaining.value == 0)
            {
                if let Some(mode) = self.inference_check.as_deref_mut() {
                    mode.exhausted = true;
                }
                break;
            }
            // 採った試行の葉とは別に数えるため、再試行と経路の切り替えで会計を作り直さない
            // （設計書 02-05「Decision limits and steps accounting」）。
            let obligation_limit = match self.inference_check.as_deref() {
                Some(mode) => StepLimit {
                    value: limit.value.min(mode.remaining.value),
                    source: limit.source,
                },
                None => limit,
            };
            let mut recorder =
                ConditionRecorder::new(self.decls.record_attempts, self.inference_check.is_some());
            let mut check_attempt = |outcome: &RefineOutcome, attempt| {
                recorder.begin_attempt(outcome, &full_outcome.ctx, &self.match_slot_calls);
                super::refine_check::check_outcome_routed(
                    outcome,
                    &self.decls.out.data_variances,
                    &self.decls.out.adts,
                    obligation_limit,
                    attempt,
                    &mut recorder,
                )
            };
            // 判定に使った経路は、コードの探索の検査が証明できた義務の事実を引き直すためだけに使う
            let (mut verdict, mut records, mut route) = if trivial {
                let accepted = RefineVerdict::Accepted { usage: Vec::new() };
                debug_assert_eq!(
                    super::refine_check::check_outcome_with_declarations(
                        &full_outcome,
                        &self.decls.out.data_variances,
                        &self.decls.out.adts,
                        obligation_limit,
                    ),
                    accepted,
                    "自明な流れの判定"
                );
                (accepted, Vec::new(), None)
            } else {
                let (verdict, records, route) = check_attempt(&narrowed, attempt);
                (verdict, records, Some(route))
            };
            // コードの探索の検査だけ: 絞った文脈でない試しで判定が決まったときの、その試しの義務。長い文脈では
            // 記録する義務の文脈を絞った文脈にするので、証明できた義務の事実はこの義務から引き直す
            let mut adopted: Option<RefineOutcome> = None;
            if !matches!(verdict, RefineVerdict::Accepted { .. }) {
                let full_ctx = all_relevant();
                if full_ctx != narrowed.ctx {
                    let full = RefineOutcome {
                        ctx: full_ctx,
                        ..full_outcome.clone()
                    };
                    let (full_verdict, full_records, full_route) =
                        check_attempt(&full, ConditionAttempt::Full);
                    (verdict, records, route) = (full_verdict, full_records, Some(full_route));
                    if self.decls.ide {
                        adopted = Some(full);
                    }
                }
            }
            // 束縛の関係の鎖が長いと、不要な前提の展開だけで手数を使い切る。
            // 型と値の項の義務はそのまま、文脈の篩の事実を除いても Proved に
            // なるときだけ採る。元の前提を減らす検査なので Lean の含意を保つ。
            if entries_len > NARROW_CONTEXT_THRESHOLD
                && matches!(&verdict, RefineVerdict::NotProved { outcome, .. } if matches!(outcome.decision, crate::proof::outcome::Decision::Unknown(_)))
            {
                let context = narrowed
                    .ctx
                    .iter()
                    .filter_map(|entry| match entry {
                        OutCtxEntry::Binding { binding, ty } => Some(OutCtxEntry::Binding {
                            binding: *binding,
                            ty: ty.erase_refinements(),
                        }),
                        OutCtxEntry::Arg { call, index, ty } => Some(OutCtxEntry::Arg {
                            call: *call,
                            index: *index,
                            ty: ty.erase_refinements(),
                        }),
                        OutCtxEntry::Fact { .. } => None,
                    })
                    .collect();
                let reduced = RefineOutcome {
                    ctx: context,
                    ..full_outcome.clone()
                };
                if let (accepted @ RefineVerdict::Accepted { .. }, reduced_records, reduced_route) =
                    check_attempt(&reduced, ConditionAttempt::Reduced)
                {
                    verdict = accepted;
                    records = reduced_records;
                    route = Some(reduced_route);
                    if self.decls.ide {
                        adopted = Some(reduced);
                    }
                }
            }
            // 記録する文脈は、腕の除外の鎖が短いときは全節のままにする。
            // 長いときは判定に使った閉包の節だけを記録する。全節を義務ごとに写すと、
            // 腕の数の二乗で確保される。判定はこの記録を
            // 使わず、絞った前提で受理できないときは上の全節で試し直している。
            let narrowed_record = full_outcome.ctx.len() > RECORDED_CONTEXT_LIMIT;
            let outcome = if !narrowed_record {
                full_outcome
            } else {
                RefineOutcome {
                    ctx: narrowed.ctx.clone(),
                    ..full_outcome
                }
            };
            let Some(index) = start
                .checked_add(outcomes.len())
                .and_then(|index| u32::try_from(index).ok())
            else {
                self.diagnostics.push(internal_diagnostic(
                    "check",
                    "refine obligation count does not fit the result index",
                    None,
                    FaultThread::Stage,
                ));
                return;
            };
            let work = match recorder.finish(index) {
                Ok(work) => Some(work),
                Err(WorkFailure::Rejected(_))
                    if matches!(&verdict, RefineVerdict::NotProved { outcome, .. }
                        if matches!(outcome.decision, crate::proof::outcome::Decision::Rejected(_))) =>
                {
                    // 選んだ葉の拒否は、下で従来どおり内部診断にする。
                    None
                }
                Err(failure) => {
                    let message = match failure {
                        WorkFailure::Overflow => "refine obligation work exceeds u64".to_owned(),
                        WorkFailure::Rejected(reason) => {
                            format!(
                                "refine obligation proof rejected on a discarded query: {reason:?}"
                            )
                        }
                    };
                    self.diagnostics.push(internal_diagnostic(
                        "check",
                        &message,
                        None,
                        FaultThread::Stage,
                    ));
                    None
                }
            };
            if let Some(work) = &work
                && let Some(mode) = self.inference_check.as_deref_mut()
            {
                mode.remaining.value = mode.remaining.value.saturating_sub(work.total_used);
            }
            let mut recovering_query = false;
            match &verdict {
                RefineVerdict::Accepted { .. } => {}
                // 分解の不一致は既存の型の誤りの符号にする。同じ位置に型の流れの
                // 検査が既に誤りを出していれば重ねない（設計書 02-05「Error reporting and continuing checking」）。
                RefineVerdict::Mismatch(mismatch) => {
                    let span = outcome.reason.span;
                    // 分解の不一致は、行き先の型が誤りから回復した形を比べていることがある。
                    // その本体に既に型の誤り（E04 の符号。02-10 の表）があれば、その報告を
                    // 主とし、同じ原因の二つ目の型の誤りを重ねない（同じ位置に限らない。
                    // 設計書 02-05「Error reporting and continuing checking」）。エフェクトの誤りだけでは型は回復しないので、
                    // 型の誤りに限る。
                    let already_reported = self.diagnostics.iter().any(|diagnostic| {
                        diagnostic.is_error()
                            && diagnostic
                                .code
                                .is_some_and(|code| code.info().id.starts_with("E04"))
                    });
                    if !already_reported {
                        let type_params = self.type_param_names();
                        let (expected, found) = {
                            let range_params = self.range_param_names();
                            let clause_ranges = self.clause_range_names();
                            let names = TyNames {
                                bindings: &self.decls.resolved.bindings,
                                adts: &self.decls.out.adts,
                                effects: &self.decls.out.effects,
                                type_params: &type_params,
                                effect_params: &self.scheme.effect_params,
                                range_params: &range_params,
                                clause_ranges: &clause_ranges,
                            };
                            let found = self
                                .slot_bases
                                .get(&obligation_index)
                                .unwrap_or(&outcome.from);
                            (outcome.to.show(&names), found.show(&names))
                        };
                        let code = match mismatch {
                            super::refine_check::Mismatch::Names => crate::diag::DiagCode::E0454,
                            super::refine_check::Mismatch::Shape
                            | super::refine_check::Mismatch::Invariant
                            | super::refine_check::Mismatch::Effect => crate::diag::DiagCode::E0401,
                        };
                        let mut diagnostic = crate::diag::DiagBuilder::new(code)
                            .arg("expected", &expected)
                            .arg("found", &found)
                            .arg("ty", &found)
                            .arg("op", "flow")
                            .primary(span)
                            .build();
                        // 不変の位置の不一致で表示が同じときは、表示できない層の違いである
                        // （隠れた局所を読む層など）。同じ行き先の注記を足す
                        // （設計書 02-10「Diagnostic codes」）。
                        if matches!(mismatch, super::refine_check::Mismatch::Invariant)
                            && expected == found
                        {
                            diagnostic.notes.insert(
                                0,
                                super::solve::layers::text::HIDDEN_LAYER_CONFLICT.to_owned(),
                            );
                        }
                        // 断った位置と比べた向きを、篩の判定の拒否と同じ語で示す
                        // （設計書 02-05「Diagnostic codes for refinement checking」）。
                        if let Some((path, point)) = super::refine_check::mismatch_point(
                            &outcome,
                            &self.decls.out.data_variances,
                        ) {
                            let site = self.refine_site(&outcome.reason);
                            let notes = self.with_refine_names(|names| {
                                super::text::mismatch_notes(&site, &path, &point, names)
                            });
                            diagnostic.notes.extend(notes);
                        }
                        self.diagnostics.push(diagnostic);
                    }
                }
                RefineVerdict::QueryFailed(error) => {
                    // 誤りの回復の途中（関数型の引数の名前の誤りでラムダの引数の型が
                    // Unit に決まった形など）は、義務の文脈の sort が利用者の型の誤りに
                    // 引きずられる。既に利用者の型の誤りがある本体では、問い合わせの
                    // sort の不一致を処理系の不具合として重ねない（設計書 02-05「Error reporting and continuing checking」。
                    // 誤りの無い本体では従来どおり不具合として返す）。
                    let recovering = matches!(error, crate::proof::query::QueryError::IllSorted(_))
                        && self.diagnostics.iter().any(|diagnostic| {
                            diagnostic.is_error()
                                && diagnostic.kind != crate::diag::ReportKind::Internal
                        });
                    if recovering {
                        if !work.as_ref().is_some_and(|work| work.queries > 0) {
                            continue;
                        }
                        // 診断を出さない回復中の義務は、コードの探索の検査の表にも載せない
                        recovering_query = true;
                        // 回復中の義務を採った葉には含めない。失敗より前に実行した
                        // 問い合わせがあれば、その手数を元の義務と対応付けて残す。
                        records.clear();
                    } else {
                        self.diagnostics.push(internal_diagnostic(
                            "check",
                            &format!("refine obligation query failed: {error:?}"),
                            None,
                            FaultThread::Stage,
                        ));
                    }
                }
                RefineVerdict::NotProved { outcome: proof, .. } => match &proof.decision {
                    // 反例の実現まで届いた拒否と候補不足は、篩を満たさない値の拒否である。
                    crate::proof::outcome::Decision::Refuted(_)
                    | crate::proof::outcome::Decision::Unproved(_) => {
                        let site_index = match &verdict {
                            RefineVerdict::NotProved { site, .. } => *site,
                            RefineVerdict::Accepted { .. }
                            | RefineVerdict::Mismatch(_)
                            | RefineVerdict::QueryFailed(_) => u32::MAX,
                        };
                        let diagnostic = if super::pattern_validity::leaf_is_pattern_goal(
                            &outcome,
                            site_index,
                            &self.decls.out.data_variances,
                        ) {
                            let expression = super::pattern_validity::find_value_expr(
                                self.decls.asts,
                                outcome.reason.span,
                                outcome.reason.node,
                            );
                            super::pattern_validity::ordinary_pattern_diagnostic(
                                self.decls,
                                expression,
                                outcome.reason.span,
                            )
                        } else {
                            self.refuted_diagnostic(&outcome, site_index, proof)
                        };
                        self.diagnostics.push(diagnostic);
                    }
                    // steps の超過（E0475）と係数の表現外（E0481）は、証明の手続きを
                    // 打ち切った拒否である。上限を上げて変わりうるかで符号を分ける
                    // （設計書 02-05「Diagnostic codes for refinement checking」）。
                    crate::proof::outcome::Decision::Unknown(reason) => {
                        let site_index = match &verdict {
                            RefineVerdict::NotProved { site, .. } => *site,
                            RefineVerdict::Accepted { .. }
                            | RefineVerdict::Mismatch(_)
                            | RefineVerdict::QueryFailed(_) => u32::MAX,
                        };
                        let invalid_pattern = if super::pattern_validity::leaf_is_pattern_goal(
                            &outcome,
                            site_index,
                            &self.decls.out.data_variances,
                        ) {
                            let expression = super::pattern_validity::find_value_expr(
                                self.decls.asts,
                                outcome.reason.span,
                                outcome.reason.node,
                            );
                            super::pattern_validity::invalid_constant_pattern_diagnostic(
                                self.decls, expression,
                            )
                        } else {
                            None
                        };
                        if let Some(diagnostic) = invalid_pattern {
                            self.diagnostics.push(diagnostic);
                        } else {
                            // 問い合わせの位置でなく、上限を選んだ本体の宣言に属性を書けるかで
                            // 案内を分ける（設計書 02-05「Decision limits and steps accounting」）。
                            let attribute_allowed = self
                                .refine_owner()
                                .and_then(|def| self.decls.resolved.bindings.get(def))
                                .is_some_and(|binding| {
                                    matches!(
                                        binding.kind,
                                        crate::resolve::BindingKind::Fn
                                            | crate::resolve::BindingKind::ImplFn { .. }
                                    )
                                });
                            self.diagnostics.push(
                                super::text::proof_cut_off(
                                    outcome.reason.span,
                                    *reason,
                                    &proof.report(),
                                    attribute_allowed,
                                )
                                .build(),
                            );
                        }
                    }
                    // `Rejected` は検査器が証明書を断ったか内部の不具合で止まった結果で、
                    // `Proved` は `leaf_verdict` が `Accepted` にするので、ここへ来ない。
                    crate::proof::outcome::Decision::Rejected(_)
                    | crate::proof::outcome::Decision::Proved { .. } => {
                        self.diagnostics.push(internal_diagnostic(
                            "check",
                            "refine obligation proof result is not a usable rejection",
                            None,
                            FaultThread::Stage,
                        ));
                    }
                },
            }
            // コードの探索の検査だけ: 義務ごとの位置の文・求める条件・事実・反例を、記録した義務から控える。
            // 推論の候補を試す回の判定は捨てるので控えない。長い文脈で絞った文脈でない試しの受理を採ったときは、
            // その試しの文脈から事実を引き直す（判定に使った事実を示す）
            if self.decls.ide && self.inference_check.is_none() && !recovering_query {
                let shown_from = match (&verdict, &adopted) {
                    (RefineVerdict::Accepted { .. }, Some(adopted)) if narrowed_record => adopted,
                    _ => &outcome,
                };
                if let Some(shown) = self.ide_obligation(shown_from, &verdict, route, records.len())
                {
                    ide_obligations.push(shown);
                }
            }
            outcomes.push(outcome);
            results.push(RefineResult {
                obligation: index,
                verdict,
            });
            leaves.extend(records.into_iter().map(|record| LeafRecord {
                obligation: index,
                ..record
            }));
            condition_work.extend(work);
            if self
                .inference_check
                .as_deref()
                .is_some_and(|mode| mode.exhausted)
            {
                break;
            }
        }
        // 義務の無いブロックの出口も、負・両方の位置で文脈に無い局所を読む型なら断る。
        if self.inference_check.is_none() {
            self.check_block_exits(closings);
        }
        self.decls.out.refine_obligations.extend(outcomes);
        self.decls.out.refine_results.extend(results);
        self.decls.out.refine_leaves.extend(leaves);
        self.decls.out.condition_work.extend(condition_work);
        self.decls.out.ide_obligations.extend(ide_obligations);
    }

    /// 呼び出しと宣言の直接読者へ、範囲を先に具体化した署名を渡す。
    pub fn signature_at_top(&mut self, binding: BindingId) -> Option<Scheme> {
        if self.decls.invalid.contains(&binding) {
            return None;
        }
        let scheme = self.decls.out.decl_types.get(binding)?.clone();
        let Some(ranges) = self
            .decls
            .out
            .range_signatures
            .get(binding)
            .filter(|ranges| ranges.range_count() != 0)
        else {
            return Some(scheme);
        };
        let operation = self
            .decls
            .resolved
            .bindings
            .get(binding)
            .is_some_and(|b| matches!(b.kind, crate::resolve::BindingKind::Op { .. }));
        let instantiated = ranges.instantiate_top(&scheme, operation);
        if instantiated.is_none() {
            self.diagnostic(internal_diagnostic(
                "check",
                "standard signature scope instantiation did not produce closed indices",
                None,
                FaultThread::Stage,
            ));
        }
        instantiated
    }

    pub fn instantiate(
        &mut self,
        node: NodeId,
        span: Span,
        binding: BindingId,
    ) -> (ITy, Vec<ITy>, ITy) {
        // 宣言の範囲を先に具体化し、型／行の代入に未具体化の範囲変数を渡さない。
        // 呼び出しの最終の列は対象の型の候補と合わせて制約の解決時に確定する
        // （設計書 02-05「Representation of types and effects」）。
        let Some(s) = self.signature_at_call(node, span, binding) else {
            return (ITy::Error, vec![], ITy::Error);
        };
        let fixed_args: Vec<Option<crate::types::Ty>> = s
            .type_params
            .iter()
            .enumerate()
            .map(|(index, p)| match p.kind {
                ParamKind::Value => u32::try_from(index).ok().and_then(|index| {
                    self.decls
                        .fixed_inference
                        .get(&super::inference::InferenceKey::TypeArg { node, index })
                        .cloned()
                }),
                ParamKind::Ctor { .. } => None,
            })
            .collect();
        let args: Vec<_> = s
            .type_params
            .iter()
            .zip(fixed_args)
            .map(|(p, fixed)| match (p.kind, fixed) {
                (ParamKind::Value, Some(ty)) => IArg::Ty(lift(&ty)),
                (ParamKind::Value, None) => IArg::Ty(self.fresh_ty()),
                (ParamKind::Ctor { .. }, _) => IArg::Head(self.fresh_head()),
            })
            .collect();
        let effs: Vec<_> = s
            .effect_params
            .iter()
            .map(|_| self.fresh_effect())
            .collect();
        for row in &s.no_fail {
            if let Some(eff) = usize::try_from(row.0).ok().and_then(|i| effs.get(i)) {
                self.solver.require_no_fail(eff.clone(), span);
            }
        }
        self.type_args.insert(node, (args.clone(), effs.clone()));
        if self.candidate_probe {
            let context = self.value_context;
            self.inference_probe_mut()
                .type_arg_contexts
                .insert(node, context);
        }
        for (p, a) in s.type_params.iter().zip(&args) {
            if let (Some(bound), IArg::Ty(t)) = (p.builtin, a) {
                let definition = self.decls.resolved.bindings.get(binding);
                let builtin = definition
                    .is_some_and(|b| matches!(b.kind, crate::resolve::BindingKind::BuiltinFn(_)));
                let name = definition.map_or_else(String::new, |b| {
                    if builtin {
                        self.decls.modules.get(b.module).map_or_else(
                            || b.name.clone(),
                            |m| {
                                format!("{}.{}", m.name.0.last().map_or("", String::as_str), b.name)
                            },
                        )
                    } else {
                        b.name.clone()
                    }
                });
                let reason = reason(
                    span,
                    if builtin {
                        ReasonKind::BuiltinParam { name }
                    } else {
                        ReasonKind::ParamBound { name }
                    },
                );
                self.add(match bound {
                    BuiltinConstraint::Equality => Constraint::Equality {
                        ty: t.clone(),
                        reason,
                    },
                    BuiltinConstraint::Key => Constraint::Key {
                        ty: t.clone(),
                        reason,
                    },
                    BuiltinConstraint::Ordered => Constraint::OneOf {
                        ty: t.clone(),
                        set: TySet::ORD,
                        reason,
                    },
                });
            }
        }
        if !s.class_constraints.is_empty() {
            super::traits::instantiate(self, node, span, &s, &args, &effs);
        }
        let params = s
            .params
            .iter()
            .map(|t| substitute(t, &args, &effs))
            .collect::<Vec<_>>();
        let ret = substitute(&s.ret, &args, &effs);
        let effect = substitute_effect(&s.effects, &args, &effs);
        let (params, ret, effect) = self.scope_shape(node, span, binding, params, ret, effect);
        (
            ITy::Fn(Box::new(IFnTy {
                contract: IContract::Known(s.param_names.clone()),
                params: params.clone(),
                ret: ret.clone(),
                effect,
            })),
            params,
            ret,
        )
    }
}
/// 値の型の芯（篩を除いた外側の形）が決まっているか。型引数だけが未確定の
/// 引数のスロットを、既定の型（`Unit`）で文脈に置けるかを見る。
fn defaultable_slot_core(solver: &Solver, ty: &ITy) -> bool {
    let mut core = solver.zonk(ty);
    while let ITy::Refined(refined) = core {
        core = refined.base.clone();
    }
    matches!(
        core,
        ITy::Con(..) | ITy::Fn(..) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Refined(_)
    )
}

/// リストの要素の義務の文脈の付け替え。`restore_list_element_contexts` が元の文脈へ
/// 戻すかを決めるために、付け替える前の文脈を持つ。
struct ListElementMove {
    /// 付け替えた義務の番号（`refine_obligations` の添字）。
    obligation: usize,
    /// 要素の位置の文脈。
    original: ValueCtxId,
    /// 付け替えた先の呼び出しの引数の文脈。
    moved: ValueCtxId,
}

/// 出力に写す義務の文脈の節の上限。これを超える鎖は、判定に使った閉包だけを
/// 記録する（出力を腕の数に対して二乗で積まないための上限）。
const RECORDED_CONTEXT_LIMIT: usize = 16;
/// `Body::always_kept_links` の、常に残す節が根まで無い印と、表を使えない印。
const NO_CONTEXT_LINK: u32 = u32::MAX;
/// 未確定の型を持つ節。型を既定化せず、値の由来を診断へ渡す。
#[derive(Clone, Copy)]
enum UnresolvedContextType {
    Binding(BindingId),
    Argument(NodeId),
}
/// `Body::always_kept_resolved` が覚える、常に残す節ごとの結果。
#[derive(Clone, Copy)]
enum KeptEntryState {
    /// まだ調べていない。
    Unknown,
    /// 型が確定し、局所を参照しない。
    Plain,
    /// 局所を参照する（従来の経路で文脈を作る）。
    Local,
    /// 型が未確定な節。利用者向けの診断の位置を特定する。
    Unresolved(UnresolvedContextType),
}
const UNKNOWN_CONTEXT_LINK: u32 = u32::MAX - 1;

/// 判定の前提を絞る文脈の節の下限。これ以下の文脈は全節で判定する。
/// 絞る目的は、関係の無い事実が多いときの証明の手数の節約なので、短い文脈では
/// 狭い文脈を作り直す確保を払わない。
const NARROW_CONTEXT_THRESHOLD: usize = 16;

/// 義務の文脈を、渡された解く段の状態で絞る（`Body::obligation_context` の実体）。
///
/// 合流の含意は `Body::solver` を解く段の外へ出した後に問い合わせるので、
/// 生きた `Solver` を引数で受け取る。絞り方は義務の判定と同じである。
pub(super) fn obligation_context_with(
    chain: &[&ValueCtxEntry],
    solver: &Solver,
    resolved: &crate::resolve::ResolveOutput,
    from: &Ty,
    to: &Ty,
    value: Option<&Term>,
) -> Option<Vec<ValueCtxEntry>> {
    obligation_context_refs(
        chain,
        solver,
        resolved,
        from,
        to,
        value,
        ObligationContextKeep {
            narrow: false,
            bound_slots: SlotKeep {
                slots: &HashSet::new(),
                own: None,
                owner: None,
            },
        },
    )
    .ok()
}

/// 義務の文脈を絞るかと、読まなくても残す束縛の引数の関係の印をまとめたもの。
struct ObligationContextKeep<'a> {
    narrow: bool,
    bound_slots: SlotKeep<'a>,
}

/// 引用されない呼び出しの節を除くときの、残すスロットと除く節の集合。
struct ObligationContextFilter<'a> {
    keep: SlotKeep<'a>,
    excluded: Option<&'a HashSet<usize>>,
}

/// 読まなくても残すスロットの集合と、その例外（設計書 02-05「Value terms and
/// binding relations」）。残すのは、束縛の関係を作れた呼び出しについて、
///
/// - 義務の主語であるスロット自身の `Arg` の節は残さない（関係が二度入らない）。
/// - 義務の文脈がその呼び出しの全引数の文脈そのものであるときだけ残す
///   （持ち主の条件。ラムダの本体や後の引数の中の入れ子の呼び出しの照会へ、
///   外側の呼び出しの引数を持ち込まない。Lean は評価する引数を元の `Γ` の
///   下で推論する）。
#[derive(Clone, Copy)]
pub(super) struct SlotKeep<'a> {
    pub(super) slots: &'a HashSet<(NodeId, u32)>,
    /// この義務の主語であるスロット（残さない）。
    pub(super) own: Option<(NodeId, u32)>,
    /// `None` なら呼び出しを問わない。`Some(owner)` なら、その呼び出しの
    /// 引数だけを残す（`owner` が `None` のときは残さない）。
    pub(super) owner: Option<Option<NodeId>>,
}

impl SlotKeep<'_> {
    fn keeps(&self, slot: (NodeId, u32)) -> bool {
        self.own != Some(slot)
            && self.owner.is_none_or(|owner| owner == Some(slot.0))
            && self.slots.contains(&slot)
    }
}

/// 節への参照の列に対して `obligation_context_with` と同じ絞り方をする。
/// `Body::obligation_context` は節を写さずに参照を集める。
///
/// `narrow` が真のときは、義務の型と値の項が参照する局所とスロットから辿る
/// 閉包に含まれる `Binding`・`Arg` だけを残す（束縛した引数の関係の `Arg` は
/// 読まなくても閉包に含める）。`Fact` は自由な局所又はスロットを
/// 閉包と共有するときだけ残す。事実の変数を閉包へは足さない。事実を足すと、
/// 一つの事実（欄の関係）が対象のスロットを閉包へ入れ、そのスロットを読む
/// 前の腕の除外が全て入って、腕の数に対して二乗で積まれる。
fn obligation_context_refs(
    chain: &[&ValueCtxEntry],
    solver: &Solver,
    resolved: &crate::resolve::ResolveOutput,
    from: &Ty,
    to: &Ty,
    value: Option<&Term>,
    keep: ObligationContextKeep<'_>,
) -> Result<Vec<ValueCtxEntry>, UnresolvedContextType> {
    let narrow = keep.narrow;
    let bound_slots = keep.bound_slots;
    let mut bindings = Vec::new();
    // スロットの閉包は `narrow` のときだけ使う。全節を記録するときは作らない。
    let mut slots = Vec::new();
    let from = lift(from);
    let to = lift(to);
    collect_ty_locals(&from, &mut bindings);
    collect_ty_locals(&to, &mut bindings);
    if let Some(value) = value {
        collect_term_locals(value, &mut bindings);
    }
    if narrow {
        collect_ty_slots(&from, &mut slots);
        collect_ty_slots(&to, &mut slots);
        if let Some(value) = value {
            collect_term_slots(value, &mut slots);
        }
    }
    let mut kept = vec![false; chain.len()];
    loop {
        let mut changed = false;
        for (index, &entry) in chain.iter().enumerate() {
            if kept.get(index).copied().unwrap_or(false) {
                continue;
            }
            // 引数のスロットと事実は、呼び出し・リスト・record の内側だけに積まれ、
            // 外の文に残らない（設計書 02-05「Value terms and binding relations」）。関数の長さで増えるのは
            // `bind`・`shadow` の局所と、枝・腕の事実なので、そのうち参照されない
            // ものを絞る。絞らない場合は従来どおり、引数・パターン・節の束縛と
            // 全ての事実を残す（記録する文脈）。
            let needed = if narrow {
                match entry {
                    ValueCtxEntry::Binding { binding, .. } => bindings.contains(binding),
                    ValueCtxEntry::Arg {
                        call, index: slot, ..
                    } => slots.contains(&(*call, *slot)) || bound_slots.keeps((*call, *slot)),
                    ValueCtxEntry::Fact { pred, .. } => {
                        // 閉包が空なら、事実の変数を閉包へ足さない規則の下で
                        // どの事実も共有しない。述語を走査しない。
                        if bindings.is_empty() && slots.is_empty() {
                            false
                        } else {
                            let mut locals = Vec::new();
                            pred_free_locals(pred, &mut locals);
                            let mut fact_slots = Vec::new();
                            collect_pred_slots(pred, &mut fact_slots);
                            locals.iter().any(|binding| bindings.contains(binding))
                                || fact_slots.iter().any(|slot| slots.contains(slot))
                        }
                    }
                }
            } else {
                match entry {
                    ValueCtxEntry::Binding { binding, .. } => {
                        bindings.contains(binding)
                            || !matches!(
                                resolved.bindings.get(*binding).map(|info| info.kind),
                                Some(crate::resolve::BindingKind::Local(
                                    crate::resolve::LocalKind::BindVar
                                ))
                            )
                    }
                    ValueCtxEntry::Arg { .. } | ValueCtxEntry::Fact { .. } => true,
                }
            };
            if !needed {
                continue;
            }
            match entry {
                ValueCtxEntry::Binding { binding, ty } => {
                    if solver.unresolved_type(ty) {
                        return Err(UnresolvedContextType::Binding(*binding));
                    }
                    let resolved = lift(&solver.finalize(ty, resolved));
                    collect_ty_locals(&resolved, &mut bindings);
                    if narrow {
                        collect_ty_slots(&resolved, &mut slots);
                    }
                }
                ValueCtxEntry::Arg { call, ty, .. } => {
                    // 引数のスロットの型引数だけが未確定のときは、影響の無い型引数を
                    // 既定の型にして文脈を作る（設計書 02-05「Joining types with refinements」）。閉じた結果型の
                    // 事実で判定でき、参照されないスロットは判定の前に落ちる。
                    if solver.unresolved_type(ty) && !defaultable_slot_core(solver, ty) {
                        return Err(UnresolvedContextType::Argument(*call));
                    }
                    let resolved = lift(&solver.finalize(ty, resolved));
                    collect_ty_locals(&resolved, &mut bindings);
                    if narrow {
                        collect_ty_slots(&resolved, &mut slots);
                    }
                }
                ValueCtxEntry::Fact { pred, .. } => {
                    // 事実の変数は閉包へ足さない（上の説明）。
                    if !narrow && pred_mentions_local(pred) {
                        let mut terms = Vec::new();
                        collect_pred_terms(pred, &mut terms);
                        for term in terms {
                            collect_term_locals(term, &mut bindings);
                        }
                    }
                }
            }
            if let Some(slot) = kept.get_mut(index) {
                *slot = true;
            }
            changed = true;
        }
        if !changed {
            break;
        }
    }
    let mut entries = Vec::new();
    for (index, &entry) in chain.iter().enumerate() {
        if kept.get(index).copied().unwrap_or(false) {
            entries.push(entry.clone());
        }
    }
    Ok(entries)
}

/// 述語が参照する局所を集める。重複は除く。
pub(super) fn pred_free_locals(pred: &Pred, out: &mut Vec<BindingId>) {
    let mut terms = Vec::new();
    collect_pred_terms(pred, &mut terms);
    for term in terms {
        collect_term_locals(term, out);
    }
}

/// 値の文脈の節を、渡された解く段の状態で出力の文脈の節にする。
///
/// 型が未確定・誤りなら `None` を返す。合流の含意は、確定した型で文脈を写せない
/// ときにその方向を失敗として扱う（設計書 02-05「Joining types with refinements」）。
pub(super) fn out_context_entries(
    entries: Vec<ValueCtxEntry>,
    solver: &Solver,
    resolved: &crate::resolve::ResolveOutput,
) -> Option<Vec<OutCtxEntry>> {
    let mut context = Vec::with_capacity(entries.len());
    for entry in entries {
        match entry {
            ValueCtxEntry::Binding { binding, ty } => {
                if solver.unresolved_type(&ty) || solver.contains_error(&ty) {
                    return None;
                }
                context.push(OutCtxEntry::Binding {
                    binding,
                    ty: solver.finalize(&ty, resolved),
                });
            }
            ValueCtxEntry::Arg { call, index, ty } => {
                if solver.unresolved_type(&ty) || solver.contains_error(&ty) {
                    return None;
                }
                context.push(OutCtxEntry::Arg {
                    call,
                    index,
                    ty: solver.finalize(&ty, resolved),
                });
            }
            ValueCtxEntry::Fact { pred, append } => {
                context.push(OutCtxEntry::Fact { pred, append })
            }
        }
    }
    Some(context)
}

pub(super) fn reason(span: Span, kind: ReasonKind) -> Reason {
    Reason {
        span,
        kind,
        related: None,
        priority: Priority::Normal,
        int_literal: None,
        call_value_help: false,
        node: None,
    }
}
pub(super) fn fixed(effects: EffectSet) -> IEffect {
    let failures = effects.failures.iter().map(lift).collect();
    let mut effects = effects;
    effects.failures.clear();
    IEffect {
        failures,
        fixed: effects,
        var: None,
    }
}
pub(super) fn lift(t: &Ty) -> ITy {
    substitute(t, &[], &[])
}

/// 型の中の推論の位置の候補の項のうち、述語が一致するものを除く。
/// 構造の不一致（`RefineVerdict::Mismatch`）の型の位置の候補の項を除く。
/// 不一致の位置が型の位置として引ければ、その容器の型の中の候補だけを除く。
fn remove_mismatch_candidates(
    outcome: &RefineOutcome,
    variances: &crate::base::BindingMap<Vec<Variance>>,
    state: &mut super::inference::InferenceLoop,
) -> bool {
    let Some((_, point)) = super::refine_check::mismatch_point(outcome, variances) else {
        return false;
    };
    let containers: Vec<Ty> = match &point {
        super::refine_check::MismatchPoint::Invariant { container, .. }
        | super::refine_check::MismatchPoint::RangeIndex { container } => vec![container.clone()],
        super::refine_check::MismatchPoint::Failure { failure } => vec![failure.clone()],
        super::refine_check::MismatchPoint::Shape
        | super::refine_check::MismatchPoint::Names
        | super::refine_check::MismatchPoint::Effects { .. } => Vec::new(),
    };
    let mut matched = false;
    for container in &containers {
        matched |= remove_terms_in_ty(container, state);
    }
    if let super::refine_check::MismatchPoint::Invariant { source, .. } = &point
        && !matched
    {
        matched |= remove_terms_in_ty(source, state);
    }
    matched
}

fn remove_terms_in_ty(ty: &Ty, state: &mut super::inference::InferenceLoop) -> bool {
    let mut matched = false;
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            Ty::Refined(refined) => {
                if let Some(position) = state.position_index_by_binder(&refined.binder().0) {
                    let mut leaves = Vec::new();
                    crate::types::refine::extend_conjuncts(&mut leaves, refined.pred());
                    let start_active = state
                        .round_start_active
                        .get(position)
                        .cloned()
                        .unwrap_or_default();
                    let mut node_hit = false;
                    if let Some(entry) = state.positions.get_mut(position) {
                        for leaf in leaves {
                            for (index, term) in entry.terms.iter_mut().enumerate() {
                                if term.predicate == leaf
                                    && start_active.get(index).copied().unwrap_or(false)
                                {
                                    term.active = false;
                                    node_hit = true;
                                }
                            }
                        }
                    }
                    if node_hit {
                        matched = true;
                    }
                }
                pending.push(refined.base());
            }
            Ty::Con(_, args, _) | Ty::App(_, args) => pending.extend(args),
            Ty::Fn(function) => {
                pending.extend(&function.params);
                pending.push(&function.ret);
                pending.extend(&function.effects.failures);
            }
            Ty::Param(_) | Ty::Rigid { .. } => {}
        }
    }
    matched
}

/// 二つの型の最上位の篩の述語が同じか。束縛名は候補の型の欄にあり、比べない。
fn same_refinement_predicate(a: &ITy, b: &ITy) -> bool {
    if let (ITy::Refined(a), ITy::Refined(b)) = (a, b) {
        a.pred == b.pred
    } else {
        false
    }
}

/// 宣言の型の中の型引数の番号を構造で集める。
fn collect_ty_type_params(ty: &Ty, out: &mut BTreeSet<u32>) {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            Ty::Param(index) => {
                out.insert(*index);
            }
            Ty::Con(_, args, _) => pending.extend(args),
            Ty::Fn(function) => {
                pending.extend(&function.params);
                pending.push(&function.ret);
                pending.extend(&function.effects.failures);
            }
            Ty::App(_, args) => pending.extend(args),
            Ty::Refined(refined) => pending.push(refined.base()),
            Ty::Rigid { .. } => {}
        }
    }
}

/// 推論の中の型の中の型引数の番号を構造で集める。
fn collect_ity_type_params(ty: &ITy, out: &mut BTreeSet<u32>) {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            ITy::Param(index) => {
                out.insert(*index);
            }
            ITy::Con(_, args, _) => pending.extend(args),
            ITy::App(_, args) => pending.extend(args),
            ITy::Fn(function) => {
                pending.extend(&function.params);
                pending.push(&function.ret);
                pending.extend(&function.effect.failures);
            }
            ITy::Refined(refined) => pending.push(&refined.base),
            ITy::Var(_) | ITy::Rigid { .. } | ITy::Error => {}
        }
    }
}

fn collect_join_candidate_ty(ty: &ITy, out: &mut Vec<ITy>) {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            ITy::Refined(refined) => {
                if !refined.base.has_refinement() && !out.iter().any(|candidate| candidate == ty) {
                    out.push(ty.clone());
                }
                pending.push(&refined.base);
            }
            ITy::Con(_, args, _) | ITy::App(_, args) => {
                pending.extend(args);
            }
            ITy::Fn(function) => {
                pending.extend(&function.params);
                pending.push(&function.ret);
                pending.extend(&function.effect.failures);
            }
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
        }
    }
}

/// 項が参照する局所を集める。重複は除く。
fn collect_term_locals(term: &Term, out: &mut Vec<BindingId>) {
    let mut pending = vec![term];
    while let Some(term) = pending.pop() {
        match term {
            Term::Var(TermVar::Local(binding)) => {
                if !out.contains(binding) {
                    out.push(*binding);
                }
            }
            Term::Var(TermVar::Bound(_) | TermVar::ArgSlot { .. })
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
            Term::ListValue(items)
            | Term::SetValue(items)
            | Term::App {
                arguments: items, ..
            } => {
                pending.extend(items.iter().flatten());
            }
            Term::MapValue { keys, values } => {
                pending.extend(keys.iter().flatten());
                pending.extend(values.iter().flatten());
            }
            Term::DataValue { fields, .. } => {
                pending.extend(fields.iter().flatten());
            }
            Term::Field(_, inner)
            | Term::Measure(_, inner)
            | Term::Neg(inner)
            | Term::Scale(_, inner) => {
                pending.push(inner);
            }
            Term::Add(left, right) => {
                pending.push(left);
                pending.push(right);
            }
        }
    }
}

/// 期待型の位置か（Lean の `coerceExpr` が `exprAs` を使う位置）。
///
/// 束縛の注釈・`return`・`resume`・定数の本体は、式の値を期待型の下で検査する。
/// 呼び出しの引数・リストの要素・record の欄・演算子の被演算子・分岐の合流は、
/// 値を新しい変数へ束縛する位置であり、式の型は閉じた型にする（設計書 02-05「Determining refinement layers」）。
pub(super) fn direct_refinement_position(kind: &ReasonKind) -> bool {
    matches!(
        kind,
        ReasonKind::BindAnnotation
            | ReasonKind::Return
            | ReasonKind::Resume
            | ReasonKind::ConstValue
            | ReasonKind::FnBody
            | ReasonKind::LambdaReturn
    )
}

/// 具体化した型が、その呼び出しのスロットを参照するか。
fn ty_uses_slot(ty: &Ty, call: NodeId) -> bool {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            Ty::Refined(refined) => {
                let mut terms = Vec::new();
                collect_pred_terms(refined.pred(), &mut terms);
                for term in terms {
                    let mut calls = Vec::new();
                    collect_arg_slot_calls_term(term, &mut calls);
                    if calls.contains(&call) {
                        return true;
                    }
                }
                pending.push(refined.base());
            }
            Ty::Con(_, args, _) | Ty::App(_, args) => pending.extend(args),
            Ty::Fn(function) => {
                pending.extend(&function.params);
                pending.push(&function.ret);
                pending.extend(&function.effects.failures);
            }
            Ty::Param(_) | Ty::Rigid { .. } => {}
        }
    }
    false
}

/// 呼び出しの結果型の部分（関数の結果・引数、構成子の型引数、篩の基）を、
/// 閉じた型の同じ位置の部分に対応づける。
///
/// 結果型から射影した型（`k(x)` の結果、`match` で取り出したリストの要素）は、
/// 呼び出しの結果型そのものではないので、`close_type_in` の等号では閉じられない。
/// 対応する部分を別の閉じ方として登録し、射影した型も閉じられるようにする。
fn collect_part_closings(
    open: &Ty,
    closed: &ITy,
    node: NodeId,
    context: ValueCtxId,
    span: Option<Span>,
    top: bool,
    out: &mut Vec<Closing>,
) {
    if lift(open) == *closed {
        return;
    }
    if !top {
        out.push(Closing {
            node,
            open: open.clone(),
            closed: closed.clone(),
            context,
            span,
            part: true,
        });
    }
    match open {
        Ty::Refined(refined) => {
            let base = if let ITy::Refined(other) = closed {
                other.base.clone()
            } else {
                closed.clone()
            };
            collect_part_closings(refined.base(), &base, node, context, span, false, out);
        }
        Ty::Con(head, args, _) => {
            if let ITy::Con(other, closed_args, _) = closed
                && head == other
                && args.len() == closed_args.len()
            {
                for (open_arg, closed_arg) in args.iter().zip(closed_args) {
                    collect_part_closings(open_arg, closed_arg, node, context, span, false, out);
                }
            }
        }
        Ty::App(head, args) => {
            if let ITy::App(IHead::Param(other), closed_args) = closed
                && *head == *other
                && args.len() == closed_args.len()
            {
                for (open_arg, closed_arg) in args.iter().zip(closed_args) {
                    collect_part_closings(open_arg, closed_arg, node, context, span, false, out);
                }
            }
        }
        Ty::Fn(function) => {
            if let ITy::Fn(closed_function) = closed
                && function.params.len() == closed_function.params.len()
                && function.effects.failures.len() == closed_function.effect.failures.len()
            {
                for (open_param, closed_param) in
                    function.params.iter().zip(&closed_function.params)
                {
                    collect_part_closings(
                        open_param,
                        closed_param,
                        node,
                        context,
                        span,
                        false,
                        out,
                    );
                }
                collect_part_closings(
                    &function.ret,
                    &closed_function.ret,
                    node,
                    context,
                    span,
                    false,
                    out,
                );
                for (open_failure, closed_failure) in function
                    .effects
                    .failures
                    .iter()
                    .zip(&closed_function.effect.failures)
                {
                    collect_part_closings(
                        open_failure,
                        closed_failure,
                        node,
                        context,
                        span,
                        false,
                        out,
                    );
                }
            }
        }
        Ty::Param(_) | Ty::Rigid { .. } => {}
    }
}

/// 型の中の、閉じる前の呼び出しの結果型を閉じた型へ置き換える。
///
/// 頂上の型だけでなく、入れ子の位置（リストの要素型・record の欄の型・関数型の
/// 引数と結果）にも同じ置き換えを当てる。置き換える型が無ければ `None`。
fn close_type_in(
    solver: &Solver,
    resolved: &crate::resolve::ResolveOutput,
    ty: &ITy,
    closings: &[Closing],
    include_parts: bool,
) -> Option<ITy> {
    // 解いた後の型で見る。型変数のままでは、その先の呼び出しの結果型を
    // 入れ子に持つことが分からない（例えば、ユーザーの関数の呼び出しを
    // 構成子の引数に置いたとき）。
    let ty = solver.zonk(ty);
    let concrete = solver.finalize(&ty, resolved);
    if let Some(closing) = closings
        .iter()
        .find(|closing| (include_parts || !closing.part) && closing.open == concrete)
    {
        return Some(closing.closed.clone());
    }
    // 閉じる前の型を入れ子に持たない型は、これ以上辿らない。
    let calls = arg_slot_calls_in_ty(&ty);
    if !calls
        .iter()
        .any(|call| closings.iter().any(|closing| closing.node == *call))
    {
        return None;
    }
    match &ty {
        ITy::Refined(refined) => {
            close_type_in(solver, resolved, &refined.base, closings, include_parts).map(|base| {
                ITy::Refined(Box::new(IRefinedTy {
                    base,
                    binder: refined.binder.clone(),
                    pred: crate::types::refine::SharedPred::clone(&refined.pred),
                }))
            })
        }
        ITy::Con(con, args, range) => {
            let (args, changed) = close_types_in(solver, resolved, args, closings, include_parts);
            changed.then(|| ITy::Con(*con, args, range.clone()))
        }
        ITy::App(head, args) => {
            let (args, changed) = close_types_in(solver, resolved, args, closings, include_parts);
            changed.then(|| ITy::App(*head, args))
        }
        ITy::Fn(function) => {
            let (params, params_changed) =
                close_types_in(solver, resolved, &function.params, closings, include_parts);
            let ret = close_type_in(solver, resolved, &function.ret, closings, include_parts);
            let (failures, failures_changed) = close_types_in(
                solver,
                resolved,
                &function.effect.failures,
                closings,
                include_parts,
            );
            if !params_changed && ret.is_none() && !failures_changed {
                return None;
            }
            Some(ITy::Fn(Box::new(IFnTy {
                contract: function.contract.clone(),
                params,
                ret: ret.unwrap_or_else(|| function.ret.clone()),
                effect: IEffect {
                    failures,
                    fixed: function.effect.fixed.clone(),
                    var: function.effect.var,
                },
            })))
        }
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => None,
    }
}

/// 型の並びを閉じ、変わったかを返す。
fn close_types_in(
    solver: &Solver,
    resolved: &crate::resolve::ResolveOutput,
    types: &[ITy],
    closings: &[Closing],
    include_parts: bool,
) -> (Vec<ITy>, bool) {
    let mut closed = Vec::with_capacity(types.len());
    let mut changed = false;
    for ty in types {
        match close_type_in(solver, resolved, ty, closings, include_parts) {
            Some(ty) => {
                changed = true;
                closed.push(ty);
            }
            None => closed.push(ty.clone()),
        }
    }
    (closed, changed)
}

/// 型の中の `ArgSlot` が指す呼び出しを集める。重複は除く。
pub(super) fn arg_slot_calls_in_ty(ty: &ITy) -> Vec<NodeId> {
    let mut out = Vec::new();
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            ITy::Refined(refined) => {
                collect_arg_slot_calls_pred(&refined.pred, &mut out);
                pending.push(&refined.base);
            }
            ITy::Con(_, args, _) | ITy::App(_, args) => pending.extend(args),
            ITy::Fn(function) => {
                pending.extend(&function.params);
                pending.push(&function.ret);
                pending.extend(&function.effect.failures);
            }
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
        }
    }
    out
}

fn collect_pred_terms<'a>(pred: &'a crate::types::refine::Pred, out: &mut Vec<&'a Term>) {
    let mut pending = vec![pred];
    while let Some(pred) = pending.pop() {
        match pred {
            crate::types::refine::Pred::True | crate::types::refine::Pred::False => {}
            crate::types::refine::Pred::Eq(left, right)
            | crate::types::refine::Pred::ObsEq(_, left, right)
            | crate::types::refine::Pred::Le(left, right)
            | crate::types::refine::Pred::Lt(left, right) => {
                out.push(left);
                out.push(right);
            }
            crate::types::refine::Pred::Compare { left, right, .. } => {
                out.push(left);
                out.push(right);
            }
            crate::types::refine::Pred::FloatClass { value, .. }
            | crate::types::refine::Pred::DecimalRepresented(value)
            | crate::types::refine::Pred::CharactersIn { text: value, .. }
            | crate::types::refine::Pred::Member { value, .. }
            | crate::types::refine::Pred::ConstructorIs { value, .. } => out.push(value),
            crate::types::refine::Pred::And(left, right)
            | crate::types::refine::Pred::Or(left, right) => {
                pending.push(left);
                pending.push(right);
            }
            crate::types::refine::Pred::Not(argument) => pending.push(argument),
        }
    }
}

fn collect_arg_slot_calls_pred(pred: &crate::types::refine::Pred, out: &mut Vec<NodeId>) {
    let mut terms = Vec::new();
    collect_pred_terms(pred, &mut terms);
    while let Some(term) = terms.pop() {
        collect_arg_slot_calls_term(term, out);
    }
}

/// 型の中の述語が参照する局所を集める。
fn collect_ty_locals(ty: &ITy, out: &mut Vec<BindingId>) {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            ITy::Refined(refined) => {
                let mut terms = Vec::new();
                collect_pred_terms(&refined.pred, &mut terms);
                while let Some(term) = terms.pop() {
                    collect_term_locals(term, out);
                }
                pending.push(&refined.base);
            }
            ITy::Con(_, args, _) | ITy::App(_, args) => pending.extend(args),
            ITy::Fn(function) => {
                pending.extend(&function.params);
                pending.push(&function.ret);
                pending.extend(&function.effect.failures);
            }
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
        }
    }
}

/// 型の中の `ArgSlot`（呼び出しと署名の位置）を集める。重複は除く。
fn collect_ty_slots(ty: &ITy, out: &mut Vec<(NodeId, u32)>) {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            ITy::Refined(refined) => {
                let mut terms = Vec::new();
                collect_pred_terms(&refined.pred, &mut terms);
                while let Some(term) = terms.pop() {
                    collect_term_slots(term, out);
                }
                pending.push(&refined.base);
            }
            ITy::Con(_, args, _) | ITy::App(_, args) => pending.extend(args),
            ITy::Fn(function) => {
                pending.extend(&function.params);
                pending.push(&function.ret);
                pending.extend(&function.effect.failures);
            }
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
        }
    }
}

/// 述語の中の `ArgSlot`（呼び出しと署名の位置）を集める。
pub(super) fn collect_pred_slots(pred: &crate::types::refine::Pred, out: &mut Vec<(NodeId, u32)>) {
    let mut terms = Vec::new();
    collect_pred_terms(pred, &mut terms);
    while let Some(term) = terms.pop() {
        collect_term_slots(term, out);
    }
}

/// 項の中の `ArgSlot`（呼び出しと署名の位置）を集める。重複は除く。
fn collect_term_slots(term: &Term, out: &mut Vec<(NodeId, u32)>) {
    let mut pending = vec![term];
    while let Some(term) = pending.pop() {
        match term {
            Term::Var(TermVar::ArgSlot { call, index }) => {
                let slot = (*call, *index);
                if !out.contains(&slot) {
                    out.push(slot);
                }
            }
            Term::Var(TermVar::Bound(_) | TermVar::Local(_))
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
            Term::ListValue(items)
            | Term::SetValue(items)
            | Term::App {
                arguments: items, ..
            } => {
                pending.extend(items.iter().flatten());
            }
            Term::MapValue { keys, values } => {
                pending.extend(keys.iter().flatten());
                pending.extend(values.iter().flatten());
            }
            Term::DataValue { fields, .. } => pending.extend(fields.iter().flatten()),
            Term::Field(_, inner)
            | Term::Measure(_, inner)
            | Term::Neg(inner)
            | Term::Scale(_, inner) => {
                pending.push(inner);
            }
            Term::Add(left, right) => {
                pending.push(left);
                pending.push(right);
            }
        }
    }
}

fn collect_arg_slot_calls_term(term: &Term, out: &mut Vec<NodeId>) {
    let mut pending = vec![term];
    while let Some(term) = pending.pop() {
        match term {
            Term::Var(TermVar::ArgSlot { call, .. }) => {
                if !out.contains(call) {
                    out.push(*call);
                }
            }
            Term::Var(TermVar::Bound(_) | TermVar::Local(_))
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
            Term::ListValue(items)
            | Term::SetValue(items)
            | Term::App {
                arguments: items, ..
            } => {
                pending.extend(items.iter().flatten());
            }
            Term::MapValue { keys, values } => {
                pending.extend(keys.iter().flatten());
                pending.extend(values.iter().flatten());
            }
            Term::DataValue { fields, .. } => pending.extend(fields.iter().flatten()),
            Term::Field(_, inner)
            | Term::Measure(_, inner)
            | Term::Neg(inner)
            | Term::Scale(_, inner) => {
                pending.push(inner);
            }
            Term::Add(left, right) => {
                pending.push(left);
                pending.push(right);
            }
        }
    }
}

/// 篩型の外側を辿った基の型。
fn core_ty(ty: &Ty) -> &Ty {
    let mut ty = ty;
    while let Ty::Refined(refined) = ty {
        ty = refined.base();
    }
    ty
}

/// 二つの型の基の形が同じか。行き先が既に不一致の流れに関係を足さないために使う。
fn same_core_shape(a: &Ty, b: &Ty) -> bool {
    match (core_ty(a), core_ty(b)) {
        (Ty::Con(left, _, _), Ty::Con(right, _, _)) => left == right,
        (Ty::App(left, _), Ty::App(right, _)) => left == right,
        (Ty::Fn(_), Ty::Fn(_)) => true,
        (Ty::Param(_), Ty::Param(_)) | (Ty::Rigid { .. }, Ty::Rigid { .. }) => true,
        (
            Ty::Con(..) | Ty::App(..) | Ty::Fn(_) | Ty::Param(_) | Ty::Rigid { .. },
            Ty::Con(..) | Ty::App(..) | Ty::Fn(_) | Ty::Param(_) | Ty::Rigid { .. },
        ) => false,
        _ => false,
    }
}

/// リストの型の要素型。篩型の外側を辿り、組み込みの `List` の引数一つを返す。
pub(super) fn list_element_raw(ty: &ITy) -> Option<&ITy> {
    match ty {
        ITy::Refined(refined) => list_element_raw(&refined.base),
        ITy::Con(TyCon::Builtin(crate::types::builtin::BuiltinTypeId::LIST), args, _)
            if args.len() == 1 =>
        {
            args.first()
        }
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => None,
    }
}

/// data の型の所有元の構成子を宣言順のまま返す。字順への整列や使用した構成子への
/// 縮約をしない（Lean の `D.dataConstructors`、設計書 02-05「Position checks」）。
fn data_constructors(ty: &Ty, decls: &Decls<'_>) -> Option<Vec<ConName>> {
    let mut core = ty;
    while let Ty::Refined(refined) = core {
        core = refined.base();
    }
    let Ty::Con(TyCon::Adt(data), _, _) = core else {
        return None;
    };
    let adt = decls.out.adts.get(*data)?;
    Some(
        adt.ctors
            .iter()
            .map(|constructor| ConName::declared(constructor.binding))
            .collect(),
    )
}
/// record の宣言した欄の型を、名前の式のノードの型引数で具体化する。
pub(super) fn instantiated_field_types(
    out: &crate::typeck::TypeckOutput,
    type_args: &BodyNodeMap<(Vec<IArg>, Vec<IEffect>)>,
    node: NodeId,
    binding: BindingId,
) -> Option<Vec<ITy>> {
    let declared = out.record_field_types.get(binding)?;
    let (args, effects) = type_args.get(node)?;
    Some(
        declared
            .types
            .iter()
            .map(|ty| substitute(ty, args, effects))
            .collect(),
    )
}

pub(super) fn substitute(t: &Ty, args: &[IArg], effs: &[IEffect]) -> ITy {
    let arg = |i: u32| usize::try_from(i).ok().and_then(|i| args.get(i));
    match t {
        Ty::Param(i) => match arg(*i) {
            Some(IArg::Ty(t)) => t.clone(),
            _ => ITy::Param(*i),
        },
        Ty::App(i, ts) => ITy::App(
            match arg(*i) {
                Some(IArg::Head(h)) => *h,
                _ => IHead::Param(*i),
            },
            ts.iter().map(|t| substitute(t, args, effs)).collect(),
        ),
        Ty::Con(c, ts, ix) => ITy::Con(
            *c,
            ts.iter().map(|t| substitute(t, args, effs)).collect(),
            ix.clone(),
        ),
        Ty::Fn(f) => ITy::Fn(Box::new(IFnTy {
            contract: IContract::Known(f.param_names.clone()),
            params: f.params.iter().map(|t| substitute(t, args, effs)).collect(),
            ret: substitute(&f.ret, args, effs),
            effect: substitute_effect(&f.effects, args, effs),
        })),
        Ty::Rigid { clause, index } => ITy::Rigid {
            clause: *clause,
            index: *index,
        },
        // 基を写し、束縛名と述語はそのまま保つ。型の置換は値の番号を変えない。
        Ty::Refined(r) => ITy::Refined(Box::new(IRefinedTy {
            base: substitute(r.base(), args, effs),
            binder: r.binder().clone(),
            pred: crate::types::refine::SharedPred::clone(r.pred_shared()),
        })),
    }
}
pub(super) fn substitute_effect(e: &EffectSet, args: &[IArg], effs: &[IEffect]) -> IEffect {
    let mut out = IEffect {
        failures: e
            .failures
            .iter()
            .map(|t| substitute(t, args, effs))
            .collect(),
        fixed: EffectSet {
            failures: vec![],
            names: e.names.clone(),
            vars: vec![],
        },
        var: None,
    };
    for v in &e.vars {
        if let Some(e) = usize::try_from(v.0).ok().and_then(|i| effs.get(i)) {
            out.fixed = out.fixed.union(&e.fixed);
            out.failures.extend(e.failures.clone());
            out.var = e.var;
        } else {
            out.fixed.insert_var(*v);
        }
    }
    out
}

/// 含まれる制約の失敗の共通の診断。E7・P5 は必要なコードと修正案で置き換える。
pub(super) fn effect_diagnostic(
    code: crate::diag::DiagCode,
    r: &Reason,
    effect: &str,
    origin: Span,
) -> Diagnostic {
    use crate::diag::{DiagBuilder, DiagCode};
    let mut d = DiagBuilder::new(code).arg("effect", effect).primary(origin);
    if code == DiagCode::E0501 {
        // 引数の関数型の効果の行が、渡した関数値の効果を覆わない形である。宣言して
        // いないのは囲む関数ではなく引数の関数型なので、署名へ足す案内を出さず、
        // 引数の関数型の行を示す（設計書 01-06「Effect subsumption」）。
        d = if let ReasonKind::CallArg { index } = r.kind {
            d.arg("index", index.to_string())
                .note("function_argument")
                .help("parameter_uses")
        } else {
            d.help("add_uses")
        };
    }
    if let Some(span) = r.related {
        d = d.secondary(span, "declared");
    }
    d.build()
}

/// 注釈の型式が値の文脈を読む構文を含むかを、ループで調べる。
fn type_expr_reads_values(ty: &crate::syntax::ast::TypeExpr) -> bool {
    use crate::syntax::ast::TypeExpr;
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            TypeExpr::Refined(_) => return true,
            TypeExpr::Named(named) => {
                if named.value_args.is_some() || named.scope.is_some() {
                    return true;
                }
                pending.extend(&named.args);
            }
            TypeExpr::Fn(function) => {
                if function.uses.is_some() {
                    return true;
                }
                pending.extend(&function.params);
                pending.push(&function.ret);
            }
            TypeExpr::Paren(paren) => pending.push(&paren.inner),
            TypeExpr::Error(_) => {}
        }
    }
    false
}

/// 篩の基を頭だけ解決し、sort と整数幅を引く。子の型は展開しない。
fn itu_sort_width_head(
    solver: &Solver,
    ty: &ITy,
) -> Option<(Sort, Option<crate::types::builtin::BuiltinTypeId>)> {
    let mut current = solver.head_type(ty);
    loop {
        match &current {
            ITy::Refined(refined) => current = solver.head_type(&refined.base),
            ITy::Con(..) => return itu_sort_width(&current),
            ITy::Var(_)
            | ITy::Fn(_)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error => return None,
        }
    }
}

fn itu_sort_width(ty: &ITy) -> Option<(Sort, Option<crate::types::builtin::BuiltinTypeId>)> {
    match ty {
        ITy::Refined(refined) => itu_sort_width(&refined.base),
        ITy::Con(con, _, range) => {
            let ty = Ty::Con(*con, Vec::new(), range.clone());
            super::decls::sort_of_ty(&ty).map(|sort| (sort, super::decls::width_of_ty(&ty)))
        }
        ITy::Var(_)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => None,
    }
}

/// 合流の出どころの展開で読む、読み取り専用の表。
///
/// 合流の変数から `joins` の位置を引く表と、合流の変数を行き先とする義務の表を
/// 持ち、入れ子の合流を線形の手数で開く。
struct JoinTables<'a> {
    joins: &'a [JoinRecord],
    index: &'a HashMap<u32, usize>,
    obligations: &'a [RefineObligation],
    incoming: &'a HashMap<u32, Vec<usize>>,
    slot_bases: &'a HashMap<usize, Ty>,
    closings: &'a [Closing],
    solver: &'a Solver,
    resolved: &'a crate::resolve::ResolveOutput,
}

/// 合流の一つの出どころの葉。行き先は、展開する義務ごとに差し替える。
#[derive(Clone)]
struct JoinLeaf {
    from: ITy,
    ctx: ValueCtxId,
    value: Option<Term>,
    base: Option<Ty>,
    reason: Reason,
}

impl JoinLeaf {
    fn into_obligation(self, to: ITy) -> RefineObligation {
        RefineObligation {
            ctx: self.ctx,
            from: self.from,
            to,
            reason: self.reason,
            value: self.value,
        }
    }
}

/// 一つの合流の変数を、その出どころの葉へ開く。結果は合流の変数ごとに一度だけ
/// 計算して `cache` に残す。入れ子の合流は内側から開き、同じ合流を二度開かない。
fn flatten_join_sources(
    var: TyVar,
    tables: &JoinTables<'_>,
    cache: &mut HashMap<u32, Option<Vec<JoinLeaf>>>,
    visiting: &mut BTreeSet<u32>,
) -> Option<Vec<JoinLeaf>> {
    if let Some(cached) = cache.get(&var.0) {
        return cached.clone();
    }
    if !visiting.insert(var.0) {
        // 合流の変数が自分自身を出どころに含む形（ハンドラの節の末尾）は、
        // その変数を葉にしない。展開を打ち切らず、外側の義務をそのまま残す。
        return None;
    }
    let result = flatten_join_sources_uncached(var, tables, cache, visiting);
    visiting.remove(&var.0);
    cache.insert(var.0, result.clone());
    result
}

fn flatten_join_sources_uncached(
    var: TyVar,
    tables: &JoinTables<'_>,
    cache: &mut HashMap<u32, Option<Vec<JoinLeaf>>>,
    visiting: &mut BTreeSet<u32>,
) -> Option<Vec<JoinLeaf>> {
    let index = *tables.index.get(&var.0)?;
    let record = tables.joins.get(index)?;
    let mut leaves = Vec::new();
    for source in &record.sources {
        if let ITy::Var(inner) = &source.ty
            && tables.index.contains_key(&inner.0)
        {
            // 自分自身の変数は葉にしない（ハンドラの節の末尾の合流）。
            if *inner == record.var {
                continue;
            }
            // 入れ子の合流は、その出どころへ同じ規則で展開する。合流の変数は
            // 解く段で合流の型へ結ばれているので、`zonk` した型ではなく
            // 記録した出どころの変数で見分ける。
            let nested = flatten_join_sources(*inner, tables, cache, visiting)?;
            leaves.extend(nested);
            continue;
        }
        let resolved = tables.solver.zonk(&source.ty);
        // 型が未確定・誤りの出どころは、義務を安全に分けられない。
        // 合流の型そのものの義務を残し、従来の型の比較に任せる。
        if tables.solver.unresolved_type(&resolved) || tables.solver.contains_error(&resolved) {
            return None;
        }
        let finalized = tables.solver.finalize(&resolved, tables.resolved);
        // 出どころから合流の変数への義務は、値の項と、リストの要素型などの
        // 後段の書き換えを既に受けている。行き先だけを同じ注釈へ向け直すと、
        // 枝を直接検査する Lean の `exprAs` と同じ型・文脈・値の項になる。
        let branch = tables.incoming.get(&record.var.0).and_then(|indices| {
            indices.iter().find_map(|index| {
                let candidate = tables.obligations.get(*index)?;
                (candidate.reason.span == source.reason.span
                    && candidate.reason.kind == source.reason.kind)
                    .then_some((*index, candidate))
            })
        });
        // 呼び出しの結果を出どころとする流れは、閉じる前の型と全引数の
        // 文脈で検査する（設計書 02-05「Closing call result types」。Lean の `.call` の腕の
        // `exprAs`）。
        let (from, ctx, value, base) = if let Some(closing) = tables
            .closings
            .iter()
            .find(|closing| closing.open == finalized)
        {
            let value = branch
                .as_ref()
                .and_then(|(_, branch)| branch.value.clone())
                .or_else(|| {
                    source.value.clone().and_then(|candidate| {
                        super::generate::obligation_value(&source.ty, candidate)
                    })
                });
            (
                source.ty.clone(),
                closing.context,
                value,
                Some(core_ty(&finalized).clone()),
            )
        } else if let Some((branch_index, branch)) = branch {
            // 枝の義務の `from` は、リストの要素型の行き先への置き換えなどを
            // 受けている。未確定のままなら、義務を安全に分けられない。
            let from = tables.solver.zonk(&branch.from);
            if tables.solver.unresolved_type(&from) || tables.solver.contains_error(&from) {
                return None;
            }
            (
                from,
                branch.ctx,
                branch.value.clone(),
                tables.slot_bases.get(&branch_index).cloned(),
            )
        } else if let Some(closed) = close_type_in(
            tables.solver,
            tables.resolved,
            &resolved,
            tables.closings,
            true,
        ) {
            let value = source
                .value
                .clone()
                .and_then(|candidate| super::generate::obligation_value(&closed, candidate));
            (closed, source.ctx, value, None)
        } else {
            let value = source
                .value
                .clone()
                .and_then(|candidate| super::generate::obligation_value(&resolved, candidate));
            (resolved, source.ctx, value, None)
        };
        leaves.push(JoinLeaf {
            from,
            ctx,
            value,
            base,
            reason: source.reason.clone(),
        });
    }
    Some(leaves)
}

/// 述語が、値の文脈に無い局所を読むか。
/// 述語が局所（`TermVar::Local`）を読むか。読まない事実の走査を省く。
///
/// 述語の連なりはソースの入れ子で決まり、値の事実は腕の数に比例して積まれる。
/// 腕の除外（対象のスロットだけを読む）で、走査のための確保を繰り返さない。
#[inline(never)]
fn pred_mentions_local(pred: &Pred) -> bool {
    match pred {
        Pred::True | Pred::False => false,
        Pred::Eq(left, right)
        | Pred::Le(left, right)
        | Pred::Lt(left, right)
        | Pred::ObsEq(_, left, right) => term_mentions_local(left) || term_mentions_local(right),
        Pred::Compare { left, right, .. } => {
            term_mentions_local(left) || term_mentions_local(right)
        }
        Pred::FloatClass { value, .. }
        | Pred::DecimalRepresented(value)
        | Pred::CharactersIn { text: value, .. }
        | Pred::Member { value, .. }
        | Pred::ConstructorIs { value, .. } => term_mentions_local(value),
        Pred::And(left, right) | Pred::Or(left, right) => {
            pred_mentions_local(left) || pred_mentions_local(right)
        }
        Pred::Not(argument) => pred_mentions_local(argument),
    }
}

/// 項が局所（`TermVar::Local`）を読むか。
#[inline(never)]
fn term_mentions_local(term: &Term) -> bool {
    match term {
        Term::Var(TermVar::Local(_)) => true,
        Term::Var(_)
        | Term::Integer(_)
        | Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::BytesValue(_)
        | Term::TargetValue(_) => false,
        Term::ListValue(items)
        | Term::SetValue(items)
        | Term::App {
            arguments: items, ..
        } => items.iter().flatten().any(term_mentions_local),
        Term::MapValue { keys, values } => {
            keys.iter().chain(values).flatten().any(term_mentions_local)
        }
        Term::DataValue { fields, .. } => fields.iter().flatten().any(term_mentions_local),
        Term::Field(_, inner) | Term::Measure(_, inner) | Term::Neg(inner) => {
            term_mentions_local(inner)
        }
        Term::Scale(_, inner) => term_mentions_local(inner),
        Term::Add(left, right) => term_mentions_local(left) || term_mentions_local(right),
    }
}

fn pred_has_absent_locals(pred: &Pred, present: &HashSet<BindingId>) -> bool {
    let mut terms = Vec::new();
    collect_pred_terms(pred, &mut terms);
    let mut locals = Vec::new();
    for term in &terms {
        collect_term_locals(term, &mut locals);
    }
    locals.iter().any(|binding| !present.contains(binding))
}

/// 述語が、その呼び出しのスロットを読むか。
fn pred_uses_call(pred: &Pred, call: NodeId) -> bool {
    let mut terms = Vec::new();
    collect_pred_terms(pred, &mut terms);
    terms.into_iter().any(|term| {
        let mut calls = Vec::new();
        collect_arg_slot_calls_term(term, &mut calls);
        calls.contains(&call)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::{BindingId, FileId};
    use crate::proof::query::{LimitSource, StepLimit};
    use crate::typeck::inference::{InferenceKey, InferenceLoop, InferencePosition, InferenceTerm};
    use crate::types::builtin::{BuiltinTypeId as B, RangeIndex};

    fn integer_ty() -> Ty {
        Ty::Con(TyCon::Builtin(B::INTEGER), Vec::new(), RangeIndex::TOP)
    }

    /// 構造の不一致の容器に含まれる推論位置の候補だけを除く。
    #[test]
    fn mismatch_removes_terms_in_the_invariant_container() {
        let binder = BinderName("__infer_position_0".to_owned());
        let leaf = Pred::Lt(Term::Integer(0), Term::Var(TermVar::Bound(0)));
        let position = InferencePosition {
            key: InferenceKey::TypeArg {
                node: NodeId(1),
                index: 0,
            },
            label: "type argument 1 of `id`".to_owned(),
            core_ty: integer_ty(),
            probe_binder: binder.clone(),
            terms: vec![InferenceTerm {
                predicate: leaf.clone(),
                binder: binder.clone(),
                display: "0 < v".to_owned(),
                active: true,
            }],
            span: None,
        };
        let limit = StepLimit {
            value: 100,
            source: LimitSource::Default,
        };
        let mut state = InferenceLoop::new(vec![position], Vec::new(), limit);
        state.round_start_active = vec![vec![true]];
        let reference = TyCon::Builtin(B::REFERENCE);
        let refined = Ty::refined(integer_ty(), binder, leaf);
        let outcome = RefineOutcome {
            def: BindingId(1),
            from: Ty::Con(reference, vec![integer_ty()], RangeIndex::TOP),
            to: Ty::Con(reference, vec![refined], RangeIndex::TOP),
            reason: reason(
                Span {
                    file: FileId(0),
                    start: crate::base::BytePos(0),
                    end: crate::base::BytePos(0),
                },
                ReasonKind::BindAnnotation,
            ),
            ctx: Vec::new(),
            value: None,
        };
        assert!(remove_mismatch_candidates(
            &outcome,
            &crate::base::BindingMap::default(),
            &mut state
        ));
        assert!(
            state
                .positions
                .first()
                .and_then(|entry| entry.terms.first())
                .is_some_and(|term| !term.active)
        );
    }

    #[test]
    fn mismatch_removes_terms_in_the_source_when_the_destination_has_none() {
        let binder = BinderName("__infer_position_0".to_owned());
        let leaf = Pred::Lt(Term::Integer(0), Term::Var(TermVar::Bound(0)));
        let position = InferencePosition {
            key: InferenceKey::TypeArg {
                node: NodeId(1),
                index: 0,
            },
            label: "type argument 1 of `id`".to_owned(),
            core_ty: integer_ty(),
            probe_binder: binder.clone(),
            terms: vec![InferenceTerm {
                predicate: leaf.clone(),
                binder: binder.clone(),
                display: "0 < v".to_owned(),
                active: true,
            }],
            span: None,
        };
        let limit = StepLimit {
            value: 100,
            source: LimitSource::Default,
        };
        let mut state = InferenceLoop::new(vec![position], Vec::new(), limit);
        state.round_start_active = vec![vec![true]];
        let reference = TyCon::Builtin(B::REFERENCE);
        let refined = Ty::refined(integer_ty(), binder, leaf);
        let outcome = RefineOutcome {
            def: BindingId(1),
            from: Ty::Con(reference, vec![refined], RangeIndex::TOP),
            to: Ty::Con(reference, vec![integer_ty()], RangeIndex::TOP),
            reason: reason(
                Span {
                    file: FileId(0),
                    start: crate::base::BytePos(0),
                    end: crate::base::BytePos(0),
                },
                ReasonKind::BindAnnotation,
            ),
            ctx: Vec::new(),
            value: None,
        };
        assert!(remove_mismatch_candidates(
            &outcome,
            &crate::base::BindingMap::default(),
            &mut state
        ));
        assert!(
            state
                .positions
                .first()
                .and_then(|entry| entry.terms.first())
                .is_some_and(|term| !term.active)
        );
    }
    #[test]
    fn shared_type_parameter_numbers_follow_type_structure() {
        let list_t = Ty::Con(TyCon::Builtin(B::LIST), vec![Ty::Param(0)], RangeIndex::TOP);
        let mut params = BTreeSet::new();
        collect_ty_type_params(&list_t, &mut params);
        assert_eq!(params.iter().copied().collect::<Vec<_>>(), vec![0]);
        let initial = Ty::Param(1);
        let mut initial_params = BTreeSet::new();
        collect_ty_type_params(&initial, &mut initial_params);
        assert!(
            !params.iter().any(|param| initial_params.contains(param)),
            "List.fold's xs and initial do not share a type parameter"
        );
        let reference_t = Ty::Con(
            TyCon::Builtin(B::REFERENCE),
            vec![Ty::Param(0)],
            RangeIndex::TOP,
        );
        let value_t = Ty::Param(0);
        let mut reference_params = BTreeSet::new();
        let mut value_params = BTreeSet::new();
        collect_ty_type_params(&reference_t, &mut reference_params);
        collect_ty_type_params(&value_t, &mut value_params);
        assert!(
            reference_params
                .iter()
                .any(|param| value_params.contains(param))
        );
        let nested = Ty::Fn(Box::new(FnTy {
            param_names: vec!["x".to_owned()],
            params: vec![Ty::Param(2)],
            ret: Ty::Param(1),
            effects: EffectSet::default(),
        }));
        let mut params = BTreeSet::new();
        collect_ty_type_params(&nested, &mut params);
        assert_eq!(params.iter().copied().collect::<Vec<_>>(), vec![1, 2]);

        let ity = ITy::Con(
            TyCon::Builtin(B::REFERENCE),
            vec![ITy::Param(3)],
            RangeIndex::TOP,
        );
        let mut params = BTreeSet::new();
        collect_ity_type_params(&ity, &mut params);
        assert_eq!(params.iter().copied().collect::<Vec<_>>(), vec![3]);
    }
}
