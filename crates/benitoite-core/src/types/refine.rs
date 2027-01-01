//! 篩型が持つ述語と項の表現（設計書 01-06「Scoped opaque standard types」）。
//!
//! 範囲付きの型と同じく、値の型に「その値が満たす条件」を添えるための語彙を置く。
//! 述語は値の項に対する比較・所属・構成子の判定と、それらの連言・選言・否定から成る。
//! 項は変数・定数・欄の射影・measure・算術だけを表し、関数呼び出しや一般の式を持たない。
//! この形なら述語の等号と sort の検査を構文だけで決められ、型の等号に表示の揺れを持ち込まない。
//!
//! 設計書に篩型の章はまだない。ここに置く形は「篩型の述語と項の表現」という設計の決定であり、
//! 篩型の意味と型付けの規則は、範囲付きの型を定める型の章（01-06）に沿って定める。

use crate::base::{BindingId, NodeId};
use crate::types::scope;
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};

/// 述語を書ける値の sort。項の sort の検査と、比較の意味の選択に使う。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Sort {
    /// 符号付き 64 ビットと符号なし 64 ビットの整数。
    Integer,
    /// Unicode の文字。
    Character,
    /// 倍精度の浮動小数点数。
    Float64,
    /// 単精度の浮動小数点数。
    Float32,
    /// 十進の小数。
    Decimal,
    /// 真偽値。
    Boolean,
    /// 単位の値。
    Unit,
    /// UTF-8 の文字列。
    String,
    /// 同じ sort の値の列。
    List,
    /// バイト列。
    Bytes,
    /// 同じ sort の鍵と値の対応。
    Map,
    /// 同じ sort の値の集合。
    Set,
    /// 利用者が宣言したデータ型またはレコードの値。
    Data,
    /// 範囲付きの型が前提にする対象の種類。所属の判定は種類と範囲の両方を見る。
    Target(scope::Kind),
}

/// 集合の大きさや文字列の長さなど、値の形から決まる量。項の算術の入力に使う。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Measure {
    /// 文字列の UTF-8 のバイト数。
    StringBytes,
    /// 文字列の Unicode の文字数。
    StringCharacters,
    /// 列の要素数。
    ListLength,
    /// バイト列のバイト数。
    BytesLength,
    /// 対応の鍵の数。
    MapSize,
    /// 集合の要素数。
    SetSize,
    /// 文字の符号位置。
    CharacterCode,
}

impl Measure {
    /// measure が引数に取る値の sort。measure の結果は常に整数である。
    fn input(&self) -> Sort {
        match self {
            Self::StringBytes | Self::StringCharacters => Sort::String,
            Self::ListLength => Sort::List,
            Self::BytesLength => Sort::Bytes,
            Self::MapSize => Sort::Map,
            Self::SetSize => Sort::Set,
            Self::CharacterCode => Sort::Character,
        }
    }
}

/// データ型またはレコードの欄の射影。どの宣言のどの欄かを、表示ではなく束縛の番号で指す。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct FieldRef {
    /// データ型またはレコードの宣言の束縛。
    pub owner: BindingId,
    /// 値を構築した構成子の束縛。レコードでは唯一の構成子を指す。
    pub constructor: BindingId,
    /// 構成子の引数の並びでの欄の位置。
    pub position: u32,
    /// 欄の値の sort。射影の項の sort を宣言の表から引くために持つ。
    pub result: Sort,
}

/// 構成子の名前。Lean の `ConName`（`String`）と同じ情報を持ち、等号は字面の一致である。
///
/// 宣言された構成子の字面は `#<束縛の番号>` であり、今の述語の表示と同じである。
/// 空の字面 `""` も、どんな字面も表せる。`from_text` は正規の `#<n>` だけを宣言された
/// 名前にするので、導出した等号が字面の一致と同じになる（`Text` は正規の `#<n>` を
/// 持たない）。字面と Lean の交換の構成子の名前の対応は交換の書き出しが決める。
///
/// 順序は、宣言された名前どうしは束縛の番号の数の順、宣言された名前は他の字面より前、
/// 他の字面どうしは字面の byte の順とする。型検査が作る名前はすべて宣言された名前なので、
/// 述語・型の順序と、それを使う失敗型の列の保存の順、表示の順は今と同じになる。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ConName(ConNameRepr);

/// `ConName` の内部の形。宣言された名前は束縛の番号、それ以外は字面で持つ。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum ConNameRepr {
    /// 宣言された構成子の束縛の番号。
    Declared(BindingId),
    /// それ以外の字面。空の名前もここに入る。
    Text(std::sync::Arc<str>),
}

/// 字面が正規の `#<n>`（先頭の 0 が無い十進で `u32` に収まる）なら束縛の番号を返す。
fn canonical_constructor_binding(text: &str) -> Option<BindingId> {
    let digits = text.strip_prefix('#')?;
    if digits.is_empty() || (digits.len() > 1 && digits.starts_with('0')) {
        return None;
    }
    if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u32>().ok().map(BindingId)
}

impl ConName {
    /// 束縛の番号が指す宣言された構成子の名前。
    pub fn declared(binding: BindingId) -> Self {
        Self(ConNameRepr::Declared(binding))
    }

    /// 空の字面。宣言された名前とは一致しないが、空の字面どうしは一致する。
    pub fn empty() -> Self {
        Self(ConNameRepr::Text(std::sync::Arc::from("")))
    }

    /// 任意の字面から作る。正規の `#<n>` だけを宣言された名前にする。
    pub fn from_text(text: &str) -> Self {
        match canonical_constructor_binding(text) {
            Some(binding) => Self::declared(binding),
            None => Self(ConNameRepr::Text(std::sync::Arc::from(text))),
        }
    }

    /// 字面。宣言された名前は `#<n>` を組み立てて返す。
    pub fn text(&self) -> std::borrow::Cow<'_, str> {
        match &self.0 {
            ConNameRepr::Declared(binding) => std::borrow::Cow::Owned(format!("#{}", binding.0)),
            ConNameRepr::Text(text) => std::borrow::Cow::Borrowed(text),
        }
    }

    /// 宣言された名前なら束縛の番号を返す。
    pub fn binding(&self) -> Option<BindingId> {
        match &self.0 {
            ConNameRepr::Declared(binding) => Some(*binding),
            ConNameRepr::Text(_) => None,
        }
    }

    /// 字面が空か。
    pub fn is_empty(&self) -> bool {
        match &self.0 {
            ConNameRepr::Declared(_) => false,
            ConNameRepr::Text(text) => text.is_empty(),
        }
    }
}

impl PartialOrd for ConName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ConName {
    fn cmp(&self, other: &Self) -> Ordering {
        match (&self.0, &other.0) {
            (ConNameRepr::Declared(left), ConNameRepr::Declared(right)) => left.cmp(right),
            (ConNameRepr::Declared(_), ConNameRepr::Text(_)) => Ordering::Less,
            (ConNameRepr::Text(_), ConNameRepr::Declared(_)) => Ordering::Greater,
            (ConNameRepr::Text(left), ConNameRepr::Text(right)) => left.cmp(right),
        }
    }
}

/// `Compare` が使う比較の種類。順序の意味は sort ごとに決まる。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Comparison {
    /// 等しい。
    Eq,
    /// 等しくない。
    Ne,
    /// 小さい。
    Lt,
    /// 以下である。
    Le,
    /// 大きい。
    Gt,
    /// 以上である。
    Ge,
}

impl Comparison {
    /// `sort` の値にこの比較を許すか（Lean の `Comparison.Allowed`）。
    ///
    /// 文字・十進・浮動小数点数はすべての比較を持ち、真偽値・文字列・単位は等号と
    /// 非等号だけを持つ。整数などのその他の sort は、この述語の比較を持たない。
    fn allowed(&self, sort: &Sort) -> bool {
        match sort {
            Sort::Character | Sort::Decimal | Sort::Float64 | Sort::Float32 => true,
            Sort::Boolean | Sort::String | Sort::Unit => matches!(self, Self::Eq | Self::Ne),
            Sort::Integer
            | Sort::List
            | Sort::Bytes
            | Sort::Map
            | Sort::Set
            | Sort::Data
            | Sort::Target(_) => false,
        }
    }
}

/// 浮動小数点数の幅。種類の判定は幅ごとに意味が違う。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum FloatWidth {
    /// 単精度（32 ビット）。
    Binary32,
    /// 倍精度（64 ビット）。
    Binary64,
}

/// 浮動小数点数の分類。NaN と符号付きの 0 を区別して表す。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum FloatClass {
    /// 有限の値。
    Finite,
    /// 非数（NaN）。
    Nan,
    /// 正の無限大。
    PositiveInfinity,
    /// 負の無限大。
    NegativeInfinity,
    /// 正の 0。
    PositiveZero,
    /// 負の 0。正の 0 とは等しいが、分類としては区別する。
    NegativeZero,
}

impl FloatWidth {
    /// 幅に対応する float の sort。
    fn sort(&self) -> Sort {
        match self {
            Self::Binary32 => Sort::Float32,
            Self::Binary64 => Sort::Float64,
        }
    }
}

/// 記号の署名の各位置の sort（Lean の `SortSlot`）。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum SortSlot {
    /// sort の決まった型。
    Fixed(Sort),
    /// 型変数。番号で区別し、型の代入が書き換える位置を決める。
    TVar(u32),
    /// 観測の無い型（関数など）。
    Unobserved,
}

/// 篩と効果を消した型（Lean の `ErasedTy`）。記号の署名の結果の data の型引数に使う。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum ErasedTy {
    /// sort の決まった基本の型。範囲の対象は種類だけを残す。
    Sort(Sort),
    /// data の型と、消した型引数の並び。
    Data {
        /// data の型の名前。
        name: std::sync::Arc<str>,
        /// 消した型引数の並び。
        arguments: Vec<ErasedTy>,
    },
    /// 列の型。
    List(Box<ErasedTy>),
    /// 対応の型。
    Map(Box<ErasedTy>, Box<ErasedTy>),
    /// 集合の型。
    Set(Box<ErasedTy>),
    /// 型変数。
    TVar(u32),
    /// 上のどれでもない型。
    Other,
}

/// 結果が data のときの data の名前と消した型引数。
pub type ResultData = Option<(std::sync::Arc<str>, Vec<ErasedTy>)>;

/// 記号の署名（Lean の `SymbolSig`）。引数と結果の sort の並びと、結果が data のときだけ
/// data の名前と消した型引数を持つ。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct SymbolSig {
    /// 引数の位置ごとの sort。
    pub arguments: Vec<SortSlot>,
    /// 結果の sort。
    pub result: SortSlot,
    /// 結果が data のときの、data の名前と消した型引数。
    pub result_data: Option<(std::sync::Arc<str>, Vec<ErasedTy>)>,
}

/// 組込みの論理関数（Lean の `LogicBuiltin`）。行は、論理に新しい演算を入れる変更が足す。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum LogicBuiltin {
    /// 整数の商（0 へ切り捨て）。
    IntDiv,
    /// 整数の余り（符号は被除数）。
    IntMod,
    /// リストの要素（範囲の外では結果の sort の既定値）。
    ListAt,
    /// リストの部分（始めと終わりの手前。範囲の外では既定値）。
    ListSlice,
    /// 文字列が正規表現の全体に一致するか。
    RegexMatch,
    /// 文字列が正規表現のパターンとして正しいか。
    RegexPattern,
}

impl LogicBuiltin {
    /// 交換と表示に使う名前（形式化の構成子名と同じ）。
    pub fn name(self) -> &'static str {
        match self {
            Self::IntDiv => "intDiv",
            Self::IntMod => "intMod",
            Self::ListAt => "listAt",
            Self::ListSlice => "listSlice",
            Self::RegexMatch => "regexMatch",
            Self::RegexPattern => "regexPattern",
        }
    }
}

/// 整数の `div`・`mod` の組込みの論理関数の署名。
pub fn logic_sig() -> SymbolSig {
    SymbolSig {
        arguments: vec![
            SortSlot::Fixed(Sort::Integer),
            SortSlot::Fixed(Sort::Integer),
        ],
        result: SortSlot::Fixed(Sort::Integer),
        result_data: None,
    }
}

/// 組込みの論理関数の適用（二引数）。
pub fn logic_app(builtin: LogicBuiltin, left: Term, right: Term) -> Term {
    Term::App {
        head: Box::new(AppHead {
            symbol: SymbolRef::Builtin(builtin),
            sig: logic_sig(),
        }),
        arguments: vec![Some(left), Some(right)],
    }
}

/// 正規表現の全体一致の組込みの論理関数の署名。引数は対象の文字列とパターン。
pub fn regex_match_sig() -> SymbolSig {
    SymbolSig {
        arguments: vec![SortSlot::Fixed(Sort::String), SortSlot::Fixed(Sort::String)],
        result: SortSlot::Fixed(Sort::Boolean),
        result_data: None,
    }
}

/// 正しいパターンかの組込みの論理関数の署名。
pub fn regex_pattern_sig() -> SymbolSig {
    SymbolSig {
        arguments: vec![SortSlot::Fixed(Sort::String)],
        result: SortSlot::Fixed(Sort::Boolean),
        result_data: None,
    }
}

/// 正規表現の全体一致の記号の適用。
pub fn regex_match_app(text: Term, pattern: Term) -> Term {
    Term::App {
        head: Box::new(AppHead {
            symbol: SymbolRef::Builtin(LogicBuiltin::RegexMatch),
            sig: regex_match_sig(),
        }),
        arguments: vec![Some(text), Some(pattern)],
    }
}

/// 正しいパターンかの記号の適用。
pub fn regex_pattern_app(pattern: Term) -> Term {
    Term::App {
        head: Box::new(AppHead {
            symbol: SymbolRef::Builtin(LogicBuiltin::RegexPattern),
            sig: regex_pattern_sig(),
        }),
        arguments: vec![Some(pattern)],
    }
}

/// リストの要素を取り出す組込みの論理関数の署名。結果の sort は要素の型の sort を写す。
pub fn list_at_sig(sort: &Sort, result_data: ResultData) -> SymbolSig {
    SymbolSig {
        arguments: vec![SortSlot::Fixed(Sort::List), SortSlot::Fixed(Sort::Integer)],
        result: SortSlot::Fixed(sort.clone()),
        result_data,
    }
}

/// リストの部分を取り出す組込みの論理関数の署名。
pub fn list_slice_sig() -> SymbolSig {
    SymbolSig {
        arguments: vec![
            SortSlot::Fixed(Sort::List),
            SortSlot::Fixed(Sort::Integer),
            SortSlot::Fixed(Sort::Integer),
        ],
        result: SortSlot::Fixed(Sort::List),
        result_data: None,
    }
}

/// リストの要素を取り出す記号の適用。
pub fn list_at_app(
    sort: &Sort,
    list: Term,
    index: Term,
    result_data: Option<(std::sync::Arc<str>, Vec<ErasedTy>)>,
) -> Term {
    Term::App {
        head: Box::new(AppHead {
            symbol: SymbolRef::Builtin(LogicBuiltin::ListAt),
            sig: list_at_sig(sort, result_data),
        }),
        arguments: vec![Some(list), Some(index)],
    }
}

/// リストの部分を取り出す記号の適用。
pub fn list_slice_app(list: Term, start: Term, stop: Term) -> Term {
    Term::App {
        head: Box::new(AppHead {
            symbol: SymbolRef::Builtin(LogicBuiltin::ListSlice),
            sig: list_slice_sig(),
        }),
        arguments: vec![Some(list), Some(start), Some(stop)],
    }
}

/// 組込みの論理関数の署名の形（Lean の `LogicBuiltin.sigOk`）。
pub fn logic_builtin_sig_ok(builtin: LogicBuiltin, sig: &SymbolSig) -> bool {
    match builtin {
        LogicBuiltin::IntDiv | LogicBuiltin::IntMod => *sig == logic_sig(),
        LogicBuiltin::ListAt => {
            sig.arguments == [SortSlot::Fixed(Sort::List), SortSlot::Fixed(Sort::Integer)]
                && matches!(sig.result, SortSlot::Fixed(_))
                && (sig.result_data.is_none() || matches!(sig.result, SortSlot::Fixed(Sort::Data)))
        }
        LogicBuiltin::ListSlice => *sig == list_slice_sig(),
        LogicBuiltin::RegexMatch => *sig == regex_match_sig(),
        LogicBuiltin::RegexPattern => *sig == regex_pattern_sig(),
    }
}

/// 記号の署名の形を確かめる。組込みだけが形を持ち、利用者の関数とパラメータは
/// 呼び出しの制約が署名を作る。
pub fn symbol_sig_ok(symbol: &SymbolRef, sig: &SymbolSig) -> bool {
    match symbol {
        SymbolRef::Builtin(builtin) => logic_builtin_sig_ok(*builtin, sig),
        SymbolRef::Defined(_) | SymbolRef::Param(_) => true,
    }
}

/// 論理の記号（Lean の `SymbolRef`）。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum SymbolRef {
    /// 利用者の関数。
    Defined(std::sync::Arc<str>),
    /// 述語のパラメータ。
    Param(u32),
    /// 組込みの論理関数。
    Builtin(LogicBuiltin),
}

/// 記号の適用の頭（記号と署名）。`Term` の大きさを変えないよう、箱に入れて持つ。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct AppHead {
    /// 適用する記号。
    pub symbol: SymbolRef,
    /// 記号の署名。
    pub sig: SymbolSig,
}

/// 述語の項が参照する値の変数。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum TermVar {
    /// 型の中の値の束縛の de Bruijn 番号。型を写すときに、この番号を付け替える。
    Bound(u32),
    /// 本体の中の局所の束縛。名前解決の束縛の番号で指し、de Bruijn 番号に依存しない。
    Local(BindingId),
    /// 呼び出しの評価済みの引数。呼び出しのノードと引数の位置で指す。
    ArgSlot {
        /// 引数を渡す呼び出しのノード。
        call: NodeId,
        /// 呼び出しの引数の並びでの位置。
        index: u32,
    },
}

/// 述語が比較・射影・measure の対象にする値の項。
///
/// `Add` などの子は `Box` の入れ子になり、項の鎖は長さで積み重なる。導出の
/// `Clone`・`PartialEq`・`Ord`・`Hash`・`Debug` と `Drop` を使わず、明示の積み重ねで
/// 辿る実装を持つ。結果と `Debug` の書式は導出と同じにする
/// （設計書 02-01「Function calls and the language implementation stack」）。
pub enum Term {
    /// 値の変数。
    Var(TermVar),
    /// 整数の定数。符号付き 64 ビットの下端から符号なし 64 ビットの上端までを
    /// 一つの型で表せるよう、`i128` で持つ（区間解析の `Interval` と同じ幅）。
    Integer(i128),
    /// 文字の定数。
    Character(char),
    /// 倍精度の浮動小数点数の定数。値ではなくビット列で持ち、NaN や符号付きの 0 の
    /// 区別を構造の等号と hash に保つ。
    Float64(u64),
    /// 単精度の浮動小数点数の定数。`Float64` と同じ理由でビット列を持つ。
    Float32(u32),
    /// 十進の小数。`coefficient * 10^(-scale)` を表す。
    Decimal {
        /// 仮数。
        coefficient: i128,
        /// 小数点以下の桁数。
        scale: u32,
    },
    /// 真偽値の定数。
    Boolean(bool),
    /// 単位の値。
    Unit,
    /// 文字列の定数。写しを安くするため、不変の文字列を共有して持つ。
    String(std::sync::Arc<str>),
    /// 列の形をした値。`None` の位置は、その要素の値を項として表していないことを示す。
    ListValue(Vec<Option<Term>>),
    /// バイト列の定数。写しを安くするため、不変のバイト列を共有して持つ。
    BytesValue(std::sync::Arc<[u8]>),
    /// 対応の形をした値。`None` の位置は、その鍵または値を項として表していないことを示す。
    MapValue {
        /// 鍵の並び。
        keys: Vec<Option<Term>>,
        /// 鍵に対応する値の並び。
        values: Vec<Option<Term>>,
    },
    /// 集合の形をした値。`None` の位置は、その要素を項として表していないことを示す。
    SetValue(Vec<Option<Term>>),
    /// データ型またはレコードの値。欄の値は宣言の順に並べ、`None` は表していない欄を示す。
    DataValue {
        /// 値を構築した構成子の名前。
        constructor: ConName,
        /// 構成子の引数の並びに対応する欄の値。
        fields: Vec<Option<Term>>,
    },
    /// 範囲付きの型が前提にする対象の値。
    TargetValue(scope::Target),
    /// 欄の射影。`Field(r, x)` は `x` の欄 `r` を表す。
    Field(FieldRef, Box<Term>),
    /// 値の形から決まる量。
    Measure(Measure, Box<Term>),
    /// 二つの項の和。
    Add(Box<Term>, Box<Term>),
    /// 項の符号を反転する。
    Neg(Box<Term>),
    /// 項を整数倍する。
    Scale(i128, Box<Term>),
    /// 記号の適用（Lean の `Term.app`）。引数は位置の並びで、`None` は表していない引数を示す。
    /// 篩の整形式は今この項に sort を与えない（Lean の `Term.Shape` の `app`）ので、
    /// 型検査が受ける述語には現れない。
    App {
        /// 記号と署名。
        head: Box<AppHead>,
        /// 引数の位置の並び。
        arguments: Vec<Option<Term>>,
    },
}

/// 項の構成子を宣言の順に区別する番号。導出の `PartialEq`・`Ord`・`Hash` が
/// 構成子を区別する順序と同じにする（`Term` の宣言を変えたらここも直す）。
fn term_rank(term: &Term) -> u8 {
    match term {
        Term::Var(..) => 0,
        Term::Integer(..) => 1,
        Term::Character(..) => 2,
        Term::Float64(..) => 3,
        Term::Float32(..) => 4,
        Term::Decimal { .. } => 5,
        Term::Boolean(..) => 6,
        Term::Unit => 7,
        Term::String(..) => 8,
        Term::ListValue(..) => 9,
        Term::BytesValue(..) => 10,
        Term::MapValue { .. } => 11,
        Term::SetValue(..) => 12,
        Term::DataValue { .. } => 13,
        Term::TargetValue(..) => 14,
        Term::Field(..) => 15,
        Term::Measure(..) => 16,
        Term::Add(..) => 17,
        Term::Neg(..) => 18,
        Term::Scale(..) => 19,
        Term::App { .. } => 20,
    }
}

/// 項の組み直しで葉として扱う構成子。位置や子を持たない。
enum TermLeaf<'a> {
    Var(&'a TermVar),
    Integer(i128),
    Character(char),
    Float64(u64),
    Float32(u32),
    Decimal { coefficient: i128, scale: u32 },
    Boolean(bool),
    Unit,
    String(&'a std::sync::Arc<str>),
    BytesValue(&'a std::sync::Arc<[u8]>),
    TargetValue(&'a scope::Target),
}

/// 列・集合・記号の適用の位置の並びの種類。
#[derive(Clone, Copy)]
enum SlotKind<'a> {
    List,
    Set,
    App(&'a AppHead),
}

impl SlotKind<'_> {
    /// 組み終えた位置の並びから、列・集合・記号の適用の項を作る。
    fn build(self, items: Vec<Option<Term>>) -> Term {
        match self {
            SlotKind::List => Term::ListValue(items),
            SlotKind::Set => Term::SetValue(items),
            SlotKind::App(head) => Term::App {
                head: Box::new(head.clone()),
                arguments: items,
            },
        }
    }
}

/// 項の組み直しの途中の枠。子の結果は結果の並びに積まず、親の枠が自分で持つ。
///
/// 各枠は次に訪ねる子だけを知り、子の結果を受け取った時点で組み直す。結果の並びと
/// 数を対応させないので、取り出しが崩れる経路が無い。
enum RebuildFrame<'a> {
    /// 列又は集合の位置の並び。`next` は次に訪ねる位置。
    Slots {
        kind: SlotKind<'a>,
        items: &'a [Option<Term>],
        next: usize,
        done: Vec<Option<Term>>,
    },
    /// 対応の鍵の並び。終わったら値の並びへ移る。
    MapKeys {
        keys: &'a [Option<Term>],
        values: &'a [Option<Term>],
        next: usize,
        done: Vec<Option<Term>>,
    },
    /// 対応の値の並び。鍵の結果を保持する。
    MapValues {
        keys: Vec<Option<Term>>,
        values: &'a [Option<Term>],
        next: usize,
        done: Vec<Option<Term>>,
    },
    /// データの欄の並び。
    Data {
        constructor: &'a ConName,
        fields: &'a [Option<Term>],
        next: usize,
        done: Vec<Option<Term>>,
    },
    /// 欄の射影の受け手を待つ。
    Field(&'a FieldRef),
    /// measure の引数を待つ。
    Measure(&'a Measure),
    /// 負号の引数を待つ。
    Neg,
    /// 整数倍の引数を待つ。係数は先に決まっている。
    Scale(i128),
    /// 和の左を訪ねており、右を覚えている。
    AddLeft(&'a Term),
    /// 和の左の結果を持ち、右を待つ。
    AddRight(Term),
}

/// 組み直しの次の段。親へ結果を渡すか、子を訪ねる。
enum RebuildStep<'a> {
    Deliver(Term),
    Visit(RebuildFrame<'a>, &'a Term),
}

/// 項の組み直しの葉と、位置の中の項を訪ねる前の判定。
trait RebuildTerm<'a> {
    /// 葉の組み直しの失敗。失敗しない組み直しは `Infallible` を使う。
    type Error;

    /// 子を持たない構成子を組み直す。
    fn leaf(&mut self, leaf: TermLeaf<'a>) -> Result<Term, Self::Error>;

    /// 位置の中の項を訪ねる前に、写さずに決まる位置ならその値を返す。
    ///
    /// `None` は訪ねる必要があることを表す。`Some(None)` は位置を「表していない値」に
    /// することを表す（束縛の像が無い位置）。
    fn slot(&mut self, term: &'a Term) -> Option<Option<Term>>;
}

/// 位置の並びを、`next` から順に組み直す。`None` の位置は訪ねずに残す。
fn rebuild_slots<'a, R: RebuildTerm<'a>>(
    kind: SlotKind<'a>,
    items: &'a [Option<Term>],
    mut next: usize,
    mut done: Vec<Option<Term>>,
    rebuilder: &mut R,
) -> RebuildStep<'a> {
    loop {
        match items.get(next) {
            None => return RebuildStep::Deliver(kind.build(done)),
            Some(None) => {
                done.push(None);
                next = next.saturating_add(1);
            }
            Some(Some(term)) => match rebuilder.slot(term) {
                Some(value) => {
                    done.push(value);
                    next = next.saturating_add(1);
                }
                None => {
                    return RebuildStep::Visit(
                        RebuildFrame::Slots {
                            kind,
                            items,
                            next,
                            done,
                        },
                        term,
                    );
                }
            },
        }
    }
}

/// 対応の鍵の並びを組み直し、終わったら値の並びへ移る。
fn rebuild_map_keys<'a, R: RebuildTerm<'a>>(
    keys: &'a [Option<Term>],
    values: &'a [Option<Term>],
    mut next: usize,
    mut done: Vec<Option<Term>>,
    rebuilder: &mut R,
) -> RebuildStep<'a> {
    loop {
        match keys.get(next) {
            None => {
                return rebuild_map_values(
                    done,
                    values,
                    0,
                    Vec::with_capacity(values.len()),
                    rebuilder,
                );
            }
            Some(None) => {
                done.push(None);
                next = next.saturating_add(1);
            }
            Some(Some(term)) => match rebuilder.slot(term) {
                Some(value) => {
                    done.push(value);
                    next = next.saturating_add(1);
                }
                None => {
                    return RebuildStep::Visit(
                        RebuildFrame::MapKeys {
                            keys,
                            values,
                            next,
                            done,
                        },
                        term,
                    );
                }
            },
        }
    }
}

/// 対応の値の並びを組み直す。鍵の結果は呼び出し側が持つ。
fn rebuild_map_values<'a, R: RebuildTerm<'a>>(
    keys: Vec<Option<Term>>,
    values: &'a [Option<Term>],
    mut next: usize,
    mut done: Vec<Option<Term>>,
    rebuilder: &mut R,
) -> RebuildStep<'a> {
    loop {
        match values.get(next) {
            None => return RebuildStep::Deliver(Term::MapValue { keys, values: done }),
            Some(None) => {
                done.push(None);
                next = next.saturating_add(1);
            }
            Some(Some(term)) => match rebuilder.slot(term) {
                Some(value) => {
                    done.push(value);
                    next = next.saturating_add(1);
                }
                None => {
                    return RebuildStep::Visit(
                        RebuildFrame::MapValues {
                            keys,
                            values,
                            next,
                            done,
                        },
                        term,
                    );
                }
            },
        }
    }
}

/// データの欄の並びを組み直す。
fn rebuild_data<'a, R: RebuildTerm<'a>>(
    constructor: &'a ConName,
    fields: &'a [Option<Term>],
    mut next: usize,
    mut done: Vec<Option<Term>>,
    rebuilder: &mut R,
) -> RebuildStep<'a> {
    loop {
        match fields.get(next) {
            None => {
                return RebuildStep::Deliver(Term::DataValue {
                    constructor: constructor.clone(),
                    fields: done,
                });
            }
            Some(None) => {
                done.push(None);
                next = next.saturating_add(1);
            }
            Some(Some(term)) => match rebuilder.slot(term) {
                Some(value) => {
                    done.push(value);
                    next = next.saturating_add(1);
                }
                None => {
                    return RebuildStep::Visit(
                        RebuildFrame::Data {
                            constructor,
                            fields,
                            next,
                            done,
                        },
                        term,
                    );
                }
            },
        }
    }
}

impl<'a> RebuildFrame<'a> {
    /// 子の結果を受け取り、次の段を返す。
    fn accept<R: RebuildTerm<'a>>(self, term: Term, rebuilder: &mut R) -> RebuildStep<'a> {
        match self {
            RebuildFrame::Slots {
                kind,
                items,
                next,
                mut done,
            } => {
                done.push(Some(term));
                rebuild_slots(kind, items, next.saturating_add(1), done, rebuilder)
            }
            RebuildFrame::MapKeys {
                keys,
                values,
                next,
                mut done,
            } => {
                done.push(Some(term));
                rebuild_map_keys(keys, values, next.saturating_add(1), done, rebuilder)
            }
            RebuildFrame::MapValues {
                keys,
                values,
                next,
                mut done,
            } => {
                done.push(Some(term));
                rebuild_map_values(keys, values, next.saturating_add(1), done, rebuilder)
            }
            RebuildFrame::Data {
                constructor,
                fields,
                next,
                mut done,
            } => {
                done.push(Some(term));
                rebuild_data(constructor, fields, next.saturating_add(1), done, rebuilder)
            }
            RebuildFrame::Field(reference) => {
                RebuildStep::Deliver(Term::Field(reference.clone(), Box::new(term)))
            }
            RebuildFrame::Measure(measure) => {
                RebuildStep::Deliver(Term::Measure(measure.clone(), Box::new(term)))
            }
            RebuildFrame::Neg => RebuildStep::Deliver(Term::Neg(Box::new(term))),
            RebuildFrame::Scale(coefficient) => {
                RebuildStep::Deliver(Term::Scale(coefficient, Box::new(term)))
            }
            RebuildFrame::AddLeft(right) => RebuildStep::Visit(RebuildFrame::AddRight(term), right),
            RebuildFrame::AddRight(left) => {
                RebuildStep::Deliver(Term::Add(Box::new(left), Box::new(term)))
            }
        }
    }
}

/// 項を、葉と位置の決め方を受け取って組み直す。子を葉まで明示の積み重ねで下りる。
///
/// 葉の組み直しが失敗したら、その失敗をそのまま返す。親の枠は子の結果を持つので、
/// 組み直しの対応が崩れる経路は無い。
fn rebuild_term<'a, R: RebuildTerm<'a>>(
    root: &'a Term,
    rebuilder: &mut R,
) -> Result<Term, R::Error> {
    enum Work<'a> {
        Visit(&'a Term),
        Deliver(Term),
    }

    let mut frames: Vec<RebuildFrame<'a>> = Vec::new();
    let mut work = Work::Visit(root);
    loop {
        match work {
            Work::Visit(term) => match term {
                Term::Var(value) => {
                    work = Work::Deliver(rebuilder.leaf(TermLeaf::Var(value))?);
                }
                Term::Integer(value) => {
                    work = Work::Deliver(rebuilder.leaf(TermLeaf::Integer(*value))?);
                }
                Term::Character(value) => {
                    work = Work::Deliver(rebuilder.leaf(TermLeaf::Character(*value))?);
                }
                Term::Float64(value) => {
                    work = Work::Deliver(rebuilder.leaf(TermLeaf::Float64(*value))?);
                }
                Term::Float32(value) => {
                    work = Work::Deliver(rebuilder.leaf(TermLeaf::Float32(*value))?);
                }
                Term::Decimal { coefficient, scale } => {
                    work = Work::Deliver(rebuilder.leaf(TermLeaf::Decimal {
                        coefficient: *coefficient,
                        scale: *scale,
                    })?);
                }
                Term::Boolean(value) => {
                    work = Work::Deliver(rebuilder.leaf(TermLeaf::Boolean(*value))?);
                }
                Term::Unit => {
                    work = Work::Deliver(rebuilder.leaf(TermLeaf::Unit)?);
                }
                Term::String(value) => {
                    work = Work::Deliver(rebuilder.leaf(TermLeaf::String(value))?);
                }
                Term::BytesValue(value) => {
                    work = Work::Deliver(rebuilder.leaf(TermLeaf::BytesValue(value))?);
                }
                Term::TargetValue(value) => {
                    work = Work::Deliver(rebuilder.leaf(TermLeaf::TargetValue(value))?);
                }
                Term::ListValue(items) => {
                    work = match rebuild_slots(
                        SlotKind::List,
                        items,
                        0,
                        Vec::with_capacity(items.len()),
                        rebuilder,
                    ) {
                        RebuildStep::Deliver(term) => Work::Deliver(term),
                        RebuildStep::Visit(frame, child) => {
                            frames.push(frame);
                            Work::Visit(child)
                        }
                    };
                }
                Term::SetValue(items) => {
                    work = match rebuild_slots(
                        SlotKind::Set,
                        items,
                        0,
                        Vec::with_capacity(items.len()),
                        rebuilder,
                    ) {
                        RebuildStep::Deliver(term) => Work::Deliver(term),
                        RebuildStep::Visit(frame, child) => {
                            frames.push(frame);
                            Work::Visit(child)
                        }
                    };
                }
                Term::App { head, arguments } => {
                    work = match rebuild_slots(
                        SlotKind::App(head),
                        arguments,
                        0,
                        Vec::with_capacity(arguments.len()),
                        rebuilder,
                    ) {
                        RebuildStep::Deliver(term) => Work::Deliver(term),
                        RebuildStep::Visit(frame, child) => {
                            frames.push(frame);
                            Work::Visit(child)
                        }
                    };
                }
                Term::MapValue { keys, values } => {
                    work = match rebuild_map_keys(
                        keys,
                        values,
                        0,
                        Vec::with_capacity(keys.len()),
                        rebuilder,
                    ) {
                        RebuildStep::Deliver(term) => Work::Deliver(term),
                        RebuildStep::Visit(frame, child) => {
                            frames.push(frame);
                            Work::Visit(child)
                        }
                    };
                }
                Term::DataValue {
                    constructor,
                    fields,
                } => {
                    work = match rebuild_data(
                        constructor,
                        fields,
                        0,
                        Vec::with_capacity(fields.len()),
                        rebuilder,
                    ) {
                        RebuildStep::Deliver(term) => Work::Deliver(term),
                        RebuildStep::Visit(frame, child) => {
                            frames.push(frame);
                            Work::Visit(child)
                        }
                    };
                }
                Term::Field(reference, receiver) => {
                    frames.push(RebuildFrame::Field(reference));
                    work = Work::Visit(receiver);
                }
                Term::Measure(measure, argument) => {
                    frames.push(RebuildFrame::Measure(measure));
                    work = Work::Visit(argument);
                }
                Term::Add(left, right) => {
                    frames.push(RebuildFrame::AddLeft(right));
                    work = Work::Visit(left);
                }
                Term::Neg(argument) => {
                    frames.push(RebuildFrame::Neg);
                    work = Work::Visit(argument);
                }
                Term::Scale(coefficient, argument) => {
                    frames.push(RebuildFrame::Scale(*coefficient));
                    work = Work::Visit(argument);
                }
            },
            Work::Deliver(term) => match frames.pop() {
                None => return Ok(term),
                Some(frame) => match frame.accept(term, rebuilder) {
                    RebuildStep::Deliver(term) => work = Work::Deliver(term),
                    RebuildStep::Visit(frame, child) => {
                        frames.push(frame);
                        work = Work::Visit(child);
                    }
                },
            },
        }
    }
}

/// 項を写す組み直し。位置はすべて訪ね、`None` の位置はそのまま残す。
struct CloneRebuild;

impl<'a> RebuildTerm<'a> for CloneRebuild {
    type Error = std::convert::Infallible;

    fn leaf(&mut self, leaf: TermLeaf<'a>) -> Result<Term, Self::Error> {
        Ok(match leaf {
            TermLeaf::Var(value) => Term::Var(value.clone()),
            TermLeaf::Integer(value) => Term::Integer(value),
            TermLeaf::Character(value) => Term::Character(value),
            TermLeaf::Float64(value) => Term::Float64(value),
            TermLeaf::Float32(value) => Term::Float32(value),
            TermLeaf::Decimal { coefficient, scale } => Term::Decimal { coefficient, scale },
            TermLeaf::Boolean(value) => Term::Boolean(value),
            TermLeaf::Unit => Term::Unit,
            TermLeaf::String(value) => Term::String(std::sync::Arc::clone(value)),
            TermLeaf::BytesValue(value) => Term::BytesValue(std::sync::Arc::clone(value)),
            TermLeaf::TargetValue(value) => Term::TargetValue(value.clone()),
        })
    }

    fn slot(&mut self, _term: &'a Term) -> Option<Option<Term>> {
        None
    }
}

impl Clone for Term {
    fn clone(&self) -> Self {
        // この組み直しの葉は失敗しない。
        match rebuild_term(self, &mut CloneRebuild) {
            Ok(term) => term,
            Err(never) => match never {},
        }
    }
}

/// 項を束縛の像へ置き換える組み直し。
///
/// 像の無い変数は、位置の外では整数の 0、位置の中では「表していない値」にする
/// （Lean の `termBind?` と `slotBind`）。最上位の像の無い変数は `bind_opt` が
/// 先に見るので、この組み直しは `None` を返さない。
struct BindRebuild<'e> {
    env: &'e ValueEnv,
}

impl<'a> RebuildTerm<'a> for BindRebuild<'_> {
    type Error = std::convert::Infallible;

    fn leaf(&mut self, leaf: TermLeaf<'a>) -> Result<Term, Self::Error> {
        Ok(match leaf {
            TermLeaf::Var(TermVar::Bound(index)) => match self.env.image_opt(*index) {
                Some(term) => term,
                None => Term::Integer(0),
            },
            TermLeaf::Var(value) => Term::Var(value.clone()),
            TermLeaf::Integer(value) => Term::Integer(value),
            TermLeaf::Character(value) => Term::Character(value),
            TermLeaf::Float64(value) => Term::Float64(value),
            TermLeaf::Float32(value) => Term::Float32(value),
            TermLeaf::Decimal { coefficient, scale } => Term::Decimal { coefficient, scale },
            TermLeaf::Boolean(value) => Term::Boolean(value),
            TermLeaf::Unit => Term::Unit,
            TermLeaf::String(value) => Term::String(std::sync::Arc::clone(value)),
            TermLeaf::BytesValue(value) => Term::BytesValue(std::sync::Arc::clone(value)),
            TermLeaf::TargetValue(value) => Term::TargetValue(value.clone()),
        })
    }

    fn slot(&mut self, term: &'a Term) -> Option<Option<Term>> {
        match term {
            // 位置の中の像の無い変数は、その位置を「表していない値」にする。
            // 像のある変数は、訪ねた場合と同じ項を直接置く。
            Term::Var(TermVar::Bound(index)) => Some(self.env.image_opt(*index)),
            Term::Var(TermVar::Local(_) | TermVar::ArgSlot { .. })
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::ListValue(_)
            | Term::BytesValue(_)
            | Term::MapValue { .. }
            | Term::SetValue(_)
            | Term::DataValue { .. }
            | Term::TargetValue(_)
            | Term::Field(..)
            | Term::Measure(..)
            | Term::Add(..)
            | Term::Neg(_)
            | Term::Scale(..)
            | Term::App { .. } => None,
        }
    }
}

/// 項の値の変数の番号を移す組み直し。
///
/// `cutoff` 以上の `Bound` の番号に `k` を足す。足した番号が `u32` に収まらない
/// ときだけ失敗する。
struct ShiftRebuild {
    k: u32,
    cutoff: u32,
}

/// 移した番号が `u32` に収まらないこと。
struct ShiftOverflow;

impl<'a> RebuildTerm<'a> for ShiftRebuild {
    type Error = ShiftOverflow;

    fn leaf(&mut self, leaf: TermLeaf<'a>) -> Result<Term, Self::Error> {
        match leaf {
            TermLeaf::Var(TermVar::Bound(index)) => {
                let shifted = if *index >= self.cutoff {
                    index.checked_add(self.k).ok_or(ShiftOverflow)?
                } else {
                    *index
                };
                Ok(Term::Var(TermVar::Bound(shifted)))
            }
            TermLeaf::Var(value) => Ok(Term::Var(value.clone())),
            TermLeaf::Integer(value) => Ok(Term::Integer(value)),
            TermLeaf::Character(value) => Ok(Term::Character(value)),
            TermLeaf::Float64(value) => Ok(Term::Float64(value)),
            TermLeaf::Float32(value) => Ok(Term::Float32(value)),
            TermLeaf::Decimal { coefficient, scale } => Ok(Term::Decimal { coefficient, scale }),
            TermLeaf::Boolean(value) => Ok(Term::Boolean(value)),
            TermLeaf::Unit => Ok(Term::Unit),
            TermLeaf::String(value) => Ok(Term::String(std::sync::Arc::clone(value))),
            TermLeaf::BytesValue(value) => Ok(Term::BytesValue(std::sync::Arc::clone(value))),
            TermLeaf::TargetValue(value) => Ok(Term::TargetValue(value.clone())),
        }
    }

    fn slot(&mut self, _term: &'a Term) -> Option<Option<Term>> {
        None
    }
}

/// 二つの位置の並びの各位置の項を、比べる待ちの並びへ積む。長さと `None` の位置も比べる。
fn eq_slots<'l, 'r>(
    left: &'l [Option<Term>],
    right: &'r [Option<Term>],
    pending: &mut Vec<(&'l Term, &'r Term)>,
) -> bool {
    if left.len() != right.len() {
        return false;
    }
    for (left, right) in left.iter().zip(right) {
        match (left, right) {
            (None, None) => {}
            (Some(left), Some(right)) => pending.push((left, right)),
            _ => return false,
        }
    }
    true
}

impl PartialEq for Term {
    fn eq(&self, other: &Self) -> bool {
        let mut pending = vec![(self, other)];
        while let Some((left, right)) = pending.pop() {
            if term_rank(left) != term_rank(right) {
                return false;
            }
            match (left, right) {
                (Term::Var(left), Term::Var(right)) => {
                    if left != right {
                        return false;
                    }
                }
                (Term::Integer(left), Term::Integer(right)) => {
                    if left != right {
                        return false;
                    }
                }
                (Term::Character(left), Term::Character(right)) => {
                    if left != right {
                        return false;
                    }
                }
                (Term::Float64(left), Term::Float64(right)) => {
                    if left != right {
                        return false;
                    }
                }
                (Term::Float32(left), Term::Float32(right)) => {
                    if left != right {
                        return false;
                    }
                }
                (
                    Term::Decimal {
                        coefficient: left_coefficient,
                        scale: left_scale,
                    },
                    Term::Decimal {
                        coefficient: right_coefficient,
                        scale: right_scale,
                    },
                ) => {
                    if left_coefficient != right_coefficient || left_scale != right_scale {
                        return false;
                    }
                }
                (Term::Boolean(left), Term::Boolean(right)) => {
                    if left != right {
                        return false;
                    }
                }
                (Term::Unit, Term::Unit) => {}
                (Term::String(left), Term::String(right)) => {
                    if left != right {
                        return false;
                    }
                }
                (Term::ListValue(left), Term::ListValue(right))
                | (Term::SetValue(left), Term::SetValue(right)) => {
                    if !eq_slots(left, right, &mut pending) {
                        return false;
                    }
                }
                (
                    Term::App {
                        head: left_head,
                        arguments: left,
                    },
                    Term::App {
                        head: right_head,
                        arguments: right,
                    },
                ) => {
                    if left_head != right_head || !eq_slots(left, right, &mut pending) {
                        return false;
                    }
                }
                (Term::BytesValue(left), Term::BytesValue(right)) => {
                    if left != right {
                        return false;
                    }
                }
                (
                    Term::MapValue {
                        keys: left_keys,
                        values: left_values,
                    },
                    Term::MapValue {
                        keys: right_keys,
                        values: right_values,
                    },
                ) => {
                    if !eq_slots(left_keys, right_keys, &mut pending)
                        || !eq_slots(left_values, right_values, &mut pending)
                    {
                        return false;
                    }
                }
                (
                    Term::DataValue {
                        constructor: left_constructor,
                        fields: left_fields,
                    },
                    Term::DataValue {
                        constructor: right_constructor,
                        fields: right_fields,
                    },
                ) => {
                    if left_constructor != right_constructor
                        || !eq_slots(left_fields, right_fields, &mut pending)
                    {
                        return false;
                    }
                }
                (Term::TargetValue(left), Term::TargetValue(right)) => {
                    if left != right {
                        return false;
                    }
                }
                (
                    Term::Field(left_reference, left_receiver),
                    Term::Field(right_reference, right_receiver),
                ) => {
                    if left_reference != right_reference {
                        return false;
                    }
                    pending.push((left_receiver, right_receiver));
                }
                (
                    Term::Measure(left_measure, left_argument),
                    Term::Measure(right_measure, right_argument),
                ) => {
                    if left_measure != right_measure {
                        return false;
                    }
                    pending.push((left_argument, right_argument));
                }
                (Term::Add(left_left, left_right), Term::Add(right_left, right_right)) => {
                    pending.push((left_right, right_right));
                    pending.push((left_left, right_left));
                }
                (Term::Neg(left), Term::Neg(right)) => pending.push((left, right)),
                (Term::Scale(left_coefficient, left), Term::Scale(right_coefficient, right)) => {
                    if left_coefficient != right_coefficient {
                        return false;
                    }
                    pending.push((left, right));
                }
                // 構成子の番号が同じなら同じ構成子である。番号の付け方が崩れたときは
                // 等しくないものとして扱い、別の構成子を同じ項にしない。
                _ => return false,
            }
        }
        true
    }
}

impl Eq for Term {}

/// 項の比較の待ち。位置の並びは、辞書の順に前から比べる。
enum TermCmpTask<'l, 'r> {
    Pair(&'l Term, &'r Term),
    Slots {
        left: &'l [Option<Term>],
        right: &'r [Option<Term>],
        index: usize,
    },
}

impl PartialOrd for Term {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Term {
    fn cmp(&self, other: &Self) -> Ordering {
        let mut pending: Vec<TermCmpTask<'_, '_>> = vec![TermCmpTask::Pair(self, other)];
        while let Some(task) = pending.pop() {
            match task {
                TermCmpTask::Pair(left, right) => {
                    match (left, right) {
                        (Term::Var(left), Term::Var(right)) => {
                            let order = left.cmp(right);
                            if order != Ordering::Equal {
                                return order;
                            }
                        }
                        (Term::Integer(left), Term::Integer(right)) => {
                            let order = left.cmp(right);
                            if order != Ordering::Equal {
                                return order;
                            }
                        }
                        (Term::Character(left), Term::Character(right)) => {
                            let order = left.cmp(right);
                            if order != Ordering::Equal {
                                return order;
                            }
                        }
                        (Term::Float64(left), Term::Float64(right)) => {
                            let order = left.cmp(right);
                            if order != Ordering::Equal {
                                return order;
                            }
                        }
                        (Term::Float32(left), Term::Float32(right)) => {
                            let order = left.cmp(right);
                            if order != Ordering::Equal {
                                return order;
                            }
                        }
                        (
                            Term::Decimal {
                                coefficient: left_coefficient,
                                scale: left_scale,
                            },
                            Term::Decimal {
                                coefficient: right_coefficient,
                                scale: right_scale,
                            },
                        ) => {
                            let order = left_coefficient
                                .cmp(right_coefficient)
                                .then_with(|| left_scale.cmp(right_scale));
                            if order != Ordering::Equal {
                                return order;
                            }
                        }
                        (Term::Boolean(left), Term::Boolean(right)) => {
                            let order = left.cmp(right);
                            if order != Ordering::Equal {
                                return order;
                            }
                        }
                        (Term::Unit, Term::Unit) => {}
                        (Term::String(left), Term::String(right)) => {
                            let order = left.cmp(right);
                            if order != Ordering::Equal {
                                return order;
                            }
                        }
                        (Term::ListValue(left), Term::ListValue(right))
                        | (Term::SetValue(left), Term::SetValue(right)) => {
                            pending.push(TermCmpTask::Slots {
                                left,
                                right,
                                index: 0,
                            });
                        }
                        (
                            Term::App {
                                head: left_head,
                                arguments: left,
                            },
                            Term::App {
                                head: right_head,
                                arguments: right,
                            },
                        ) => {
                            // 導出の順序と同じく、頭を先に比べ、次に引数の並びを比べる。
                            let order = left_head.cmp(right_head);
                            if order != Ordering::Equal {
                                return order;
                            }
                            pending.push(TermCmpTask::Slots {
                                left,
                                right,
                                index: 0,
                            });
                        }
                        (Term::BytesValue(left), Term::BytesValue(right)) => {
                            let order = left.cmp(right);
                            if order != Ordering::Equal {
                                return order;
                            }
                        }
                        (
                            Term::MapValue {
                                keys: left_keys,
                                values: left_values,
                            },
                            Term::MapValue {
                                keys: right_keys,
                                values: right_values,
                            },
                        ) => {
                            pending.push(TermCmpTask::Slots {
                                left: left_values,
                                right: right_values,
                                index: 0,
                            });
                            pending.push(TermCmpTask::Slots {
                                left: left_keys,
                                right: right_keys,
                                index: 0,
                            });
                        }
                        (
                            Term::DataValue {
                                constructor: left_constructor,
                                fields: left_fields,
                            },
                            Term::DataValue {
                                constructor: right_constructor,
                                fields: right_fields,
                            },
                        ) => {
                            let order = left_constructor.cmp(right_constructor);
                            if order != Ordering::Equal {
                                return order;
                            }
                            pending.push(TermCmpTask::Slots {
                                left: left_fields,
                                right: right_fields,
                                index: 0,
                            });
                        }
                        (Term::TargetValue(left), Term::TargetValue(right)) => {
                            let order = left.cmp(right);
                            if order != Ordering::Equal {
                                return order;
                            }
                        }
                        (
                            Term::Field(left_reference, left_receiver),
                            Term::Field(right_reference, right_receiver),
                        ) => {
                            let order = left_reference.cmp(right_reference);
                            if order != Ordering::Equal {
                                return order;
                            }
                            pending.push(TermCmpTask::Pair(left_receiver, right_receiver));
                        }
                        (
                            Term::Measure(left_measure, left_argument),
                            Term::Measure(right_measure, right_argument),
                        ) => {
                            let order = left_measure.cmp(right_measure);
                            if order != Ordering::Equal {
                                return order;
                            }
                            pending.push(TermCmpTask::Pair(left_argument, right_argument));
                        }
                        (Term::Add(left_left, left_right), Term::Add(right_left, right_right)) => {
                            pending.push(TermCmpTask::Pair(left_right, right_right));
                            pending.push(TermCmpTask::Pair(left_left, right_left));
                        }
                        (Term::Neg(left), Term::Neg(right)) => {
                            pending.push(TermCmpTask::Pair(left, right));
                        }
                        (
                            Term::Scale(left_coefficient, left),
                            Term::Scale(right_coefficient, right),
                        ) => {
                            let order = left_coefficient.cmp(right_coefficient);
                            if order != Ordering::Equal {
                                return order;
                            }
                            pending.push(TermCmpTask::Pair(left, right));
                        }
                        // 構成子が違えば、宣言の順の番号で決める。`term_rank` は
                        // 構成子ごとに一意なので、この腕で番号が等しくなる組は無い。
                        _ => return term_rank(left).cmp(&term_rank(right)),
                    }
                }
                TermCmpTask::Slots { left, right, index } => {
                    match (left.get(index), right.get(index)) {
                        (None, None) => {}
                        (None, Some(_)) => return Ordering::Less,
                        (Some(_), None) => return Ordering::Greater,
                        (Some(left_slot), Some(right_slot)) => match (left_slot, right_slot) {
                            (None, None) => {
                                pending.push(TermCmpTask::Slots {
                                    left,
                                    right,
                                    index: index.saturating_add(1),
                                });
                            }
                            (None, Some(_)) => return Ordering::Less,
                            (Some(_), None) => return Ordering::Greater,
                            (Some(left_term), Some(right_term)) => {
                                pending.push(TermCmpTask::Slots {
                                    left,
                                    right,
                                    index: index.saturating_add(1),
                                });
                                pending.push(TermCmpTask::Pair(left_term, right_term));
                            }
                        },
                    }
                }
            }
        }
        Ordering::Equal
    }
}

/// 項の hash の待ち。対応の値の並びは、鍵の後まで待ってから長さを書く。
enum TermHashTask<'a> {
    Term(&'a Term),
    Slot(&'a Option<Term>),
    AfterKeys(&'a [Option<Term>]),
}

impl Hash for Term {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let mut pending = vec![TermHashTask::Term(self)];
        while let Some(task) = pending.pop() {
            match task {
                TermHashTask::Term(term) => {
                    state.write_isize(isize::from(term_rank(term)));
                    match term {
                        Term::Var(value) => value.hash(state),
                        Term::Integer(value) => value.hash(state),
                        Term::Character(value) => value.hash(state),
                        Term::Float64(value) => value.hash(state),
                        Term::Float32(value) => value.hash(state),
                        Term::Decimal { coefficient, scale } => {
                            coefficient.hash(state);
                            scale.hash(state);
                        }
                        Term::Boolean(value) => value.hash(state),
                        Term::Unit => {}
                        Term::String(value) => value.hash(state),
                        Term::ListValue(items) | Term::SetValue(items) => {
                            state.write_usize(items.len());
                            push_hash_slots(&mut pending, items);
                        }
                        Term::BytesValue(value) => value.hash(state),
                        Term::MapValue { keys, values } => {
                            state.write_usize(keys.len());
                            pending.push(TermHashTask::AfterKeys(values));
                            push_hash_slots(&mut pending, keys);
                        }
                        Term::DataValue {
                            constructor,
                            fields,
                        } => {
                            constructor.hash(state);
                            state.write_usize(fields.len());
                            push_hash_slots(&mut pending, fields);
                        }
                        Term::TargetValue(value) => value.hash(state),
                        Term::Field(reference, receiver) => {
                            reference.hash(state);
                            pending.push(TermHashTask::Term(receiver));
                        }
                        Term::Measure(measure, argument) => {
                            measure.hash(state);
                            pending.push(TermHashTask::Term(argument));
                        }
                        Term::Add(left, right) => {
                            pending.push(TermHashTask::Term(right));
                            pending.push(TermHashTask::Term(left));
                        }
                        Term::Neg(argument) => pending.push(TermHashTask::Term(argument)),
                        Term::Scale(coefficient, argument) => {
                            coefficient.hash(state);
                            pending.push(TermHashTask::Term(argument));
                        }
                        Term::App { head, arguments } => {
                            head.hash(state);
                            state.write_usize(arguments.len());
                            push_hash_slots(&mut pending, arguments);
                        }
                    }
                }
                TermHashTask::Slot(None) => state.write_isize(0),
                TermHashTask::Slot(Some(term)) => {
                    state.write_isize(1);
                    pending.push(TermHashTask::Term(term));
                }
                TermHashTask::AfterKeys(values) => {
                    state.write_usize(values.len());
                    push_hash_slots(&mut pending, values);
                }
            }
        }
    }
}

fn push_hash_slots<'a>(pending: &mut Vec<TermHashTask<'a>>, slots: &'a [Option<Term>]) {
    for slot in slots.iter().rev() {
        pending.push(TermHashTask::Slot(slot));
    }
}

/// 項の `Debug` の待ち。導出の書式と同じ字面を、子を積み重ねで辿りながら書く。
enum TermDebugTask<'a> {
    Term(&'a Term),
    Slot(&'a Option<Term>),
    Slots(&'a [Option<Term>]),
    Text(&'static str),
}

/// 導出と同じ書式なのは `{:?}` に限る。`{:#?}` の整形は導出と違う（手書きの実装は
/// 一行で書き、`Decimal` だけ `debug_struct` を使う）。本番のコードは項に `{:#?}` を
/// 使わない（設計書 01-12「Core calculus formalization with refinements」）。
impl fmt::Debug for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut pending = vec![TermDebugTask::Term(self)];
        while let Some(task) = pending.pop() {
            match task {
                TermDebugTask::Text(text) => f.write_str(text)?,
                TermDebugTask::Slots(items) => {
                    f.write_str("[")?;
                    pending.push(TermDebugTask::Text("]"));
                    for (index, slot) in items.iter().enumerate().rev() {
                        pending.push(TermDebugTask::Slot(slot));
                        if index > 0 {
                            pending.push(TermDebugTask::Text(", "));
                        }
                    }
                }
                TermDebugTask::Slot(None) => f.write_str("None")?,
                TermDebugTask::Slot(Some(term)) => {
                    f.write_str("Some(")?;
                    pending.push(TermDebugTask::Text(")"));
                    pending.push(TermDebugTask::Term(term));
                }
                TermDebugTask::Term(term) => match term {
                    Term::Var(value) => write!(f, "Var({value:?})")?,
                    Term::Integer(value) => write!(f, "Integer({value:?})")?,
                    Term::Character(value) => write!(f, "Character({value:?})")?,
                    Term::Float64(value) => write!(f, "Float64({value:?})")?,
                    Term::Float32(value) => write!(f, "Float32({value:?})")?,
                    Term::Decimal { coefficient, scale } => {
                        f.debug_struct("Decimal")
                            .field("coefficient", coefficient)
                            .field("scale", scale)
                            .finish()?;
                    }
                    Term::Boolean(value) => write!(f, "Boolean({value:?})")?,
                    Term::Unit => f.write_str("Unit")?,
                    Term::String(value) => write!(f, "String({value:?})")?,
                    Term::ListValue(items) => {
                        f.write_str("ListValue(")?;
                        pending.push(TermDebugTask::Text(")"));
                        pending.push(TermDebugTask::Slots(items));
                    }
                    Term::BytesValue(value) => write!(f, "BytesValue({value:?})")?,
                    Term::MapValue { keys, values } => {
                        f.write_str("MapValue { keys: ")?;
                        pending.push(TermDebugTask::Text(" }"));
                        pending.push(TermDebugTask::Slots(values));
                        pending.push(TermDebugTask::Text(", values: "));
                        pending.push(TermDebugTask::Slots(keys));
                    }
                    Term::SetValue(items) => {
                        f.write_str("SetValue(")?;
                        pending.push(TermDebugTask::Text(")"));
                        pending.push(TermDebugTask::Slots(items));
                    }
                    Term::DataValue {
                        constructor,
                        fields,
                    } => {
                        f.write_str("DataValue { constructor: ")?;
                        write!(f, "{constructor:?}")?;
                        f.write_str(", fields: ")?;
                        pending.push(TermDebugTask::Text(" }"));
                        pending.push(TermDebugTask::Slots(fields));
                    }
                    Term::TargetValue(value) => write!(f, "TargetValue({value:?})")?,
                    Term::Field(reference, receiver) => {
                        f.write_str("Field(")?;
                        write!(f, "{reference:?}")?;
                        f.write_str(", ")?;
                        pending.push(TermDebugTask::Text(")"));
                        pending.push(TermDebugTask::Term(receiver));
                    }
                    Term::Measure(measure, argument) => {
                        f.write_str("Measure(")?;
                        write!(f, "{measure:?}")?;
                        f.write_str(", ")?;
                        pending.push(TermDebugTask::Text(")"));
                        pending.push(TermDebugTask::Term(argument));
                    }
                    Term::Add(left, right) => {
                        f.write_str("Add(")?;
                        pending.push(TermDebugTask::Text(")"));
                        pending.push(TermDebugTask::Term(right));
                        pending.push(TermDebugTask::Text(", "));
                        pending.push(TermDebugTask::Term(left));
                    }
                    Term::Neg(argument) => {
                        f.write_str("Neg(")?;
                        pending.push(TermDebugTask::Text(")"));
                        pending.push(TermDebugTask::Term(argument));
                    }
                    Term::Scale(coefficient, argument) => {
                        f.write_str("Scale(")?;
                        write!(f, "{coefficient:?}")?;
                        f.write_str(", ")?;
                        pending.push(TermDebugTask::Text(")"));
                        pending.push(TermDebugTask::Term(argument));
                    }
                    Term::App { head, arguments } => {
                        f.write_str("App { head: ")?;
                        write!(f, "{head:?}")?;
                        f.write_str(", arguments: ")?;
                        pending.push(TermDebugTask::Text(" }"));
                        pending.push(TermDebugTask::Slots(arguments));
                    }
                },
            }
        }
        Ok(())
    }
}

/// 項の子を取り出し、葉の場所に置き換えて `out` へ積む。
fn take_term_children(term: &mut Term, out: &mut Vec<Term>) {
    match term {
        Term::ListValue(items)
        | Term::SetValue(items)
        | Term::App {
            arguments: items, ..
        } => {
            out.extend(std::mem::take(items).into_iter().flatten());
        }
        Term::MapValue { keys, values } => {
            out.extend(std::mem::take(keys).into_iter().flatten());
            out.extend(std::mem::take(values).into_iter().flatten());
        }
        Term::DataValue { fields, .. } => {
            out.extend(std::mem::take(fields).into_iter().flatten());
        }
        Term::Field(_, receiver)
        | Term::Measure(_, receiver)
        | Term::Neg(receiver)
        | Term::Scale(_, receiver) => {
            out.push(std::mem::replace(&mut **receiver, Term::Unit));
        }
        Term::Add(left, right) => {
            out.push(std::mem::replace(&mut **left, Term::Unit));
            out.push(std::mem::replace(&mut **right, Term::Unit));
        }
        Term::Var(..)
        | Term::Integer(..)
        | Term::Character(..)
        | Term::Float64(..)
        | Term::Float32(..)
        | Term::Decimal { .. }
        | Term::Boolean(..)
        | Term::Unit
        | Term::String(..)
        | Term::BytesValue(..)
        | Term::TargetValue(..) => {}
    }
}

impl Drop for Term {
    fn drop(&mut self) {
        // `Box` の入れ子を再帰で落とすと、項の鎖の長さだけスタックを使う。
        // 子を `Unit` に置き換えて積み重ねへ移し、各節点は子を持たない形で落とす。
        let mut pending = Vec::new();
        take_term_children(self, &mut pending);
        while let Some(mut term) = pending.pop() {
            take_term_children(&mut term, &mut pending);
        }
    }
}

/// 篩型が値に要求する条件。
///
/// `And`・`Or` の連なりは長さで積み重なるので、導出の `Clone`・`PartialEq`・
/// `Ord`・`Hash`・`Debug` と `Drop` を使わず、明示の積み重ねで辿る実装を持つ。
pub enum Pred {
    /// 常に成り立つ。
    True,
    /// 成り立たない。
    False,
    /// 二つの項が等しい。
    Eq(Term, Term),
    /// 左の項が右の項以下である。
    Le(Term, Term),
    /// 左の項が右の項より小さい。
    Lt(Term, Term),
    /// sort ごとの比較。浮動小数点数や十進の小数のように、等号と順序の意味が
    /// 項の形だけでは決まらない sort のために、比較の sort を明示して持つ。
    Compare {
        /// 比較する項の sort。
        sort: Sort,
        /// 比較の種類。
        op: Comparison,
        /// 左の項。
        left: Term,
        /// 右の項。
        right: Term,
    },
    /// 浮動小数点数の分類。
    FloatClass {
        /// 値の幅。
        width: FloatWidth,
        /// 要求する分類。
        class: FloatClass,
        /// 分類する値。
        value: Term,
    },
    /// 十進の小数が、その値を表す形（正規化した係数と桁数）で表されている。
    DecimalRepresented(Term),
    /// 文字列のすべての文字が `lo` 以上 `hi` 以下である。
    CharactersIn {
        /// 調べる文字列の項。
        text: Term,
        /// 許す文字の下端。
        lo: char,
        /// 許す文字の上端。
        hi: char,
    },
    /// 対象の値が、種類と閉じた範囲で決まる集合に属する。
    Member {
        /// 対象の種類。範囲の種類と一致することを検査する。
        kind: scope::Kind,
        /// 所属を調べる値。
        value: Term,
        /// 閉じた範囲。相対形は篩型では表さない。
        range: scope::Range,
    },
    /// データ型の値が指定の構成子で構築されている。
    ConstructorIs {
        /// 調べる値。
        value: Term,
        /// 期待する構成子の名前。
        constructor: ConName,
    },
    /// 二つの項の sort の観測が構造で等しい（Lean の `Pred.obsEq`。内部の述語で、
    /// 利用者の篩には書けない）。data の sort では観測できる欄が等しいことを表す。
    /// 篩の整形式は今 data の sort だけを許す（Lean の `Pred.Sorted`）。
    ObsEq(Sort, Term, Term),
    /// 二つの述語がともに成り立つ。
    And(Box<Pred>, Box<Pred>),
    /// 二つの述語のどちらかが成り立つ。
    Or(Box<Pred>, Box<Pred>),
    /// 述語が成り立たない。
    Not(Box<Pred>),
}

/// 構成子を宣言の順に区別する番号。導出の `PartialEq`・`Ord`・`Hash` が
/// 構成子を区別する順序と同じにする（`Pred` の宣言を変えたらここも直す）。
fn pred_rank(pred: &Pred) -> u8 {
    match pred {
        Pred::True => 0,
        Pred::False => 1,
        Pred::Eq(..) => 2,
        Pred::Le(..) => 3,
        Pred::Lt(..) => 4,
        Pred::Compare { .. } => 5,
        Pred::FloatClass { .. } => 6,
        Pred::DecimalRepresented(..) => 7,
        Pred::CharactersIn { .. } => 8,
        Pred::Member { .. } => 9,
        Pred::ConstructorIs { .. } => 10,
        Pred::ObsEq(..) => 11,
        Pred::And(..) => 12,
        Pred::Or(..) => 13,
        Pred::Not(..) => 14,
    }
}

/// `Clone` の組み直しの途中の節。左を写し終えて右を待つか、まだ写していない右を持つか、
/// `Not` の子を待つかを持つ。結果の並びと数を対応させないので、対応が崩れる経路が無い。
enum CloneFrame<'a> {
    Awaiting { op: ChainOp, left: Pred },
    Sibling { op: ChainOp, right: &'a Pred },
    Not,
}

/// 連なりの左と `Not` の子を葉まで下り、写した葉を返す。途中の右と `Not` を `frames` に積む。
///
/// 葉の構成子はすべてこの関数が写す。`And`・`Or`・`Not` を写す腕を持たないので、
/// 連なりを葉として写して篩を弱める経路が無い。
fn clone_pred_spine<'a>(mut cursor: &'a Pred, frames: &mut Vec<CloneFrame<'a>>) -> Pred {
    loop {
        match cursor {
            Pred::And(left, right) => {
                frames.push(CloneFrame::Sibling {
                    op: ChainOp::And,
                    right,
                });
                cursor = left;
            }
            Pred::Or(left, right) => {
                frames.push(CloneFrame::Sibling {
                    op: ChainOp::Or,
                    right,
                });
                cursor = left;
            }
            Pred::Not(argument) => {
                frames.push(CloneFrame::Not);
                cursor = argument;
            }
            Pred::True => return Pred::True,
            Pred::False => return Pred::False,
            Pred::Eq(left, right) => return Pred::Eq(left.clone(), right.clone()),
            Pred::ObsEq(sort, left, right) => {
                return Pred::ObsEq(sort.clone(), left.clone(), right.clone());
            }
            Pred::Le(left, right) => return Pred::Le(left.clone(), right.clone()),
            Pred::Lt(left, right) => return Pred::Lt(left.clone(), right.clone()),
            Pred::Compare {
                sort,
                op,
                left,
                right,
            } => {
                return Pred::Compare {
                    sort: sort.clone(),
                    op: op.clone(),
                    left: left.clone(),
                    right: right.clone(),
                };
            }
            Pred::FloatClass {
                width,
                class,
                value,
            } => {
                return Pred::FloatClass {
                    width: width.clone(),
                    class: class.clone(),
                    value: value.clone(),
                };
            }
            Pred::DecimalRepresented(value) => {
                return Pred::DecimalRepresented(value.clone());
            }
            Pred::CharactersIn { text, lo, hi } => {
                return Pred::CharactersIn {
                    text: text.clone(),
                    lo: *lo,
                    hi: *hi,
                };
            }
            Pred::Member { kind, value, range } => {
                return Pred::Member {
                    kind: *kind,
                    value: value.clone(),
                    range: range.clone(),
                };
            }
            Pred::ConstructorIs { value, constructor } => {
                return Pred::ConstructorIs {
                    value: value.clone(),
                    constructor: constructor.clone(),
                };
            }
        }
    }
}

/// 連なりを持たない構成子の等号。`And`・`Or`・`Not` は呼び出し側が扱う。
fn eq_pred_leaf(left: &Pred, right: &Pred) -> bool {
    match (left, right) {
        (Pred::True, Pred::True) | (Pred::False, Pred::False) => true,
        (Pred::ObsEq(s1, a1, b1), Pred::ObsEq(s2, a2, b2)) => s1 == s2 && a1 == a2 && b1 == b2,
        (Pred::Eq(a1, b1), Pred::Eq(a2, b2))
        | (Pred::Le(a1, b1), Pred::Le(a2, b2))
        | (Pred::Lt(a1, b1), Pred::Lt(a2, b2)) => a1 == a2 && b1 == b2,
        (
            Pred::Compare {
                sort: s1,
                op: o1,
                left: l1,
                right: r1,
            },
            Pred::Compare {
                sort: s2,
                op: o2,
                left: l2,
                right: r2,
            },
        ) => s1 == s2 && o1 == o2 && l1 == l2 && r1 == r2,
        (
            Pred::FloatClass {
                width: w1,
                class: c1,
                value: v1,
            },
            Pred::FloatClass {
                width: w2,
                class: c2,
                value: v2,
            },
        ) => w1 == w2 && c1 == c2 && v1 == v2,
        (Pred::DecimalRepresented(a), Pred::DecimalRepresented(b)) => a == b,
        (
            Pred::CharactersIn {
                text: t1,
                lo: l1,
                hi: h1,
            },
            Pred::CharactersIn {
                text: t2,
                lo: l2,
                hi: h2,
            },
        ) => t1 == t2 && l1 == l2 && h1 == h2,
        (
            Pred::Member {
                kind: k1,
                value: v1,
                range: r1,
            },
            Pred::Member {
                kind: k2,
                value: v2,
                range: r2,
            },
        ) => k1 == k2 && v1 == v2 && r1 == r2,
        (
            Pred::ConstructorIs {
                value: v1,
                constructor: c1,
            },
            Pred::ConstructorIs {
                value: v2,
                constructor: c2,
            },
        ) => v1 == v2 && c1 == c2,
        _ => false,
    }
}

/// 連なりを持たない構成子の順序。欄の宣言の順に比べる。
fn cmp_pred_leaf(left: &Pred, right: &Pred) -> Ordering {
    match (left, right) {
        (Pred::True, Pred::True) | (Pred::False, Pred::False) => Ordering::Equal,
        // 左・右の後に sort を比べる。data どうしの順序は sort の欄を足す前と同じである
        // （Lean の `Order.lean` の木は、data 以外の sort だけ子の末尾に sort の葉を足す）。
        (Pred::ObsEq(s1, a1, b1), Pred::ObsEq(s2, a2, b2)) => {
            a1.cmp(a2).then_with(|| b1.cmp(b2)).then_with(|| s1.cmp(s2))
        }
        (Pred::Eq(a1, b1), Pred::Eq(a2, b2))
        | (Pred::Le(a1, b1), Pred::Le(a2, b2))
        | (Pred::Lt(a1, b1), Pred::Lt(a2, b2)) => a1.cmp(a2).then_with(|| b1.cmp(b2)),
        (
            Pred::Compare {
                sort: s1,
                op: o1,
                left: l1,
                right: r1,
            },
            Pred::Compare {
                sort: s2,
                op: o2,
                left: l2,
                right: r2,
            },
        ) => s1
            .cmp(s2)
            .then_with(|| o1.cmp(o2))
            .then_with(|| l1.cmp(l2))
            .then_with(|| r1.cmp(r2)),
        (
            Pred::FloatClass {
                width: w1,
                class: c1,
                value: v1,
            },
            Pred::FloatClass {
                width: w2,
                class: c2,
                value: v2,
            },
        ) => w1.cmp(w2).then_with(|| c1.cmp(c2)).then_with(|| v1.cmp(v2)),
        (Pred::DecimalRepresented(a), Pred::DecimalRepresented(b)) => a.cmp(b),
        (
            Pred::CharactersIn {
                text: t1,
                lo: l1,
                hi: h1,
            },
            Pred::CharactersIn {
                text: t2,
                lo: l2,
                hi: h2,
            },
        ) => t1.cmp(t2).then_with(|| l1.cmp(l2)).then_with(|| h1.cmp(h2)),
        (
            Pred::Member {
                kind: k1,
                value: v1,
                range: r1,
            },
            Pred::Member {
                kind: k2,
                value: v2,
                range: r2,
            },
        ) => k1.cmp(k2).then_with(|| v1.cmp(v2)).then_with(|| r1.cmp(r2)),
        (
            Pred::ConstructorIs {
                value: v1,
                constructor: c1,
            },
            Pred::ConstructorIs {
                value: v2,
                constructor: c2,
            },
        ) => v1.cmp(v2).then_with(|| c1.cmp(c2)),
        // 連なりを持つ構成子は呼び出し側が扱う。構成子が違えば、宣言の順の番号で
        // 決める（`pred_rank` は構成子ごとに一意なので、番号が等しくなる組は無い）。
        _ => pred_rank(left).cmp(&pred_rank(right)),
    }
}

/// 連なりを持たない構成子の欄を、宣言の順に hash へ書く。
fn hash_pred_leaf<H: Hasher>(pred: &Pred, state: &mut H) {
    match pred {
        Pred::True | Pred::False => {}
        Pred::Eq(left, right) | Pred::Le(left, right) | Pred::Lt(left, right) => {
            left.hash(state);
            right.hash(state);
        }
        // data の sort は hash に混ぜない。sort の欄を足す前と同じ値にし、索引の候補の
        // 照合の回数を変えない。data 以外の sort だけ、項の後に sort を混ぜる。
        Pred::ObsEq(sort, left, right) => {
            left.hash(state);
            right.hash(state);
            if *sort != Sort::Data {
                sort.hash(state);
            }
        }
        Pred::Compare {
            sort,
            op,
            left,
            right,
        } => {
            sort.hash(state);
            op.hash(state);
            left.hash(state);
            right.hash(state);
        }
        Pred::FloatClass {
            width,
            class,
            value,
        } => {
            width.hash(state);
            class.hash(state);
            value.hash(state);
        }
        Pred::DecimalRepresented(value) => value.hash(state),
        Pred::CharactersIn { text, lo, hi } => {
            text.hash(state);
            lo.hash(state);
            hi.hash(state);
        }
        Pred::Member { kind, value, range } => {
            kind.hash(state);
            value.hash(state);
            range.hash(state);
        }
        Pred::ConstructorIs { value, constructor } => {
            value.hash(state);
            constructor.hash(state);
        }
        Pred::And(..) | Pred::Or(..) | Pred::Not(..) => {}
    }
}

/// 連なりを持たない構成子を、導出の `Debug` と同じ形で書く。
fn debug_pred_leaf(pred: &Pred, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match pred {
        Pred::True => f.write_str("True"),
        Pred::False => f.write_str("False"),
        Pred::Eq(left, right) => f.debug_tuple("Eq").field(left).field(right).finish(),
        Pred::ObsEq(sort, left, right) => f
            .debug_tuple("ObsEq")
            .field(sort)
            .field(left)
            .field(right)
            .finish(),
        Pred::Le(left, right) => f.debug_tuple("Le").field(left).field(right).finish(),
        Pred::Lt(left, right) => f.debug_tuple("Lt").field(left).field(right).finish(),
        Pred::Compare {
            sort,
            op,
            left,
            right,
        } => f
            .debug_struct("Compare")
            .field("sort", sort)
            .field("op", op)
            .field("left", left)
            .field("right", right)
            .finish(),
        Pred::FloatClass {
            width,
            class,
            value,
        } => f
            .debug_struct("FloatClass")
            .field("width", width)
            .field("class", class)
            .field("value", value)
            .finish(),
        Pred::DecimalRepresented(value) => {
            f.debug_tuple("DecimalRepresented").field(value).finish()
        }
        Pred::CharactersIn { text, lo, hi } => f
            .debug_struct("CharactersIn")
            .field("text", text)
            .field("lo", lo)
            .field("hi", hi)
            .finish(),
        Pred::Member { kind, value, range } => f
            .debug_struct("Member")
            .field("kind", kind)
            .field("value", value)
            .field("range", range)
            .finish(),
        Pred::ConstructorIs { value, constructor } => f
            .debug_struct("ConstructorIs")
            .field("value", value)
            .field("constructor", constructor)
            .finish(),
        Pred::And(..) | Pred::Or(..) | Pred::Not(..) => {
            debug_assert!(false, "連なりは積み重ねで書くので、この腕へは来ない");
            f.write_str("<chain>")
        }
    }
}

impl Clone for Pred {
    fn clone(&self) -> Self {
        let mut frames = Vec::new();
        let mut value = clone_pred_spine(self, &mut frames);
        while let Some(frame) = frames.pop() {
            match frame {
                CloneFrame::Awaiting { op, left } => {
                    value = match op {
                        ChainOp::And => Pred::And(Box::new(left), Box::new(value)),
                        ChainOp::Or => Pred::Or(Box::new(left), Box::new(value)),
                    };
                }
                CloneFrame::Sibling { op, right } => {
                    frames.push(CloneFrame::Awaiting { op, left: value });
                    value = clone_pred_spine(right, &mut frames);
                }
                CloneFrame::Not => value = Pred::Not(Box::new(value)),
            }
        }
        value
    }
}

impl PartialEq for Pred {
    fn eq(&self, other: &Self) -> bool {
        let mut pending = vec![(self, other)];
        while let Some((left, right)) = pending.pop() {
            if pred_rank(left) != pred_rank(right) {
                return false;
            }
            match (left, right) {
                (Pred::And(a1, b1), Pred::And(a2, b2)) | (Pred::Or(a1, b1), Pred::Or(a2, b2)) => {
                    pending.push((b1, b2));
                    pending.push((a1, a2));
                }
                (Pred::Not(a), Pred::Not(b)) => pending.push((a, b)),
                _ => {
                    if !eq_pred_leaf(left, right) {
                        return false;
                    }
                }
            }
        }
        true
    }
}

impl Eq for Pred {}

impl PartialOrd for Pred {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Pred {
    fn cmp(&self, other: &Self) -> Ordering {
        let mut pending = vec![(self, other)];
        while let Some((left, right)) = pending.pop() {
            match pred_rank(left).cmp(&pred_rank(right)) {
                Ordering::Equal => {}
                order @ (Ordering::Less | Ordering::Greater) => return order,
            }
            match (left, right) {
                (Pred::And(a1, b1), Pred::And(a2, b2)) | (Pred::Or(a1, b1), Pred::Or(a2, b2)) => {
                    pending.push((b1, b2));
                    pending.push((a1, a2));
                }
                (Pred::Not(a), Pred::Not(b)) => pending.push((a, b)),
                _ => match cmp_pred_leaf(left, right) {
                    Ordering::Equal => {}
                    order @ (Ordering::Less | Ordering::Greater) => return order,
                },
            }
        }
        Ordering::Equal
    }
}

impl Hash for Pred {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let mut pending = vec![self];
        while let Some(pred) = pending.pop() {
            state.write_u8(pred_rank(pred));
            match pred {
                Pred::And(left, right) | Pred::Or(left, right) => {
                    pending.push(right);
                    pending.push(left);
                }
                Pred::Not(argument) => pending.push(argument),
                leaf @ (Pred::True
                | Pred::False
                | Pred::Eq(..)
                | Pred::Le(..)
                | Pred::Lt(..)
                | Pred::Compare { .. }
                | Pred::FloatClass { .. }
                | Pred::DecimalRepresented(..)
                | Pred::CharactersIn { .. }
                | Pred::Member { .. }
                | Pred::ConstructorIs { .. }
                | Pred::ObsEq(..)) => hash_pred_leaf(leaf, state),
            }
        }
    }
}

impl fmt::Debug for Pred {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        enum Step<'a> {
            Pred(&'a Pred),
            Text(&'static str),
        }
        let mut steps = vec![Step::Pred(self)];
        while let Some(step) = steps.pop() {
            match step {
                Step::Text(text) => f.write_str(text)?,
                Step::Pred(Pred::And(left, right)) => {
                    f.write_str("And(")?;
                    steps.push(Step::Text(")"));
                    steps.push(Step::Pred(right));
                    steps.push(Step::Text(", "));
                    steps.push(Step::Pred(left));
                }
                Step::Pred(Pred::Or(left, right)) => {
                    f.write_str("Or(")?;
                    steps.push(Step::Text(")"));
                    steps.push(Step::Pred(right));
                    steps.push(Step::Text(", "));
                    steps.push(Step::Pred(left));
                }
                Step::Pred(Pred::Not(argument)) => {
                    f.write_str("Not(")?;
                    steps.push(Step::Text(")"));
                    steps.push(Step::Pred(argument));
                }
                Step::Pred(leaf) => debug_pred_leaf(leaf, f)?,
            }
        }
        Ok(())
    }
}

impl Drop for Pred {
    fn drop(&mut self) {
        // `Box` の入れ子を再帰で落とすと、連なりの長さだけスタックを使う。
        // 子を `True` に置き換えて積み重ねへ移し、各節点は子を持たない形で落とす。
        let mut pending = Vec::new();
        take_pred_children(self, &mut pending);
        while let Some(mut pred) = pending.pop() {
            take_pred_children(&mut pred, &mut pending);
        }
    }
}

/// `pred` の連なりの子を取り出し、`True` の場所に置き換えて `out` へ積む。
fn take_pred_children(pred: &mut Pred, out: &mut Vec<Pred>) {
    match pred {
        Pred::And(left, right) | Pred::Or(left, right) => {
            out.push(std::mem::replace(&mut **left, Pred::True));
            out.push(std::mem::replace(&mut **right, Pred::True));
        }
        Pred::Not(argument) => out.push(std::mem::replace(&mut **argument, Pred::True)),
        Pred::True
        | Pred::False
        | Pred::Eq(..)
        | Pred::Le(..)
        | Pred::Lt(..)
        | Pred::Compare { .. }
        | Pred::FloatClass { .. }
        | Pred::DecimalRepresented(..)
        | Pred::CharactersIn { .. }
        | Pred::Member { .. }
        | Pred::ConstructorIs { .. }
        | Pred::ObsEq(..) => {}
    }
}

/// 篩型の束縛名。表示だけに使い、型の等号には影響させない。
///
/// 束縛名を等号・hash・順序から外すことで、名前だけが違う篩型（α 同値な形）を
/// 同じ型として扱える。名前は診断と表示のために保持する。
#[derive(Clone, Debug)]
pub struct BinderName(pub String);

impl PartialEq for BinderName {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for BinderName {}

impl Hash for BinderName {
    fn hash<H: Hasher>(&self, _state: &mut H) {
        // 束縛名は表示だけに使い、型の等号に影響させない。
    }
}

impl PartialOrd for BinderName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BinderName {
    fn cmp(&self, _other: &Self) -> Ordering {
        Ordering::Equal
    }
}

/// 値の束縛の番号を項へ置き換える環境。
///
/// `images` の範囲の番号はその像に置き換え、範囲の外の番号 `i` は
/// `Bound(i - images.len() + shift_rest)` に移す。Lean の `termBind` が受け取る像のうち、
/// 先頭の有限個だけを明示の項に置き換えて残りを一様に番号で移す形に当たる。
/// 値の束縛を越えるときは、呼び出し側が束縛を残す像を先頭に足して `shift_rest` を増やす
/// （Lean の `upValues` に当たる）。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct ValueEnv {
    /// 先頭から順に、値の束縛の番号に対応する像。`None` は項として表せない値。
    pub images: Vec<Option<Term>>,
    /// `images` の外の番号を移す量。束縛を越えるたびに増やす。
    pub shift_rest: u32,
}

impl ValueEnv {
    /// 束縛の番号 `index` の像を返す。明示の `None` の番号は `None` を返す。
    ///
    /// Lean の `termBind?` と同じく、像の無いことを「項として表していない」として
    /// 呼び出し側へ残す。最上位と子の位置では、呼び出し側が `termBind` の
    /// `getD (.integer 0)` に合わせて整数の 0 にする。
    fn image_opt(&self, index: u32) -> Option<Term> {
        match usize::try_from(index)
            .ok()
            .and_then(|slot| self.images.get(slot))
        {
            Some(Some(term)) => Some(term.clone()),
            Some(None) => None,
            None => Some(self.shifted_image(index)),
        }
    }

    /// 像の範囲の外の番号を、`shift_rest` だけずらした変数にする。
    ///
    /// 移した番号が `u32` に収まらないときは、この関数が失敗を返せないため、
    /// 像の無い番号と同じ整数の 0 にする（実際の番号は束縛の深さより十分小さい）。
    fn shifted_image(&self, index: u32) -> Term {
        let Ok(len) = u32::try_from(self.images.len()) else {
            return Term::Integer(0);
        };
        let Some(rest) = index.checked_sub(len) else {
            return Term::Integer(0);
        };
        match rest.checked_add(self.shift_rest) {
            Some(shifted) => Term::Var(TermVar::Bound(shifted)),
            None => Term::Integer(0),
        }
    }

    /// 値の束縛を一つ越えた環境（Lean の `upValues`）。
    ///
    /// 先頭に、越えた束縛自身を指す番号 0 の像を足す。既存の像の番号はすべて一つ
    /// ずらし（`Bound(i)` を `Bound(i+1)` にする）、像の範囲の外の番号を移す量も
    /// 一つ増やす。これで、越えた束縛の内側の番号が、外側の環境の番号へ正しく写る。
    ///
    /// 像の項を移せない（番号が `u32` に収まらない）ときは、`shifted_image` と同じく
    /// その項を整数の 0 にする。この関数は失敗を返せないので、像を落として篩を弱める
    /// のではなく、その番号に整数の 0 を置く（実際の番号は束縛の深さより十分小さい）。
    /// `shift_rest` が増やせないときも同じ理由で上限に留める。その場合は、範囲の外の
    /// 番号の移動が `shifted_image` の桁あふれと同じく整数の 0 になる。
    pub(crate) fn lifted(&self) -> ValueEnv {
        let mut images = Vec::with_capacity(self.images.len().saturating_add(1));
        images.push(Some(Term::Var(TermVar::Bound(0))));
        for image in &self.images {
            images.push(image.as_ref().map(|term| match term.shift(1, 0) {
                Some(shifted) => shifted,
                None => Term::Integer(0),
            }));
        }
        ValueEnv {
            images,
            shift_rest: self.shift_rest.saturating_add(1),
        }
    }
}

/// 項の sort を引くための文脈。変数の sort は、型の中の束縛と本体の局所の束縛から引く。
pub trait SortCtx {
    /// 型の中の値の束縛の de Bruijn 番号の sort。
    fn bound(&self, index: u32) -> Option<Sort>;
    /// 本体の中の局所の束縛の sort。
    fn local(&self, id: BindingId) -> Option<Sort>;
    /// 呼び出しの評価済みの引数の sort。既定は持たない（既存の実装者の振る舞いを保つ）。
    fn arg_slot(&self, call: NodeId, index: u32) -> Option<Sort> {
        let _ = (call, index);
        None
    }
    /// 変数を参照できるか（Lean の `Ctx.Readable`）。sort を持つ変数は参照できる。sort を
    /// 持たない値（型パラメータ・関数などの値）も、文脈にあれば列・対応・集合・データの値の
    /// 位置の中から参照できる。既定は sort の有無で答える（既存の実装者の振る舞いを保つ）。
    fn readable(&self, var: &TermVar) -> bool {
        match var {
            TermVar::Bound(index) => self.bound(*index).is_some(),
            TermVar::Local(id) => self.local(*id).is_some(),
            TermVar::ArgSlot { call, index } => self.arg_slot(*call, *index).is_some(),
        }
    }
}

/// 述語の sort の検査の誤り。最初に見つかった一つを返す。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SortError {
    /// 項の sort が期待と違う。
    Mismatch {
        /// 期待した sort。
        expected: Sort,
        /// 実際の sort。
        found: Sort,
    },
    /// 項に sort が無い。
    NoSort,
    /// 変数の sort を文脈から引けない。
    UnboundVar(TermVar),
    /// その sort の値に、その種類の比較を許さない（Lean の `Comparison.Allowed`）。
    ComparisonNotAllowed {
        /// 比較する項の sort。
        sort: Sort,
        /// 許されない比較の種類。
        op: Comparison,
    },
}

/// 連言の葉を、左から順に `out` の末尾へ足す。`True` は落とし、`And` は左右とも
/// 葉までほどく（`Or`・`Not` は葉として残す）。Lean の `Pred.conjuncts` と同じ並びにする。
///
/// 連なりが長さで積み重なるので、右の部分木を積み重ねへ回して再帰を避ける。
pub(crate) fn extend_conjuncts(out: &mut Vec<Pred>, pred: &Pred) {
    let mut pending = vec![pred];
    while let Some(pred) = pending.pop() {
        match pred {
            Pred::True => {}
            Pred::And(left, right) => {
                pending.push(right);
                pending.push(left);
            }
            leaf @ (Pred::False
            | Pred::Eq(..)
            | Pred::Le(..)
            | Pred::Lt(..)
            | Pred::Compare { .. }
            | Pred::FloatClass { .. }
            | Pred::DecimalRepresented(..)
            | Pred::CharactersIn { .. }
            | Pred::Member { .. }
            | Pred::ConstructorIs { .. }
            | Pred::ObsEq(..)
            | Pred::Or(..)
            | Pred::Not(_)) => out.push(leaf.clone()),
        }
    }
}

/// 篩型が持つ述語の共有の写し。型の複製と解放で述語の木を写さず、参照の数だけを
/// 増減する。型は段のスレッドから呼び出し側へ返す（`pipeline::on_large_stack` は
/// `Send` を要する）ので `Arc` にする。述語を書き換えるときは `Arc::make_mut` で、
/// 共有していれば写してから書き換える（設計書 02-05「Representation of types and effects」）。
pub type SharedPred = std::sync::Arc<Pred>;

/// `and_of_conjuncts` の結果と同じ形か（`True` でなく、`And` の左が葉で右へ入れ子に
/// した連なり）。この形の述語は `extend_conjuncts` と `and_of_conjuncts` で組み直しても
/// 同じ木になるので、組み直さずに共有してよい。
pub(crate) fn is_conjunct_normal(pred: &Pred) -> bool {
    let mut cursor = pred;
    loop {
        match cursor {
            Pred::True => return false,
            Pred::And(left, right) => {
                if matches!(**left, Pred::True | Pred::And(..)) {
                    return false;
                }
                cursor = right;
            }
            Pred::False
            | Pred::Eq(..)
            | Pred::Le(..)
            | Pred::Lt(..)
            | Pred::Compare { .. }
            | Pred::FloatClass { .. }
            | Pred::DecimalRepresented(..)
            | Pred::CharactersIn { .. }
            | Pred::Member { .. }
            | Pred::ConstructorIs { .. }
            | Pred::ObsEq(..)
            | Pred::Or(..)
            | Pred::Not(_) => return true,
        }
    }
}

/// 連言の葉の並びを、右へ入れ子にした `And` へ組み直す（Lean の `Pred.ofConjuncts`）。
/// 空の並びは `True`、一つの葉はその葉になる。
pub(crate) fn and_of_conjuncts(mut leaves: Vec<Pred>) -> Pred {
    let Some(mut right) = leaves.pop() else {
        return Pred::True;
    };
    while let Some(left) = leaves.pop() {
        right = Pred::And(Box::new(left), Box::new(right));
    }
    right
}

/// 連言・選言の同じ演算子の連なりを区別する。
#[derive(Clone, Copy)]
enum ChainOp {
    And,
    Or,
}

/// 列・対応・集合・データの値の位置の項を、参照の検査の待ちへ元の順に積む。
fn push_slot_terms<'a>(pending: &mut Vec<&'a Term>, slots: &'a [Option<Term>]) {
    for term in slots.iter().rev().flatten() {
        pending.push(term);
    }
}

impl Term {
    /// 値の変数の番号を、`cutoff` 以上のものだけ `k` 増やす（Lean の `Ty.shiftV` の項の場合）。
    ///
    /// 番号が `u32` に収まらないときだけ `None` を返す。葉の `Bound` の番号の `checked_add`
    /// の失敗だけであり、組み直しの対応の崩れは `None` に混ぜない（親の枠が子の結果を持つ）。
    /// 呼び出し側は `None` を処理系の不具合として扱う（AGENTS.md「実装の規約」の
    /// 「失敗を panic で表さない」）。
    pub fn shift(&self, k: u32, cutoff: u32) -> Option<Term> {
        let mut rebuilder = ShiftRebuild { k, cutoff };
        rebuild_term(self, &mut rebuilder).ok()
    }

    /// 束縛の番号を `env` の像へ置き換える（Lean の `termBind`）。
    ///
    /// `Local` と `ArgSlot` は型の中の de Bruijn 番号ではないので変えない。
    /// 最上位と `Field`・`Measure`・`Add` などの子の位置では、像の無い番号を
    /// Lean の `termBind` の `getD (.integer 0)` に合わせて整数の 0 にする。
    /// 列・対応・集合・データの値の位置の中では、位置の意味を保つため `None` を残す
    /// （Lean の `slotBind`）。最上位が像の無い変数のときの整数の 0 は、Lean の
    /// `(termBind? ν t).getD (.integer 0)` と同じ意味であり、組み直しの失敗を埋める
    /// 値ではない。
    pub fn bind(&self, env: &ValueEnv) -> Term {
        match self.bind_opt(env) {
            Some(term) => term,
            None => Term::Integer(0),
        }
    }

    /// 束縛の番号を `env` の像へ置き換える（Lean の `termBind?`）。
    ///
    /// 像の無い変数は、項として表していない値として `None` を返す。位置の中
    /// （列・対応・集合・データの値）ではこの `None` をそのまま位置に残し、
    /// 位置の外では整数の 0 にする。`None` を返すのは最上位が像の無い変数の場合だけであり、
    /// 組み直しの途中で取り出しに失敗する経路は無い（`rebuild_term` の枠が子の結果を持つ）。
    fn bind_opt(&self, env: &ValueEnv) -> Option<Term> {
        match self {
            Term::Var(TermVar::Bound(index)) => env.image_opt(*index),
            Term::Var(TermVar::Local(_) | TermVar::ArgSlot { .. })
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::ListValue(_)
            | Term::BytesValue(_)
            | Term::MapValue { .. }
            | Term::SetValue(_)
            | Term::DataValue { .. }
            | Term::TargetValue(_)
            | Term::Field(..)
            | Term::Measure(..)
            | Term::Add(..)
            | Term::Neg(_)
            | Term::Scale(..)
            | Term::App { .. } => {
                let mut rebuilder = BindRebuild { env };
                // この組み直しの葉は失敗しない。
                match rebuild_term(self, &mut rebuilder) {
                    Ok(term) => Some(term),
                    Err(never) => match never {},
                }
            }
        }
    }

    /// 項の sort。sort を持たなければ `None`（Lean の `Term.HasSort`）。
    ///
    /// 欄の射影は受け手が `Data` のとき、measure は引数が measure の入力の sort のときに
    /// だけ sort を持つ（Lean の `Term.Shape` と同じ）。
    pub fn sort(&self, ctx: &dyn SortCtx) -> Option<Sort> {
        self.sort_checked(ctx).ok()
    }

    /// sort の誤りを理由ごと返す（証明書の項の検査で、数えを変えずに引数の
    /// sort を確かめるために公開する）。
    pub fn sort_result(&self, ctx: &dyn SortCtx) -> Result<Sort, SortError> {
        self.sort_checked(ctx)
    }

    /// sort の誤りの理由を保ったまま sort を引く。公開の `sort` は理由を捨てる。
    fn sort_checked(&self, ctx: &dyn SortCtx) -> Result<Sort, SortError> {
        enum Task<'a> {
            Visit(&'a Term),
            Expect(&'a Term, Sort),
            Check(Sort),
            Push(Sort),
            Field(&'a FieldRef),
        }
        let mut tasks = vec![Task::Visit(self)];
        let mut sorts: Vec<Sort> = Vec::new();
        while let Some(task) = tasks.pop() {
            match task {
                Task::Visit(term) => match term {
                    Term::Var(TermVar::Bound(index)) => sorts.push(
                        ctx.bound(*index)
                            .ok_or(SortError::UnboundVar(TermVar::Bound(*index)))?,
                    ),
                    Term::Var(TermVar::Local(id)) => sorts.push(
                        ctx.local(*id)
                            .ok_or(SortError::UnboundVar(TermVar::Local(*id)))?,
                    ),
                    // 呼び出しの引数の sort は `SortCtx::arg_slot` から引く。既定は
                    // `None` なので、既定の文脈では今までどおり引けない変数として返す。
                    Term::Var(TermVar::ArgSlot { call, index }) => {
                        sorts.push(ctx.arg_slot(*call, *index).ok_or(SortError::UnboundVar(
                            TermVar::ArgSlot {
                                call: *call,
                                index: *index,
                            },
                        ))?)
                    }
                    Term::Integer(_) => sorts.push(Sort::Integer),
                    Term::Character(_) => sorts.push(Sort::Character),
                    Term::Float64(_) => sorts.push(Sort::Float64),
                    Term::Float32(_) => sorts.push(Sort::Float32),
                    Term::Decimal { .. } => sorts.push(Sort::Decimal),
                    Term::Boolean(_) => sorts.push(Sort::Boolean),
                    Term::Unit => sorts.push(Sort::Unit),
                    Term::String(_) => sorts.push(Sort::String),
                    // Lean の `Term.HasSort` は `References` も要求する。列・対応・集合・
                    // データの値の位置は `Term.Shape` が見ないが、`Term.VarsIn` は位置の
                    // 中の変数も辿るので、位置の中の変数が文脈にあることを確かめる。
                    // 位置の中の項の sort も Lean の `termAppsFormed?` と同じく再帰的に調べる。
                    Term::ListValue(items) => {
                        term.check_references(ctx)?;
                        for item in items.iter().flatten() {
                            item.apps_formed(ctx)?;
                        }
                        sorts.push(Sort::List);
                    }
                    Term::BytesValue(_) => sorts.push(Sort::Bytes),
                    Term::MapValue { keys, values } => {
                        term.check_references(ctx)?;
                        for item in keys.iter().chain(values).flatten() {
                            item.apps_formed(ctx)?;
                        }
                        sorts.push(Sort::Map);
                    }
                    Term::SetValue(items) => {
                        term.check_references(ctx)?;
                        for item in items.iter().flatten() {
                            item.apps_formed(ctx)?;
                        }
                        sorts.push(Sort::Set);
                    }
                    Term::DataValue { fields, .. } => {
                        term.check_references(ctx)?;
                        for item in fields.iter().flatten() {
                            item.apps_formed(ctx)?;
                        }
                        sorts.push(Sort::Data);
                    }
                    Term::TargetValue(target) => sorts.push(Sort::Target(target.kind())),
                    Term::Field(reference, receiver) => {
                        tasks.push(Task::Field(reference));
                        tasks.push(Task::Expect(receiver, Sort::Data));
                    }
                    Term::Measure(measure, argument) => {
                        tasks.push(Task::Push(Sort::Integer));
                        tasks.push(Task::Expect(argument, measure.input()));
                    }
                    Term::Add(left, right) => {
                        tasks.push(Task::Push(Sort::Integer));
                        tasks.push(Task::Expect(right, Sort::Integer));
                        tasks.push(Task::Expect(left, Sort::Integer));
                    }
                    Term::Neg(argument) | Term::Scale(_, argument) => {
                        tasks.push(Task::Push(Sort::Integer));
                        tasks.push(Task::Expect(argument, Sort::Integer));
                    }
                    // 記号の適用は、署名の結果の sort が fixed のときその sort を持つ
                    // （Lean の `Term.Shape` の `app`）。結果が型変数か観測の無い型のときは
                    // sort を持たない。
                    Term::App { head, arguments } => {
                        term.check_references(ctx)?;
                        if !symbol_sig_ok(&head.symbol, &head.sig)
                            || head.sig.arguments.len() != arguments.len()
                        {
                            return Err(SortError::NoSort);
                        }
                        match &head.sig.result {
                            SortSlot::Fixed(sort) => {
                                tasks.push(Task::Push(sort.clone()));
                            }
                            SortSlot::TVar(_) | SortSlot::Unobserved => {
                                return Err(SortError::NoSort);
                            }
                        }
                        for (slot, argument) in
                            head.sig.arguments.iter().zip(arguments.iter()).rev()
                        {
                            match (slot, argument) {
                                (SortSlot::Fixed(expected), Some(argument)) => {
                                    tasks.push(Task::Expect(argument, expected.clone()));
                                }
                                (_, Some(argument)) => {
                                    argument.sort_checked(ctx)?;
                                }
                                (_, None) => {}
                            }
                        }
                    }
                },
                Task::Expect(term, expected) => {
                    tasks.push(Task::Check(expected));
                    tasks.push(Task::Visit(term));
                }
                Task::Check(expected) => {
                    let found = sorts.pop().ok_or(SortError::NoSort)?;
                    if found != expected {
                        return Err(SortError::Mismatch { expected, found });
                    }
                }
                Task::Push(sort) => sorts.push(sort),
                Task::Field(reference) => sorts.push(reference.result.clone()),
            }
        }
        sorts.pop().ok_or(SortError::NoSort)
    }

    /// この項とその容器の位置の中の記号の適用が、署名の形と固定の引数の sort に合う
    /// （Lean の `termAppsFormed?`）。容器の位置の中の素の変数は、sort を持たなくても
    /// 参照できるだけでよい。
    fn apps_formed(&self, ctx: &dyn SortCtx) -> Result<(), SortError> {
        match self {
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
            | Term::TargetValue(_) => Ok(()),
            Term::Field(_, argument) | Term::Measure(_, argument) | Term::Neg(argument) => {
                argument.apps_formed(ctx)
            }
            Term::Scale(_, argument) => argument.apps_formed(ctx),
            Term::Add(left, right) => {
                left.apps_formed(ctx)?;
                right.apps_formed(ctx)
            }
            Term::ListValue(items) | Term::SetValue(items) => {
                for item in items.iter().flatten() {
                    item.apps_formed(ctx)?;
                }
                Ok(())
            }
            Term::DataValue { fields, .. } => {
                for item in fields.iter().flatten() {
                    item.apps_formed(ctx)?;
                }
                Ok(())
            }
            Term::MapValue { keys, values } => {
                for item in keys.iter().chain(values).flatten() {
                    item.apps_formed(ctx)?;
                }
                Ok(())
            }
            Term::App { head, arguments } => {
                if !symbol_sig_ok(&head.symbol, &head.sig)
                    || head.sig.arguments.len() != arguments.len()
                {
                    return Err(SortError::NoSort);
                }
                for (slot, argument) in head.sig.arguments.iter().zip(arguments.iter()) {
                    match (slot, argument) {
                        (SortSlot::Fixed(expected), Some(argument)) => {
                            let found = argument.sort_result(ctx)?;
                            if found != *expected {
                                return Err(SortError::Mismatch {
                                    expected: expected.clone(),
                                    found,
                                });
                            }
                            argument.apps_formed(ctx)?;
                        }
                        (SortSlot::TVar(_) | SortSlot::Unobserved, Some(argument)) => {
                            argument.apps_formed(ctx)?;
                        }
                        (_, None) => {}
                    }
                }
                Ok(())
            }
        }
    }

    /// この項が参照する値の変数が、すべて文脈にあることを確かめる
    /// （Lean の `Term.VarsIn` と `Term.References`）。
    ///
    /// Lean の `Term.HasSort` は `References` と `Shape` の両方を要求する。`Shape` が
    /// 見ない位置（列・対応・集合・データの値）の中の変数も、ここで辿る。位置の項の
    /// sort は `Shape` が要求しないので、この関数は sort を引かず、参照できること
    /// （`SortCtx::readable`、Lean の `Ctx.Readable`）だけを確かめる。
    fn check_references(&self, ctx: &dyn SortCtx) -> Result<(), SortError> {
        let mut pending: Vec<&Term> = vec![self];
        while let Some(term) = pending.pop() {
            match term {
                Term::Var(var) => {
                    if !ctx.readable(var) {
                        return Err(SortError::UnboundVar(var.clone()));
                    }
                }
                Term::Field(_, receiver)
                | Term::Measure(_, receiver)
                | Term::Neg(receiver)
                | Term::Scale(_, receiver) => pending.push(receiver),
                Term::Add(left, right) => {
                    pending.push(right);
                    pending.push(left);
                }
                Term::ListValue(items)
                | Term::SetValue(items)
                | Term::App {
                    arguments: items, ..
                } => {
                    push_slot_terms(&mut pending, items);
                }
                Term::DataValue { fields, .. } => push_slot_terms(&mut pending, fields),
                Term::MapValue { keys, values } => {
                    push_slot_terms(&mut pending, values);
                    push_slot_terms(&mut pending, keys);
                }
                Term::Integer(_)
                | Term::Character(_)
                | Term::Float64(_)
                | Term::Float32(_)
                | Term::Decimal { .. }
                | Term::Boolean(_)
                | Term::Unit
                | Term::String(_)
                | Term::BytesValue(_)
                | Term::TargetValue(_) => {}
            }
        }
        Ok(())
    }

    /// この項が `expected` の sort を持つことを確かめる。
    fn expect_sort(&self, expected: Sort, ctx: &dyn SortCtx) -> Result<(), SortError> {
        let found = self.sort_checked(ctx)?;
        if found == expected {
            Ok(())
        } else {
            Err(SortError::Mismatch { expected, found })
        }
    }
}

impl Pred {
    /// 値の変数の番号を、`cutoff` 以上のものだけ `k` 増やす
    /// （Lean の `liftRef`・`Ty.shiftV` の述語の場合）。
    ///
    /// `And`・`Or` の同じ演算子の連なりは長さで積み重なるため、再帰で下りずに
    /// 明示の積み重ねで葉まで下りる（AGENTS.md「再帰の深さ」）。左の結果は親の枠が
    /// 持ち、右の結果が出た時点で組み直すので、取り出しの失敗で `None` になる経路は無い。
    /// `None` を返すのは、葉の項の `shift` が番号の桁あふれで `None` を返したときだけである。
    pub fn shift(&self, k: u32, cutoff: u32) -> Option<Pred> {
        enum Frame<'a> {
            /// 左を訪ねており、右を覚えている。
            AndLeft(&'a Pred),
            OrLeft(&'a Pred),
            /// 左を組み終え、右を待つ。
            AndRight {
                left: Pred,
            },
            OrRight {
                left: Pred,
            },
            /// 引数を待つ。
            Not,
        }
        enum Work<'a> {
            Visit(&'a Pred),
            Deliver(Pred),
        }

        let mut frames: Vec<Frame<'_>> = Vec::new();
        let mut work = Work::Visit(self);
        loop {
            match work {
                Work::Visit(pred) => match pred {
                    Self::And(left, right) => {
                        frames.push(Frame::AndLeft(right));
                        work = Work::Visit(left);
                    }
                    Self::Or(left, right) => {
                        frames.push(Frame::OrLeft(right));
                        work = Work::Visit(left);
                    }
                    Self::Not(argument) => {
                        frames.push(Frame::Not);
                        work = Work::Visit(argument);
                    }
                    Self::True => work = Work::Deliver(Self::True),
                    Self::False => work = Work::Deliver(Self::False),
                    Self::Eq(left, right) => {
                        work = Work::Deliver(Self::Eq(
                            left.shift(k, cutoff)?,
                            right.shift(k, cutoff)?,
                        ));
                    }
                    Self::Le(left, right) => {
                        work = Work::Deliver(Self::Le(
                            left.shift(k, cutoff)?,
                            right.shift(k, cutoff)?,
                        ));
                    }
                    Self::Lt(left, right) => {
                        work = Work::Deliver(Self::Lt(
                            left.shift(k, cutoff)?,
                            right.shift(k, cutoff)?,
                        ));
                    }
                    Self::ObsEq(sort, left, right) => {
                        work = Work::Deliver(Self::ObsEq(
                            sort.clone(),
                            left.shift(k, cutoff)?,
                            right.shift(k, cutoff)?,
                        ));
                    }
                    Self::Compare {
                        sort,
                        op,
                        left,
                        right,
                    } => {
                        work = Work::Deliver(Self::Compare {
                            sort: sort.clone(),
                            op: op.clone(),
                            left: left.shift(k, cutoff)?,
                            right: right.shift(k, cutoff)?,
                        });
                    }
                    Self::FloatClass {
                        width,
                        class,
                        value,
                    } => {
                        work = Work::Deliver(Self::FloatClass {
                            width: width.clone(),
                            class: class.clone(),
                            value: value.shift(k, cutoff)?,
                        });
                    }
                    Self::DecimalRepresented(value) => {
                        work = Work::Deliver(Self::DecimalRepresented(value.shift(k, cutoff)?));
                    }
                    Self::CharactersIn { text, lo, hi } => {
                        work = Work::Deliver(Self::CharactersIn {
                            text: text.shift(k, cutoff)?,
                            lo: *lo,
                            hi: *hi,
                        });
                    }
                    Self::Member { kind, value, range } => {
                        work = Work::Deliver(Self::Member {
                            kind: *kind,
                            value: value.shift(k, cutoff)?,
                            range: range.clone(),
                        });
                    }
                    Self::ConstructorIs { value, constructor } => {
                        work = Work::Deliver(Self::ConstructorIs {
                            value: value.shift(k, cutoff)?,
                            constructor: constructor.clone(),
                        });
                    }
                },
                Work::Deliver(pred) => match frames.pop() {
                    None => return Some(pred),
                    Some(Frame::AndLeft(right)) => {
                        frames.push(Frame::AndRight { left: pred });
                        work = Work::Visit(right);
                    }
                    Some(Frame::OrLeft(right)) => {
                        frames.push(Frame::OrRight { left: pred });
                        work = Work::Visit(right);
                    }
                    Some(Frame::AndRight { left }) => {
                        work = Work::Deliver(Self::And(Box::new(left), Box::new(pred)));
                    }
                    Some(Frame::OrRight { left }) => {
                        work = Work::Deliver(Self::Or(Box::new(left), Box::new(pred)));
                    }
                    Some(Frame::Not) => {
                        work = Work::Deliver(Self::Not(Box::new(pred)));
                    }
                },
            }
        }
    }

    /// 束縛の番号を `env` の像へ置き換える（Lean の `predBind`）。
    ///
    /// `And`・`Or` の連なりと `Not` の入れ子は明示の積み重ねで下りる。左の結果は
    /// 親の枠が持ち、右の結果が出た時点で組み直すので、結果の並びと数を対応させない。
    /// 葉の項は `Term::bind` が自分で積み重ねで辿る。
    pub fn bind(&self, env: &ValueEnv) -> Pred {
        enum Frame<'a> {
            /// 左を組み終え、右を待つ。
            AndRight {
                left: Pred,
            },
            OrRight {
                left: Pred,
            },
            /// 左を訪ねており、右を覚えている。
            AndLeft(&'a Pred),
            OrLeft(&'a Pred),
            /// 引数を待つ。
            Not,
        }
        enum Work<'a> {
            Visit(&'a Pred),
            Deliver(Pred),
        }

        let mut frames: Vec<Frame<'_>> = Vec::new();
        let mut work = Work::Visit(self);
        loop {
            match work {
                Work::Visit(pred) => match pred {
                    Self::And(left, right) => {
                        frames.push(Frame::AndLeft(right));
                        work = Work::Visit(left);
                    }
                    Self::Or(left, right) => {
                        frames.push(Frame::OrLeft(right));
                        work = Work::Visit(left);
                    }
                    Self::Not(argument) => {
                        frames.push(Frame::Not);
                        work = Work::Visit(argument);
                    }
                    Self::True => work = Work::Deliver(Self::True),
                    Self::False => work = Work::Deliver(Self::False),
                    Self::Eq(left, right) => {
                        work = Work::Deliver(Self::Eq(left.bind(env), right.bind(env)));
                    }
                    Self::Le(left, right) => {
                        work = Work::Deliver(Self::Le(left.bind(env), right.bind(env)));
                    }
                    Self::Lt(left, right) => {
                        work = Work::Deliver(Self::Lt(left.bind(env), right.bind(env)));
                    }
                    Self::ObsEq(sort, left, right) => {
                        work = Work::Deliver(Self::ObsEq(
                            sort.clone(),
                            left.bind(env),
                            right.bind(env),
                        ));
                    }
                    Self::Compare {
                        sort,
                        op,
                        left,
                        right,
                    } => {
                        work = Work::Deliver(Self::Compare {
                            sort: sort.clone(),
                            op: op.clone(),
                            left: left.bind(env),
                            right: right.bind(env),
                        });
                    }
                    Self::FloatClass {
                        width,
                        class,
                        value,
                    } => {
                        work = Work::Deliver(Self::FloatClass {
                            width: width.clone(),
                            class: class.clone(),
                            value: value.bind(env),
                        });
                    }
                    Self::DecimalRepresented(value) => {
                        work = Work::Deliver(Self::DecimalRepresented(value.bind(env)));
                    }
                    Self::CharactersIn { text, lo, hi } => {
                        work = Work::Deliver(Self::CharactersIn {
                            text: text.bind(env),
                            lo: *lo,
                            hi: *hi,
                        });
                    }
                    Self::Member { kind, value, range } => {
                        work = Work::Deliver(Self::Member {
                            kind: *kind,
                            value: value.bind(env),
                            range: range.clone(),
                        });
                    }
                    Self::ConstructorIs { value, constructor } => {
                        work = Work::Deliver(Self::ConstructorIs {
                            value: value.bind(env),
                            constructor: constructor.clone(),
                        });
                    }
                },
                Work::Deliver(pred) => match frames.pop() {
                    None => return pred,
                    Some(Frame::AndLeft(right)) => {
                        frames.push(Frame::AndRight { left: pred });
                        work = Work::Visit(right);
                    }
                    Some(Frame::OrLeft(right)) => {
                        frames.push(Frame::OrRight { left: pred });
                        work = Work::Visit(right);
                    }
                    Some(Frame::AndRight { left }) => {
                        work = Work::Deliver(Self::And(Box::new(left), Box::new(pred)));
                    }
                    Some(Frame::OrRight { left }) => {
                        work = Work::Deliver(Self::Or(Box::new(left), Box::new(pred)));
                    }
                    Some(Frame::Not) => {
                        work = Work::Deliver(Self::Not(Box::new(pred)));
                    }
                },
            }
        }
    }

    /// True を消す連言（Lean の連言の正規形に当たる）。
    pub fn and(left: Pred, right: Pred) -> Pred {
        match (left, right) {
            (Self::True, right) => right,
            (left, Self::True) => left,
            (left, right) => Self::And(Box::new(left), Box::new(right)),
        }
    }

    /// sort の検査（Lean の `Pred.Sorted`）。最初の誤りを返す。
    ///
    /// `Compare` は、Lean の連言の順に、その sort に比較の種類が許されること
    /// （`Comparison.Allowed`）を先に確かめ、その後に両辺が記録した sort を持つことを確かめる。
    /// 比較は両辺が整数の sort を持ち、measure の引数の sort と欄の射影の受け手の sort は、
    /// 項の sort を引くときに確かめる。
    pub fn check_sorts(&self, ctx: &dyn SortCtx) -> Result<(), SortError> {
        let mut pending: Vec<&Pred> = vec![self];
        while let Some(pred) = pending.pop() {
            match pred {
                Self::True | Self::False => {}
                Self::And(left, right) | Self::Or(left, right) => {
                    pending.push(right);
                    pending.push(left);
                }
                Self::Not(argument) => pending.push(argument),
                Self::Eq(left, right) | Self::Le(left, right) | Self::Lt(left, right) => {
                    left.expect_sort(Sort::Integer, ctx)?;
                    right.expect_sort(Sort::Integer, ctx)?;
                }
                // 篩の整形式は data と list の sort を許す（Lean の `Pred.Sorted` の `obsEq`）。
                Self::ObsEq(sort, left, right) => {
                    if !matches!(*sort, Sort::Data | Sort::List) {
                        return Err(SortError::Mismatch {
                            expected: Sort::Data,
                            found: sort.clone(),
                        });
                    }
                    left.expect_sort(sort.clone(), ctx)?;
                    right.expect_sort(sort.clone(), ctx)?;
                }
                Self::Compare {
                    sort,
                    op,
                    left,
                    right,
                } => {
                    if !op.allowed(sort) {
                        return Err(SortError::ComparisonNotAllowed {
                            sort: sort.clone(),
                            op: op.clone(),
                        });
                    }
                    left.expect_sort(sort.clone(), ctx)?;
                    right.expect_sort(sort.clone(), ctx)?;
                }
                Self::FloatClass { width, value, .. } => value.expect_sort(width.sort(), ctx)?,
                Self::DecimalRepresented(value) => value.expect_sort(Sort::Decimal, ctx)?,
                Self::CharactersIn { text, .. } => text.expect_sort(Sort::String, ctx)?,
                Self::Member { kind, value, .. } => {
                    let found = value.sort_checked(ctx)?;
                    // Lean の `Pred.Sorted` は、path と host の所属の値に文字列も許す。
                    if found != Sort::Target(*kind)
                        && !(matches!(*kind, scope::Kind::Path | scope::Kind::Host)
                            && found == Sort::String)
                    {
                        return Err(SortError::Mismatch {
                            expected: Sort::Target(*kind),
                            found,
                        });
                    }
                }
                Self::ConstructorIs { value, .. } => value.expect_sort(Sort::Data, ctx)?,
            }
        }
        Ok(())
    }
}

impl Term {
    /// 記号の適用を含むか（Lean の `Term.noApp` の否定）。項の入れ子は明示の積み重ねで辿る。
    pub fn has_app(&self) -> bool {
        let mut pending = vec![self];
        while let Some(term) = pending.pop() {
            match term {
                Term::App { .. } => return true,
                Term::ListValue(items) | Term::SetValue(items) => {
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
                | Term::Scale(_, inner) => pending.push(inner),
                Term::Add(left, right) => {
                    pending.push(left);
                    pending.push(right);
                }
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
                | Term::TargetValue(_) => {}
            }
        }
        false
    }
}

impl Pred {
    /// 篩の束縛名（番号 0）以外の値の変数を含むか。呼び出しの結果の型が引数の値に
    /// 依存するかを調べ、`ArgSlot` に開いてから結果の変数へ結ぶ必要があるかの判定に
    /// 使う（`typeck::calls` の `ret_needs_arg_slots`）。
    pub fn has_free_value(&self) -> bool {
        self.has_free_value_where(true)
    }

    /// 篩の束縛名（番号 0）と局所（`Local`）以外の値の変数を含むか。
    /// `Bound(1)` 以上と引数のスロットだけを見る。
    pub fn has_unbindable_free_value(&self) -> bool {
        self.has_free_value_where(false)
    }

    fn has_free_value_where(&self, include_local: bool) -> bool {
        let mut preds = vec![self];
        let mut terms = Vec::new();
        while let Some(pred) = preds.pop() {
            match pred {
                Pred::True | Pred::False => {}
                Pred::Eq(left, right)
                | Pred::Le(left, right)
                | Pred::Lt(left, right)
                | Pred::ObsEq(_, left, right) => {
                    terms.push(left);
                    terms.push(right);
                }
                Pred::Compare { left, right, .. } => {
                    terms.push(left);
                    terms.push(right);
                }
                Pred::FloatClass { value, .. }
                | Pred::DecimalRepresented(value)
                | Pred::CharactersIn { text: value, .. }
                | Pred::Member { value, .. }
                | Pred::ConstructorIs { value, .. } => terms.push(value),
                Pred::And(left, right) | Pred::Or(left, right) => {
                    preds.push(left);
                    preds.push(right);
                }
                Pred::Not(argument) => preds.push(argument),
            }
        }
        while let Some(term) = terms.pop() {
            match term {
                Term::Var(TermVar::Bound(index)) => {
                    if *index >= 1 {
                        return true;
                    }
                }
                Term::Var(TermVar::Local(_)) => {
                    if include_local {
                        return true;
                    }
                }
                Term::Var(TermVar::ArgSlot { .. }) => return true,
                Term::ListValue(items) => terms.extend(items.iter().flatten()),
                Term::MapValue { keys, values } => {
                    terms.extend(keys.iter().flatten());
                    terms.extend(values.iter().flatten());
                }
                Term::SetValue(items) => terms.extend(items.iter().flatten()),
                Term::App {
                    arguments: items, ..
                } => terms.extend(items.iter().flatten()),
                Term::DataValue { fields, .. } => terms.extend(fields.iter().flatten()),
                Term::Field(_, inner)
                | Term::Measure(_, inner)
                | Term::Neg(inner)
                | Term::Scale(_, inner) => terms.push(inner),
                Term::Add(left, right) => {
                    terms.push(left);
                    terms.push(right);
                }
                Term::Integer(_)
                | Term::Character(_)
                | Term::Float64(_)
                | Term::Float32(_)
                | Term::Decimal { .. }
                | Term::Boolean(_)
                | Term::Unit
                | Term::String(_)
                | Term::BytesValue(_)
                | Term::TargetValue(_) => {}
            }
        }
        false
    }
}

#[cfg(test)]
#[allow(clippy::panic)] // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
mod tests {
    use super::*;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::sync::Arc;

    fn app_term(name: &str, arguments: Vec<Option<Term>>) -> Term {
        Term::App {
            head: Box::new(AppHead {
                symbol: SymbolRef::Defined(Arc::from(name)),
                sig: SymbolSig {
                    arguments: vec![SortSlot::Fixed(Sort::Integer); arguments.len()],
                    result: SortSlot::Fixed(Sort::Integer),
                    result_data: None,
                },
            }),
            arguments,
        }
    }

    fn var(index: u32) -> Term {
        Term::Var(TermVar::Bound(index))
    }

    /// 値の束縛の番号から sort を引く、テストのための文脈。
    struct TestCtx {
        bounds: Vec<Option<Sort>>,
    }

    impl SortCtx for TestCtx {
        fn bound(&self, index: u32) -> Option<Sort> {
            match usize::try_from(index)
                .ok()
                .and_then(|slot| self.bounds.get(slot))
            {
                Some(sort) => sort.clone(),
                None => None,
            }
        }

        fn local(&self, _id: BindingId) -> Option<Sort> {
            None
        }
    }

    fn hash_of<T: Hash>(value: &T) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    }

    // 束縛名は表示だけに使い、名前だけが違う篩型を別の型にしない契約を守る。
    #[test]
    fn binder_names_do_not_affect_equality() {
        let left = BinderName("left".to_string());
        let right = BinderName("right".to_string());

        assert_eq!(left, right);
        assert_eq!(left.cmp(&right), Ordering::Equal);
        assert_eq!(left.partial_cmp(&right), Some(Ordering::Equal));
        assert_eq!(hash_of(&left), hash_of(&right));

        let pred = Pred::Eq(Term::Integer(1), Term::Integer(2));
        assert_eq!((left.clone(), pred.clone()), (right.clone(), pred.clone()));
        assert_eq!(hash_of(&(left, pred.clone())), hash_of(&(right, pred)));
    }

    // 手書きの `PartialEq`・`Ord`・`Hash` が、構成子と欄の宣言の順で比べた導出の意味と
    // 一致する契約を守る。`a == b` なら hash が一致し、`cmp` の `Equal` と `==` が一致する。
    #[test]
    fn handwritten_traits_agree_with_structural_order() {
        let a = Pred::Eq(var(0), Term::Integer(1));
        let b = Pred::Eq(var(0), Term::Integer(2));
        let c = Pred::Le(var(0), Term::Integer(1));
        let float_eq = Pred::Compare {
            sort: Sort::Float64,
            op: Comparison::Eq,
            left: var(0),
            right: Term::Integer(1),
        };
        let float_ne = Pred::Compare {
            sort: Sort::Float64,
            op: Comparison::Ne,
            left: var(0),
            right: Term::Integer(1),
        };
        let left_chain = Pred::And(
            Box::new(Pred::And(Box::new(a.clone()), Box::new(b.clone()))),
            Box::new(c.clone()),
        );
        let right_chain = Pred::And(
            Box::new(a.clone()),
            Box::new(Pred::And(Box::new(b.clone()), Box::new(c.clone()))),
        );

        let rows: Vec<(Pred, Pred, Ordering)> = vec![
            // 構成子の違いは宣言の順。
            (Pred::True, Pred::False, Ordering::Less),
            (a.clone(), c.clone(), Ordering::Less),
            (
                Pred::And(Box::new(a.clone()), Box::new(b.clone())),
                Pred::Or(Box::new(a.clone()), Box::new(b.clone())),
                Ordering::Less,
            ),
            // 欄の違いは宣言の順。
            (a.clone(), b.clone(), Ordering::Less),
            (float_eq.clone(), float_ne.clone(), Ordering::Less),
            (
                Pred::CharactersIn {
                    text: Term::String(Arc::from("a")),
                    lo: 'a',
                    hi: 'z',
                },
                Pred::CharactersIn {
                    text: Term::String(Arc::from("a")),
                    lo: 'a',
                    hi: 'y',
                },
                Ordering::Greater,
            ),
            (
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: var(0),
                    range: scope::Range::Top,
                },
                Pred::Member {
                    kind: scope::Kind::Host,
                    value: var(0),
                    range: scope::Range::Top,
                },
                Ordering::Less,
            ),
            (
                Pred::ConstructorIs {
                    value: var(0),
                    constructor: ConName::declared(BindingId(1)),
                },
                Pred::ConstructorIs {
                    value: var(0),
                    constructor: ConName::declared(BindingId(2)),
                },
                Ordering::Less,
            ),
            (
                Pred::Not(Box::new(a.clone())),
                Pred::Not(Box::new(b.clone())),
                Ordering::Less,
            ),
            // 連なりの向きの違いは木の形の違いとして比べる。
            (left_chain.clone(), right_chain.clone(), Ordering::Greater),
            // 同じ向きの連なりは、右の葉の違いで決まる。
            (
                Pred::And(Box::new(a.clone()), Box::new(b.clone())),
                Pred::And(Box::new(a.clone()), Box::new(c.clone())),
                Ordering::Less,
            ),
            // 等しい連なり。
            (left_chain.clone(), left_chain.clone(), Ordering::Equal),
        ];
        for (left, right, expected) in rows {
            assert_eq!(left.cmp(&right), expected);
            assert_eq!(right.cmp(&left), expected.reverse());
            assert_eq!(left.partial_cmp(&right), Some(expected));
            assert_eq!(left == right, expected == Ordering::Equal);
            assert_eq!(left.cmp(&right) == Ordering::Equal, left == right);
            if expected == Ordering::Equal {
                assert_eq!(hash_of(&left), hash_of(&right));
            }
        }
    }

    /// `Term` が導出していた `Clone`・`PartialEq`・`Eq`・`PartialOrd`・`Ord`・`Hash`・
    /// `Debug` と同じ意味を持つ写し。手書きの実装の期待を作るためにテストの中だけに置く。
    #[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
    enum DerivedTerm {
        Var(TermVar),
        Integer(i128),
        Character(char),
        Float64(u64),
        Float32(u32),
        Decimal {
            coefficient: i128,
            scale: u32,
        },
        Boolean(bool),
        Unit,
        String(Arc<str>),
        ListValue(Vec<Option<DerivedTerm>>),
        BytesValue(Arc<[u8]>),
        MapValue {
            keys: Vec<Option<DerivedTerm>>,
            values: Vec<Option<DerivedTerm>>,
        },
        SetValue(Vec<Option<DerivedTerm>>),
        DataValue {
            constructor: ConName,
            fields: Vec<Option<DerivedTerm>>,
        },
        TargetValue(scope::Target),
        Field(FieldRef, Box<DerivedTerm>),
        Measure(Measure, Box<DerivedTerm>),
        Add(Box<DerivedTerm>, Box<DerivedTerm>),
        Neg(Box<DerivedTerm>),
        Scale(i128, Box<DerivedTerm>),
        App {
            head: Box<AppHead>,
            arguments: Vec<Option<DerivedTerm>>,
        },
    }

    fn derived_slots(slots: &[Option<Term>]) -> Vec<Option<DerivedTerm>> {
        slots
            .iter()
            .map(|slot| slot.as_ref().map(derived_term))
            .collect()
    }

    fn derived_term(term: &Term) -> DerivedTerm {
        match term {
            Term::Var(value) => DerivedTerm::Var(value.clone()),
            Term::Integer(value) => DerivedTerm::Integer(*value),
            Term::Character(value) => DerivedTerm::Character(*value),
            Term::Float64(value) => DerivedTerm::Float64(*value),
            Term::Float32(value) => DerivedTerm::Float32(*value),
            Term::Decimal { coefficient, scale } => DerivedTerm::Decimal {
                coefficient: *coefficient,
                scale: *scale,
            },
            Term::Boolean(value) => DerivedTerm::Boolean(*value),
            Term::Unit => DerivedTerm::Unit,
            Term::String(value) => DerivedTerm::String(Arc::clone(value)),
            Term::ListValue(items) => DerivedTerm::ListValue(derived_slots(items)),
            Term::BytesValue(value) => DerivedTerm::BytesValue(Arc::clone(value)),
            Term::MapValue { keys, values } => DerivedTerm::MapValue {
                keys: derived_slots(keys),
                values: derived_slots(values),
            },
            Term::SetValue(items) => DerivedTerm::SetValue(derived_slots(items)),
            Term::DataValue {
                constructor,
                fields,
            } => DerivedTerm::DataValue {
                constructor: constructor.clone(),
                fields: derived_slots(fields),
            },
            Term::TargetValue(value) => DerivedTerm::TargetValue(value.clone()),
            Term::Field(reference, receiver) => {
                DerivedTerm::Field(reference.clone(), Box::new(derived_term(receiver)))
            }
            Term::Measure(measure, argument) => {
                DerivedTerm::Measure(measure.clone(), Box::new(derived_term(argument)))
            }
            Term::Add(left, right) => {
                DerivedTerm::Add(Box::new(derived_term(left)), Box::new(derived_term(right)))
            }
            Term::Neg(argument) => DerivedTerm::Neg(Box::new(derived_term(argument))),
            Term::Scale(coefficient, argument) => {
                DerivedTerm::Scale(*coefficient, Box::new(derived_term(argument)))
            }
            Term::App { head, arguments } => DerivedTerm::App {
                head: head.clone(),
                arguments: derived_slots(arguments),
            },
        }
    }

    // 手書きの `Clone`・等号・順序・hash・`Debug` が、書き換える前の導出と同じである契約を守る。
    // 21 構成子を一行ずつ並べ、全対の比較も導出の写しと比べる。
    #[test]
    fn term_impls_match_derived() {
        let field = FieldRef {
            owner: BindingId(61),
            constructor: BindingId(62),
            position: 3,
            result: Sort::Integer,
        };
        // 欄の射影の比較で、欄の参照を先に比べることを確かめるための、より後ろの欄。
        // 受け手の項はこの欄より小さい値にして、参照を先に見ない実装を落とす。
        let later_field = FieldRef {
            owner: BindingId(63),
            constructor: BindingId(62),
            position: 3,
            result: Sort::Integer,
        };
        let target = match scope::Path::parse("/tmp") {
            Ok(path) => scope::Target::Path(path),
            Err(_) => panic!("テストの対象のパスを組み立てられない"),
        };
        let terms: Vec<Term> = vec![
            Term::Var(TermVar::Bound(4)),
            Term::Integer(-9_223_372_036_854_775_808_i128),
            Term::Character('あ'),
            Term::Float64(0x7ff8_0000_0000_0000),
            Term::Float32(0x3f80_0000),
            Term::Decimal {
                coefficient: 125,
                scale: 2,
            },
            Term::Boolean(true),
            Term::Unit,
            Term::String(Arc::from("text")),
            Term::ListValue(vec![Some(Term::Integer(1)), None]),
            Term::BytesValue(Arc::from(&[1_u8, 2, 3][..])),
            Term::MapValue {
                keys: vec![Some(Term::Integer(1))],
                values: vec![None, Some(Term::Boolean(false))],
            },
            Term::SetValue(vec![Some(Term::Integer(2)), None]),
            Term::DataValue {
                constructor: ConName::declared(BindingId(51)),
                fields: vec![Some(Term::Integer(1)), None],
            },
            Term::TargetValue(target),
            Term::Field(field.clone(), Box::new(Term::Integer(1))),
            Term::Measure(Measure::ListLength, Box::new(var(0))),
            Term::Add(Box::new(Term::Integer(1)), Box::new(Term::Integer(2))),
            Term::Neg(Box::new(Term::Integer(1))),
            Term::Scale(7, Box::new(Term::Integer(1))),
            app_term("f", vec![Some(Term::Integer(1)), None]),
            // 記号の適用の頭を引数より先に比べることを、頭と引数の違う組で確かめる。
            app_term("g", vec![None]),
            app_term("f", vec![Some(Term::Integer(0)), Some(var(1))]),
            // 同じ構成子で違う値の組。位置の並びの `None` と `Some`、長さの違い、
            // 対応の鍵を値より先に比べること、データの構成子を欄より先に比べること、
            // 欄の参照を受け手より先に比べること、整数倍の係数を引数より先に比べることを、
            // 導出の写しとの全対の比較で確かめる。
            Term::ListValue(vec![None]),
            Term::ListValue(vec![None, None]),
            Term::ListValue(vec![Some(Term::Integer(0))]),
            Term::MapValue {
                keys: vec![Some(Term::Integer(1))],
                values: vec![Some(Term::Integer(9))],
            },
            Term::MapValue {
                keys: vec![Some(Term::Integer(2))],
                values: vec![Some(Term::Integer(0))],
            },
            Term::DataValue {
                constructor: ConName::declared(BindingId(52)),
                fields: vec![Some(Term::Integer(0))],
            },
            Term::DataValue {
                constructor: ConName::declared(BindingId(51)),
                fields: vec![Some(Term::Integer(9))],
            },
            Term::Field(field, Box::new(Term::Integer(9))),
            Term::Field(later_field, Box::new(Term::Integer(0))),
            Term::Scale(1, Box::new(Term::Integer(9))),
            Term::Scale(2, Box::new(Term::Integer(0))),
        ];
        let derived: Vec<DerivedTerm> = terms.iter().map(derived_term).collect();

        for (term, shadow) in terms.iter().zip(&derived) {
            assert_eq!(format!("{term:?}"), format!("{shadow:?}"));
            assert_eq!(hash_of(term), hash_of(shadow));
            assert_eq!(term.clone().cmp(term), Ordering::Equal);
        }

        for (i, (left, left_shadow)) in terms.iter().zip(&derived).enumerate() {
            for (j, (right, right_shadow)) in terms.iter().zip(&derived).enumerate() {
                let expected = left_shadow.cmp(right_shadow);
                assert_eq!(left.cmp(right), expected, "行 {i} と行 {j}");
                assert_eq!(left.partial_cmp(right), Some(expected));
                assert_eq!(left == right, expected == Ordering::Equal);
            }
        }
    }

    // 整数の定数が、符号付き 64 ビットと符号なし 64 ビットの両方の端を
    // 一つの型で切り捨てずに持てる契約を守る。
    #[test]
    fn integer_constants_cover_all_widths() {
        let unsigned_max = Term::Integer(i128::from(u64::MAX));
        let signed_min = Term::Integer(i128::from(i64::MIN));

        assert_eq!(unsigned_max, Term::Integer(18_446_744_073_709_551_615_i128));
        assert_eq!(signed_min, Term::Integer(-9_223_372_036_854_775_808_i128));
    }

    // Lean の `termBind_*` の `@[simp]` の定理と `predBind` の各構成子に当たる行を、
    // `shift` と `bind` の結果で確かめる。行の一覧は結果の記録に置く。
    #[test]
    fn shift_then_bind_matches_lean_predbind_examples() {
        let env = ValueEnv {
            images: vec![Some(Term::Integer(10)), None],
            shift_rest: 1,
        };

        let local = BindingId(31);
        let call = NodeId(41);
        let constructor = ConName::declared(BindingId(51));
        let field = FieldRef {
            owner: BindingId(61),
            constructor: BindingId(62),
            position: 0,
            result: Sort::Integer,
        };
        let target = match scope::Path::parse("/tmp") {
            Ok(path) => scope::Target::Path(path),
            Err(_) => panic!("テストの対象のパスを組み立てられない"),
        };

        // termBind_var（像あり・明示の None・範囲の外）と、変えない二つの形。
        let term_rows: Vec<(Term, Term)> = vec![
            (var(0), Term::Integer(10)),
            (var(1), Term::Integer(0)),
            (var(2), var(1)),
            (var(5), var(4)),
            (
                Term::Var(TermVar::Local(local)),
                Term::Var(TermVar::Local(local)),
            ),
            (
                Term::Var(TermVar::ArgSlot { call, index: 3 }),
                Term::Var(TermVar::ArgSlot { call, index: 3 }),
            ),
            // termBind_integer などの定数は変えない。
            (Term::Integer(-3), Term::Integer(-3)),
            (Term::Character('あ'), Term::Character('あ')),
            (
                Term::Float64(0x7ff8_0000_0000_0000),
                Term::Float64(0x7ff8_0000_0000_0000),
            ),
            (Term::Float32(0x7fc0_0000), Term::Float32(0x7fc0_0000)),
            (
                Term::Decimal {
                    coefficient: 125,
                    scale: 2,
                },
                Term::Decimal {
                    coefficient: 125,
                    scale: 2,
                },
            ),
            (Term::Boolean(true), Term::Boolean(true)),
            (Term::Unit, Term::Unit),
            (
                Term::String(Arc::from("text")),
                Term::String(Arc::from("text")),
            ),
            // termBind_listValue: 位置の中の像の無い変数は、表していない位置として残す
            // （Lean の `slotBind`。位置の外の子は `termBind` の getD で整数の 0 になる）。
            (
                Term::ListValue(vec![Some(var(0)), None, Some(var(1))]),
                Term::ListValue(vec![Some(Term::Integer(10)), None, None]),
            ),
            // 位置の中の像の無い変数の行（列・対応・集合・データの各一行）。
            (
                Term::ListValue(vec![Some(var(1))]),
                Term::ListValue(vec![None]),
            ),
            // termBind_bytesValue は変えない。
            (
                Term::BytesValue(Arc::from(&[1_u8, 2, 3][..])),
                Term::BytesValue(Arc::from(&[1_u8, 2, 3][..])),
            ),
            // termBind_mapValue。
            (
                Term::MapValue {
                    keys: vec![Some(var(0))],
                    values: vec![None, Some(var(2))],
                },
                Term::MapValue {
                    keys: vec![Some(Term::Integer(10))],
                    values: vec![None, Some(var(1))],
                },
            ),
            (
                Term::MapValue {
                    keys: vec![Some(var(1))],
                    values: vec![Some(var(1))],
                },
                Term::MapValue {
                    keys: vec![None],
                    values: vec![None],
                },
            ),
            // termBind_setValue。
            (
                Term::SetValue(vec![None, Some(var(1))]),
                Term::SetValue(vec![None, None]),
            ),
            (
                Term::SetValue(vec![Some(var(1))]),
                Term::SetValue(vec![None]),
            ),
            // termBind_dataValue。
            (
                Term::DataValue {
                    constructor: constructor.clone(),
                    fields: vec![Some(var(0)), None],
                },
                Term::DataValue {
                    constructor: constructor.clone(),
                    fields: vec![Some(Term::Integer(10)), None],
                },
            ),
            (
                Term::DataValue {
                    constructor: constructor.clone(),
                    fields: vec![Some(var(1))],
                },
                Term::DataValue {
                    constructor: constructor.clone(),
                    fields: vec![None],
                },
            ),
            // termBind_targetValue は変えない。
            (Term::TargetValue(target.clone()), Term::TargetValue(target)),
            // termBind_field・termBind_measure・termBind_add・termBind_neg・termBind_scale。
            (
                Term::Field(field.clone(), Box::new(var(0))),
                Term::Field(field, Box::new(Term::Integer(10))),
            ),
            (
                Term::Measure(Measure::ListLength, Box::new(var(0))),
                Term::Measure(Measure::ListLength, Box::new(Term::Integer(10))),
            ),
            (
                Term::Add(Box::new(var(0)), Box::new(var(2))),
                Term::Add(Box::new(Term::Integer(10)), Box::new(var(1))),
            ),
            (Term::Neg(Box::new(var(5))), Term::Neg(Box::new(var(4)))),
            (
                Term::Scale(7, Box::new(var(0))),
                Term::Scale(7, Box::new(Term::Integer(10))),
            ),
        ];
        for (input, expected) in term_rows {
            assert_eq!(input.bind(&env), expected);
        }

        // predBind の各構成子に当たる行。
        let pred_rows: Vec<(Pred, Pred)> = vec![
            (Pred::True, Pred::True),
            (Pred::False, Pred::False),
            (
                Pred::Eq(var(0), var(2)),
                Pred::Eq(Term::Integer(10), var(1)),
            ),
            (Pred::Le(var(2), var(5)), Pred::Le(var(1), var(4))),
            (
                Pred::Lt(var(0), var(1)),
                Pred::Lt(Term::Integer(10), Term::Integer(0)),
            ),
            (
                Pred::Compare {
                    sort: Sort::Float64,
                    op: Comparison::Lt,
                    left: var(0),
                    right: var(2),
                },
                Pred::Compare {
                    sort: Sort::Float64,
                    op: Comparison::Lt,
                    left: Term::Integer(10),
                    right: var(1),
                },
            ),
            (
                Pred::FloatClass {
                    width: FloatWidth::Binary64,
                    class: FloatClass::Finite,
                    value: var(0),
                },
                Pred::FloatClass {
                    width: FloatWidth::Binary64,
                    class: FloatClass::Finite,
                    value: Term::Integer(10),
                },
            ),
            (
                Pred::DecimalRepresented(var(0)),
                Pred::DecimalRepresented(Term::Integer(10)),
            ),
            (
                Pred::CharactersIn {
                    text: var(2),
                    lo: 'a',
                    hi: 'z',
                },
                Pred::CharactersIn {
                    text: var(1),
                    lo: 'a',
                    hi: 'z',
                },
            ),
            (
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: var(0),
                    range: scope::Range::Top,
                },
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: Term::Integer(10),
                    range: scope::Range::Top,
                },
            ),
            (
                Pred::ConstructorIs {
                    value: var(0),
                    constructor: constructor.clone(),
                },
                Pred::ConstructorIs {
                    value: Term::Integer(10),
                    constructor: constructor.clone(),
                },
            ),
            (
                Pred::And(
                    Box::new(Pred::Eq(var(0), var(1))),
                    Box::new(Pred::Eq(var(2), var(5))),
                ),
                Pred::And(
                    Box::new(Pred::Eq(Term::Integer(10), Term::Integer(0))),
                    Box::new(Pred::Eq(var(1), var(4))),
                ),
            ),
            (
                Pred::Or(Box::new(Pred::Eq(var(0), var(2))), Box::new(Pred::True)),
                Pred::Or(
                    Box::new(Pred::Eq(Term::Integer(10), var(1))),
                    Box::new(Pred::True),
                ),
            ),
            (
                Pred::Not(Box::new(Pred::Eq(var(0), var(1)))),
                Pred::Not(Box::new(Pred::Eq(Term::Integer(10), Term::Integer(0)))),
            ),
        ];
        for (input, expected) in pred_rows {
            assert_eq!(input.bind(&env), expected);
        }

        // shift: cutoff 未満は残し、cutoff 以上だけ k 増やす。
        assert_eq!(
            Pred::Eq(var(0), var(2)).shift(3, 1),
            Some(Pred::Eq(var(0), var(5)))
        );
        assert_eq!(
            Term::Add(Box::new(var(0)), Box::new(var(2))).shift(3, 1),
            Some(Term::Add(Box::new(var(0)), Box::new(var(5))))
        );
        assert_eq!(
            Term::Var(TermVar::Local(local)).shift(3, 0),
            Some(Term::Var(TermVar::Local(local)))
        );
        assert_eq!(
            Term::ListValue(vec![Some(var(0)), None]).shift(1, 0),
            Some(Term::ListValue(vec![Some(var(1)), None]))
        );
        // 番号が u32 に収まらない移動は None にする。
        assert_eq!(var(u32::MAX).shift(1, 0), None);
        assert_eq!(Pred::Eq(var(u32::MAX), Term::Integer(0)).shift(1, 0), None);

        // shift と bind を続ける。Lean の predBind の合成に当たる。
        let shifted = Pred::Eq(var(0), var(2)).shift(2, 0);
        assert_eq!(shifted, Some(Pred::Eq(var(2), var(4))));
        let composed = match shifted {
            Some(pred) => pred.bind(&ValueEnv {
                images: vec![
                    Some(Term::Integer(1)),
                    Some(Term::Integer(2)),
                    Some(Term::Integer(3)),
                ],
                shift_rest: 0,
            }),
            None => panic!("shift が番号を移せなかった"),
        };
        assert_eq!(composed, Pred::Eq(Term::Integer(3), var(1)));

        // liftRef に当たる形。篩の束縛（番号 0）を残し、外側の番号を移してから、
        // 束縛を残す像を先頭に足した環境（Lean の upValues）で置き換える。
        let lifted = Pred::Eq(var(0), var(1)).shift(3, 1);
        assert_eq!(lifted, Some(Pred::Eq(var(0), var(4))));
        let composed = match lifted {
            Some(pred) => pred.bind(&ValueEnv {
                images: vec![Some(var(0)), Some(Term::Integer(9))],
                shift_rest: 1,
            }),
            None => panic!("shift が番号を移せなかった"),
        };
        assert_eq!(composed, Pred::Eq(var(0), var(3)));
    }

    // True を消す連言の契約を守る。
    #[test]
    fn conjunction_drops_true() {
        let pred = Pred::Eq(Term::Integer(1), Term::Integer(2));
        assert_eq!(Pred::and(Pred::True, pred.clone()), pred);
        assert_eq!(Pred::and(pred.clone(), Pred::True), pred);
        assert_eq!(
            Pred::and(pred.clone(), Pred::False),
            Pred::And(Box::new(pred), Box::new(Pred::False))
        );
    }

    // measure の引数の sort の誤りを、項の sort の検査が捕まえる契約を守る。
    #[test]
    fn check_sorts_rejects_measure_on_integer() {
        let context = TestCtx {
            bounds: vec![Some(Sort::Integer), Some(Sort::List)],
        };

        let on_integer = Pred::Eq(
            Term::Measure(Measure::ListLength, Box::new(Term::Var(TermVar::Bound(0)))),
            Term::Integer(0),
        );
        assert_eq!(
            on_integer.check_sorts(&context),
            Err(SortError::Mismatch {
                expected: Sort::List,
                found: Sort::Integer,
            })
        );

        let on_list = Pred::Eq(
            Term::Measure(Measure::ListLength, Box::new(Term::Var(TermVar::Bound(1)))),
            Term::Integer(0),
        );
        assert_eq!(on_list.check_sorts(&context), Ok(()));

        let unbound = Pred::Eq(Term::Var(TermVar::Bound(9)), Term::Integer(0));
        assert_eq!(
            unbound.check_sorts(&context),
            Err(SortError::UnboundVar(TermVar::Bound(9)))
        );
    }

    // Lean の `Pred.Sorted` は `Term.HasSort` を通じて、列・対応・集合・データの
    // 値の位置の中の変数も文脈にあることを要求する契約を守る。位置の項の sort は
    // `Term.Shape` が要求しないので、この検査は sort を引かない。
    #[test]
    fn check_sorts_requires_variables_inside_values() {
        let context = TestCtx {
            bounds: vec![Some(Sort::Integer)],
        };
        let constructor = ConName::declared(BindingId(51));
        let list_value = |index: u32| {
            Term::Measure(
                Measure::ListLength,
                Box::new(Term::ListValue(vec![Some(var(index))])),
            )
        };
        let map_value = |index: u32| {
            Term::Measure(
                Measure::MapSize,
                Box::new(Term::MapValue {
                    keys: vec![Some(var(index))],
                    values: vec![None],
                }),
            )
        };
        let set_value = |index: u32| {
            Term::Measure(
                Measure::SetSize,
                Box::new(Term::SetValue(vec![Some(var(index))])),
            )
        };
        let data_value = |index: u32| Pred::ConstructorIs {
            value: Term::DataValue {
                constructor: constructor.clone(),
                fields: vec![Some(var(index))],
            },
            constructor: constructor.clone(),
        };

        let unbound = SortError::UnboundVar(TermVar::Bound(99));
        let rows: Vec<(Pred, Result<(), SortError>)> = vec![
            // 文脈にある番号は、位置の中でも通る。
            (Pred::Eq(list_value(0), Term::Integer(0)), Ok(())),
            (Pred::Eq(map_value(0), Term::Integer(0)), Ok(())),
            (Pred::Eq(set_value(0), Term::Integer(0)), Ok(())),
            (data_value(0), Ok(())),
            // 文脈に無い番号は、位置の中でも断る。
            (
                Pred::Eq(list_value(99), Term::Integer(0)),
                Err(unbound.clone()),
            ),
            (
                Pred::Eq(map_value(99), Term::Integer(0)),
                Err(unbound.clone()),
            ),
            (
                Pred::Eq(set_value(99), Term::Integer(0)),
                Err(unbound.clone()),
            ),
            (data_value(99), Err(unbound.clone())),
        ];
        for (pred, expected) in rows {
            assert_eq!(pred.check_sorts(&context), expected);
        }

        // 位置の外の項と同じく、位置の中の変数も番号で示す。
        let direct = Pred::Eq(Term::ListValue(vec![Some(var(99))]), Term::Integer(0));
        assert_eq!(direct.check_sorts(&context), Err(unbound));
    }

    /// 比較の組が Lean の `Comparison.Allowed` に合うかを、`Compare` の `check_sorts` で確かめる。
    fn assert_comparison(sort: Sort, op: Comparison, allowed: bool) {
        let context = TestCtx {
            bounds: vec![Some(sort.clone())],
        };
        let pred = Pred::Compare {
            sort: sort.clone(),
            op: op.clone(),
            left: var(0),
            right: var(0),
        };
        if allowed {
            assert_eq!(pred.check_sorts(&context), Ok(()));
        } else {
            assert_eq!(
                pred.check_sorts(&context),
                Err(SortError::ComparisonNotAllowed { sort, op })
            );
        }
    }

    // Lean の `Pred.Sorted` が `Compare` に求める `Comparison.Allowed` の全ての場合を守る。
    #[test]
    fn check_sorts_follows_lean_comparison_allowed() {
        let all = [
            Comparison::Eq,
            Comparison::Ne,
            Comparison::Lt,
            Comparison::Le,
            Comparison::Gt,
            Comparison::Ge,
        ];

        // 文字・十進・浮動小数点数は全ての比較を持つ。
        for sort in [Sort::Character, Sort::Decimal, Sort::Float64, Sort::Float32] {
            for op in &all {
                assert_comparison(sort.clone(), op.clone(), true);
            }
        }

        // 真偽値・文字列・単位は等号と非等号だけを持つ。
        for sort in [Sort::Boolean, Sort::String, Sort::Unit] {
            for op in &all {
                let allowed = matches!(op, Comparison::Eq | Comparison::Ne);
                assert_comparison(sort.clone(), op.clone(), allowed);
            }
        }

        // それ以外の sort はどの比較も持たない。
        for sort in [
            Sort::Integer,
            Sort::List,
            Sort::Bytes,
            Sort::Map,
            Sort::Set,
            Sort::Data,
            Sort::Target(scope::Kind::Path),
            Sort::Target(scope::Kind::Host),
            Sort::Target(scope::Kind::Endpoint),
        ] {
            for op in &all {
                assert_comparison(sort.clone(), op.clone(), false);
            }
        }

        // Lean の連言の順: 比較の種類を先に確かめ、両辺の sort は後に確かめる。
        let unbound = Pred::Compare {
            sort: Sort::Integer,
            op: Comparison::Lt,
            left: var(9),
            right: var(9),
        };
        assert_eq!(
            unbound.check_sorts(&TestCtx { bounds: Vec::new() }),
            Err(SortError::ComparisonNotAllowed {
                sort: Sort::Integer,
                op: Comparison::Lt,
            })
        );

        // 許される比較の後には、両辺の sort を確かめる。
        let mismatched = Pred::Compare {
            sort: Sort::Character,
            op: Comparison::Lt,
            left: var(0),
            right: var(1),
        };
        assert_eq!(
            mismatched.check_sorts(&TestCtx {
                bounds: vec![Some(Sort::Character), Some(Sort::Integer)],
            }),
            Err(SortError::Mismatch {
                expected: Sort::Character,
                found: Sort::Integer,
            })
        );
    }

    /// 連なりを葉まで下りる。葉は `And`・`Or` 以外の述語である。
    fn chain_leaves(pred: &Pred) -> Vec<&Pred> {
        let mut leaves = Vec::new();
        let mut pending = vec![pred];
        while let Some(node) = pending.pop() {
            match node {
                Pred::And(left, right) | Pred::Or(left, right) => {
                    pending.push(&**right);
                    pending.push(&**left);
                }
                Pred::True
                | Pred::False
                | Pred::Eq(..)
                | Pred::Le(..)
                | Pred::Lt(..)
                | Pred::Compare { .. }
                | Pred::FloatClass { .. }
                | Pred::DecimalRepresented(..)
                | Pred::CharactersIn { .. }
                | Pred::Member { .. }
                | Pred::ConstructorIs { .. }
                | Pred::ObsEq(..)
                | Pred::Not(..) => leaves.push(node),
            }
        }
        leaves
    }

    /// 連なりが左（または右）に伸びるときの `And` の段の数。
    fn spine_depth(pred: &Pred, left: bool) -> usize {
        let mut depth = 0_usize;
        let mut node = pred;
        loop {
            match (node, left) {
                (Pred::And(inner, _), true) => {
                    depth = depth.saturating_add(1);
                    node = &**inner;
                }
                (Pred::And(_, inner), false) => {
                    depth = depth.saturating_add(1);
                    node = &**inner;
                }
                _ => return depth,
            }
        }
    }

    /// `n` 個の `Eq` を `And` で連ねる。`left` なら左に、そうでなければ右に伸ばす。
    fn conjunction_chain(n: u32, left: bool) -> Pred {
        let leaf = |index: u32| {
            Pred::Eq(
                Term::Var(TermVar::Bound(0)),
                Term::Integer(i128::from(index)),
            )
        };
        if left {
            let mut chain = leaf(0);
            for index in 1..n {
                chain = Pred::And(Box::new(chain), Box::new(leaf(index)));
            }
            chain
        } else {
            let mut chain = leaf(n.saturating_sub(1));
            for index in (0..n.saturating_sub(1)).rev() {
                chain = Pred::And(Box::new(leaf(index)), Box::new(chain));
            }
            chain
        }
    }

    /// 連なりが `n` 個の葉を順に保ち、葉の左辺が `expected_left` であることを確かめる。
    fn assert_chain(pred: &Pred, n: u32, left: bool, expected_left: &Term) {
        let Ok(count) = usize::try_from(n) else {
            panic!("連なりの大きさが usize に収まらない");
        };
        assert_eq!(spine_depth(pred, left).saturating_add(1), count);
        let leaves = chain_leaves(pred);
        assert_eq!(leaves.len(), count);
        for (position, leaf) in leaves.iter().enumerate() {
            let Ok(index) = u32::try_from(position) else {
                panic!("葉の位置が u32 に収まらない");
            };
            let expected = Pred::Eq(expected_left.clone(), Term::Integer(i128::from(index)));
            assert_eq!(**leaf, expected);
        }
    }

    // 長い連言を `shift`・`bind`・`check_sorts` が再帰せずに下りる契約を守る。
    #[test]
    fn long_conjunction_is_walked_without_recursion() {
        let size: u32 = if cfg!(feature = "gc-stress") {
            1_000
        } else {
            100_000
        };
        let context = TestCtx {
            bounds: vec![Some(Sort::Integer), Some(Sort::Integer)],
        };
        let env = ValueEnv {
            images: vec![Some(Term::Integer(42))],
            shift_rest: 0,
        };
        let bindings = crate::base::BindingMap::default();
        let effects = crate::base::BindingMap::default();
        let adts = crate::types::AdtTable::default();
        let names = crate::types::TyNames {
            bindings: &bindings,
            adts: &adts,
            effects: &effects,
            type_params: &[],
            effect_params: &[],
            range_params: &[],
            clause_ranges: &[],
        };

        for left in [true, false] {
            let original = conjunction_chain(size, left);
            let shifted = match original.shift(1, 0) {
                Some(pred) => pred,
                None => panic!("長い連なりの番号を移せなかった"),
            };
            let bound = original.bind(&env);

            assert_chain(&original, size, left, &Term::Var(TermVar::Bound(0)));
            assert_chain(&shifted, size, left, &Term::Var(TermVar::Bound(1)));
            assert_chain(&bound, size, left, &Term::Integer(42));

            assert_eq!(original.check_sorts(&context), Ok(()));
            assert_eq!(shifted.check_sorts(&context), Ok(()));
            assert_eq!(bound.check_sorts(&context), Ok(()));

            // 導出の `Clone`・`PartialEq`・`Ord`・`Hash`・`Debug` と表示、`Drop` の代わりに
            // 手書きの実装が連なりを積み重ねで辿ることを確かめる。
            let cloned = original.clone();
            assert_chain(&cloned, size, left, &Term::Var(TermVar::Bound(0)));
            assert!(original == cloned);
            assert_eq!(original.cmp(&cloned), Ordering::Equal);
            assert_eq!(original.partial_cmp(&cloned), Some(Ordering::Equal));
            assert_eq!(hash_of(&original), hash_of(&cloned));
            let debug = format!("{original:?}");
            assert!(debug.starts_with("And("));

            let ty = crate::types::Ty::refined(
                integer_ty(),
                BinderName("x".to_string()),
                original.clone(),
            );
            let shown = ty.show(&names);
            assert!(shown.starts_with("refinement("));

            drop(cloned);
            drop(debug);
            drop(shown);
            drop(ty);
            drop(original);
            drop(shifted);
            drop(bound);
        }
    }

    /// `size` 段の `Add` を左へ入れ子にした項。最も深い葉は `leaf`。
    fn deep_add_term_from(size: u32, leaf: Term) -> Term {
        let mut term = leaf;
        for _ in 0..size {
            term = Term::Add(Box::new(term), Box::new(Term::Integer(1)));
        }
        term
    }

    /// `size` 段の `Add` を左へ入れ子にした項。`Integer(1)` を足し続ける。
    fn deep_add_term(size: u32) -> Term {
        deep_add_term_from(size, Term::Integer(0))
    }

    /// 左へ入れ子にした `Add` の最も深い葉。
    fn deepest_leaf(term: &Term) -> &Term {
        let mut node = term;
        while let Term::Add(left, _) = node {
            node = left.as_ref();
        }
        node
    }

    /// `size` 段の `Not` で `Pred::Eq(Bound(0), 1)` を包んだ述語。
    fn deep_not_term(size: u32) -> Pred {
        let mut pred = Pred::Eq(var(0), Term::Integer(1));
        for _ in 0..size {
            pred = Pred::Not(Box::new(pred));
        }
        pred
    }

    fn not_depth(pred: &Pred) -> usize {
        let mut depth = 0_usize;
        let mut node = pred;
        while let Pred::Not(inner) = node {
            depth = depth.saturating_add(1);
            node = inner;
        }
        depth
    }

    fn not_body(pred: &Pred) -> &Pred {
        let mut node = pred;
        while let Pred::Not(inner) = node {
            node = inner;
        }
        node
    }

    // 深い `Add` の項を、複製・等号・順序・hash・`Debug`・破棄が再帰せずに扱う契約を守る。
    // 同じ項を `Pred::Le` に入れて `shift`・`bind`・`check_sorts` と項の `sort` を通し、
    // `ListValue` の入れ子の深い鎖を `check_references` に通す。`Term` の関数は計上器を
    // 受け取らないので、steps の使用数は条件にしない。
    #[test]
    #[ignore = "long: 1,000,000 段の Add の複製・比較・hash・表示・破棄"]
    fn deep_term_is_cloned_compared_hashed_and_dropped_without_recursion() {
        let size: u32 = if cfg!(feature = "gc-stress") {
            10_000
        } else {
            1_000_000
        };
        let depth = match usize::try_from(size) {
            Ok(depth) => depth,
            Err(_) => panic!("段の数が usize に収まらない"),
        };
        let original = deep_add_term(size);
        let cloned = original.clone();

        assert!(original == cloned);
        assert_eq!(original.cmp(&cloned), Ordering::Equal);
        assert_eq!(original.partial_cmp(&cloned), Some(Ordering::Equal));
        assert_eq!(hash_of(&original), hash_of(&cloned));

        // 一段短い鎖との比較で、根だけでなく深い位置まで順序を辿る。
        let shorter = deep_add_term(size.saturating_sub(1));
        assert_eq!(original.cmp(&shorter), Ordering::Greater);
        assert_eq!(original.partial_cmp(&shorter), Some(Ordering::Greater));

        // 導出の `Debug` は一段ごとに `Add(` と `, Integer(1))` を書くので、
        // 文字列の長さは段の数に比例する。
        let debug = format!("{original:?}");
        assert!(debug.len() >= depth);
        assert!(debug.len() <= depth.saturating_mul(20).saturating_add(100));

        // 深い `Add` の項を `Pred::Le` に入れ、項の `sort`、述語の `check_sorts`、
        // `shift`、`bind` を再帰せずに通す。項に変数は無いので、結果は元の項と同じ。
        let context = TestCtx { bounds: Vec::new() };
        let env = ValueEnv {
            images: Vec::new(),
            shift_rest: 0,
        };
        assert_eq!(original.sort(&context), Some(Sort::Integer));
        let deep_pred = Pred::Le(cloned, Term::Integer(0));
        assert_eq!(deep_pred.check_sorts(&context), Ok(()));
        let shifted_pred = match deep_pred.shift(1, 0) {
            Some(pred) => pred,
            None => panic!("深い Add の述語の番号を移せなかった"),
        };
        // 項に変数は無いので、結果は元の述語と等しい（`==` は明示の積み重ねで比べる）。
        assert!(shifted_pred == deep_pred);
        assert_eq!(shifted_pred.check_sorts(&context), Ok(()));
        drop(shifted_pred);
        let bound_pred = deep_pred.bind(&env);
        assert!(bound_pred == deep_pred);
        assert_eq!(bound_pred.check_sorts(&context), Ok(()));
        drop(bound_pred);
        drop(deep_pred);

        // 最も深い葉を `Bound(0)` にすると、`shift` と `bind` が深い位置の葉まで届く。
        let variable_term = deep_add_term_from(size, Term::Var(TermVar::Bound(0)));
        let shifted_variable = match variable_term.shift(1, 0) {
            Some(term) => term,
            None => panic!("深い可変の項の番号を移せなかった"),
        };
        assert_eq!(
            deepest_leaf(&shifted_variable),
            &Term::Var(TermVar::Bound(1))
        );
        let image_env = ValueEnv {
            images: vec![Some(Term::Integer(7))],
            shift_rest: 0,
        };
        let bound_variable = variable_term.bind(&image_env);
        assert_eq!(deepest_leaf(&bound_variable), &Term::Integer(7));
        drop(shifted_variable);
        drop(bound_variable);
        drop(variable_term);

        // `ListValue` の入れ子の深い鎖を、位置の中の参照の検査に通す。
        let mut nested = Term::Integer(0);
        for _ in 0..size {
            nested = Term::ListValue(vec![Some(nested)]);
        }
        assert_eq!(nested.check_references(&context), Ok(()));
        drop(nested);

        // 値の破棄を終えてテストが戻ることを確かめる。
        drop(shorter);
        drop(debug);
        drop(original);
    }

    // 深い `Not` の述語を、`bind`・`shift`・`check_sorts` が再帰せずに扱う契約を守る。
    // 結果の `Not` の段の数と本体を、元の段の数の偶奇から決まる期待と比べる。
    #[test]
    #[ignore = "long: 1,000,000 段の Not の bind・shift・check_sorts"]
    fn deep_negation_binds_and_sorts_without_recursion() {
        let size: u32 = if cfg!(feature = "gc-stress") {
            10_000
        } else {
            1_000_000
        };
        let depth = match usize::try_from(size) {
            Ok(depth) => depth,
            Err(_) => panic!("段の数が usize に収まらない"),
        };
        let context = TestCtx {
            bounds: vec![Some(Sort::Integer), Some(Sort::Integer)],
        };
        let env = ValueEnv {
            images: vec![Some(Term::Integer(42))],
            shift_rest: 0,
        };
        let original = deep_not_term(size);
        let bound = original.bind(&env);
        let shifted = match original.shift(1, 0) {
            Some(pred) => pred,
            None => panic!("深い否定の番号を移せなかった"),
        };

        let expected_bound = Pred::Eq(Term::Integer(42), Term::Integer(1));
        let expected_shifted = Pred::Eq(var(1), Term::Integer(1));
        for (pred, expected) in [
            (&original, &Pred::Eq(var(0), Term::Integer(1))),
            (&bound, &expected_bound),
            (&shifted, &expected_shifted),
        ] {
            assert_eq!(not_depth(pred), depth);
            assert_eq!(not_body(pred), expected);
            assert_eq!(pred.check_sorts(&context), Ok(()));
        }

        // 段の数の偶奇は、結果の `Not` の段の数の偶奇と一致する。
        assert_eq!(size % 2, u32::try_from(not_depth(&bound) % 2).unwrap_or(0));

        drop(original);
        drop(bound);
        drop(shifted);
    }

    // `SortCtx::arg_slot` の既定が `None` で、既存の実装者の振る舞いを変えない契約を守る。
    #[test]
    fn arg_slot_sort_defaults_to_none() {
        let call = NodeId(41);
        let index = 2;
        let term = Term::Var(TermVar::ArgSlot { call, index });
        let context = TestCtx { bounds: Vec::new() };

        assert_eq!(term.sort(&context), None);
        assert_eq!(
            term.sort_checked(&context),
            Err(SortError::UnboundVar(TermVar::ArgSlot { call, index }))
        );
        // `check_references` の経路（位置の中の変数）も既定では断る。
        let snapshot = Term::ListValue(vec![Some(term)]);
        assert_eq!(snapshot.sort(&context), None);
    }

    /// 呼び出しの評価済みの引数の sort だけを引く文脈。
    struct ArgSlotCtx {
        call: NodeId,
        index: u32,
        sort: Sort,
    }

    impl SortCtx for ArgSlotCtx {
        fn bound(&self, _index: u32) -> Option<Sort> {
            None
        }

        fn local(&self, _id: BindingId) -> Option<Sort> {
            None
        }

        fn arg_slot(&self, call: NodeId, index: u32) -> Option<Sort> {
            if call == self.call && index == self.index {
                Some(self.sort.clone())
            } else {
                None
            }
        }
    }

    // `SortCtx::arg_slot` を実装した文脈で、`ArgSlot` の項と位置の中の `ArgSlot` の
    // 両方の sort を引ける契約を守る。
    #[test]
    fn arg_slot_sort_is_read_from_context() {
        let call = NodeId(41);
        let index = 2;
        let context = ArgSlotCtx {
            call,
            index,
            sort: Sort::Integer,
        };
        let term = Term::Var(TermVar::ArgSlot { call, index });

        assert_eq!(term.sort(&context), Some(Sort::Integer));
        let snapshot = Term::ListValue(vec![Some(term.clone())]);
        assert_eq!(snapshot.sort(&context), Some(Sort::List));
        let data = Term::DataValue {
            constructor: ConName::declared(BindingId(51)),
            fields: vec![Some(term)],
        };
        assert_eq!(data.sort(&context), Some(Sort::Data));

        // 呼び出し又は位置の違う引数は、この文脈では引けない。
        let other = Term::Var(TermVar::ArgSlot {
            call,
            index: index.saturating_add(1),
        });
        assert_eq!(other.sort(&context), None);
    }

    // 列・対応・集合・データの位置の中の記号の適用も、署名と固定の引数の sort を調べる
    // （Lean の `termAppsFormed?` と同じ強さ）。
    #[test]
    fn container_slots_check_nested_term_sorts() {
        let bad = app_term("f", vec![Some(Term::String(Arc::from("x")))]);
        let context = TestCtx { bounds: Vec::new() };
        assert_eq!(bad.sort(&context), None);
        assert_eq!(
            Term::ListValue(vec![Some(bad.clone())]).sort(&context),
            None
        );
        assert_eq!(
            Term::SetValue(vec![Some(Term::Integer(1)), Some(bad.clone())]).sort(&context),
            None
        );
        assert_eq!(
            Term::MapValue {
                keys: vec![Some(bad.clone())],
                values: vec![Some(Term::Integer(1))],
            }
            .sort(&context),
            None
        );
        assert_eq!(
            Term::DataValue {
                constructor: ConName::declared(BindingId(51)),
                fields: vec![Some(bad)],
            }
            .sort(&context),
            None
        );
        let good = Term::ListValue(vec![Some(Term::Integer(1))]);
        assert_eq!(good.sort(&context), Some(Sort::List));
    }

    fn integer_ty() -> crate::types::Ty {
        crate::types::Ty::Con(
            crate::types::TyCon::Builtin(crate::types::builtin::BuiltinTypeId::INTEGER),
            vec![],
            crate::types::builtin::RangeIndex::TOP,
        )
    }

    fn conjunction_leaf(index: i128) -> Pred {
        Pred::Le(var(0), Term::Integer(index))
    }

    // 篩の条件が True だけなら、篩を付けた型は基の型と同じである契約を守る。
    #[test]
    fn refined_drops_true_predicate() {
        let base = integer_ty();
        let binder = BinderName("x".to_string());
        assert_eq!(
            crate::types::Ty::refined(base.clone(), binder.clone(), Pred::True),
            base
        );
        let only_true = Pred::And(
            Box::new(Pred::True),
            Box::new(Pred::And(Box::new(Pred::True), Box::new(Pred::True))),
        );
        assert_eq!(
            crate::types::Ty::refined(base.clone(), binder, only_true),
            base
        );
    }

    // 篩型を基にした篩型が一つの篩へ平坦化され、述語が内側を先にした右入れ子の連言になり、
    // 束縛名と And の入れ子の向きが型の等号と hash に影響しない契約を守る。
    #[test]
    fn refined_flattens_nested_refinements() {
        let base = integer_ty();
        let a = conjunction_leaf(1);
        let b = conjunction_leaf(2);
        let c = conjunction_leaf(3);

        let inner = crate::types::Ty::refined(base.clone(), BinderName("a".to_string()), a.clone());
        let outer = crate::types::Ty::refined(
            inner,
            BinderName("b".to_string()),
            Pred::And(Box::new(b.clone()), Box::new(c.clone())),
        );
        let crate::types::Ty::Refined(flattened) = &outer else {
            panic!("平坦化した篩型を作れなかった");
        };
        assert!(matches!(flattened.base(), crate::types::Ty::Con(..)));
        assert_eq!(
            flattened.pred(),
            &Pred::And(
                Box::new(a.clone()),
                Box::new(Pred::And(Box::new(b.clone()), Box::new(c.clone())))
            )
        );

        let left_named = crate::types::Ty::refined(
            crate::types::Ty::refined(base.clone(), BinderName("inner".to_string()), a.clone()),
            BinderName("left".to_string()),
            Pred::And(Box::new(b.clone()), Box::new(c.clone())),
        );
        let right_named = crate::types::Ty::refined(
            crate::types::Ty::refined(base.clone(), BinderName("inner".to_string()), a.clone()),
            BinderName("right".to_string()),
            Pred::And(Box::new(b.clone()), Box::new(c.clone())),
        );
        assert_eq!(left_named, right_named);
        assert_eq!(hash_of(&left_named), hash_of(&right_named));

        let left_nested = crate::types::Ty::refined(
            base.clone(),
            BinderName("x".to_string()),
            Pred::And(
                Box::new(Pred::And(Box::new(a.clone()), Box::new(b.clone()))),
                Box::new(c.clone()),
            ),
        );
        let right_nested = crate::types::Ty::refined(
            base,
            BinderName("x".to_string()),
            Pred::And(Box::new(a), Box::new(Pred::And(Box::new(b), Box::new(c)))),
        );
        assert_eq!(left_nested, right_nested);
    }

    fn list_ty(element: crate::types::Ty) -> crate::types::Ty {
        crate::types::Ty::Con(
            crate::types::TyCon::Builtin(crate::types::builtin::BuiltinTypeId::LIST),
            vec![element],
            crate::types::builtin::RangeIndex::TOP,
        )
    }

    fn refined_ty(base: crate::types::Ty, binder: &str, pred: Pred) -> crate::types::Ty {
        crate::types::Ty::refined(base, BinderName(binder.to_string()), pred)
    }

    fn refinement_pred(ty: &crate::types::Ty) -> &Pred {
        match ty {
            crate::types::Ty::Refined(r) => r.pred(),
            crate::types::Ty::Con(..)
            | crate::types::Ty::Fn(_)
            | crate::types::Ty::Param(_)
            | crate::types::Ty::App(..)
            | crate::types::Ty::Rigid { .. } => panic!("篩型を期待した"),
        }
    }

    fn list_element(ty: &crate::types::Ty) -> &crate::types::Ty {
        match ty {
            crate::types::Ty::Con(_, args, _) => match args.first() {
                Some(element) => element,
                None => panic!("引数の無い型構成子を期待した"),
            },
            crate::types::Ty::Fn(_)
            | crate::types::Ty::Param(_)
            | crate::types::Ty::App(..)
            | crate::types::Ty::Rigid { .. }
            | crate::types::Ty::Refined(_) => panic!("型構成子を期待した"),
        }
    }

    fn fn_param(function: &crate::types::FnTy, index: usize) -> &crate::types::Ty {
        match function.params.get(index) {
            Some(param) => param,
            None => panic!("引数が足りない"),
        }
    }

    /// 設計書 01-12「Refinement normal forms and constraint interpretation」の例の形。別名 `Bounded(n)` は展開した後の型で持つ。
    fn example_function() -> crate::types::FnTy {
        let xs = list_ty(integer_ty());
        let n = refined_ty(
            integer_ty(),
            "k",
            Pred::And(
                Box::new(Pred::Le(
                    var(0),
                    Term::Measure(Measure::ListLength, Box::new(var(1))),
                )),
                Box::new(Pred::Le(var(2), var(0))),
            ),
        );
        let p = refined_ty(
            integer_ty(),
            "i",
            Pred::And(
                Box::new(Pred::And(
                    Box::new(Pred::Le(Term::Integer(0), var(0))),
                    Box::new(Pred::Lt(var(0), var(1))),
                )),
                Box::new(Pred::Le(var(3), var(0))),
            ),
        );
        let q = list_ty(refined_ty(
            integer_ty(),
            "y",
            Pred::And(
                Box::new(Pred::Le(var(0), var(2))),
                Box::new(Pred::Le(var(4), var(0))),
            ),
        ));
        let ret = refined_ty(
            list_ty(integer_ty()),
            "ys",
            Pred::And(
                Box::new(Pred::Eq(
                    Term::Measure(Measure::ListLength, Box::new(var(0))),
                    var(3),
                )),
                Box::new(Pred::Le(var(5), var(0))),
            ),
        );
        crate::types::FnTy {
            param_names: vec![
                "xs".to_string(),
                "n".to_string(),
                "p".to_string(),
                "q".to_string(),
            ],
            params: vec![xs, n, p, q],
            ret,
            effects: crate::types::EffectSet::default(),
        }
    }

    // 自身の引数を参照しない関数型（外の値だけを参照する）と、2 番目の引数の篩が
    // 1 番目の引数を参照する関数型を、Lean の `Ty.foldFn` が `.fn` に畳む条件で分ける。
    #[test]
    fn fn_without_bound_references_is_not_dependent() {
        // 引数 0 の篩の中の番号 0 は篩の束縛なので、外の値は番号 1 になる。
        let outer_only = crate::types::FnTy {
            param_names: vec!["x".to_string()],
            params: vec![refined_ty(
                integer_ty(),
                "x",
                Pred::Lt(var(1), Term::Integer(10)),
            )],
            ret: integer_ty(),
            effects: crate::types::EffectSet::default(),
        };
        assert!(!outer_only.is_dependent());

        // 2 番目の引数の篩の中では、0 が篩の束縛、1 が 1 番目の引数である。
        let dependent = crate::types::FnTy {
            param_names: vec!["xs".to_string(), "n".to_string()],
            params: vec![
                list_ty(integer_ty()),
                refined_ty(
                    integer_ty(),
                    "k",
                    Pred::Le(var(0), Term::Measure(Measure::ListLength, Box::new(var(1)))),
                ),
            ],
            ret: integer_ty(),
            effects: crate::types::EffectSet::default(),
        };
        assert!(dependent.is_dependent());
    }

    // 篩の束縛と関数型の引数を越えるごとに像が持ち上がる契約を、Tel の数え方の表で守る。
    #[test]
    fn bind_values_shifts_under_refinement_binder() {
        let function = example_function();
        assert!(function.is_dependent());
        let ty = crate::types::Ty::Fn(Box::new(function));
        assert!(ty.has_refinement());

        // shift_values(3, 0): 引数 i の型は切れ目 0+i、結果型と効果は 0+4、篩の述語は
        // さらに +1 で移す。自身の引数を指す番号は切れ目より小さいので変わらず、外の
        // 値の番号だけが 3 増える。
        let shifted = match ty.shift_values(3, 0) {
            Some(shifted) => shifted,
            None => panic!("番号を移せなかった"),
        };
        let crate::types::Ty::Fn(shifted) = &shifted else {
            panic!("関数型を期待した");
        };
        let shifted_rows: Vec<(&Pred, Pred)> = vec![
            // 篩の中（引数 1 `n` の篩）: xs は 0 が篩の束縛なので番号 1、外の値は 2。
            // 切れ目は 0+1+1 = 2。xs は変わらず、外の値は 2+3 = 5。
            (
                refinement_pred(fn_param(shifted, 1)),
                Pred::And(
                    Box::new(Pred::Le(
                        var(0),
                        Term::Measure(Measure::ListLength, Box::new(var(1))),
                    )),
                    Box::new(Pred::Le(var(5), var(0))),
                ),
            ),
            // 篩の外（引数 2 `p` の型 `Bounded(n)` を展開した後の篩の中）: n は番号 1、
            // 外の値は 3。切れ目は 0+2+1 = 3。n は変わらず、外の値は 3+3 = 6。
            (
                refinement_pred(fn_param(shifted, 2)),
                Pred::And(
                    Box::new(Pred::Le(Term::Integer(0), var(0))),
                    Box::new(Pred::And(
                        Box::new(Pred::Lt(var(0), var(1))),
                        Box::new(Pred::Le(var(6), var(0))),
                    )),
                ),
            ),
            // 入れ子の篩の中（引数 3 `q` の List の要素の篩）: n は番号 2、外の値は 4。
            // 切れ目は 0+3+1 = 4。n は変わらず、外の値は 4+3 = 7。
            (
                refinement_pred(list_element(fn_param(shifted, 3))),
                Pred::And(
                    Box::new(Pred::Le(var(0), var(2))),
                    Box::new(Pred::Le(var(7), var(0))),
                ),
            ),
            // 結果型の篩の中: n は番号 3、外の値は 5。切れ目は 0+4+1 = 5。
            // n は変わらず、外の値は 5+3 = 8。
            (
                refinement_pred(&shifted.ret),
                Pred::And(
                    Box::new(Pred::Eq(
                        Term::Measure(Measure::ListLength, Box::new(var(0))),
                        var(3),
                    )),
                    Box::new(Pred::Le(var(8), var(0))),
                ),
            ),
        ];
        for (actual, expected) in shifted_rows {
            assert_eq!(actual, &expected);
        }

        // bind_values: 束縛を越えるごとに環境を持ち上げるので、どの深さでも外の値は
        // 同じ像（Integer(7)）になり、自身の引数は番号のまま残る。
        let bound = ty.bind_values(&ValueEnv {
            images: vec![Some(Term::Integer(7))],
            shift_rest: 0,
        });
        let crate::types::Ty::Fn(bound) = &bound else {
            panic!("関数型を期待した");
        };
        let bound_rows: Vec<(&Pred, Pred)> = vec![
            (
                refinement_pred(fn_param(bound, 1)),
                Pred::And(
                    Box::new(Pred::Le(
                        var(0),
                        Term::Measure(Measure::ListLength, Box::new(var(1))),
                    )),
                    Box::new(Pred::Le(Term::Integer(7), var(0))),
                ),
            ),
            (
                refinement_pred(fn_param(bound, 2)),
                Pred::And(
                    Box::new(Pred::Le(Term::Integer(0), var(0))),
                    Box::new(Pred::And(
                        Box::new(Pred::Lt(var(0), var(1))),
                        Box::new(Pred::Le(Term::Integer(7), var(0))),
                    )),
                ),
            ),
            (
                refinement_pred(list_element(fn_param(bound, 3))),
                Pred::And(
                    Box::new(Pred::Le(var(0), var(2))),
                    Box::new(Pred::Le(Term::Integer(7), var(0))),
                ),
            ),
            (
                refinement_pred(&bound.ret),
                Pred::And(
                    Box::new(Pred::Eq(
                        Term::Measure(Measure::ListLength, Box::new(var(0))),
                        var(3),
                    )),
                    Box::new(Pred::Le(Term::Integer(7), var(0))),
                ),
            ),
        ];
        for (actual, expected) in bound_rows {
            assert_eq!(actual, &expected);
        }

        // 篩の外（別名の値引数の番号 0）は、別名の本体の篩の中では束縛を一つ越えて
        // 番号 1 になる。像の番号 0 を本体へ入れると 1 に持ち上がり、shift_values は
        // 篩の述語の切れ目 0+1 で 1 を 4 へ移す（外の値の番号 0 は 3 になる）。
        let body = refined_ty(
            list_ty(integer_ty()),
            "xs",
            Pred::Eq(Term::Measure(Measure::ListLength, Box::new(var(0))), var(1)),
        );
        let bound_body = body.bind_values(&ValueEnv {
            images: vec![Some(var(0))],
            shift_rest: 0,
        });
        assert_eq!(
            refinement_pred(&bound_body),
            &Pred::Eq(Term::Measure(Measure::ListLength, Box::new(var(0))), var(1),)
        );
        let shifted_body = match body.shift_values(3, 0) {
            Some(shifted) => shifted,
            None => panic!("番号を移せなかった"),
        };
        assert_eq!(
            refinement_pred(&shifted_body),
            &Pred::Eq(Term::Measure(Measure::ListLength, Box::new(var(0))), var(4),)
        );
    }

    // 型パラメータが篩型の位置へ入るとき、一つの篩へ平坦化され、述語が内側を先に
    // 並べる契約（Lean の `refineNorm`）を守る。
    #[test]
    fn substitution_flattens_nested_refinements() {
        let inner = Pred::Lt(Term::Integer(0), var(0));
        let outer = Pred::Le(var(0), Term::Integer(5));
        let target = refined_ty(integer_ty(), "y", inner.clone());
        let source = refined_ty(crate::types::Ty::Param(0), "x", outer.clone());

        let substituted = source.subst(&[crate::types::TypeArg::Ty(target)], &[]);
        let crate::types::Ty::Refined(flattened) = &substituted else {
            panic!("篩型を期待した");
        };
        assert!(matches!(flattened.base(), crate::types::Ty::Con(..)));
        assert_eq!(
            flattened.pred(),
            &Pred::And(Box::new(inner.clone()), Box::new(outer.clone()))
        );

        // 一つの篩であり、基に篩は残らない。述語は内側（q）を先にする。
        assert_eq!(
            substituted,
            refined_ty(
                integer_ty(),
                "x",
                Pred::And(Box::new(inner), Box::new(outer))
            )
        );
    }

    fn constructor_refined(binding: BindingId) -> crate::types::Ty {
        refined_ty(
            integer_ty(),
            "v",
            Pred::ConstructorIs {
                value: var(0),
                constructor: ConName::declared(binding),
            },
        )
    }

    // 構成子だけが違う失敗型を集合へ入れたとき、保存の順と表示の順が束縛の番号の
    // 数の順（9/10 と 99/100 の対照）のままである契約を守る。字面の順だけを見る
    // 実装に変えると、10 と 9、100 と 99 の順が入れ替わって失敗する。
    #[test]
    fn failure_types_keep_order_and_display() {
        let effects = crate::base::BindingMap::default();
        let adts = crate::types::AdtTable::default();
        let mut set = crate::types::EffectSet::empty();
        for binding in [BindingId(10), BindingId(9), BindingId(100), BindingId(99)] {
            set.insert_failure(constructor_refined(binding));
        }
        let expected = [9_u32, 10, 99, 100]
            .into_iter()
            .map(|number| constructor_refined(BindingId(number)))
            .collect::<Vec<_>>();
        assert_eq!(set.failures, expected);

        let function = crate::types::FnTy {
            param_names: Vec::new(),
            params: Vec::new(),
            ret: integer_ty(),
            effects: set,
        };
        // 診断に内部の番号を出さないので、束縛の名前を引ける表を渡し、
        // 並びの順が表示でも保たれることを確かめる。
        let mut bindings = crate::base::BindingMap::default();
        bindings.insert(
            BindingId(0),
            crate::resolve::Binding {
                kind: crate::resolve::BindingKind::Data,
                name: "Shape".into(),
                module: crate::base::ModuleId(0),
                decl: crate::resolve::DeclSite::Table,
                span: None,
                public: false,
                package: false,
                opaque: false,
                deprecated: None,
            },
        );
        for number in [9_u32, 10, 99, 100] {
            bindings.insert(
                BindingId(number),
                crate::resolve::Binding {
                    kind: crate::resolve::BindingKind::Ctor {
                        data: BindingId(0),
                        tag: number,
                    },
                    name: format!("C{number}"),
                    module: crate::base::ModuleId(0),
                    decl: crate::resolve::DeclSite::Table,
                    span: None,
                    public: false,
                    package: false,
                    opaque: false,
                    deprecated: None,
                },
            );
        }
        let shown = crate::types::Ty::Fn(Box::new(function)).show(&crate::types::TyNames {
            bindings: &bindings,
            adts: &adts,
            effects: &effects,
            type_params: &[],
            effect_params: &[],
            range_params: &[],
            clause_ranges: &[],
        });
        assert_eq!(
            shown,
            "function() -> Integer uses \
Failure.Fail[refinement(v: Integer) where Shape.isC9(v)], \
Failure.Fail[refinement(v: Integer) where Shape.isC10(v)], \
Failure.Fail[refinement(v: Integer) where Shape.isC99(v)], \
Failure.Fail[refinement(v: Integer) where Shape.isC100(v)]"
        );
    }

    // Lean の `String` と同じく、構成子の名前の等号が字面の一致であり、正規の
    // `#<n>` だけが宣言された名前として束縛の番号に戻る契約を守る。
    #[test]
    fn con_name_identity_is_text() {
        let declared = ConName::declared(BindingId(12));
        assert_eq!(declared.text(), "#12");
        assert_eq!(declared.binding(), Some(BindingId(12)));
        assert_eq!(ConName::from_text("#12"), declared);
        assert_eq!(
            hash_of(&ConName::from_text("#12")),
            hash_of(&declared),
            "字面の一致は hash の一致でもある"
        );

        // 先頭に 0 のある字面は正規の形ではないので、別の字面として持つ。
        let padded = ConName::from_text("#012");
        assert_ne!(padded, declared);
        assert_eq!(padded.text(), "#012");
        assert_eq!(padded.binding(), None);
        assert_ne!(ConName::from_text("#00"), ConName::declared(BindingId(0)));
        assert_eq!(
            ConName::from_text("#0"),
            ConName::declared(BindingId(0)),
            "0 だけは先頭の 0 を持たない正規の形として扱う"
        );
        for text in ["#", "#-1", "#1.0", "# 1", "#+1", "#4294967296", "12"] {
            let name = ConName::from_text(text);
            assert_eq!(name.binding(), None, "{text:?}");
            assert_eq!(name.text(), text);
        }

        // 空の名前どうしは一致し、宣言された名前とは一致しない。
        assert_eq!(ConName::empty(), ConName::from_text(""));
        assert!(ConName::empty().is_empty());
        assert_eq!(ConName::empty().text(), "");
        assert_eq!(ConName::empty().binding(), None);
        assert_ne!(ConName::empty(), ConName::declared(BindingId(0)));

        // 任意の字面も持てる。
        let arbitrary = ConName::from_text("Circle");
        assert_eq!(arbitrary.text(), "Circle");
        assert_eq!(arbitrary.binding(), None);
        assert!(!arbitrary.is_empty());
        assert_ne!(arbitrary, declared);
    }

    // 宣言された名前どうしは束縛の番号の数の順に並び、字面の順にはならない契約を守る。
    // 字面の順にすると 9 と 10、99 と 100 の対照が入れ替わって失敗する。
    #[test]
    fn con_name_order_keeps_binding_order() {
        assert!(ConName::declared(BindingId(9)) < ConName::declared(BindingId(10)));
        assert!(ConName::declared(BindingId(99)) < ConName::declared(BindingId(100)));
        assert!(
            ConName::declared(BindingId(9)).text() > ConName::declared(BindingId(10)).text(),
            "字面では #9 が #10 より後になることを確かめる"
        );

        // 宣言された名前は他の字面より前。
        assert!(ConName::declared(BindingId(100)) < ConName::from_text(""));
        assert!(ConName::declared(BindingId(1)) < ConName::from_text("A"));
        assert!(ConName::from_text("A") > ConName::declared(BindingId(1)));

        // 他の字面どうしは字面の byte の順。
        assert!(ConName::from_text("") < ConName::from_text("A"));
        assert!(ConName::from_text("A") < ConName::from_text("a"));
        assert!(ConName::from_text("a") < ConName::from_text("ab"));
        assert_eq!(
            ConName::from_text("#012").cmp(&ConName::from_text("#012")),
            Ordering::Equal
        );
    }

    // 二つの欄が Lean の `Pred.constructorIs`・`Term.dataValue` と同じ名前の型を持ち、
    // 欄の射影の構成子は束縛の番号のままである契約を守る。型が違えばコンパイルの誤りになる。
    #[test]
    fn constructor_fields_use_con_name() {
        let declared = ConName::declared(BindingId(12));
        let empty = ConName::empty();
        let atom = Pred::ConstructorIs {
            value: Term::DataValue {
                constructor: empty.clone(),
                fields: vec![None],
            },
            constructor: declared.clone(),
        };
        let field = FieldRef {
            owner: BindingId(3),
            constructor: BindingId(4),
            position: 0,
            result: Sort::Data,
        };
        // 欄の射影の構成子は束縛の番号の型のままである。
        let reference: BindingId = field.constructor;
        assert_eq!(reference, BindingId(4));

        let Pred::ConstructorIs {
            value:
                Term::DataValue {
                    constructor: value_name,
                    ..
                },
            constructor: atom_name,
        } = &atom
        else {
            panic!("構成子の判定を期待した");
        };
        let atom_name: &ConName = atom_name;
        assert_eq!(atom_name.text(), "#12");
        assert_eq!(atom_name.binding(), Some(BindingId(12)));
        let value_name: &ConName = value_name;
        assert!(value_name.is_empty());
    }

    // 空の名前の原子と任意の字面の `DataValue` が、Lean の観測の原子と同じ形で
    // `shift`・`bind`・`check_sorts` を通り、名前が値の移動で変わらない契約を守る。
    #[test]
    fn constructor_is_and_data_value_keep_lean_shape() {
        let context = TestCtx {
            bounds: vec![Some(Sort::Integer)],
        };
        let env = ValueEnv {
            images: vec![Some(Term::Integer(7))],
            shift_rest: 0,
        };
        let atom = |constructor: ConName| Pred::ConstructorIs {
            value: Term::DataValue {
                constructor: constructor.clone(),
                fields: vec![Some(var(0))],
            },
            constructor,
        };

        let empty = atom(ConName::empty());
        assert_eq!(empty.check_sorts(&context), Ok(()));
        let shifted = match empty.shift(1, 0) {
            Some(pred) => pred,
            None => panic!("空の名前の原子の番号を移せなかった"),
        };
        assert_eq!(
            shifted,
            Pred::ConstructorIs {
                value: Term::DataValue {
                    constructor: ConName::empty(),
                    fields: vec![Some(var(1))],
                },
                constructor: ConName::empty(),
            }
        );
        assert_eq!(
            empty.bind(&env),
            Pred::ConstructorIs {
                value: Term::DataValue {
                    constructor: ConName::empty(),
                    fields: vec![Some(Term::Integer(7))],
                },
                constructor: ConName::empty(),
            }
        );
        assert_eq!(empty.bind(&env).check_sorts(&context), Ok(()));

        // 任意の字面（Lean の交換の名前）も構成子として通る。
        let arbitrary = atom(ConName::from_text("exchange.constructor"));
        assert_eq!(arbitrary.check_sorts(&context), Ok(()));
        let shifted = match arbitrary.shift(2, 0) {
            Some(pred) => pred,
            None => panic!("任意の字面の原子の番号を移せなかった"),
        };
        assert_eq!(
            shifted,
            Pred::ConstructorIs {
                value: Term::DataValue {
                    constructor: ConName::from_text("exchange.constructor"),
                    fields: vec![Some(var(2))],
                },
                constructor: ConName::from_text("exchange.constructor"),
            },
        );
        assert_eq!(
            arbitrary.bind(&env),
            Pred::ConstructorIs {
                value: Term::DataValue {
                    constructor: ConName::from_text("exchange.constructor"),
                    fields: vec![Some(Term::Integer(7))],
                },
                constructor: ConName::from_text("exchange.constructor"),
            },
        );
    }
}
