//! パターンの検査: 網羅性、選ばれない分岐、必ず照合するパターン（設計書 02-05「Post-body checks」、01-05）。

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use super::limits::{
    MAX_COVERAGE_ENUM_WORK, MAX_COVERAGE_KEY_BYTES, MAX_COVERAGE_MEMO_CELLS, MAX_COVERAGE_WORK,
};
use crate::base::{BindingId, ModuleId};
use crate::modules::ModuleTable;
use crate::types::builtin::{BuiltinTypeId as B, RangeIndex};
use crate::types::refine::{Measure, Pred, Term, TermVar};

/// 本体からパッケージ外にある、将来の形を考慮する ADT の集合。
/// 型表を複製せず、一つのソース照合の間は同じ集合を参照する。
pub type CoverageView = BTreeSet<BindingId>;

/// 型の指定と本体の所属から view を作る。公開範囲と同じパッケージ比較を使う。
pub fn coverage_view(modules: &ModuleTable, adts: &AdtTable, module: ModuleId) -> CoverageView {
    adts.adts
        .iter()
        .filter_map(|(id, adt)| {
            (adt.extensible && !crate::resolve::same_package(modules, module, adt.module))
                .then_some(id)
        })
        .collect()
}

/// 検査に使うパターン。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Pat {
    /// ワイルドカードと変数のパターン（どちらもすべての値に照合する）
    Wild,
    /// 構成子のパターン（レコードを含む）。`adt` は型の宣言の束縛の番号
    Ctor {
        adt: BindingId,
        tag: u32,
        args: Vec<Pat>,
    },
    Integer(i64),
    Character(char),
    String(String),
    Boolean(bool),
    Unit,
    /// 範囲のパターン（両端を含む）
    IntegerRange(i64, i64),
    CharacterRange(char, char),
    /// リストのパターン。`rest` は `..` を書いたか
    List {
        before: Vec<Pat>,
        rest: bool,
        after: Vec<Pat>,
    },
}

/// `match` の分岐一つ。
#[derive(Clone, PartialEq, Debug)]
pub struct ArmPats {
    /// コンマで並べた選択肢
    pub alts: Vec<Pat>,
    /// ガードを持つか。ガードの付いた分岐の行は、後の分岐を覆うものに数えない（02-05「Post-body checks」）
    pub guarded: bool,
}

/// 検査の結果。
#[derive(Clone, PartialEq, Debug)]
pub enum MatchIssue {
    /// 網羅していない。`witness` はどの分岐にも照合しない値の形（`Tree.Node(Tree.Leaf, _, _)` など）
    NonExhaustive {
        witness: String,
        future_types: BTreeSet<BindingId>,
    },
    /// `arm` 番目の分岐の `alt` 番目の選択肢（どちらも 0 から数える）は選ばれない。
    /// `covered_by` は覆っている前の分岐の番号（昇順。02-05「Post-body checks」の選び方）
    Unreachable {
        arm: usize,
        alt: usize,
        covered_by: Vec<usize>,
    },
}

use crate::types::{AdtTable, Ty};

/// 仕事量の予算を超えて判定をやめたこと（設計書 02-05「Post-body checks」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Undecided;

/// 選ばれない選択肢の位置と、それを覆う選択肢の位置。
pub type CoveringAlternatives = ((usize, usize), Vec<(usize, usize)>);

/// 一つの `match` の判定の結果。途中で予算を超えた場合、部分的な結果は返さない。
#[derive(Clone, PartialEq, Debug)]
pub struct MatchCheck {
    /// 選ばれない選択肢を分岐と選択肢の順に、その後に網羅していないこと（あれば一つ）。
    pub issues: Vec<MatchIssue>,
    /// 選ばれない選択肢 `(arm, alt)` ごとの、覆っている選択肢の位置。
    pub covering: Vec<CoveringAlternatives>,
    /// 判定に使った仕事量。
    pub work: usize,
}

/// 束縛の文の判定の結果。
#[derive(Clone, PartialEq, Debug)]
pub struct BindingCheck {
    /// 必ず照合するなら `None`、そうでなければ照合しない値の形。
    pub witness: Option<String>,
    /// 反例に含まれる将来の形の宣言。表示文字列から推測しない。
    pub future_types: BTreeSet<BindingId>,
    /// 判定に使った仕事量。
    pub work: usize,
}

// 各列の表示と型の出どころを一緒に記憶し、入れ子の反例を組み立てる。
#[derive(Clone, PartialEq, Debug)]
struct Witness {
    text: String,
    future_types: BTreeSet<BindingId>,
    cells: usize,
    /// 反例の構造。欠けた腕の書けるパターンを作るためだけに持ち、判定と表示の文には使わない。
    /// `None` は `Found::Any`。探索の枠に置く反例を大きくしないよう箱に置く
    found: Option<Box<Found>>,
    /// `found` の入れ子の深さ（`MAX_FOUND_DEPTH` 以下）
    depth: u32,
}
impl Witness {
    fn found(&self) -> Found {
        self.found.as_deref().cloned().unwrap_or(Found::Any)
    }
}
fn boxed(found: Found) -> Option<Box<Found>> {
    (found != Found::Any).then(|| Box::new(found))
}

/// 反例の構造の入れ子の深さの上限。深い反例の構造を複製・破棄・比較する再帰が、深いパターンの
/// 探索を明示したスタックで行う作り（07-03「Test design principles」の深い入力）を壊さないよう、
/// 外から数えてこれより深い部分は `Found::Any` に丸める（外の構成子と浅い兄弟の形は残す）。
/// 丸めた構造から作る書けるパターンも反例を含む。
const MAX_FOUND_DEPTH: u32 = 32;
impl From<String> for Witness {
    fn from(text: String) -> Self {
        Self {
            text,
            future_types: BTreeSet::new(),
            cells: 1,
            found: None,
            depth: 0,
        }
    }
}

/// 反例の構造。表示の文（`Witness::text`）と同じ探索の結果から作る。
#[derive(Clone, PartialEq, Debug)]
enum Found {
    /// どの値でもよい位置（ワイルドカードの列、開いた領域の残り、文字、文字列）
    Any,
    /// 拡張できる型の将来の形
    Future,
    Ctor {
        adt: BindingId,
        tag: u32,
        args: Vec<Found>,
    },
    Boolean(bool),
    Unit,
    /// 整数の区間（両端を含む）
    Integer(i128, i128),
    List {
        before: Vec<Found>,
        rest: bool,
        after: Vec<Found>,
    },
}
impl Found {
    // 不整合の行列で問いのパターンをそのまま反例にしたときの構造。`room` より深い部分は `Any` にする。
    fn from_pat(p: &Pat, room: u32) -> Self {
        let Some(inner) = room.checked_sub(1) else {
            return Self::Any;
        };
        let map = |ps: &[Pat]| ps.iter().map(|p| Self::from_pat(p, inner)).collect();
        match p {
            Pat::Ctor { adt, tag, args } => Self::Ctor {
                adt: *adt,
                tag: *tag,
                args: map(args),
            },
            Pat::Integer(v) => Self::Integer(i128::from(*v), i128::from(*v)),
            Pat::IntegerRange(a, b) => Self::Integer(i128::from(*a), i128::from(*b)),
            Pat::Boolean(v) => Self::Boolean(*v),
            Pat::Unit => Self::Unit,
            Pat::List {
                before,
                rest,
                after,
            } => Self::List {
                before: map(before),
                rest: *rest,
                after: map(after),
            },
            Pat::Wild | Pat::Character(_) | Pat::CharacterRange(..) | Pat::String(_) => Self::Any,
        }
    }
    // 入れ子の深さ。`Any` は 0、ほかの形は欄の深さの最大に 1 を足す（`Witness::depth` と同じ数え方）。
    // `from_pat` と `from_shape` は上限より深い構造を作らないので、再帰も上限の中にある。
    fn depth(&self) -> u32 {
        match self {
            Self::Any => return 0,
            Self::Ctor { args, .. } => args.iter().map(Self::depth).max().unwrap_or(0),
            Self::List { before, after, .. } => before
                .iter()
                .chain(after)
                .map(Self::depth)
                .max()
                .unwrap_or(0),
            Self::Future | Self::Boolean(_) | Self::Unit | Self::Integer(..) => 0,
        }
        .saturating_add(1)
    }
    // 上から `room` 段を残し、それより深い部分を `Any` にする（`from_pat` と同じ向き）。
    fn truncate(self, room: u32) -> Self {
        let Some(inner) = room.checked_sub(1) else {
            return Self::Any;
        };
        let cut = |xs: Vec<Self>| xs.into_iter().map(|x| x.truncate(inner)).collect();
        match self {
            Self::Ctor { adt, tag, args } => Self::Ctor {
                adt,
                tag,
                args: cut(args),
            },
            Self::List {
                before,
                rest,
                after,
            } => Self::List {
                before: cut(before),
                rest,
                after: cut(after),
            },
            leaf @ (Self::Any
            | Self::Future
            | Self::Boolean(_)
            | Self::Unit
            | Self::Integer(..)) => leaf,
        }
    }
    // 形一つと、その欄の反例の構造から、入れ子の反例の構造とその深さを作る。欄の深さは上限の中に
    // あるので、組み立てた構造は上限を一段だけ超えうる。超えたら上から上限の段を残して深い部分を
    // `Any` にし、外の構成子と浅い兄弟の形を残す。
    fn from_shape(shape: &Shape, fields: &[Witness]) -> (Option<Box<Self>>, u32) {
        let found = Self::from_fields(shape, fields);
        if found == Self::Any {
            return (None, 0);
        }
        let depth = fields
            .iter()
            .map(|w| w.depth)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        if depth > MAX_FOUND_DEPTH {
            let trimmed = found.truncate(MAX_FOUND_DEPTH);
            let depth = trimmed.depth();
            return (boxed(trimmed), depth);
        }
        (boxed(found), depth)
    }
    fn from_fields(shape: &Shape, fields: &[Witness]) -> Self {
        let args = || fields.iter().map(Witness::found).collect::<Vec<_>>();
        match shape {
            Shape::Ctor { adt, tag, .. } => Self::Ctor {
                adt: *adt,
                tag: *tag,
                args: args(),
            },
            Shape::Future(_) => Self::Future,
            Shape::Boolean(v) => Self::Boolean(*v),
            Shape::Unit => Self::Unit,
            Shape::Interval {
                character: false,
                lo,
                hi,
            } => Self::Integer(*lo, *hi),
            Shape::Exact(..) => Self::List {
                before: args(),
                rest: false,
                after: Vec::new(),
            },
            Shape::Long {
                min, front, back, ..
            } => {
                if *min == 0 {
                    return Self::Any;
                }
                let all = args();
                let mut before = all.iter().take(*front).cloned().collect::<Vec<_>>();
                before.resize((*front).max(min.saturating_sub(*back)), Self::Any);
                Self::List {
                    before,
                    rest: true,
                    after: all.iter().skip(*front).cloned().collect(),
                }
            }
            Shape::Interval {
                character: true, ..
            }
            | Shape::IntegerOther(_)
            | Shape::String(_)
            | Shape::Other => Self::Any,
        }
    }
}
impl From<&str> for Witness {
    fn from(text: &str) -> Self {
        text.to_owned().into()
    }
}

#[derive(PartialEq, Eq)]
struct SearchKey {
    hash: u64,
    types: Vec<Ty>,
    matrix: Vec<Vec<Pat>>,
    query: Vec<Pat>,
}

// 表と予算は一つの match または束縛の文の間だけ共有する。表を引く順序は探索の順序に影響しない。
struct MemoEntry {
    key: SearchKey,
    result: Option<Vec<Witness>>,
}
struct Search<'a> {
    view: &'a CoverageView,
    limit: usize,
    used: usize,
    memo: Option<HashMap<u64, Vec<MemoEntry>>>,
    enum_work: usize,
    memo_cells: usize,
    key_bytes: usize,
    concrete: bool,
}
impl<'a> Search<'a> {
    fn new(limit: usize, view: &'a CoverageView) -> Self {
        Self {
            view,
            limit,
            used: 0,
            memo: Some(HashMap::new()),
            enum_work: 0,
            memo_cells: 0,
            key_bytes: 0,
            concrete: false,
        }
    }
    fn charge(&mut self, work: usize) -> Result<(), Undecided> {
        self.used = self.used.saturating_add(work);
        if self.used > self.limit {
            Err(Undecided)
        } else {
            Ok(())
        }
    }
    fn matrix(&mut self, rows: &[Vec<Pat>]) -> Result<(), Undecided> {
        self.charge(
            rows.iter()
                .fold(0usize, |n, row| n.saturating_add(row.len())),
        )
    }
    fn enumerate(&mut self, work: usize) -> Result<(), Undecided> {
        debit(&mut self.enum_work, work, MAX_COVERAGE_ENUM_WORK)
    }
    fn retain(&mut self, cells: usize, bytes: usize) -> Result<(), Undecided> {
        debit(&mut self.memo_cells, cells, MAX_COVERAGE_MEMO_CELLS)?;
        debit(&mut self.key_bytes, bytes, MAX_COVERAGE_KEY_BYTES)
    }
    fn finish(
        &mut self,
        key: Option<Box<SearchKey>>,
        result: Option<Vec<Witness>>,
    ) -> Result<Option<Vec<Witness>>, Undecided> {
        if let Some(key) = key {
            let cells = result.as_ref().map_or(0, |ws| {
                ws.iter().fold(0usize, |n, w| n.saturating_add(w.cells))
            });
            self.enumerate(cells)?;
            self.retain(cells, 0)?;
            if let Some(memo) = &mut self.memo {
                memo.entry(key.hash).or_default().push(MemoEntry {
                    key: *key,
                    result: result.clone(),
                });
            }
        }
        Ok(result)
    }
    fn key_cost(
        &mut self,
        types: &[Ty],
        matrix: &[Vec<Pat>],
        query: &[Pat],
    ) -> Result<(usize, usize), Undecided> {
        let (mut cells, mut bytes) = pattern_cost(matrix.iter().flatten().chain(query), self)?;
        let mut pending = types.iter().collect::<Vec<_>>();
        while let Some(ty) = pending.pop() {
            self.enumerate(1)?;
            cells = cells.saturating_add(1);
            match ty {
                Ty::Con(_, args, _) | Ty::App(_, args) => pending.extend(args),
                Ty::Fn(f) => {
                    for name in &f.param_names {
                        self.enumerate(name.len())?;
                        bytes = bytes.saturating_add(name.len());
                    }
                    pending.extend(&f.params);
                    pending.push(&f.ret);
                    pending.extend(&f.effects.failures);
                }
                // パターンの形は基の型で決まる。
                Ty::Refined(r) => pending.push(r.base()),
                Ty::Param(_) | Ty::Rigid { .. } => {}
            }
        }
        Ok((cells, bytes))
    }
}

fn debit(used: &mut usize, work: usize, limit: usize) -> Result<(), Undecided> {
    let next = used.checked_add(work).ok_or(Undecided)?;
    if next > limit {
        return Err(Undecided);
    }
    *used = next;
    Ok(())
}
fn pattern_cost<'p>(
    pats: impl IntoIterator<Item = &'p Pat>,
    search: &mut Search,
) -> Result<(usize, usize), Undecided> {
    let mut cells = 0usize;
    let mut bytes = 0usize;
    for root in pats {
        let mut pending = vec![root];
        while let Some(p) = pending.pop() {
            search.enumerate(1)?;
            cells = cells.saturating_add(1);
            match p {
                Pat::Ctor { args, .. } => pending.extend(args),
                Pat::List { before, after, .. } => {
                    pending.extend(before);
                    pending.extend(after);
                }
                Pat::String(s) => {
                    search.enumerate(s.len())?;
                    bytes = bytes.saturating_add(s.len());
                }
                Pat::Wild
                | Pat::Integer(_)
                | Pat::Character(_)
                | Pat::Boolean(_)
                | Pat::Unit
                | Pat::IntegerRange(..)
                | Pat::CharacterRange(..) => {}
            }
        }
    }
    Ok((cells, bytes))
}

/// 篩型の長さの初期領域として扱う最大の長さ。
///
/// Lean の `initialDomain` は `.integer n` の `n` をそのまま長さの問いにするので、
/// 大きな `n` は問いの列をその長さだけ作る。処理系では問いの列と反例の表示を
/// 有界に保つため、これを超える長さを「判定できない」として扱い、値を取りこぼした
/// 網羅と判定しない（`InitialDomain.length` の枝の Lean より狭い点）。
const MAX_DOMAIN_LENGTH: usize = 1 << 10;

/// 網羅性の初期の領域（Lean の `Coverage.InitialDomain`）。
///
/// 照合する式の型の**頂上の篩**だけから選び、分岐や腕の事実（文脈）は読まない
/// （`L/Coverage.lean` の `initialDomain`。設計書 02-05「Post-body checks」）。
/// 篩を読まない形は `Plain` として、従来どおり元の型で行列を判定する。
enum InitialDomain<'a> {
    /// 篩を読まない通常の行列判定。基の型は元の型のまま。
    Plain,
    /// 値を持たない型 `refinement(v: a) where false`。どのパターンも値を持たない。
    Empty,
    /// 月の範囲 `1 <= v and v <= 12` を持つ整数。
    Month(&'a Ty),
    /// 非空のリスト `0 < List.length(v)`。
    Nonempty(&'a Ty),
    /// 長さが閉じた整数 `n` に等しいリスト。
    Length(&'a Ty, usize),
    /// 長さが負の整数に等しいリスト。値を持たないが、Lean の判定は空のリストの
    /// 問いを残す（`exactLengthPattern n.toNat` が `[]` になる）。
    LengthNegative(&'a Ty),
}

/// 型の頂上の篩から初期の領域を選ぶ。
///
/// 述語は構文で比べる（Lean の `predEq`）。連言は右に入れ子に正規化されており、
/// 月の範囲は `and` の二つの葉として現れる。
fn initial_domain(ty: &Ty) -> Result<InitialDomain<'_>, Undecided> {
    let Ty::Refined(refined) = ty else {
        return Ok(InitialDomain::Plain);
    };
    let base = refined.base();
    let pred = refined.pred();
    // 空の篩は基の型によらず値を持たない。
    if matches!(pred, Pred::False) {
        return Ok(InitialDomain::Empty);
    }
    if let Ty::Con(TyCon::Builtin(id), args, index) = base {
        // 範囲の添字を持つ型は Lean の `Ty.base` ではないので、篩を読まない形として扱う。
        let plain_index = *index == RangeIndex::TOP;
        if *id == B::INTEGER && args.is_empty() && plain_index && is_month_predicate(pred) {
            return Ok(InitialDomain::Month(base));
        }
        if *id == B::LIST && args.len() == 1 && plain_index {
            if is_nonempty_predicate(pred) {
                return Ok(InitialDomain::Nonempty(base));
            }
            if let Some(n) = length_predicate(pred) {
                if n < 0 {
                    return Ok(InitialDomain::LengthNegative(base));
                }
                let Ok(n) = usize::try_from(n) else {
                    return Err(Undecided);
                };
                if n > MAX_DOMAIN_LENGTH {
                    return Err(Undecided);
                }
                return Ok(InitialDomain::Length(base, n));
            }
        }
    }
    Ok(InitialDomain::Plain)
}

/// 篩で網羅と判定した `match` か（初期の領域が `Plain` でないか）。
///
/// 判定の木への変換は、この形の `match` と `bind` だけに値の届かない枝を許す。
/// `Plain` の `match` では、今までどおり行の無い枝を処理系の不具合にする。
pub(super) fn narrowed_domain(ty: &Ty) -> bool {
    match initial_domain(ty) {
        Ok(InitialDomain::Plain) | Err(Undecided) => false,
        Ok(_) => true,
    }
}

/// 月の範囲の述語 `1 <= v and v <= 12` か。
fn is_month_predicate(pred: &Pred) -> bool {
    let Pred::And(left, right) = pred else {
        return false;
    };
    matches!(
        (&**left, &**right),
        (
            Pred::Le(Term::Integer(1), Term::Var(TermVar::Bound(0))),
            Pred::Le(Term::Var(TermVar::Bound(0)), Term::Integer(12))
        )
    )
}

/// 非空のリストの述語 `0 < List.length(v)` か。
fn is_nonempty_predicate(pred: &Pred) -> bool {
    matches!(
        pred,
        Pred::Lt(Term::Integer(0), Term::Measure(Measure::ListLength, measured))
            if matches!(**measured, Term::Var(TermVar::Bound(0)))
    )
}

/// 長さの等号 `List.length(v) = n` の `n`。他の形は `None`。
fn length_predicate(pred: &Pred) -> Option<i128> {
    let Pred::Eq(Term::Measure(Measure::ListLength, measured), Term::Integer(n)) = pred else {
        return None;
    };
    matches!(**measured, Term::Var(TermVar::Bound(0))).then_some(*n)
}

impl<'a> InitialDomain<'a> {
    /// 行列の判定に渡す基の型。空の領域は値を持たないので `None`。
    ///
    /// 篩を読まない形は元の型（篩を含む）をそのまま使う。四つの形は Lean の
    /// `InitialDomain.baseType` と同じく基の型を使う。
    fn base_type(&self, ty: &'a Ty) -> Option<&'a Ty> {
        match self {
            Self::Plain => Some(ty),
            Self::Empty => None,
            Self::Month(base)
            | Self::Nonempty(base)
            | Self::Length(base, _)
            | Self::LengthNegative(base) => Some(*base),
        }
    }

    /// 初期の領域を表す問いのパターン（Lean の `InitialDomain.query`）。
    fn query(&self) -> Pat {
        match self {
            Self::Plain | Self::Empty => Pat::Wild,
            Self::Month(_) => month_pattern(),
            Self::Nonempty(_) => nonempty_pattern(),
            Self::Length(_, n) => exact_length_pattern(*n),
            Self::LengthNegative(_) => empty_list_pattern(),
        }
    }

    /// 候補のパターンを初期の領域へ制限する（Lean の `InitialDomain.target`）。
    ///
    /// `None` は、そのパターンが初期の領域の値を持たないことを示す。篩を読まない形は
    /// 元のパターンをそのまま返し、腕ごとの複製を作らない。
    fn target<'p>(&self, pat: &'p Pat) -> Option<Cow<'p, Pat>> {
        match self {
            Self::Plain => Some(Cow::Borrowed(pat)),
            Self::Empty | Self::LengthNegative(_) => None,
            Self::Month(_) => month_target(pat).map(Cow::Owned),
            Self::Nonempty(_) => nonempty_target(pat).map(Cow::Owned),
            Self::Length(_, n) => length_target(*n, pat).map(Cow::Owned),
        }
    }
}

/// 月の範囲のパターン（Lean の `monthPattern`）。
fn month_pattern() -> Pat {
    Pat::IntegerRange(1, 12)
}

/// 非空のリストのパターン `[_, ..]`（Lean の `headRestPattern`）。
fn nonempty_pattern() -> Pat {
    Pat::List {
        before: vec![Pat::Wild],
        rest: true,
        after: Vec::new(),
    }
}

/// 長さが `n` に等しいリストのパターン（Lean の `exactLengthPattern`）。
fn exact_length_pattern(n: usize) -> Pat {
    Pat::List {
        before: vec![Pat::Wild; n],
        rest: false,
        after: Vec::new(),
    }
}

/// 空のリストのパターン。
fn empty_list_pattern() -> Pat {
    Pat::List {
        before: Vec::new(),
        rest: false,
        after: Vec::new(),
    }
}

/// 月の初期の領域へ候補を制限する（Lean の `monthTarget`）。
fn month_target(pat: &Pat) -> Option<Pat> {
    match pat {
        Pat::Wild => Some(month_pattern()),
        Pat::Integer(n) => {
            if (1..=12).contains(n) {
                Some(pat.clone())
            } else {
                None
            }
        }
        Pat::IntegerRange(lo, hi) => {
            let lo = (*lo).max(1);
            let hi = (*hi).min(12);
            (lo <= hi).then_some(Pat::IntegerRange(lo, hi))
        }
        Pat::Character(_)
        | Pat::String(_)
        | Pat::Boolean(_)
        | Pat::Unit
        | Pat::Ctor { .. }
        | Pat::CharacterRange(..)
        | Pat::List { .. } => Some(pat.clone()),
    }
}

/// 非空のリストの初期の領域へ候補を制限する（Lean の `InitialDomain.target` の
/// `.nonempty` の枝）。
fn nonempty_target(pat: &Pat) -> Option<Pat> {
    match pat {
        Pat::Wild => Some(nonempty_pattern()),
        Pat::List {
            before,
            rest: false,
            after,
        } if before.is_empty() && after.is_empty() => None,
        Pat::List {
            before,
            rest: true,
            after,
        } if before.is_empty() && after.is_empty() => Some(nonempty_pattern()),
        Pat::Ctor { .. }
        | Pat::Integer(_)
        | Pat::Character(_)
        | Pat::String(_)
        | Pat::Boolean(_)
        | Pat::Unit
        | Pat::IntegerRange(..)
        | Pat::CharacterRange(..)
        | Pat::List { .. } => Some(pat.clone()),
    }
}

/// 長さ `n` の初期の領域へ候補を制限する（Lean の `InitialDomain.target` の
/// `.length` の枝）。制限した候補は長さを問いの形に合わせて埋める。
fn length_target(n: usize, pat: &Pat) -> Option<Pat> {
    match pat {
        Pat::Wild => Some(exact_length_pattern(n)),
        Pat::List {
            before,
            rest,
            after,
        } => {
            let count = before.len().saturating_add(after.len());
            let fits = if *rest { count <= n } else { count == n };
            if !fits {
                return None;
            }
            let mut args = before.clone();
            args.resize(n.saturating_sub(after.len()), Pat::Wild);
            args.extend(after.iter().cloned());
            Some(Pat::List {
                before: args,
                rest: false,
                after: Vec::new(),
            })
        }
        Pat::Character(_)
        | Pat::String(_)
        | Pat::Boolean(_)
        | Pat::Unit
        | Pat::Ctor { .. }
        | Pat::Integer(_)
        | Pat::IntegerRange(..)
        | Pat::CharacterRange(..) => Some(pat.clone()),
    }
}

/// 診断に添える欠けた腕の数の上限（設計書 02-10「Suggestions」）。
pub(super) const MAX_MISSING_ARMS: usize = 16;

/// 欠けた腕の書けるパターン（設計書 02-10「Suggestions」）。
#[derive(Clone, PartialEq, Debug)]
pub(super) struct MissingArms {
    /// 今のモジュールで書けるパターンを、足す順に並べたもの。前のパターンの後に足せば、
    /// どれも選ばれない腕にならない
    pub patterns: Vec<String>,
    /// 全てのパターンを足せば網羅するか。上限を超えたときと、追加の探索が予算に達したときは偽
    pub complete: bool,
}

/// 構成子とレコードの、今のモジュールから見える修飾の頭（`""`・`"G."`・`"Benitoite."`）を返す。
/// 構成子を書けない型（宣言のモジュールの外の `@opaque` 型、`import` していないモジュールの型、
/// 見えない型）は `None`。
pub(super) type ArmNames<'a> = dyn Fn(BindingId) -> Option<String> + 'a;

/// ソースの診断の判定。`MatchCheck` は公開の交換結果と同じ判定で、網羅しないときだけ、
/// 同じ予算の残りで欠けた腕を集める。集める探索は `MatchCheck::work` に数えない。
pub(super) fn check_match_diagnostic(
    scrutinee: &Ty,
    arms: &[ArmPats],
    adts: &AdtTable,
    view: &CoverageView,
    names: &ArmNames<'_>,
) -> Result<(MatchCheck, Option<MissingArms>), Undecided> {
    let mut search = Search::new(MAX_COVERAGE_WORK, view);
    search.concrete = true;
    let (mut checked, missing) = check_match_rows(scrutinee, arms, adts, &mut search)?;
    if matches!(scrutinee, Ty::Con(TyCon::Builtin(b), _, _) if *b == B::INTEGER) {
        for issue in &mut checked.issues {
            if let MatchIssue::NonExhaustive { witness, .. } = issue
                && witness == "_"
            {
                *witness = i64::MIN.to_string();
            }
        }
    }
    let missing =
        missing.map(|(rows, found)| missing_arms(scrutinee, rows, found, adts, &mut search, names));
    Ok((checked, missing))
}

// 最初の反例の後、書けるパターンを行に足して探し直し、上限まで欠けた形を集める。書けるパターンは
// 反例を含むので、足した行は前の行の覆わない値を必ず覆い、探索は同じ形を二度返さない。最初の反例で
// 網羅しないことは決まっているので、予算に達しても判定を止めず、そこまでの形を `complete: false` で返す。
fn missing_arms(
    scrutinee: &Ty,
    mut rows: Vec<Pat>,
    first: Found,
    adts: &AdtTable,
    search: &mut Search,
    names: &ArmNames<'_>,
) -> MissingArms {
    let Ok(domain) = initial_domain(scrutinee) else {
        return MissingArms {
            patterns: Vec::new(),
            complete: false,
        };
    };
    // 整数の値と範囲を書くのは、篩で狭めた頂上の領域（月）だけである。広い領域は `_` にする。
    let narrow = matches!(domain, InitialDomain::Month(_));
    let query = domain.query();
    let mut patterns = Vec::new();
    let mut found = first;
    let complete = loop {
        let (pat, text) = writable(&found, adts, names, narrow);
        patterns.push(text);
        rows.push(pat);
        let Some(base) = domain.base_type(scrutinee) else {
            break true;
        };
        match useful(base, &rows, &query, adts, search) {
            Ok(None) => break true,
            Ok(Some(_)) if patterns.len() >= MAX_MISSING_ARMS => break false,
            Ok(Some(next)) => found = next.found(),
            Err(Undecided) => break false,
        }
    };
    MissingArms { patterns, complete }
}

// 反例の構造から、今のモジュールで書けるパターンと、探し直すときに行に足すパターンを作る。
// 書けない形は `_` に丸める（丸めたパターンも反例を含む）。
fn writable(found: &Found, adts: &AdtTable, names: &ArmNames<'_>, narrow: bool) -> (Pat, String) {
    let wild = || (Pat::Wild, "_".to_owned());
    match found {
        Found::Any | Found::Future => wild(),
        Found::Boolean(v) => (Pat::Boolean(*v), v.to_string()),
        Found::Unit => (Pat::Unit, "()".to_owned()),
        Found::Integer(lo, hi) if narrow => {
            let (Ok(a), Ok(b)) = (i64::try_from(*lo), i64::try_from(*hi)) else {
                return wild();
            };
            if a == b {
                (Pat::Integer(a), a.to_string())
            } else {
                (Pat::IntegerRange(a, b), format!("{a}..{b}"))
            }
        }
        Found::Integer(..) => wild(),
        Found::Ctor { adt, tag, args } => {
            let Some(prefix) = names(*adt) else {
                return wild();
            };
            let Some(def) = adts.get(*adt) else {
                return wild();
            };
            let Some(ctor) = def.ctors.iter().find(|c| c.tag == *tag) else {
                return wild();
            };
            let parts = args
                .iter()
                .map(|arg| writable(arg, adts, names, false))
                .collect::<Vec<_>>();
            if def.record.is_some() && parts.iter().all(|(p, _)| matches!(p, Pat::Wild)) {
                return wild();
            }
            // 型の名前を省けるのは、名前の解決が型の名前で構成子を引く形だけである。`resolve/lookup.rs`
            // の `final_name` は、構成子の位置の data の名前を、構成子がただ一つで型と同じ名前のときだけ
            // その構成子に読み替える（判定の関数は数えない）。レコードは型の名前で引く。構成子が二つ
            // 以上の型の、型と同じ名前の構成子は `Node.Node(_)` と型の名前から書く。
            let name = if def.record.is_some() || (def.ctors.len() == 1 && def.name == ctor.name) {
                format!("{prefix}{}", ctor.name)
            } else {
                format!("{prefix}{}.{}", def.name, ctor.name)
            };
            let text = if let Some(fields) = &def.record {
                let values = fields
                    .iter()
                    .zip(&parts)
                    .map(|(f, (_, p))| format!("{}: {p}", f.name))
                    .collect::<Vec<_>>();
                format!("{name}({})", values.join(", "))
            } else if parts.is_empty() {
                name
            } else {
                let values = parts.iter().map(|(_, p)| p.as_str()).collect::<Vec<_>>();
                format!("{name}({})", values.join(", "))
            };
            let pat = Pat::Ctor {
                adt: *adt,
                tag: *tag,
                args: parts.into_iter().map(|(p, _)| p).collect(),
            };
            (pat, text)
        }
        Found::List {
            before,
            rest,
            after,
        } => {
            if *rest && before.is_empty() && after.is_empty() {
                return wild();
            }
            let before = before
                .iter()
                .map(|p| writable(p, adts, names, false))
                .collect::<Vec<_>>();
            let after = after
                .iter()
                .map(|p| writable(p, adts, names, false))
                .collect::<Vec<_>>();
            let mut texts = before.iter().map(|(_, t)| t.clone()).collect::<Vec<_>>();
            if *rest {
                texts.push("..".to_owned());
            }
            texts.extend(after.iter().map(|(_, t)| t.clone()));
            let pat = Pat::List {
                before: before.into_iter().map(|(p, _)| p).collect(),
                rest: *rest,
                after: after.into_iter().map(|(p, _)| p).collect(),
            };
            (pat, format!("[{}]", texts.join(", ")))
        }
    }
}

/// 一つの `match` を検査する。構成子の名前は型名で修飾し、同名の構成子とレコードは修飾しない。
pub fn check_match(
    scrutinee: &Ty,
    arms: &[ArmPats],
    adts: &AdtTable,
    view: &CoverageView,
) -> Result<MatchCheck, Undecided> {
    check_match_with(
        scrutinee,
        arms,
        adts,
        &mut Search::new(MAX_COVERAGE_WORK, view),
    )
}
fn check_match_with(
    scrutinee: &Ty,
    arms: &[ArmPats],
    adts: &AdtTable,
    search: &mut Search,
) -> Result<MatchCheck, Undecided> {
    check_match_rows(scrutinee, arms, adts, search).map(|(checked, _)| checked)
}
// 網羅しない `match` の、反例を探した行と最初の反例の構造。
type Unmatched = (Vec<Pat>, Found);

// 判定の結果と、網羅しないときは `Unmatched`。
fn check_match_rows(
    scrutinee: &Ty,
    arms: &[ArmPats],
    adts: &AdtTable,
    search: &mut Search,
) -> Result<(MatchCheck, Option<Unmatched>), Undecided> {
    let domain = initial_domain(scrutinee)?;
    let mut issues = Vec::new();
    let mut covering = Vec::new();
    let mut rows = Vec::new();
    for (arm, a) in arms.iter().enumerate() {
        let previous_len = rows.len();
        for (alt, pat) in a.alts.iter().enumerate() {
            // 初期の領域の値を持たないパターンは、先行の腕がなくても選ばれない。
            // 行にはそのまま積み、後の腕の被覆の判定から外さない。
            let covered = match (domain.target(pat), domain.base_type(scrutinee)) {
                (Some(target), Some(base)) => {
                    useful(base, &rows, target.as_ref(), adts, search)?.is_none()
                }
                (Some(_), None) | (None, _) => true,
            };
            if covered {
                let positions = covering_alternatives(scrutinee, arms, arm, alt, adts, search)?;
                let mut covered_by = positions
                    .iter()
                    .map(|(i, _)| *i)
                    .filter(|i| *i != arm)
                    .collect::<Vec<_>>();
                covered_by.sort_unstable();
                covered_by.dedup();
                covering.push(((arm, alt), positions));
                issues.push(MatchIssue::Unreachable {
                    arm,
                    alt,
                    covered_by,
                });
            }
            // 同じ分岐の前の選択肢はガードによらず後の選択肢を覆う（01-05「Unreachable branch checking」）。
            pattern_cost(std::iter::once(pat), search)?;
            rows.push(pat.clone());
        }
        if a.guarded {
            rows.truncate(previous_len);
        }
    }
    let witness = match domain.base_type(scrutinee) {
        Some(base) => useful(base, &rows, &domain.query(), adts, search)?,
        // 空の領域は値を持たないので、空の腕も網羅する。
        None => None,
    };
    let mut missing = None;
    if let Some(witness) = witness {
        let found = witness.found();
        issues.push(MatchIssue::NonExhaustive {
            witness: witness.text,
            future_types: witness.future_types,
        });
        missing = Some((rows, found));
    }
    Ok((
        MatchCheck {
            issues,
            covering,
            work: search.used,
        },
        missing,
    ))
}

/// 束縛の文の反例まで、一つの予算で一度だけ求める。
pub fn check_binding(
    ty: &Ty,
    pat: &Pat,
    adts: &AdtTable,
    view: &CoverageView,
) -> Result<BindingCheck, Undecided> {
    let mut search = Search::new(MAX_COVERAGE_WORK, view);
    let domain = initial_domain(ty)?;
    // 束縛の左辺も、照合する値の型の初期の領域で判定する（Lean の
    // `irrefutableWithView` は `domainReport` を読む）。空の領域はどのパターンも
    // 反例を持たない。
    let witness = match domain.base_type(ty) {
        Some(base) => useful(
            base,
            std::slice::from_ref(pat),
            &domain.query(),
            adts,
            &mut search,
        )?,
        None => None,
    };
    let future_types = witness
        .as_ref()
        .map(|w| w.future_types.clone())
        .unwrap_or_default();
    Ok(BindingCheck {
        witness: witness.map(|w| w.text),
        future_types,
        work: search.used,
    })
}

use crate::types::TyCon;

// 区間と長さも構成子と同じ特殊化で扱う。各列で行列と候補の両方から境界を求める
// （設計書 02-05「Post-body checks」）。
#[derive(Clone)]
enum Shape {
    Ctor {
        adt: BindingId,
        tag: u32,
        fields: Vec<Ty>,
    },
    Boolean(bool),
    Unit,
    Interval {
        character: bool,
        lo: i128,
        hi: i128,
    },
    String(String),
    Exact(usize, Ty),
    Long {
        min: usize,
        front: usize,
        back: usize,
        elem: Ty,
    },
    Future(BindingId),
    IntegerOther(i128),
    Other,
}
impl Shape {
    fn fields(&self) -> Vec<Ty> {
        match self {
            Self::Ctor { fields, .. } => fields.clone(),
            Self::Exact(n, t) => vec![t.clone(); *n],
            Self::Long {
                front, back, elem, ..
            } => vec![elem.clone(); front.saturating_add(*back)],
            Self::Boolean(_)
            | Self::Unit
            | Self::Interval { .. }
            | Self::String(_)
            | Self::Future(_)
            | Self::IntegerOther(_)
            | Self::Other => {
                vec![]
            }
        }
    }
    fn show(&self, args: &[String], adts: &AdtTable, concrete: bool) -> String {
        match self {
            Self::Ctor { adt, tag, .. } => {
                let Some(def) = adts.get(*adt) else {
                    return "_".into();
                };
                let Some(ctor) = def.ctors.iter().find(|c| c.tag == *tag) else {
                    return "_".into();
                };
                let name = if def.record.is_some() || def.name == ctor.name {
                    ctor.name.clone()
                } else {
                    format!("{}.{}", def.name, ctor.name)
                };
                if let Some(fields) = &def.record {
                    let values = fields
                        .iter()
                        .zip(args)
                        .map(|(f, p)| format!("{}: {p}", f.name))
                        .collect::<Vec<_>>();
                    format!("{name}({})", values.join(", "))
                } else if args.is_empty() {
                    name
                } else {
                    format!("{name}({})", args.join(", "))
                }
            }
            Self::Future(id) => {
                let Some(def) = adts.get(*id) else {
                    return "_".into();
                };
                super::text::future_shape(&def.name, def.record.is_some())
            }
            Self::Boolean(v) => v.to_string(),
            Self::Unit => "()".into(),
            Self::Exact(_, _) => format!("[{}]", args.join(", ")),
            Self::Long {
                min, front, back, ..
            } => {
                if *min == 0 {
                    return "[..]".into();
                }
                let mut parts = args.iter().take(*front).cloned().collect::<Vec<_>>();
                parts.resize((*front).max(min.saturating_sub(*back)), "_".into());
                parts.push("..".into());
                parts.extend(args.iter().skip(*front).cloned());
                format!("[{}]", parts.join(", "))
            }
            Self::Interval {
                character: true,
                lo,
                hi,
            } => u32::try_from(*lo)
                .ok()
                .and_then(char::from_u32)
                .filter(|_| lo <= hi)
                .map(show_character)
                .unwrap_or_else(|| "_".into()),
            Self::IntegerOther(lo)
            | Self::Interval {
                character: false,
                lo,
                ..
            } if concrete => lo.to_string(),
            Self::IntegerOther(_)
            | Self::Interval {
                character: false, ..
            }
            | Self::String(_)
            | Self::Other => "_".into(),
        }
    }
}
fn interval(p: &Pat) -> Option<(i128, i128)> {
    match p {
        Pat::Integer(v) => Some((i128::from(*v), i128::from(*v))),
        Pat::IntegerRange(a, b) => Some((i128::from(*a), i128::from(*b))),
        Pat::Character(v) => Some((i128::from(u32::from(*v)), i128::from(u32::from(*v)))),
        Pat::CharacterRange(a, b) => Some((i128::from(u32::from(*a)), i128::from(u32::from(*b)))),
        Pat::Wild
        | Pat::Ctor { .. }
        | Pat::String(_)
        | Pat::Boolean(_)
        | Pat::Unit
        | Pat::List { .. } => None,
    }
}
fn shapes(
    ty: &Ty,
    column: &[&Pat],
    adts: &AdtTable,
    search: &mut Search,
) -> Result<Option<Vec<Shape>>, Undecided> {
    search.enumerate(column.len().saturating_add(1))?;
    Ok(Some(match ty {
        Ty::Con(TyCon::Adt(id), args, _) => {
            let Some(d) = adts.get(*id) else {
                return Ok(Some(vec![Shape::Other]));
            };
            let mut result = Vec::new();
            search.enumerate(d.ctors.len().saturating_add(1))?;
            for c in &d.ctors {
                result.push(Shape::Ctor {
                    adt: *id,
                    tag: c.tag,
                    fields: match adts.field_types(*id, c.tag, args) {
                        Some(fields) => fields,
                        None => return Ok(None),
                    },
                });
            }
            if search.view.contains(id) {
                result.push(Shape::Future(*id));
            }
            result
        }
        Ty::Con(TyCon::Builtin(b), _, _) if *b == B::BOOLEAN => {
            vec![Shape::Boolean(true), Shape::Boolean(false)]
        }
        Ty::Con(TyCon::Builtin(b), _, _) if *b == B::UNIT => vec![Shape::Unit],
        Ty::Con(TyCon::Builtin(b), _, _) if *b == B::INTEGER || *b == B::CHARACTER => {
            let character = *b == B::CHARACTER;
            // 整列した端点を一度だけ走査し、各最小区間の被覆を活動区間数で求める。
            // max64+1 は i128 のまま保ち、Integer の値へ戻さない（02-05「Post-body checks」）。
            search.enumerate(column.len().saturating_mul(2).saturating_add(4))?;
            let mut events = Vec::new();
            for p in column {
                if let Some((lo, hi)) = interval(p) {
                    events.push((lo, 1i128));
                    events.push((hi.saturating_add(1), -1i128));
                }
            }
            let (min, domain_end) = if character {
                (0, 0x110000)
            } else {
                (i128::from(i64::MIN), i128::from(i64::MAX).saturating_add(1))
            };
            events.extend([(min, 0), (domain_end, 0)]);
            if character {
                events.extend([(0xd800, 0), (0xe000, 0)]);
            }
            let mut comparisons = 0usize;
            events.sort_unstable_by(|a, b| {
                comparisons = comparisons.saturating_add(1);
                a.0.cmp(&b.0)
            });
            search.enumerate(comparisons)?;
            let mut result = Vec::new();
            let mut other = None;
            let mut active = 0i128;
            let mut i = 0usize;
            while let Some((lo, _)) = events.get(i).copied() {
                while let Some((at, delta)) = events.get(i) {
                    if *at != lo {
                        break;
                    }
                    search.enumerate(1)?;
                    active = active.saturating_add(*delta);
                    i = i.saturating_add(1);
                }
                let Some((end, _)) = events.get(i).copied() else {
                    break;
                };
                let hi = end.saturating_sub(1);
                if lo < min || hi >= domain_end || (character && (0xd800..0xe000).contains(&lo)) {
                    continue;
                }
                if character || active > 0 {
                    search.enumerate(1)?;
                    result.push(Shape::Interval { character, lo, hi });
                } else if other.is_none() {
                    other = Some(lo);
                }
            }
            if let Some(lo) = other {
                search.enumerate(1)?;
                result.insert(0, Shape::IntegerOther(lo));
            }
            result
        }
        Ty::Con(TyCon::Builtin(b), _, _) if *b == B::STRING => {
            let mut result = vec![Shape::Other];
            let mut seen = HashSet::new();
            for p in column {
                if let Pat::String(s) = p {
                    search.enumerate(s.len().saturating_add(1))?;
                    if seen.insert(s.as_str()) {
                        search.enumerate(s.len().saturating_add(1))?;
                        result.push(Shape::String(s.clone()));
                    }
                }
            }
            result
        }
        Ty::Con(TyCon::Builtin(b), args, _) if *b == B::LIST => {
            let elem = args.first().cloned().unwrap_or(Ty::Param(0));
            let (mut exact_end, mut front, mut back) = (0, 0, 0);
            for p in column {
                if let Pat::List {
                    before,
                    rest,
                    after,
                } = p
                {
                    if *rest {
                        front = front.max(before.len());
                        back = back.max(after.len());
                    } else {
                        exact_end = exact_end
                            .max(before.len().saturating_add(after.len()).saturating_add(1));
                    }
                }
            }
            let min = exact_end.max(front.saturating_add(back));
            search.enumerate(min.saturating_add(1))?;
            let mut result = (0..min)
                .map(|k| Shape::Exact(k, elem.clone()))
                .collect::<Vec<_>>();
            result.push(Shape::Long {
                min,
                front,
                back,
                elem,
            });
            result
        }
        // パターンの形は基の型で決まる。
        Ty::Refined(r) => return shapes(r.base(), column, adts, search),
        Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => {
            vec![Shape::Other]
        }
    }))
}
fn budget_specialize(
    p: &Pat,
    shape: &Shape,
    search: &mut Search,
) -> Result<Option<Vec<Pat>>, Undecided> {
    pattern_cost(std::iter::once(p), search)?;
    let arity = match shape {
        Shape::Ctor { fields, .. } => fields.len(),
        Shape::Exact(n, _) => *n,
        Shape::Long { front, back, .. } => front.saturating_add(*back),
        Shape::Boolean(_)
        | Shape::Unit
        | Shape::Interval { .. }
        | Shape::String(_)
        | Shape::Future(_)
        | Shape::IntegerOther(_)
        | Shape::Other => 0,
    };
    search.enumerate(arity)?;
    Ok(specialize(p, shape))
}
fn specialize(p: &Pat, shape: &Shape) -> Option<Vec<Pat>> {
    if matches!(p, Pat::Wild) {
        return Some(vec![Pat::Wild; shape.fields().len()]);
    }
    match (p, shape) {
        (Pat::Ctor { adt, tag, args }, Shape::Ctor { adt: a, tag: t, .. })
            if adt == a && tag == t =>
        {
            Some(args.clone())
        }
        (Pat::Boolean(a), Shape::Boolean(b)) if a == b => Some(vec![]),
        (Pat::Unit, Shape::Unit) => Some(vec![]),
        (p, Shape::Interval { lo, hi, .. })
            if interval(p).is_some_and(|(a, b)| a <= *lo && *hi <= b) =>
        {
            Some(vec![])
        }
        (Pat::String(a), Shape::String(b)) if a == b => Some(vec![]),
        (
            Pat::List {
                before,
                rest,
                after,
            },
            Shape::Exact(n, _),
        ) => {
            let count = before.len().saturating_add(after.len());
            if (*rest && count <= *n) || (!*rest && count == *n) {
                let mut args = before.clone();
                args.resize(n.saturating_sub(after.len()), Pat::Wild);
                args.extend(after.clone());
                Some(args)
            } else {
                None
            }
        }
        (
            Pat::List {
                before,
                rest: true,
                after,
            },
            Shape::Long {
                min, front, back, ..
            },
        ) if before.len().saturating_add(after.len()) <= *min => {
            let mut args = before.clone();
            args.resize(
                front.saturating_add(*back).saturating_sub(after.len()),
                Pat::Wild,
            );
            args.extend(after.clone());
            Some(args)
        }
        _ => None,
    }
}
fn useful(
    ty: &Ty,
    rows: &[Pat],
    pat: &Pat,
    adts: &AdtTable,
    search: &mut Search,
) -> Result<Option<Witness>, Undecided> {
    search.charge(rows.len())?;
    pattern_cost(rows.iter().chain(std::iter::once(pat)), search)?;
    let input = SearchInput {
        types: vec![ty.clone()],
        matrix: rows.iter().map(|p| vec![p.clone()]).collect(),
        query: vec![pat.clone()],
    };
    Ok(usefulness(input, adts, search)?.and_then(|v| v.into_iter().next()))
}

struct SearchInput {
    types: Vec<Ty>,
    matrix: Vec<Vec<Pat>>,
    query: Vec<Pat>,
}
impl SearchInput {
    fn fallback(&self, adts: &AdtTable) -> Option<Vec<Witness>> {
        let mut witnesses = self.fallback_texts(adts);
        // 構造は表示の文を作った後に別に作り、深いパターンを表示する再帰の枠を大きくしない。
        for (witness, p) in witnesses.iter_mut().zip(&self.query) {
            let found = Found::from_pat(p, MAX_FOUND_DEPTH);
            witness.depth = found.depth();
            witness.found = boxed(found);
        }
        Some(witnesses)
    }
    fn fallback_texts(&self, adts: &AdtTable) -> Vec<Witness> {
        {
            self.query
                .iter()
                .map(|p| {
                    let text = show_pattern(p, adts);
                    let mut pending = vec![p];
                    let mut cells = 0usize;
                    while let Some(p) = pending.pop() {
                        cells = cells.saturating_add(1);
                        match p {
                            Pat::Ctor { args, .. } => pending.extend(args),
                            Pat::List { before, after, .. } => {
                                pending.extend(before);
                                pending.extend(after);
                            }
                            Pat::Wild
                            | Pat::Integer(_)
                            | Pat::Character(_)
                            | Pat::String(_)
                            | Pat::Boolean(_)
                            | Pat::Unit
                            | Pat::IntegerRange(..)
                            | Pat::CharacterRange(..) => {}
                        }
                    }
                    Witness {
                        text,
                        cells,
                        future_types: BTreeSet::new(),
                        found: None,
                        depth: 0,
                    }
                })
                .collect::<Vec<_>>()
        }
    }
}
struct Branches {
    key: Option<Box<SearchKey>>,
    input: SearchInput,
    shapes: std::vec::IntoIter<Shape>,
    specialized: bool,
}
enum Continue {
    Wild(usize),
    Branch {
        branches: Box<Branches>,
        shape: Shape,
        arity: usize,
    },
}
enum Step {
    Done(Option<Vec<Witness>>),
    Descend(SearchInput, Continue),
}

fn usefulness(
    input: SearchInput,
    adts: &AdtTable,
    search: &mut Search,
) -> Result<Option<Vec<Witness>>, Undecided> {
    // 再帰の戻り先を明示したスタックに置く。深い構成子やリストでも、鍵の複製と
    // ハッシュの再帰を探索の再帰と重ねない（07-03「Test design principles」の深い入力）。
    let mut pending = Vec::new();
    let mut step = enter(input, adts, search)?;
    loop {
        match step {
            Step::Descend(input, continuation) => {
                pending.push(continuation);
                step = enter(input, adts, search)?;
            }
            Step::Done(result) => {
                let Some(continuation) = pending.pop() else {
                    return Ok(result);
                };
                step = match continuation {
                    Continue::Wild(count) => {
                        let result = result.map(|result| {
                            let mut witness = vec!["_".into(); count];
                            witness.extend(result);
                            witness
                        });
                        Step::Done(result)
                    }
                    Continue::Branch {
                        branches,
                        shape,
                        arity,
                    } => {
                        if let Some(result) = result {
                            let tail_len = branches.input.query.len().saturating_sub(1);
                            let witness = if result.len() == arity.saturating_add(tail_len) {
                                if let Some((fields, rest)) = result.split_at_checked(arity) {
                                    let text = shape.show(
                                        &fields.iter().map(|w| w.text.clone()).collect::<Vec<_>>(),
                                        adts,
                                        search.concrete,
                                    );
                                    let mut future_types = fields
                                        .iter()
                                        .flat_map(|w| w.future_types.iter().copied())
                                        .collect::<BTreeSet<_>>();
                                    if let Shape::Future(id) = shape {
                                        future_types.insert(id);
                                    }
                                    let cells = fields
                                        .iter()
                                        .fold(1usize, |n, w| n.saturating_add(w.cells));
                                    let cells = if let Shape::Long {
                                        min, front, back, ..
                                    } = &shape
                                    {
                                        cells.saturating_add(
                                            min.saturating_sub(front.saturating_add(*back)),
                                        )
                                    } else {
                                        cells
                                    };
                                    let (found, depth) = Found::from_shape(&shape, fields);
                                    let mut witness = vec![Witness {
                                        text,
                                        future_types,
                                        cells,
                                        found,
                                        depth,
                                    }];
                                    witness.extend_from_slice(rest);
                                    Some(witness)
                                } else {
                                    branches.input.fallback(adts)
                                }
                            } else {
                                branches.input.fallback(adts)
                            };
                            Step::Done(search.finish(branches.key, witness)?)
                        } else {
                            next_branch(*branches, adts, search)?
                        }
                    }
                };
            }
        }
    }
}
fn enter(mut input: SearchInput, adts: &AdtTable, search: &mut Search) -> Result<Step, Undecided> {
    search.charge(1)?;
    // Lean の usefulFuel と同じく、長さの違う行を被覆と記憶の判定より先に除く。
    input.matrix.retain(|row| row.len() == input.query.len());
    // 不整合は有用の側に倒し、問いの形を返す（02-05「Post-body checks」）。
    if input.types.len() != input.query.len() {
        return Ok(Step::Done(input.fallback(adts)));
    }
    if input
        .matrix
        .iter()
        .any(|row| row.iter().all(|p| matches!(p, Pat::Wild)))
    {
        return Ok(Step::Done(None));
    }
    let (Some(q), Some(ty)) = (input.query.first(), input.types.first()) else {
        return Ok(Step::Done(input.fallback(adts)));
    };
    if input.matrix.is_empty() {
        return Ok(Step::Done(input.fallback(adts)));
    }
    // ワイルドカードだけの先頭の列は、連続する分を一度に落とす。
    // 行列の残りを複製するのは一回だけであり、作るセルをすべて先に数える。
    let wild_columns = input
        .query
        .iter()
        .enumerate()
        .take_while(|(i, p)| {
            matches!(p, Pat::Wild)
                && input
                    .matrix
                    .iter()
                    .all(|row| matches!(row.get(*i), Some(Pat::Wild)))
        })
        .count();
    if wild_columns > 0 {
        search.charge(input.matrix.iter().fold(0usize, |n, row| {
            n.saturating_add(row.len().saturating_sub(wild_columns))
        }))?;
        let matrix = input
            .matrix
            .iter()
            .map(|row| row.iter().skip(wild_columns).cloned().collect())
            .collect::<Vec<_>>();
        return Ok(Step::Descend(
            SearchInput {
                types: input.types.into_iter().skip(wild_columns).collect(),
                query: input.query.into_iter().skip(wild_columns).collect(),
                matrix,
            },
            Continue::Wild(wild_columns),
        ));
    }
    let column = input
        .matrix
        .iter()
        .filter_map(|row| row.first())
        .chain(std::iter::once(q))
        .collect::<Vec<_>>();
    let Some(shapes) = shapes(ty, &column, adts, search)? else {
        return Ok(Step::Done(input.fallback(adts)));
    };
    // 記憶は構成子で分ける段の入力だけに持つ。検索のための複製も、表で再利用
    // できた場合を含めて数える（型の並びと問いのセルも含む）。
    let key = if search.memo.is_some() {
        search.matrix(&input.matrix)?;
        search.charge(input.types.len().saturating_add(input.query.len()))?;
        let (cells, bytes) = search.key_cost(&input.types, &input.matrix, &input.query)?;
        let mut hasher = DefaultHasher::new();
        input.types.hash(&mut hasher);
        input.matrix.hash(&mut hasher);
        input.query.hash(&mut hasher);
        let hash = hasher.finish();
        let mut found = None;
        if let Some(bucket) = search.memo.as_ref().and_then(|memo| memo.get(&hash)) {
            // 衝突しても構造の等値で照合する。比較の走査も複製前に計上する。
            let work = cells.saturating_add(bytes).saturating_mul(bucket.len());
            debit(&mut search.enum_work, work, MAX_COVERAGE_ENUM_WORK)?;
            found = bucket
                .iter()
                .find(|entry| {
                    entry.key.types == input.types
                        && entry.key.matrix == input.matrix
                        && entry.key.query == input.query
                })
                .map(|entry| entry.result.clone());
        }
        if let Some(result) = found {
            return Ok(Step::Done(result));
        }
        search.retain(cells, bytes)?;
        Some(Box::new(SearchKey {
            hash,
            types: input.types.clone(),
            matrix: input.matrix.clone(),
            query: input.query.clone(),
        }))
    } else {
        None
    };
    next_branch(
        Branches {
            key,
            input,
            shapes: shapes.into_iter(),
            specialized: false,
        },
        adts,
        search,
    )
}
fn next_branch(
    mut branches: Branches,
    adts: &AdtTable,
    search: &mut Search,
) -> Result<Step, Undecided> {
    for shape in branches.shapes.by_ref() {
        let Some(q) = branches.input.query.first() else {
            break;
        };
        let Some(mut query) = budget_specialize(q, &shape, search)? else {
            continue;
        };
        branches.specialized = true;
        query.extend(branches.input.query.iter().skip(1).cloned());
        let mut matrix = Vec::new();
        for row in &branches.input.matrix {
            let Some(first) = row.first() else {
                continue;
            };
            let Some(mut specialized) = budget_specialize(first, &shape, search)? else {
                continue;
            };
            // 行全体を複製する前に数える。予算に当たる行があれば、その先の行を作らない。
            search.charge(
                specialized
                    .len()
                    .saturating_add(row.len().saturating_sub(1)),
            )?;
            specialized.extend(row.iter().skip(1).cloned());
            matrix.push(specialized);
        }
        let mut types = shape.fields();
        let arity = types.len();
        types.extend(branches.input.types.iter().skip(1).cloned());
        return Ok(Step::Descend(
            SearchInput {
                types,
                matrix,
                query,
            },
            Continue::Branch {
                branches: Box::new(branches),
                shape,
                arity,
            },
        ));
    }
    let result =
        if !branches.specialized && !matches!(branches.input.query.first(), Some(Pat::Wild)) {
            branches.input.fallback(adts)
        } else {
            None
        };
    Ok(Step::Done(search.finish(branches.key, result)?))
}
fn show_character(c: char) -> String {
    let body = match c {
        '\n' => "\\n".into(),
        '\r' => "\\r".into(),
        '\t' => "\\t".into(),
        '\\' => "\\\\".into(),
        '\'' => "\\'".into(),
        ' '..='~' => c.to_string(),
        _ => format!("\\u{{{:x}}}", u32::from(c)),
    };
    format!("'{body}'")
}
fn show_pattern(p: &Pat, adts: &AdtTable) -> String {
    match p {
        Pat::Ctor { adt, tag, args } => Shape::Ctor {
            adt: *adt,
            tag: *tag,
            fields: vec![],
        }
        .show(
            &args
                .iter()
                .map(|p| show_pattern(p, adts))
                .collect::<Vec<_>>(),
            adts,
            false,
        ),
        Pat::Boolean(v) => v.to_string(),
        Pat::Unit => "()".into(),
        Pat::List {
            before,
            rest,
            after,
        } => {
            let mut parts = before
                .iter()
                .map(|p| show_pattern(p, adts))
                .collect::<Vec<_>>();
            if *rest {
                parts.push("..".into());
            }
            parts.extend(after.iter().map(|p| show_pattern(p, adts)));
            format!("[{}]", parts.join(", "))
        }
        Pat::Character(c) | Pat::CharacterRange(c, _) => show_character(*c),
        Pat::Wild | Pat::Integer(_) | Pat::String(_) | Pat::IntegerRange(..) => "_".into(),
    }
}
fn overlaps(
    ty: &Ty,
    a: &Pat,
    b: &Pat,
    adts: &AdtTable,
    search: &mut Search,
) -> Result<bool, Undecided> {
    search.charge(1)?;
    if matches!(a, Pat::Wild) || matches!(b, Pat::Wild) {
        return Ok(true);
    }
    if let Some(shapes) = shapes(ty, &[a, b], adts, search)? {
        for shape in shapes {
            let (Some(xs), Some(ys)) = (
                budget_specialize(a, &shape, search)?,
                budget_specialize(b, &shape, search)?,
            ) else {
                continue;
            };
            if xs.len() != ys.len() {
                continue;
            }
            let mut all = true;
            for (t, (x, y)) in shape.fields().iter().zip(xs.iter().zip(&ys)) {
                if !overlaps(t, x, y, adts, search)? {
                    all = false;
                    break;
                }
            }
            if all {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
/// 補助の位置は分岐の番号だけでは足りないので、選択肢の単位で求める。
fn covering_alternatives(
    ty: &Ty,
    arms: &[ArmPats],
    arm: usize,
    alt: usize,
    adts: &AdtTable,
    search: &mut Search,
) -> Result<Vec<(usize, usize)>, Undecided> {
    let Some(target) = arms.get(arm).and_then(|a| a.alts.get(alt)) else {
        return Ok(vec![]);
    };
    // 初期の領域の値を持たない候補は、先行の腕がなくても選ばれない。
    let domain = initial_domain(ty)?;
    let Some(base) = domain.base_type(ty) else {
        return Ok(vec![]);
    };
    let Some(target) = domain.target(target) else {
        return Ok(vec![]);
    };
    let previous = arms
        .iter()
        .enumerate()
        .take(arm.saturating_add(1))
        .filter(|(i, a)| *i == arm || !a.guarded)
        .flat_map(|(i, a)| {
            a.alts
                .iter()
                .enumerate()
                .take(if i == arm { alt } else { a.alts.len() })
                .map(move |(j, p)| ((i, j), p))
        })
        .collect::<Vec<_>>();
    for (position, p) in &previous {
        if useful(
            base,
            std::slice::from_ref(*p),
            target.as_ref(),
            adts,
            search,
        )?
        .is_none()
        {
            return Ok(vec![*position]);
        }
    }
    let mut rows = vec![];
    for (k, (_, p)) in previous.iter().enumerate() {
        rows.push((*p).clone());
        if useful(base, &rows, target.as_ref(), adts, search)?.is_none() {
            let mut positions = vec![];
            for (position, p) in previous.iter().take(k.saturating_add(1)) {
                if overlaps(base, p, target.as_ref(), adts, search)? {
                    positions.push(*position);
                }
            }
            return Ok(positions);
        }
    }
    Ok(vec![])
}

#[cfg(test)]
mod tests {
    // 公開の判定 API の契約を表で確かめる。型検査の例だけでは、合成による被覆の
    // 最小の接頭辞と、長さごとの前後の要素の対応の誤りを区別できない。
    // 期待値を独立に書き、本番の差し込み口を増やさない（設計書 07-03「Test design principles」）。
    #![allow(
        clippy::unwrap_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]
    use super::*;
    use crate::base::ModuleId;
    use crate::types::{AdtDef, CtorDef, TypeSummary};

    #[test]
    fn coverage_views_follow_package_identity_and_type_flags() {
        use crate::modules::{ModuleInfo, ModuleKind, ModulePath};

        // 型表の指定から作者/外部を区別する判定 API の契約を確かめる。
        // 表示名は全型で同じにして、名前から所属や record を推測する退行を防ぐ。
        let modules = ModuleTable {
            modules: [
                (ModuleKind::Entry, "Main"),
                (ModuleKind::User, "Words.Use"),
                (ModuleKind::Prelude, "Benitoite.Integer"),
                (ModuleKind::Stdlib, "Benitoite.Json"),
                (ModuleKind::Package, "Words.Kinds"),
                (ModuleKind::Package, "Words.Use"),
                (ModuleKind::Package, "Other.Kinds"),
                (ModuleKind::Config, "Main"),
                (ModuleKind::PackageConfig, "Words"),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (kind, name))| ModuleInfo {
                id: ModuleId(u32::try_from(i).unwrap()),
                name: ModulePath(name.split('.').map(str::to_owned).collect()),
                kind,
                imports: vec![],
                internal_dependencies: vec![],
            })
            .collect(),
        };
        let mut adts = AdtTable::default();
        for i in 0..8 {
            let binding = BindingId(i);
            adts.adts.insert(
                binding,
                AdtDef {
                    binding,
                    name: "Kind".into(),
                    module: ModuleId(if i == 7 { 0 } else { i }),
                    extensible: false,
                    type_params: vec![],
                    ctors: vec![],
                    record: (i == 3).then(Vec::new),
                    eq_summary: TypeSummary::default(),
                    key_summary: TypeSummary::default(),
                },
            );
        }
        assert!(coverage_view(&modules, &adts, ModuleId(0)).is_empty());
        for i in 0..7 {
            let mut adt = adts.adts.get(BindingId(i)).unwrap().clone();
            adt.extensible = true;
            adts.adts.insert(BindingId(i), adt);
        }
        for (module, expected) in [
            (0, vec![2, 3, 4, 5, 6]),
            (1, vec![2, 3, 4, 5, 6]),
            (2, vec![0, 1, 4, 5, 6]),
            (3, vec![0, 1, 4, 5, 6]),
            (4, vec![0, 1, 2, 3, 6]),
            (5, vec![0, 1, 2, 3, 6]),
            (6, vec![0, 1, 2, 3, 4, 5]),
            (7, vec![0, 1, 2, 3, 4, 5, 6]),
            (8, vec![0, 1, 2, 3, 4, 5, 6]),
            (u32::MAX, vec![0, 1, 2, 3, 4, 5, 6]),
        ] {
            assert_eq!(
                coverage_view(&modules, &adts, ModuleId(module)),
                expected.into_iter().map(BindingId).collect(),
                "module {module}"
            );
        }
    }

    fn builtin(b: B) -> Ty {
        Ty::Con(
            TyCon::Builtin(b),
            vec![],
            crate::types::builtin::RangeIndex::TOP,
        )
    }
    fn arm(p: Pat) -> ArmPats {
        ArmPats {
            alts: vec![p],
            guarded: false,
        }
    }
    fn list(before: Vec<Pat>, rest: bool, after: Vec<Pat>) -> Pat {
        Pat::List {
            before,
            rest,
            after,
        }
    }
    fn missing(witness: &str) -> MatchIssue {
        MatchIssue::NonExhaustive {
            future_types: BTreeSet::new(),
            witness: witness.into(),
        }
    }
    fn unreachable(arm: usize, alt: usize, covered_by: &[usize]) -> MatchIssue {
        MatchIssue::Unreachable {
            arm,
            alt,
            covered_by: covered_by.into(),
        }
    }
    #[test]
    fn finite_and_open_types_have_the_specified_coverage() {
        let table = AdtTable::default();
        for (ty, arms, expected) in [
            (
                builtin(B::BOOLEAN),
                vec![arm(Pat::Boolean(true)), arm(Pat::Boolean(false))],
                vec![],
            ),
            (
                builtin(B::BOOLEAN),
                vec![arm(Pat::Boolean(true))],
                vec![missing("false")],
            ),
            (
                builtin(B::UNIT),
                vec![arm(Pat::Unit), arm(Pat::Wild)],
                vec![unreachable(1, 0, &[0])],
            ),
            (
                builtin(B::INTEGER),
                vec![arm(Pat::IntegerRange(i64::MIN, i64::MAX))],
                vec![],
            ),
            (
                builtin(B::CHARACTER),
                vec![arm(Pat::CharacterRange('\0', '\u{10ffff}'))],
                vec![],
            ),
            (
                builtin(B::STRING),
                vec![arm(Pat::String("a".into())), arm(Pat::String("a".into()))],
                vec![unreachable(1, 0, &[0]), missing("_")],
            ),
            (builtin(B::FLOAT), vec![arm(Pat::Wild)], vec![]),
            (Ty::Param(0), vec![arm(Pat::Wild)], vec![]),
        ] {
            assert_eq!(checked_issues(&ty, &arms, &table), expected);
        }
        assert!(
            check_binding(&builtin(B::UNIT), &Pat::Unit, &table, &CoverageView::new())
                .unwrap()
                .witness
                .is_none()
        );
        assert!(
            check_binding(
                &builtin(B::BOOLEAN),
                &Pat::Boolean(true),
                &table,
                &CoverageView::new()
            )
            .unwrap()
            .witness
            .is_some()
        );
    }
    // 文字全域の有用性と実在する反例を、公開の判定 API で確かめる。
    #[test]
    fn character_domain_partition_and_witnesses() {
        let table = AdtTable::default();
        let ty = builtin(B::CHARACTER);
        let full = Pat::CharacterRange('\0', '\u{10ffff}');
        for (arms, expected) in [
            (vec![arm(full.clone())], vec![]),
            (
                vec![
                    arm(Pat::CharacterRange('\0', '\u{d7ff}')),
                    arm(Pat::CharacterRange('\u{e000}', '\u{10ffff}')),
                ],
                vec![],
            ),
            (
                vec![
                    arm(Pat::Character('\0')),
                    arm(Pat::CharacterRange('\u{1}', '\u{10ffff}')),
                ],
                vec![],
            ),
            (
                vec![arm(full.clone()), arm(Pat::Wild)],
                vec![unreachable(1, 0, &[0])],
            ),
            (
                vec![ArmPats {
                    alts: vec![full.clone(), Pat::Character('a')],
                    guarded: false,
                }],
                vec![unreachable(0, 1, &[])],
            ),
            (
                vec![ArmPats {
                    alts: vec![full.clone()],
                    guarded: true,
                }],
                vec![missing("_")],
            ),
        ] {
            assert_eq!(checked_issues(&ty, &arms, &table), expected);
        }
        assert!(
            check_binding(&ty, &full, &table, &CoverageView::new())
                .unwrap()
                .witness
                .is_none()
        );
        for (c, shown) in [
            ('\0', "'\\u{0}'"),
            ('a', "'a'"),
            ('\n', "'\\n'"),
            ('\r', "'\\r'"),
            ('\t', "'\\t'"),
            ('\\', "'\\\\'"),
            ('\'', "'\\''"),
            ('\u{e000}', "'\\u{e000}'"),
            ('\u{10ffff}', "'\\u{10ffff}'"),
        ] {
            let n = u32::from(c);
            let mut arms = vec![];
            if let Some(lo) = n
                .checked_sub(1)
                .and_then(char::from_u32)
                .or_else(|| (n == 0xe000).then_some('\u{d7ff}'))
            {
                arms.push(arm(Pat::CharacterRange('\0', lo)));
            }
            if let Some(hi) = n.checked_add(1).and_then(char::from_u32) {
                arms.push(arm(Pat::CharacterRange(hi, '\u{10ffff}')));
            }
            assert_eq!(checked_issues(&ty, &arms, &table), vec![missing(shown)]);
        }
    }

    #[test]
    fn intervals_choose_single_cover_before_minimal_joint_cover() {
        let table = AdtTable::default();
        let ty = builtin(B::INTEGER);
        for (pats, expected) in [
            (
                vec![
                    Pat::IntegerRange(1, 5),
                    Pat::IntegerRange(6, 10),
                    Pat::IntegerRange(1, 10),
                    Pat::Wild,
                ],
                vec![unreachable(2, 0, &[0, 1])],
            ),
            (
                vec![
                    Pat::Integer(99),
                    Pat::IntegerRange(1, 5),
                    Pat::IntegerRange(6, 10),
                    Pat::IntegerRange(1, 10),
                    Pat::Wild,
                ],
                vec![unreachable(3, 0, &[1, 2])],
            ),
            (
                vec![
                    Pat::IntegerRange(1, 5),
                    Pat::IntegerRange(6, 10),
                    Pat::IntegerRange(1, 20),
                    Pat::IntegerRange(1, 10),
                    Pat::Wild,
                ],
                vec![unreachable(3, 0, &[2])],
            ),
            (
                vec![
                    Pat::IntegerRange(i64::MIN, 0),
                    Pat::IntegerRange(1, i64::MAX),
                    Pat::IntegerRange(i64::MIN, i64::MAX),
                    Pat::Wild,
                ],
                vec![unreachable(2, 0, &[0, 1]), unreachable(3, 0, &[2])],
            ),
            (
                vec![Pat::IntegerRange(1, 5), Pat::IntegerRange(5, 10), Pat::Wild],
                vec![],
            ),
        ] {
            assert_eq!(
                checked_issues(&ty, &pats.into_iter().map(arm).collect::<Vec<_>>(), &table),
                expected
            );
        }
        let arms = vec![
            ArmPats {
                alts: vec![Pat::Integer(1), Pat::Integer(1)],
                guarded: false,
            },
            arm(Pat::Wild),
        ];
        assert_eq!(
            checked_issues(&ty, &arms, &table),
            vec![unreachable(0, 1, &[])]
        );
        let ty = builtin(B::CHARACTER);
        assert_eq!(
            checked_issues(
                &ty,
                &[
                    arm(Pat::CharacterRange('a', 'm')),
                    arm(Pat::CharacterRange('n', 'z')),
                    arm(Pat::CharacterRange('a', 'z')),
                    arm(Pat::Wild)
                ],
                &table
            ),
            vec![unreachable(2, 0, &[0, 1])]
        );
        assert_eq!(
            checked_issues(
                &ty,
                &[
                    arm(Pat::CharacterRange('\0', '\u{d7ff}')),
                    arm(Pat::CharacterRange('\u{e000}', '\u{10ffff}')),
                    arm(Pat::CharacterRange('\0', '\u{10ffff}')),
                    arm(Pat::Wild)
                ],
                &table
            ),
            vec![unreachable(2, 0, &[0, 1]), unreachable(3, 0, &[2])]
        );
    }
    #[test]
    fn guards_never_cover_later_rows() {
        let ty = builtin(B::INTEGER);
        let adts = AdtTable::default();
        let guarded = ArmPats {
            alts: vec![Pat::Wild],
            guarded: true,
        };
        assert_eq!(
            checked_issues(&ty, std::slice::from_ref(&guarded), &adts),
            vec![missing("_")]
        );
        assert_eq!(
            checked_issues(&ty, &[guarded.clone(), arm(Pat::Wild)], &adts),
            vec![]
        );
        assert_eq!(
            checked_issues(&ty, &[arm(Pat::Wild), guarded], &adts),
            vec![unreachable(1, 0, &[0])]
        );
    }
    // spec: 01-05 Unreachable branch checking
    #[test]
    fn guarded_alternatives_cover_only_later_alternatives_in_the_same_arm() {
        let ty = builtin(B::INTEGER);
        let table = AdtTable::default();
        for (arms, expected) in [
            (
                vec![
                    ArmPats {
                        alts: vec![Pat::Integer(1), Pat::Integer(1)],
                        guarded: true,
                    },
                    arm(Pat::Integer(1)),
                    arm(Pat::Wild),
                ],
                vec![unreachable(0, 1, &[])],
            ),
            (
                vec![
                    arm(Pat::IntegerRange(0, 1)),
                    arm(Pat::IntegerRange(2, 3)),
                    ArmPats {
                        alts: vec![Pat::IntegerRange(0, 3), Pat::IntegerRange(0, 3)],
                        guarded: true,
                    },
                    arm(Pat::Wild),
                ],
                vec![unreachable(2, 0, &[0, 1]), unreachable(2, 1, &[])],
            ),
        ] {
            assert_eq!(checked_issues(&ty, &arms, &table), expected);
        }
    }
    // spec: 02-05 Post-body checks
    #[test]
    fn inconsistent_constructor_matrices_remain_useful() {
        let (ty, table) = option();
        let malformed = |args| Pat::Ctor {
            adt: BindingId(0),
            tag: 1,
            args,
        };
        // 引数の足りない問いと多すぎる問い、長さの違うワイルドカードの行を含む行列。
        for arms in [
            vec![arm(some(Pat::Wild)), arm(malformed(vec![])), arm(Pat::Wild)],
            vec![
                arm(some(Pat::Wild)),
                arm(malformed(vec![Pat::Wild, Pat::Wild])),
                arm(Pat::Wild),
            ],
            vec![
                arm(malformed(vec![])),
                arm(some(Pat::Boolean(true))),
                arm(Pat::Wild),
            ],
            vec![
                arm(malformed(vec![Pat::Wild, Pat::Wild])),
                arm(some(Pat::Boolean(true))),
                arm(Pat::Wild),
            ],
        ] {
            assert_eq!(checked_issues(&ty, &arms, &table), vec![]);
        }
        // 型引数が足りず構成子の欄の型を取得できない場合も、問いの形を保つ。
        let missing_args = Ty::Con(
            TyCon::Adt(BindingId(0)),
            vec![],
            crate::types::builtin::RangeIndex::TOP,
        );
        assert_eq!(
            checked_issues(
                &missing_args,
                &[arm(some(Pat::Wild)), arm(some(Pat::Boolean(true)))],
                &table
            ),
            vec![missing("_")]
        );
        // ワイルドカードでない問いが、型のどの構成子にも特殊化できない。
        assert_eq!(
            checked_issues(
                &builtin(B::INTEGER),
                &[
                    arm(Pat::Integer(0)),
                    arm(Pat::Boolean(true)),
                    arm(Pat::Wild)
                ],
                &table
            ),
            vec![]
        );
    }
    #[test]
    fn lists_distinguish_exact_lengths_and_front_back_alignment() {
        let table = AdtTable::default();
        let ty = Ty::Con(
            TyCon::Builtin(B::LIST),
            vec![builtin(B::BOOLEAN)],
            crate::types::builtin::RangeIndex::TOP,
        );
        let empty = list(vec![], false, vec![]);
        let any_nonempty = list(vec![Pat::Wild], true, vec![]);
        let exact_one = list(vec![Pat::Wild], false, vec![]);
        for (pats, expected) in [
            (vec![empty.clone(), any_nonempty.clone()], vec![]),
            (
                vec![empty.clone(), exact_one.clone()],
                vec![missing("[_, _, ..]")],
            ),
            (
                vec![
                    empty.clone(),
                    list(vec![Pat::Boolean(true)], true, vec![]),
                    list(vec![Pat::Boolean(false)], true, vec![]),
                ],
                vec![],
            ),
            (
                vec![
                    empty.clone(),
                    list(vec![], true, vec![Pat::Boolean(true)]),
                    list(vec![], true, vec![Pat::Boolean(false)]),
                ],
                vec![],
            ),
            (
                vec![
                    list(vec![Pat::Boolean(true)], true, vec![Pat::Boolean(false)]),
                    list(vec![Pat::Boolean(true), Pat::Boolean(false)], false, vec![]),
                    Pat::Wild,
                ],
                vec![unreachable(1, 0, &[0])],
            ),
            (
                vec![
                    list(vec![Pat::Boolean(true)], true, vec![Pat::Boolean(false)]),
                    list(vec![Pat::Boolean(true)], false, vec![]),
                    Pat::Wild,
                ],
                vec![],
            ),
            (
                vec![
                    list(vec![Pat::Wild], true, vec![Pat::Wild]),
                    list(vec![Pat::Wild, Pat::Wild, Pat::Wild], true, vec![]),
                    Pat::Wild,
                ],
                vec![unreachable(1, 0, &[0])],
            ),
        ] {
            assert_eq!(
                checked_issues(&ty, &pats.into_iter().map(arm).collect::<Vec<_>>(), &table),
                expected
            );
        }
        assert!(
            check_binding(
                &ty,
                &list(vec![], true, vec![]),
                &table,
                &CoverageView::new()
            )
            .unwrap()
            .witness
            .is_none()
        );
        assert!(
            check_binding(&ty, &exact_one, &table, &CoverageView::new())
                .unwrap()
                .witness
                .is_some()
        );
        // 長い長さの反例は min 未満のリストを表さない。
        let pats = [
            empty,
            exact_one,
            list(vec![Pat::Boolean(true)], true, vec![Pat::Boolean(true)]),
        ];
        assert_eq!(
            checked_issues(&ty, &pats.into_iter().map(arm).collect::<Vec<_>>(), &table),
            vec![missing("[true, .., false]")]
        );
    }
    fn option() -> (Ty, AdtTable) {
        let id = BindingId(0);
        let mut table = AdtTable::default();
        table.adts.insert(
            id,
            AdtDef {
                extensible: false,
                binding: id,
                name: "Option".into(),
                module: ModuleId(0),
                type_params: vec!["T".into()],
                ctors: vec![
                    CtorDef {
                        name: "None".into(),
                        binding: BindingId(1),
                        tag: 0,
                        fields: vec![],
                    },
                    CtorDef {
                        name: "Some".into(),
                        binding: BindingId(2),
                        tag: 1,
                        fields: vec![Ty::Param(0)],
                    },
                ],
                record: None,
                eq_summary: TypeSummary::default(),
                key_summary: TypeSummary::default(),
            },
        );
        (
            Ty::Con(
                TyCon::Adt(id),
                vec![builtin(B::BOOLEAN)],
                crate::types::builtin::RangeIndex::TOP,
            ),
            table,
        )
    }
    fn some(p: Pat) -> Pat {
        Pat::Ctor {
            adt: BindingId(0),
            tag: 1,
            args: vec![p],
        }
    }

    // 欠けた腕は、書ける形を行に足して探し直して全て集め、足した後は網羅する。最初の反例の後の
    // 探索が予算に達したら、判定を止めずに、そこまでの形を `complete: false` で返す。
    #[test]
    fn missing_arms_are_collected_and_stop_at_the_budget() {
        let (ty, table) = option();
        let view = CoverageView::new();
        let names = |_: BindingId| Some(String::new());
        let arms = [arm(some(Pat::Boolean(true)))];
        let (checked, collected) =
            check_match_diagnostic(&ty, &arms, &table, &view, &names).unwrap();
        assert_eq!(checked.issues, [missing("Option.None")]);
        // 集める探索は判定の仕事量に数えない
        assert_eq!(checked, check_match(&ty, &arms, &table, &view).unwrap());
        assert_eq!(
            collected,
            Some(MissingArms {
                patterns: vec!["Option.None".into(), "Option.Some(false)".into()],
                complete: true,
            })
        );
        // 型を書けなければ `_` に丸め、丸めた行で網羅する
        let hidden = |_: BindingId| None;
        let (_, collected) = check_match_diagnostic(&ty, &arms, &table, &view, &hidden).unwrap();
        assert_eq!(
            collected,
            Some(MissingArms {
                patterns: vec!["_".into()],
                complete: true,
            })
        );
        let mut search = Search::new(MAX_COVERAGE_WORK, &view);
        let (_, state) = check_match_rows(&ty, &arms, &table, &mut search).unwrap();
        let (rows, first) = state.unwrap();
        let mut spent = Search::new(0, &view);
        assert_eq!(
            missing_arms(&ty, rows, first, &table, &mut spent, &names),
            MissingArms {
                patterns: vec!["Option.None".into()],
                complete: false,
            }
        );
    }
    // 単体の試験の data: 名前・構成子（名前と欄の型）を与え、モジュール 0 に置く。
    fn data_def(id: u32, name: &str, ctors: Vec<(&str, Vec<Ty>)>) -> AdtDef {
        AdtDef {
            extensible: false,
            binding: BindingId(id),
            name: name.into(),
            module: ModuleId(0),
            type_params: vec![],
            ctors: ctors
                .into_iter()
                .enumerate()
                .map(|(tag, (name, fields))| CtorDef {
                    name: name.into(),
                    binding: BindingId(id + 1 + u32::try_from(tag).unwrap()),
                    tag: u32::try_from(tag).unwrap(),
                    fields,
                })
                .collect(),
            record: None,
            eq_summary: TypeSummary::default(),
            key_summary: TypeSummary::default(),
        }
    }
    fn adt(id: u32) -> Ty {
        Ty::Con(
            TyCon::Adt(BindingId(id)),
            vec![],
            crate::types::builtin::RangeIndex::TOP,
        )
    }
    fn ctor(id: u32, tag: u32, args: Vec<Pat>) -> Pat {
        Pat::Ctor {
            adt: BindingId(id),
            tag,
            args,
        }
    }

    // 型の名前を省けるのは、名前の解決と同じく、構成子がただ一つで型と同じ名前の data だけである。
    // 構成子が二つ以上なら、型と同じ名前の構成子も型の名前から書く（`Node(_)` は data を指して断られる）。
    #[test]
    fn missing_arms_omit_the_type_name_only_for_a_single_constructor_of_its_name() {
        let mut table = AdtTable::default();
        table.adts.insert(
            BindingId(0),
            data_def(
                0,
                "Node",
                vec![("Node", vec![builtin(B::INTEGER)]), ("Empty", vec![])],
            ),
        );
        table.adts.insert(
            BindingId(10),
            data_def(10, "Box", vec![("Box", vec![builtin(B::BOOLEAN)])]),
        );
        let view = CoverageView::new();
        let names = |_: BindingId| Some(String::new());
        for (ty, arms, expected) in [
            (adt(0), [arm(ctor(0, 1, vec![]))], "Node.Node(_)"),
            (
                adt(10),
                [arm(ctor(10, 0, vec![Pat::Boolean(true)]))],
                "Box(false)",
            ),
        ] {
            let (_, collected) = check_match_diagnostic(&ty, &arms, &table, &view, &names).unwrap();
            assert_eq!(
                collected,
                Some(MissingArms {
                    patterns: vec![expected.into()],
                    complete: true,
                })
            );
        }
    }

    // 32 段より深い反例は、外から 32 段を残して深い部分を `_` にする。外の構成子と、書ける兄弟の
    // 構成子が残り、反例を深くしても書けるパターンは変わらない（深さに対して単調）。
    #[test]
    fn deep_missing_arms_keep_the_outer_levels() {
        let mut table = AdtTable::default();
        table.adts.insert(
            BindingId(0),
            data_def(0, "Chain", vec![("End", vec![]), ("Next", vec![adt(0)])]),
        );
        table.adts.insert(
            BindingId(10),
            data_def(10, "D", vec![("A", vec![adt(0)]), ("B", vec![])]),
        );
        let view = CoverageView::new();
        let names = |_: BindingId| Some(String::new());
        let chain = |nexts: usize, last: Pat| (0..nexts).fold(last, |p, _| ctor(0, 1, vec![p]));
        // `D.A` と 31 段の `Chain.Next` の 32 段を残し、その下を `_` にする
        let kept = format!("D.A({}_{})", "Chain.Next(".repeat(31), ")".repeat(31));
        // 腕に `D.A(Chain.Next^k(Chain.End))`（k < nexts）を全て書くと、反例は
        // `D.A(Chain.Next^nexts(_))` で、深さは nexts + 1 段（33・34・66 段を含む）
        for nexts in [31, 32, 33, 65] {
            let arms = (0..nexts)
                .map(|k| arm(ctor(10, 0, vec![chain(k, ctor(0, 0, vec![]))])))
                .collect::<Vec<_>>();
            let (checked, collected) =
                check_match_diagnostic(&adt(10), &arms, &table, &view, &names).unwrap();
            assert_eq!(checked.issues.len(), 1, "{nexts}");
            let collected = collected.unwrap();
            assert!(collected.complete, "{nexts}");
            let mut patterns = collected.patterns;
            patterns.sort();
            assert_eq!(patterns, [kept.clone(), "D.B".to_owned()], "{nexts}");
        }
        // 丸めた構造は上限の深さに収まり、浅い構造は丸めない
        let deep = Found::from_pat(&chain(40, Pat::Wild), 40);
        assert_eq!(deep.depth(), 40);
        let trimmed = deep.truncate(MAX_FOUND_DEPTH);
        assert_eq!(trimmed.depth(), MAX_FOUND_DEPTH);
        assert_eq!(
            trimmed,
            Found::from_pat(&chain(40, Pat::Wild), MAX_FOUND_DEPTH)
        );
        let shallow = Found::from_pat(&chain(3, Pat::Wild), MAX_FOUND_DEPTH);
        assert_eq!(shallow.clone().truncate(MAX_FOUND_DEPTH), shallow);
    }
    #[test]
    fn constructor_fields_are_instantiated_and_combined() {
        let (ty, table) = option();
        let none = Pat::Ctor {
            adt: BindingId(0),
            tag: 0,
            args: vec![],
        };
        assert_eq!(
            checked_issues(
                &ty,
                &[
                    arm(none.clone()),
                    arm(some(Pat::Boolean(true))),
                    arm(some(Pat::Boolean(false)))
                ],
                &table
            ),
            vec![]
        );
        assert_eq!(
            checked_issues(
                &ty,
                &[arm(none.clone()), arm(some(Pat::Boolean(true)))],
                &table
            ),
            vec![missing("Option.Some(false)")]
        );
        assert_eq!(
            checked_issues(
                &ty,
                &[
                    arm(some(Pat::Boolean(true))),
                    arm(none),
                    arm(some(Pat::Boolean(false))),
                    arm(some(Pat::Wild))
                ],
                &table
            ),
            vec![unreachable(3, 0, &[0, 2])]
        );
        assert!(
            check_binding(&ty, &some(Pat::Wild), &table, &CoverageView::new())
                .unwrap()
                .witness
                .is_some()
        );
    }

    // 将来の形の追加、包括的な選択肢、覆っている位置と反例の出どころを公開 API で確認する。
    #[test]
    fn extensible_shapes_require_catchalls_in_nested_source_patterns() {
        for record in [false, true] {
            let (ty, mut table) = boolean_record(1);
            let mut def = table.get(BindingId(0)).unwrap().clone();
            def.extensible = true;
            def.name = "Failure".into();
            def.ctors[0].name = "Failure".into();
            if !record {
                def.record = None;
            }
            table.adts.insert(BindingId(0), def);
            let known = Pat::Ctor {
                adt: BindingId(0),
                tag: 0,
                args: vec![Pat::Wild],
            };
            let view = BTreeSet::from([BindingId(0)]);
            let future = if record {
                "<future shape of Failure>"
            } else {
                "<future constructor of Failure>"
            };
            assert!(
                check_match(&ty, &[arm(known.clone())], &table, &CoverageView::new())
                    .unwrap()
                    .issues
                    .is_empty()
            );
            assert_eq!(
                check_match(&ty, &[arm(known.clone())], &table, &view)
                    .unwrap()
                    .issues,
                vec![MatchIssue::NonExhaustive {
                    witness: future.into(),
                    future_types: view.clone()
                }]
            );
            let binding = check_binding(&ty, &known, &table, &view).unwrap();
            assert_eq!(binding.witness.as_deref(), Some(future));
            assert_eq!(binding.future_types, view);
            assert!(
                check_binding(&ty, &Pat::Wild, &table, &view)
                    .unwrap()
                    .witness
                    .is_none()
            );
            for arms in [
                vec![arm(known.clone()), arm(Pat::Wild)],
                vec![ArmPats {
                    alts: vec![known.clone(), Pat::Wild],
                    guarded: false,
                }],
            ] {
                assert!(
                    check_match(&ty, &arms, &table, &view)
                        .unwrap()
                        .issues
                        .is_empty()
                );
            }
            let guarded = check_match(
                &ty,
                &[ArmPats {
                    alts: vec![Pat::Wild],
                    guarded: true,
                }],
                &table,
                &view,
            )
            .unwrap();
            assert_eq!(guarded.issues, vec![missing("_")]);
            let checked = check_match(
                &ty,
                &[arm(known.clone()), arm(Pat::Wild), arm(Pat::Wild)],
                &table,
                &view,
            )
            .unwrap();
            assert_eq!(checked.issues, vec![unreachable(2, 0, &[1])]);
            assert_eq!(checked.covering, vec![((2, 0), vec![(1, 0)])]);
            let checked = check_match(
                &ty,
                &[ArmPats {
                    alts: vec![known.clone(), Pat::Wild, Pat::Wild],
                    guarded: false,
                }],
                &table,
                &view,
            )
            .unwrap();
            assert_eq!(checked.issues, vec![unreachable(0, 2, &[])]);
            assert_eq!(checked.covering, vec![((0, 2), vec![(0, 1)])]);
            let list_ty = Ty::Con(
                TyCon::Builtin(B::LIST),
                vec![ty.clone()],
                crate::types::builtin::RangeIndex::TOP,
            );
            let arms = [
                arm(list(vec![], false, vec![])),
                arm(list(vec![known.clone()], true, vec![])),
            ];
            let checked = check_match(&list_ty, &arms, &table, &view).unwrap();
            assert_eq!(
                checked.issues,
                vec![MatchIssue::NonExhaustive {
                    witness: format!("[{future}, ..]"),
                    future_types: view.clone()
                }]
            );
            // 閉じた外側の Option の内側だけを外部扱いにする。
            let (_, mut outer) = option();
            let mut inner = table.get(BindingId(0)).unwrap().clone();
            inner.binding = BindingId(10);
            inner.ctors[0].binding = BindingId(11);
            if let Some(fields) = &mut inner.record {
                fields[0].binding = BindingId(12);
            }
            outer.adts.insert(BindingId(10), inner);
            let nested_ty = Ty::Con(
                TyCon::Adt(BindingId(0)),
                vec![Ty::Con(
                    TyCon::Adt(BindingId(10)),
                    vec![],
                    crate::types::builtin::RangeIndex::TOP,
                )],
                crate::types::builtin::RangeIndex::TOP,
            );
            let nested_known = Pat::Ctor {
                adt: BindingId(10),
                tag: 0,
                args: vec![Pat::Wild],
            };
            let nested_view = BTreeSet::from([BindingId(10)]);
            let arms = [
                arm(Pat::Ctor {
                    adt: BindingId(0),
                    tag: 0,
                    args: vec![],
                }),
                arm(some(nested_known)),
            ];
            assert_eq!(
                check_match(&nested_ty, &arms, &outer, &nested_view)
                    .unwrap()
                    .issues,
                vec![MatchIssue::NonExhaustive {
                    witness: format!("Option.Some({future})"),
                    future_types: nested_view
                }]
            );
            let expected = check_match(&ty, &[arm(known.clone())], &table, &view).unwrap();
            for limit in [0, expected.work - 1] {
                assert_eq!(
                    check_match_with(
                        &ty,
                        &[arm(known.clone())],
                        &table,
                        &mut Search::new(limit, &view)
                    ),
                    Err(Undecided)
                );
            }
        }
    }

    // 省略した先頭の欄が多くても、後ろの少数の欄を調べるだけで予算を使い切らない。
    // 判定 API で確かめ、時間や内部の記憶の表の形には依存しない。
    #[test]
    fn wide_record_tail_checks_fit_the_budget() {
        let width = 1000;
        let (ty, table) = boolean_record(width);
        let mut arms = (0..10)
            .map(|k| {
                let mut args = vec![Pat::Wild; width];
                args[width - 1 - k] = Pat::Boolean(true);
                arm(Pat::Ctor {
                    adt: BindingId(0),
                    tag: 0,
                    args,
                })
            })
            .collect::<Vec<_>>();
        arms.push(arm(Pat::Wild));
        let checked = check_match(&ty, &arms, &table, &CoverageView::new()).unwrap();
        assert!(checked.issues.is_empty());
        assert!(checked.covering.is_empty());
    }
    fn checked_issues(ty: &Ty, arms: &[ArmPats], table: &AdtTable) -> Vec<MatchIssue> {
        let view = CoverageView::new();
        let checked = check_match(ty, arms, table, &CoverageView::new()).unwrap();
        let mut search = Search::new(MAX_COVERAGE_WORK, &view);
        search.memo = None;
        let plain = check_match_with(ty, arms, table, &mut search).unwrap();
        assert_eq!(checked.issues, plain.issues);
        assert_eq!(checked.covering, plain.covering);
        checked.issues
    }
    // 予算切れは部分的な診断を返さず、ちょうど予算の内側なら以前と同じ結果を返す。
    // 非公開の探索を同じモジュールから使い、テスト用の公開の差し込み口は設けない。
    #[test]
    fn budget_stops_instead_of_returning_partial_coverage() {
        let view = CoverageView::new();
        let table = AdtTable::default();
        let ty = builtin(B::INTEGER);
        let arms = [
            arm(Pat::IntegerRange(1, 5)),
            arm(Pat::IntegerRange(6, 10)),
            arm(Pat::IntegerRange(1, 10)),
        ];
        let expected = check_match(&ty, &arms, &table, &CoverageView::new()).unwrap();
        assert_eq!(
            expected.issues,
            vec![unreachable(2, 0, &[0, 1]), missing("_")]
        );
        assert_eq!(expected.covering, vec![((2, 0), vec![(0, 0), (1, 0)])]);
        for limit in [0, expected.work - 1] {
            assert_eq!(
                check_match_with(&ty, &arms, &table, &mut Search::new(limit, &view)),
                Err(Undecided)
            );
        }
        assert_eq!(
            check_match_with(&ty, &arms, &table, &mut Search::new(expected.work, &view)),
            Ok(expected)
        );
        let pat = Pat::Boolean(true);
        assert_eq!(
            useful(
                &builtin(B::BOOLEAN),
                std::slice::from_ref(&pat),
                &Pat::Wild,
                &table,
                &mut Search::new(0, &view)
            ),
            Err(Undecided)
        );
        assert_eq!(
            check_binding(&builtin(B::BOOLEAN), &pat, &table, &CoverageView::new())
                .unwrap()
                .witness,
            Some("false".into())
        );
    }

    // 判定 API の独立した三予算。枯渇直前の状態から本物の探索を通し、
    // 公開の結果を部分的に返す退行と、境界ちょうどの拒否を捕まえる。
    #[test]
    fn enumeration_and_memo_budgets_are_independent() {
        let view = CoverageView::new();
        let table = AdtTable::default();
        let ty = builtin(B::STRING);
        let arms = [
            arm(Pat::String("first".into())),
            arm(Pat::String("second".into())),
        ];
        let mut measured = Search::new(MAX_COVERAGE_WORK, &view);
        let expected = check_match_with(&ty, &arms, &table, &mut measured).unwrap();
        assert_eq!(expected.issues, vec![missing("_")]);
        for metric in 0..3 {
            let (used, limit) = match metric {
                0 => (measured.enum_work, MAX_COVERAGE_ENUM_WORK),
                1 => (measured.memo_cells, MAX_COVERAGE_MEMO_CELLS),
                _ => (measured.key_bytes, MAX_COVERAGE_KEY_BYTES),
            };
            assert!(used > 0);
            for extra in [0, 1] {
                let mut search = Search::new(MAX_COVERAGE_WORK, &view);
                let initial = limit - used + extra;
                match metric {
                    0 => search.enum_work = initial,
                    1 => search.memo_cells = initial,
                    _ => search.key_bytes = initial,
                }
                let result = check_match_with(&ty, &arms, &table, &mut search);
                assert_eq!(
                    result,
                    if extra == 0 {
                        Ok(expected.clone())
                    } else {
                        Err(Undecided)
                    }
                );
            }
        }
    }

    // 900 行は design の受け入れ入力。大きさで決まる予算の契約なので
    // GC に触れない判定 API では stress でも同じ行数を使う。
    #[test]
    fn nine_hundred_scalar_arms_fit_the_fixed_budgets() {
        let table = AdtTable::default();
        let view = CoverageView::new();
        for string in [false, true] {
            let ty = builtin(if string { B::STRING } else { B::INTEGER });
            let mut arms = (0..900)
                .map(|n| {
                    arm(if string {
                        Pat::String(format!("s{n}"))
                    } else {
                        Pat::Integer(n)
                    })
                })
                .collect::<Vec<_>>();
            arms.push(arm(Pat::Wild));
            let mut search = Search::new(MAX_COVERAGE_WORK, &view);
            let checked = check_match_with(&ty, &arms, &table, &mut search).unwrap();
            assert_eq!(checked.issues, vec![]);
            assert_eq!(checked.covering, vec![]);
            println!(
                "coverage scalar string={string}: cells={}, enumeration={}, memo={}, bytes={}",
                search.used, search.enum_work, search.memo_cells, search.key_bytes
            );
        }
    }

    fn boolean_record(width: usize) -> (Ty, AdtTable) {
        let id = BindingId(0);
        let mut table = AdtTable::default();
        table.adts.insert(
            id,
            AdtDef {
                extensible: false,
                binding: id,
                name: "Flags".into(),
                module: ModuleId(0),
                type_params: vec![],
                ctors: vec![CtorDef {
                    name: "Flags".into(),
                    binding: BindingId(1),
                    tag: 0,
                    fields: vec![builtin(B::BOOLEAN); width],
                }],
                record: Some(
                    (0..width)
                        .map(|i| crate::types::FieldInfo {
                            name: format!("f{i}"),
                            binding: BindingId(u32::try_from(i + 2).unwrap()),
                        })
                        .collect(),
                ),
                eq_summary: TypeSummary::default(),
                key_summary: TypeSummary::default(),
            },
        );
        (
            Ty::Con(
                TyCon::Adt(id),
                vec![],
                crate::types::builtin::RangeIndex::TOP,
            ),
            table,
        )
    }
    fn review_arms(n: usize) -> Vec<ArmPats> {
        let mut arms = vec![];
        for group in 0..n {
            let mut args = vec![Pat::Wild; 4 * n + 1];
            for field in &mut args[4 * group..4 * group + 4] {
                *field = Pat::Boolean(false);
            }
            arms.push(arm(Pat::Ctor {
                adt: BindingId(0),
                tag: 0,
                args,
            }));
        }
        for value in [true, false] {
            let mut args = vec![Pat::Wild; 4 * n + 1];
            args[4 * n] = Pat::Boolean(value);
            arms.push(arm(Pat::Ctor {
                adt: BindingId(0),
                tag: 0,
                args,
            }));
        }
        arms
    }
    // FE-03 の重複した探索を再現する。時間の閾値には依存しない。
    #[test]
    fn repeated_boolean_groups_fit_with_memo_and_stop_without_it() {
        let view = CoverageView::new();
        let (ty, table) = boolean_record(49);
        let arms = review_arms(12);
        let checked = check_match(&ty, &arms, &table, &CoverageView::new()).unwrap();
        assert!(checked.issues.is_empty());
        assert!(checked.work <= MAX_COVERAGE_WORK);
        let mut plain = Search::new(MAX_COVERAGE_WORK, &view);
        plain.memo = None;
        assert_eq!(
            check_match_with(&ty, &arms, &table, &mut plain),
            Err(Undecided)
        );
    }
}
