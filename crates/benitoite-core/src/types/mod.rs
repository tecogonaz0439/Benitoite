//! 型とエフェクトの表現、宣言の情報、辞書の求め方、定数の値
//! （設計書 01-06、02-05「Representation of types and effects」「Output」、02-06「Dictionary arguments」）。
//! 型パラメータとエフェクト変数の番号は、定義ごとにそれぞれの宣言の順で振る。
//! 型クラスのメソッドは 0 番が型クラスの引数で、1 番からメソッド自身の型パラメータを並べる。
//! 実装の中の関数は実装の型パラメータを先に、関数自身の型パラメータを後に並べる。
//! ラムダの本体も外側の定義の番号を使い、操作の節の型パラメータは `Ty::Rigid` で区別する。
//! 型クラスの制約の番号も、定義ごとに宣言の順で振る。メソッドは 0 番が自己のクラスである。
//! 実装の中の関数は実装の制約を先に、関数自身の制約を後に並べる。

pub mod builtin;
pub mod check_plan;
pub mod refine;
mod refinement_display;
pub mod scope;
pub mod signature;
pub mod variance;

mod text {
    pub const EXCLUDES_FAILURE: &str = "excludes Failure.Fail";

    /// 名前を引けない範囲変数。内部の番号を診断と値に出さない（設計書 02-10「Displaying types」）。
    pub const UNKNOWN_RANGE_VARIABLE: &str = "_";

    /// 節が束縛した範囲変数のうち、外の関数やほかの節の範囲変数と同じ名前のもの。
    /// 節の操作の名前を添えて区別する。
    pub fn clause_range_variable(name: &str, operation: &str) -> String {
        format!("{name} of {operation}")
    }

    /// 篩型の表示の区切り。利用者が書く短い形 `refinement(x: T) where p` で、型の表示と同じ行に
    /// 述語を置く（設計書 02-10「Displaying types」）。
    pub const REFINEMENT_OPEN: &str = "refinement(";
    pub const REFINEMENT_BINDER_SEPARATOR: &str = ": ";
    pub const REFINEMENT_WHERE: &str = ") where ";

    pub const TRUE: &str = "true";
    pub const FALSE: &str = "false";
    /// 論理の演算子は利用者が書く中置と前置の形で示す（設計書 01-02「Operator precedence and associativity」）。
    pub const AND: &str = " and ";
    pub const OR: &str = " or ";
    pub const NOT: &str = "not ";
    pub const EQUAL: &str = " = ";
    /// 内部の `dataEq` の表示の接尾辞（設計書 02-05「Implication decision procedure」）。
    pub const DATA_EQ_SUFFIX: &str = " have equal observable fields";
    pub const NOT_EQUAL: &str = " <> ";
    pub const LESS: &str = " < ";
    pub const LESS_EQUAL: &str = " <= ";
    pub const GREATER: &str = " > ";
    pub const GREATER_EQUAL: &str = " >= ";
    pub const COMMA: &str = ", ";

    /// 対応の値と和・積の項の表示の区切り。
    pub const MAP_ARROW: &str = " => ";
    pub const ADD: &str = " + ";
    pub const SUBTRACT: &str = " - ";
    pub const MULTIPLY: &str = " * ";
    pub const NEGATE: &str = "-";

    /// 浮動小数点数は、利用者が書けるリテラルで示す。有限の値は `Float.toString`・
    /// `Float32.toString` と同じ最短の十進表記に、幅のリテラルの接尾辞を足す（設計書
    /// 01-04「Type conversions」、01-01「Floating-point literals」）。最短表記は読み戻すと同じ値に
    /// なる。リテラルで書けない NaN と無限大は、同じ値を作る除算の式で示す（NaN の
    /// 追加のビット情報は 01-04「Float」のとおり保存を保証しない）。
    pub fn float64(bits: u64) -> String {
        let value = f64::from_bits(bits);
        if value.is_nan() {
            FLOAT64_NAN.to_owned()
        } else if value == f64::INFINITY {
            FLOAT64_INFINITY.to_owned()
        } else if value == f64::NEG_INFINITY {
            FLOAT64_NEG_INFINITY.to_owned()
        } else {
            crate::base::prim::float_to_text(value)
        }
    }
    pub fn float32(bits: u32) -> String {
        let value = f32::from_bits(bits);
        if value.is_nan() {
            FLOAT32_NAN.to_owned()
        } else if value == f32::INFINITY {
            FLOAT32_INFINITY.to_owned()
        } else if value == f32::NEG_INFINITY {
            FLOAT32_NEG_INFINITY.to_owned()
        } else {
            let mut text = crate::base::prim::float32_to_text(value);
            text.push_str(FLOAT32_SUFFIX);
            text
        }
    }
    const FLOAT32_SUFFIX: &str = "f32";
    const FLOAT64_NAN: &str = "(0.0 / 0.0)";
    const FLOAT64_INFINITY: &str = "(1.0 / 0.0)";
    const FLOAT64_NEG_INFINITY: &str = "(-1.0 / 0.0)";
    const FLOAT32_NAN: &str = "(0.0f32 / 0.0f32)";
    const FLOAT32_INFINITY: &str = "(1.0f32 / 0.0f32)";
    const FLOAT32_NEG_INFINITY: &str = "(-1.0f32 / 0.0f32)";
    /// バイト列は中身ではなく長さだけを示す。
    pub fn bytes_length(len: usize) -> String {
        format!("#bytes[{len}]")
    }
    /// 十進の小数は、`Decimal.toString` と同じ書式（小数の桁数どおりの数字）に接尾辞
    /// `m` を足した Decimal リテラルで示す（設計書 01-04「Type conversions」、01-01「Decimal
    /// literals (first release)」）。
    pub fn decimal(coefficient: i128, scale: u32) -> String {
        let digits = coefficient.unsigned_abs().to_string();
        // 桁数は 28 以下で usize に収まる。収まらない値は来ないので桁数 0 として示す。
        let scale = usize::try_from(scale).unwrap_or_default();
        let mut out = String::new();
        if coefficient < 0 {
            out.push('-');
        }
        if scale == 0 {
            out.push_str(&digits);
        } else if digits.len() <= scale {
            out.push_str("0.");
            for _ in digits.len()..scale {
                out.push('0');
            }
            out.push_str(&digits);
        } else {
            let split = digits.len().saturating_sub(scale);
            out.push_str(digits.get(..split).unwrap_or_default());
            out.push('.');
            out.push_str(digits.get(split..).unwrap_or_default());
        }
        out.push_str(DECIMAL_SUFFIX);
        out
    }
    const DECIMAL_SUFFIX: &str = "m";

    /// 利用者の書ける判定の関数を持たない述語の名前。内部の形をそのまま見せる。
    pub const DECIMAL_REPRESENTED: &str = "decimal_represented";
    pub const MEMBER: &str = "member";
    pub const UNIT: &str = "()";
    pub const TARGET: &str = "target";

    /// 述語を利用者が書く判定の関数の呼び出しで示す（設計書 01-06「Types」、03-06）。
    pub const CHARACTERS_IN: &str = "String.charactersIn";
    pub const CHARACTERS_TEXT: &str = "text: ";
    pub const CHARACTERS_MINIMUM: &str = "minimum: ";
    pub const CHARACTERS_MAXIMUM: &str = "maximum: ";
    pub const PATH_MATCHES: &str = "Scope.pathMatches";
    pub const HOST_MATCHES: &str = "Scope.hostMatches";
    pub const MATCH_PATTERN: &str = "pattern: ";
    pub const MATCH_PATH: &str = "path: ";
    pub const MATCH_HOST: &str = "host: ";

    /// 構成子の判定の関数の名前（`Shape.isCircle`）。名前解決が作る名前と同じ形にする。
    pub fn tester(data: &str, constructor: &str) -> String {
        format!("{data}.is{constructor}")
    }
    /// 宣言の分からない字面の構成子の判定。
    pub fn text_tester(constructor: &str) -> String {
        format!("is{constructor}")
    }

    /// measure は標準ライブラリの関数の名前で示す（`typeck::refine_lower` の measure の表と同じ組）。
    pub fn measure(measure: &super::refine::Measure) -> &'static str {
        use super::refine::Measure;
        match measure {
            Measure::StringBytes => "String.byteLength",
            Measure::StringCharacters => "String.characterCount",
            Measure::ListLength => "List.length",
            Measure::BytesLength => "Bytes.length",
            Measure::MapSize => "Map.size",
            Measure::SetSize => "Set.size",
            Measure::CharacterCode => "Character.toInteger",
        }
    }

    /// 浮動小数点数の分類の判定の関数（`Float.isFinite`）。`typeck::refine_lower` の
    /// 分類の表の逆である。
    pub fn float_tester(
        width: &super::refine::FloatWidth,
        class: &super::refine::FloatClass,
    ) -> &'static str {
        use super::refine::{FloatClass, FloatWidth};
        match (width, class) {
            (FloatWidth::Binary64, FloatClass::Finite) => "Float.isFinite",
            (FloatWidth::Binary64, FloatClass::Nan) => "Float.isNaN",
            (FloatWidth::Binary64, FloatClass::PositiveInfinity) => "Float.isPositiveInfinity",
            (FloatWidth::Binary64, FloatClass::NegativeInfinity) => "Float.isNegativeInfinity",
            (FloatWidth::Binary64, FloatClass::PositiveZero) => "Float.isPositiveZero",
            (FloatWidth::Binary64, FloatClass::NegativeZero) => "Float.isNegativeZero",
            (FloatWidth::Binary32, FloatClass::Finite) => "Float32.isFinite",
            (FloatWidth::Binary32, FloatClass::Nan) => "Float32.isNaN",
            (FloatWidth::Binary32, FloatClass::PositiveInfinity) => "Float32.isPositiveInfinity",
            (FloatWidth::Binary32, FloatClass::NegativeInfinity) => "Float32.isNegativeInfinity",
            (FloatWidth::Binary32, FloatClass::PositiveZero) => "Float32.isPositiveZero",
            (FloatWidth::Binary32, FloatClass::NegativeZero) => "Float32.isNegativeZero",
        }
    }

    pub fn comparison(op: &super::refine::Comparison) -> &'static str {
        use super::refine::Comparison;
        match op {
            Comparison::Eq => EQUAL,
            Comparison::Ne => NOT_EQUAL,
            Comparison::Lt => LESS,
            Comparison::Le => LESS_EQUAL,
            Comparison::Gt => GREATER,
            Comparison::Ge => GREATER_EQUAL,
        }
    }

    pub fn target_kind(kind: super::scope::Kind) -> &'static str {
        use super::scope::Kind;
        match kind {
            Kind::Path => "Path",
            Kind::Host => "Host",
            Kind::Endpoint => "Endpoint",
        }
    }
}

use crate::base::{BindingId, BindingMap, Decimal, ModuleId, NodeId, Span};
pub use crate::syntax::ast::BuiltinConstraint;
use builtin::{BuiltinEffectId, BuiltinTypeId};

/// 型構成子。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum TyCon {
    /// 組み込みの型（基本型、`List`・`Map`・`Set`・`Bytes`、不透明型、リソースの型）
    Builtin(BuiltinTypeId),
    /// ソースで宣言した代数的データ型とレコード。宣言の束縛の番号で指す
    Adt(BindingId),
    /// コンポーネントの resource に対応する、中身を見せない外部の型
    External(BindingId),
}

/// 値の型を書く位置の型構成子の頭（型構成子そのもの、または型構成子を表す型パラメータ）。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum TyHead {
    Con(TyCon),
    /// 型構成子を表す型パラメータの番号
    Param(u32),
}

/// 名前と範囲の位置を持つエフェクトの原子（02-05「Representation of types and effects」）。
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EffectName {
    /// 組み込みのエフェクト（`State`、`Console.Write` など）
    Builtin(BuiltinEffectId, builtin::RangeIndex),
    /// 利用者が宣言したエフェクト。宣言の束縛の番号で指す
    User(BindingId, builtin::RangeIndex),
}

impl EffectName {
    /// 同じ名前の一原子の範囲で `other` を覆う。構造等号には使わない。
    pub fn covers(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Builtin(a, r), Self::Builtin(b, s)) => a == b && r.covers(s),
            (Self::User(a, r), Self::User(b, s)) => a == b && r.covers(s),
            _ => false,
        }
    }

    /// 節の境界の被覆。同じ名前の一原子の範囲で `other` を
    /// `RangeIndex::covers_at_clause_boundary` により覆う。`closing` は今閉じる節の
    /// ノードだけを持つ（Lean の `ClauseCoverage.AtomCovers`。
    /// 設計書 01-06「Typing effect declarations and handlers (first release)」）。
    pub fn covers_at_clause_boundary(&self, other: &Self, closing: &[NodeId]) -> bool {
        match (self, other) {
            (Self::Builtin(a, r), Self::Builtin(b, s)) => {
                a == b && r.covers_at_clause_boundary(s, closing)
            }
            (Self::User(a, r), Self::User(b, s)) => {
                a == b && r.covers_at_clause_boundary(s, closing)
            }
            _ => false,
        }
    }

    /// 閉じた原子の範囲。標準署名の範囲変数なら値を返さない。
    pub fn range(&self) -> Option<&scope::expr::RangeExpr> {
        self.index().range()
    }

    /// 名前の原子が持つ範囲の位置。比較は名前と添字の両方を使う。
    pub fn index(&self) -> &builtin::RangeIndex {
        match self {
            Self::Builtin(_, index) | Self::User(_, index) => index,
        }
    }

    /// 署名の内部だけに範囲変数を許し、非 Top の固定範囲は認定した名前と種類を照合する。
    pub fn indices_valid(&self, count: u32) -> bool {
        self.index().vars_in(count)
            && match self {
                Self::Builtin(id, ix) => match (id.scope_kind(), ix.range()) {
                    (_, Some(scope::expr::RangeExpr::Absolute(scope::Range::Top))) => true,
                    (Some(kind), Some(range)) => range.fits_kind(kind),
                    (Some(_), None) => true,
                    (None, _) => false,
                },
                Self::User(_, ix) => ix == &builtin::RangeIndex::TOP,
            }
    }

    /// 型と同じ列で原子の側の範囲変数も具体化する。列の外の番号は None。
    pub fn instantiate_indices(&self, ranges: &[builtin::RangeIndex]) -> Option<Self> {
        match self {
            Self::Builtin(id, ix) => ix
                .instantiate_indices(ranges)
                .map(|ix| Self::Builtin(*id, ix)),
            Self::User(id, ix) => ix.instantiate_indices(ranges).map(|ix| Self::User(*id, ix)),
        }
    }

    /// 標準署名の閉じた範囲で原子の範囲を具体化する。
    pub fn instantiate_ranges(&self, ranges: &[scope::expr::RangeExpr]) -> Self {
        match self {
            Self::Builtin(id, ix) => Self::Builtin(*id, ix.instantiate(ranges)),
            Self::User(id, ix) => Self::User(*id, ix.instantiate(ranges)),
        }
    }
}

/// エフェクト変数。定義の中の番号（`types` のモジュールの説明）。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct EffVar(pub u32);

/// 確定したエフェクトの集合。`names` と `vars` は昇順で重複を持たない。`IO.All` は展開してある。
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, PartialOrd, Ord)]
pub struct EffectSet {
    /// 型付きの失敗。型の固定順序で整列し、重複を持たない。
    pub failures: Vec<Ty>,
    pub names: Vec<EffectName>,
    pub vars: Vec<EffVar>,
}

/// 一つの元宣言が加えた効果と、そのソース上の位置（設計書 02-05「Output」）。
#[derive(Clone, Debug)]
pub struct EffectOrigin {
    /// IO.All は展開済み、Fail の別名は展開済みである。
    pub effects: EffectSet,
    /// 診断で使う元の修飾名。
    pub name: String,
    pub span: Span,
    /// ファイル単位の宣言なら真。共通宣言を一関数の編集範囲に使わない。
    pub file: bool,
}

/// 関数の最外側の有効な効果行と個別・ファイルの追加元。
#[derive(Clone, Debug, Default)]
pub struct EffectiveEffects {
    pub effects: EffectSet,
    /// 同じ効果を両リストに書いた場合も、それぞれの元位置を残す。
    pub origins: Vec<EffectOrigin>,
    pub wrote_io_all: bool,
}

impl EffectSet {
    pub fn empty() -> EffectSet {
        EffectSet::default()
    }

    /// 開いた列で型と原子の範囲変数を具体化し、整列と重複除去を保つ。
    pub fn instantiate_indices(&self, ranges: &[builtin::RangeIndex]) -> Option<EffectSet> {
        let mut out = EffectSet::empty();
        for failure in &self.failures {
            out.insert_failure(failure.instantiate_indices(ranges)?);
        }
        for name in &self.names {
            out.insert_name(name.instantiate_indices(ranges)?);
        }
        for variable in &self.vars {
            out.insert_var(*variable);
        }
        Some(out)
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty() && self.vars.is_empty() && self.failures.is_empty()
    }

    pub fn insert_name(&mut self, n: EffectName) {
        if let Err(pos) = self.names.binary_search(&n) {
            self.names.insert(pos, n);
        }
    }

    pub fn insert_var(&mut self, v: EffVar) {
        if let Err(pos) = self.vars.binary_search(&v) {
            self.vars.insert(pos, v);
        }
    }

    /// 正規化した失敗型を集合へ挿入する。
    pub fn insert_failure(&mut self, ty: Ty) {
        if let Err(pos) = self.failures.binary_search(&ty) {
            self.failures.insert(pos, ty);
        }
    }

    pub fn union(&self, other: &EffectSet) -> EffectSet {
        let mut out = self.clone();
        for ty in &other.failures {
            out.insert_failure(ty.clone());
        }
        for n in &other.names {
            out.insert_name(n.clone());
        }
        for v in &other.vars {
            out.insert_var(*v);
        }
        out
    }

    /// `other` の各原子を self の一原子で覆う。Fail と行は構造の所属を使う。
    pub fn covers(&self, other: &EffectSet) -> bool {
        other
            .names
            .iter()
            .all(|n| self.names.iter().any(|outer| outer.covers(n)))
            && other.vars.iter().all(|v| self.vars.contains(v))
            && other.failures.iter().all(|ty| self.failures.contains(ty))
    }

    /// `covers` の節の境界の版。各原子を `EffectName::covers_at_clause_boundary` で覆い、
    /// 行と Fail は `covers` と同じ構造の所属で比べる。`closing` は今閉じる節のノードだけを
    /// 持ち、Top はそれらの節が束縛した範囲変数だけを覆える（Lean の
    /// `ClauseCoverage.Covers`。設計書 01-06「Typing effect declarations and handlers
    /// (first release)」）。
    pub fn covers_at_clause_boundary(&self, other: &EffectSet, closing: &[NodeId]) -> bool {
        other.names.iter().all(|n| {
            self.names
                .iter()
                .any(|outer| outer.covers_at_clause_boundary(n, closing))
        }) && other.vars.iter().all(|v| self.vars.contains(v))
            && other.failures.iter().all(|ty| self.failures.contains(ty))
    }

    /// self ⊆ other
    pub fn is_subset(&self, other: &EffectSet) -> bool {
        self.failures.iter().all(|ty| other.failures.contains(ty))
            && self
                .names
                .iter()
                .all(|n| other.names.binary_search(n).is_ok())
            && self
                .vars
                .iter()
                .all(|v| other.vars.binary_search(v).is_ok())
    }
}

/// 型と標準署名の内部表現。範囲変数を置いてよいのは、標準署名と、範囲パラメータを宣言した
/// 利用者の関数・型の別名の内側だけである（設計書 02-05「Representation of types and effects」）。呼び出しの
/// 具体化の後に残ってよいのは呼出し元が宣言した範囲パラメータの変数だけで、実行の段へは
/// 呼出し元の具体化で閉じた範囲だけを渡す。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Ty {
    /// 型構成子・型引数・不変の添字。既存の型も明示の Top を持つ。
    Con(TyCon, Vec<Ty>, builtin::RangeIndex),
    Fn(Box<FnTy>),
    /// 型パラメータ（値の型を表すもの）
    Param(u32),
    /// 型構成子を表す型パラメータの適用 `F[A]`（01-06「Higher-kinded types (first release)」）
    App(u32, Vec<Ty>),
    /// `handle` の節の中の操作の型パラメータ。ほかの何とも等しくない（02-05「Constraint generation」の `handle`）
    Rigid {
        clause: NodeId,
        index: u32,
    },
    /// 篩型 `refinement(x: T) where p`。正規形を保つため、必ず `Ty::refined` で作る。
    Refined(Box<RefinedTy>),
}

/// 篩型の基・束縛名・述語。正規形を保つため、欄は非公開にして `Ty::refined` だけから作る。
///
/// 束縛名を型の等号から外すのは `BinderName` の責務である。基は篩型にならない
/// （`Ty::refined` が一つの篩へ平坦化する）。
#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct RefinedTy {
    base: Ty,
    binder: refine::BinderName,
    pred: refine::SharedPred,
}

impl RefinedTy {
    /// 篩を除いた基の型。
    pub fn base(&self) -> &Ty {
        &self.base
    }

    /// 表示に使う束縛名。
    pub fn binder(&self) -> &refine::BinderName {
        &self.binder
    }

    /// 基の値に要求する述語。
    pub fn pred(&self) -> &refine::Pred {
        &self.pred
    }

    /// 共有している述語。型を作り直すときに述語の木を写さずに渡す。
    pub fn pred_shared(&self) -> &refine::SharedPred {
        &self.pred
    }

    /// 基・束縛名・述語を持ち主ごと取り出す。基を写して `Ty::refined_shared` で
    /// 正規形を作り直すときに、写しを作らずに済ませるためだけに使う。
    pub fn into_parts(self) -> (Ty, refine::BinderName, refine::SharedPred) {
        (self.base, self.binder, self.pred)
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct FnTy {
    /// params と同じ長さで、一意な契約名を宣言順に並べる。
    pub param_names: Vec<String>,
    pub params: Vec<Ty>,
    pub ret: Ty,
    pub effects: EffectSet,
}

impl FnTy {
    pub(crate) fn valid_contract(&self) -> bool {
        self.param_names.len() == self.params.len()
            && self
                .param_names
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                == self.param_names.len()
    }

    /// 引数の型・結果型・効果のどこかが、この関数型自身の引数を参照するか。
    ///
    /// 引数 i の型の中の番号は `Tel` の数え方である（0 が引数 i−1）。したがって
    /// 引数 i の型では番号 `0..i` が自身の引数を指し、結果型と効果では番号 `0..n`
    /// （n は引数の数）が自身の引数を指す。篩の束縛と入れ子の関数型の引数を越えると
    /// 番号がずれるので、越えた束縛の数を足して判定する。
    ///
    /// 処理系は Lean の `.fn` と `.dependentFn` をどちらも `FnTy` で表す。Lean の
    /// `Ty.foldFn` が `.fn` に畳まない条件（依存する `Tel`）が、この判定に当たる。
    /// 外の束縛だけを参照する `FnTy` は依存しない。
    pub fn is_dependent(&self) -> bool {
        let count = match u32::try_from(self.params.len()) {
            Ok(count) => u64::from(count),
            // 現実の引数の数は u32 に収まる。収まらない入力を依存とみなして、
            // 依存の無い型として畳む側へ倒さない。
            Err(_) => return true,
        };
        for (index, param) in self.params.iter().enumerate() {
            let Ok(index) = u32::try_from(index) else {
                return true;
            };
            if ty_references_own_values(param, u64::from(index), 0) {
                return true;
            }
        }
        ty_references_own_values(&self.ret, count, 0)
            || self
                .effects
                .failures
                .iter()
                .any(|failure| ty_references_own_values(failure, count, 0))
    }
}

/// 多相な名前の型パラメータに与える引数一つ。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum TypeArg {
    /// 値の型を表す型パラメータへの引数
    Ty(Ty),
    /// 型構成子を表す型パラメータへの引数（`Option`、または外側の定義の型構成子を表す型パラメータ）
    Head(TyHead),
}

/// 多相な名前を使う箇所の、型パラメータとエフェクト変数を置き換えたもの（01-12 の `[T̄; Ē]`）。
/// `tys` は型パラメータの番号の順、`effects` はエフェクト変数の番号の順。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct TypeArgs {
    pub tys: Vec<TypeArg>,
    pub effects: Vec<EffectSet>,
}

/// 型パラメータの形（01-06「Higher-kinded types (first release)」）。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ParamKind {
    /// 値の型
    Value,
    /// 型引数を `arity` 個とる型構成子（初回リリース版では 1 だけを書ける）
    Ctor { arity: u32 },
}

/// 型パラメータの情報。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct TypeParamInfo {
    pub name: String,
    pub kind: ParamKind,
    /// 組み込みの制約（`equality`・`key`・`ordered`）。`key` は `equality` を含む。
    /// 二つ以上書いたときは強いほう（`key`）を持つ
    pub builtin: Option<BuiltinConstraint>,
}

/// 型クラスの制約一つ（`[T: Show]`）。辞書の引数一つに当たる。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClassConstraint {
    /// 制約を付けた型パラメータの番号
    pub param: u32,
    /// 型クラスの束縛の番号
    pub class: BindingId,
}

/// 多相な名前の宣言の型（02-05「Output」の「宣言の型」）。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Scheme {
    /// params と同じ長さで、一意な契約名を宣言順に並べる。
    pub param_names: Vec<String>,
    pub type_params: Vec<TypeParamInfo>,
    /// エフェクト変数の名前（番号の順）
    pub effect_params: Vec<String>,
    /// シグネチャの同じ uses で Fail と並ぶ行。
    pub no_fail: Vec<EffVar>,
    /// 型クラスの制約。並びの順が制約の番号であり、辞書の引数の順である（設計書 02-06「Dictionary arguments」）
    pub class_constraints: Vec<ClassConstraint>,
    pub params: Vec<Ty>,
    pub ret: Ty,
    pub effects: EffectSet,
    /// `uses` に `IO.All` を書いたか（警告と診断のため。02-05「Representation of types and effects」）
    pub wrote_io_all: bool,
}

impl Scheme {
    /// シグネチャ全体から行の条件を集める。
    pub fn signature_no_fail(&self) -> Vec<EffVar> {
        let mut out = std::collections::BTreeSet::new();
        if !self.effects.failures.is_empty() {
            out.extend(self.effects.vars.iter().copied());
        }
        let mut pending = self
            .params
            .iter()
            .chain(std::iter::once(&self.ret))
            .chain(&self.effects.failures)
            .collect::<Vec<_>>();
        while let Some(t) = pending.pop() {
            match t {
                Ty::Fn(f) => {
                    if !f.effects.failures.is_empty() {
                        out.extend(f.effects.vars.iter().copied());
                    }
                    pending.extend(&f.params);
                    pending.push(&f.ret);
                    pending.extend(&f.effects.failures);
                }
                Ty::Con(_, ts, _) | Ty::App(_, ts) => pending.extend(ts),
                // 篩は行を持たないので、基の型を辿れば足りる。
                Ty::Refined(r) => pending.push(r.base()),
                Ty::Param(_) | Ty::Rigid { .. } => {}
            }
        }
        out.into_iter().collect()
    }
    /// 関数の型として見た型（型パラメータは置き換えない）。
    pub fn fn_ty(&self) -> Ty {
        Ty::Fn(Box::new(FnTy {
            param_names: self.param_names.clone(),
            params: self.params.clone(),
            ret: self.ret.clone(),
            effects: self.effects.clone(),
        }))
    }
}

/// 型が関数の型または等値を持たない組み込みの不透明型（鍵の要約では `Float`・`Float32`）を含むかの要約（01-06「Equality types」）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct TypeSummary {
    /// 型引数によらず含む
    pub always: bool,
    /// 含むかどうかが型引数に依存する型パラメータの番号（昇順）
    pub depends_on: Vec<u32>,
}

/// データ構成子の定義。
#[derive(Clone, PartialEq, Debug)]
pub struct CtorDef {
    pub name: String,
    /// 構成子の束縛の番号
    pub binding: BindingId,
    /// 型の宣言の中で 0 から数えた番号（宣言の順）。レコードの構成子は 0
    pub tag: u32,
    /// 引数の型。型の宣言の型パラメータを `Ty::Param` で表す。レコードではフィールドの型を宣言の順に並べる
    pub fields: Vec<Ty>,
}

/// レコードのフィールドの情報。
#[derive(Clone, PartialEq, Debug)]
pub struct FieldInfo {
    pub name: String,
    /// フィールド（フィールドを取り出す関数を兼ねる）の束縛の番号
    pub binding: BindingId,
}

/// 代数的データ型とレコードの定義。レコードは構成子が一つの代数的データ型として扱う（02-06「Desugaring」）。
#[derive(Clone, PartialEq, Debug)]
pub struct AdtDef {
    /// 型の宣言（`data` か `record`）の束縛の番号
    pub binding: BindingId,
    pub name: String,
    pub module: ModuleId,
    /// パッケージ外のソース照合で将来の形を考慮する指定。宣言の `@extensible` を反映する。
    pub extensible: bool,
    pub type_params: Vec<String>,
    /// タグの順（宣言の順）。レコードでは一つ
    pub ctors: Vec<CtorDef>,
    /// レコードなら、フィールドを宣言の順に並べたもの。`data` なら `None`
    pub record: Option<Vec<FieldInfo>>,
    /// 等値の型の要約
    pub eq_summary: TypeSummary,
    /// 鍵の型の要約（`Float`・`Float32` を無条件に含むものとした要約。02-05「Declaration checks」）
    pub key_summary: TypeSummary,
}

/// 代数的データ型とレコードの表。すべてのモジュール（標準ライブラリのソースを含む）の型を持つ。
#[derive(Clone, Debug, Default)]
pub struct AdtTable {
    pub adts: BindingMap<AdtDef>,
}

/// 型クラスの定義。
#[derive(Clone, PartialEq, Debug)]
pub struct TraitDef {
    pub binding: BindingId,
    pub name: String,
    pub module: ModuleId,
    /// 型クラスの引数の形
    pub param_kind: ParamKind,
    /// 上位の型クラスの束縛の番号（宣言の順）。実装の辞書の上位の型クラスの辞書 Ū の順
    pub supers: Vec<BindingId>,
    /// メソッドの束縛の番号（宣言の順）。辞書のメソッドの並びの順
    pub methods: Vec<BindingId>,
}

/// 実装の定義。実装の宣言のノード番号で指す（02-04「Bindings and tables」）。
#[derive(Clone, PartialEq, Debug)]
pub struct ImplDef {
    pub decl: NodeId,
    pub module: ModuleId,
    /// 型クラスの束縛の番号
    pub class: BindingId,
    /// 対象。値の型を引数にとる型クラスでは `TypeArg::Ty`（`Option[T]` は型パラメータ 0 番を引数にした型）、
    /// 型構成子を引数にとる型クラスでは `TypeArg::Head`
    pub target: TypeArg,
    /// 対象の最も外側の型構成子（重なりの検査と、制約を解くときの実装の表の鍵）
    pub target_con: TyCon,
    pub type_params: Vec<TypeParamInfo>,
    /// 実装の型パラメータの制約。並びの順が実装の辞書の引数 d̄ の順
    pub class_constraints: Vec<ClassConstraint>,
    /// 実装の中の関数の束縛の番号を、型クラスのメソッドの宣言の順に並べたもの
    pub methods: Vec<BindingId>,
    /// 上位の型クラスの辞書の求め方を、`TraitDef::supers` の順に並べたもの（02-05「Implementation checks」）
    pub supers: Vec<DictExpr>,
    /// 実装の範囲パラメータの種類（`implement[range R: k]`）。範囲パラメータを持たない実装では空
    /// （設計書 01-06「Type classes (first release)」）。
    pub ranges: Vec<crate::types::scope::Kind>,
}

/// エフェクトの定義。ソースの宣言と、標準専用の Fail の宣言を含む。
#[derive(Clone, PartialEq, Debug)]
pub struct EffectDef {
    /// エフェクトの宣言の束縛の番号
    pub binding: BindingId,
    pub name: EffectName,
    /// 診断に示す名前（宣言に書いた名前。`Log`）。`Ty::show` が利用者のエフェクトを示すのに使う
    pub display_name: String,
    /// 操作の束縛の番号（宣言の順）
    pub ops: Vec<BindingId>,
    /// 効果に属するが操作でない組込みの束縛。発行を持つ効果はハンドラで差し引かない
    /// （設計書 07-04「Scope of the formalization with refinements」の HandlerContracts）。
    pub issuers: Vec<BindingId>,
}

/// 辞書の求め方（02-05「Resolving type class constraints」）。
#[derive(Clone, PartialEq, Debug)]
pub enum DictExpr {
    /// 実装 I の辞書 `I[T̄](V̄)`。`type_args` は I の型パラメータに与える引数、
    /// `args` は I の型パラメータの制約ごとの辞書の求め方（`ImplDef::class_constraints` の順）
    Impl {
        impl_decl: NodeId,
        type_args: Vec<TypeArg>,
        args: Vec<DictExpr>,
        /// 実装の範囲パラメータへ渡す範囲の添字（範囲パラメータを持たない実装では空）。
        /// 呼出し元の範囲変数か閉じた範囲である（設計書 02-05「Resolving type class constraints」）。
        ranges: Vec<crate::types::builtin::RangeIndex>,
    },
    /// 操作の節が受け取った辞書。節の所属を外側の定義の制約番号と区別する。
    Clause {
        clause: NodeId,
        constraint: u32,
        supers: Vec<BindingId>,
    },
    /// いま検査している定義が受け取った辞書。`constraint` はその定義の制約の番号、
    /// `supers` はそこから辿る上位の型クラスの並び（辿らなければ空。`d↑Monoid↑Semigroup` の Monoid・Semigroup）
    Param {
        constraint: u32,
        supers: Vec<BindingId>,
    },
}

/// 定数の値（02-05「Constant checking and evaluation」）。定数の評価器が求め、脱糖とコード生成が読む。
/// `Float`・`Float32` を含むので `PartialEq` を導出しない。
#[derive(Clone, Debug)]
pub enum ConstValue {
    Integer(i64),
    Float(f64),
    String(String),
    Character(char),
    Boolean(bool),
    Unit,
    Byte(u8),
    Decimal(Decimal),
    /// 構成子を適用した値（レコード、`Pair`・`Triple` を含む）。`adt` は型の宣言の束縛の番号
    Ctor {
        adt: BindingId,
        tag: u32,
        args: Vec<ConstValue>,
    },
    List(Vec<ConstValue>),
    /// 鍵の順に並べた組。同じ鍵は現れない
    Map(Vec<(ConstValue, ConstValue)>),
    /// 鍵の順に並べた要素。同じ要素は現れない
    Set(Vec<ConstValue>),
    Integer8(i8),
    Integer16(i16),
    Integer32(i32),
    UnsignedInteger16(u16),
    UnsignedInteger32(u32),
    UnsignedInteger64(u64),
    Float32(f32),
}

/// 演算子の型の集まり（01-06「Operator typing」）と、文字列補間の集まり。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TySet(pub &'static [BuiltinTypeId]);

impl TySet {
    /// `+`
    pub const ADD: TySet = TySet(&[
        BuiltinTypeId::INTEGER,
        BuiltinTypeId::FLOAT,
        BuiltinTypeId::STRING,
        BuiltinTypeId::DECIMAL,
        BuiltinTypeId::INTEGER8,
        BuiltinTypeId::INTEGER16,
        BuiltinTypeId::INTEGER32,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        BuiltinTypeId::FLOAT32,
    ]);
    /// 二項の `-`・`*`
    pub const ARITH: TySet = TySet(&[
        BuiltinTypeId::INTEGER,
        BuiltinTypeId::FLOAT,
        BuiltinTypeId::DECIMAL,
        BuiltinTypeId::INTEGER8,
        BuiltinTypeId::INTEGER16,
        BuiltinTypeId::INTEGER32,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        BuiltinTypeId::FLOAT32,
    ]);
    /// 単項の `-`。符号なし整数と Byte は含まない。
    pub const NEG: TySet = TySet(&[
        BuiltinTypeId::INTEGER,
        BuiltinTypeId::FLOAT,
        BuiltinTypeId::DECIMAL,
        BuiltinTypeId::INTEGER8,
        BuiltinTypeId::INTEGER16,
        BuiltinTypeId::INTEGER32,
        BuiltinTypeId::FLOAT32,
    ]);
    /// `div`・`mod`。Byte は含まない。
    pub const INT_DIV: TySet = TySet(&[
        BuiltinTypeId::INTEGER,
        BuiltinTypeId::INTEGER8,
        BuiltinTypeId::INTEGER16,
        BuiltinTypeId::INTEGER32,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        BuiltinTypeId::UNSIGNED_INTEGER64,
    ]);
    /// `/`
    pub const DIV: TySet = TySet(&[
        BuiltinTypeId::FLOAT,
        BuiltinTypeId::DECIMAL,
        BuiltinTypeId::FLOAT32,
    ]);
    /// `<`・`<=`・`>`・`>=` と、標準ライブラリの制約 `ordered`
    pub const ORD: TySet = TySet(&[
        BuiltinTypeId::INTEGER,
        BuiltinTypeId::FLOAT,
        BuiltinTypeId::STRING,
        BuiltinTypeId::CHARACTER,
        BuiltinTypeId::BYTE,
        BuiltinTypeId::DECIMAL,
        BuiltinTypeId::INTEGER8,
        BuiltinTypeId::INTEGER16,
        BuiltinTypeId::INTEGER32,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        BuiltinTypeId::FLOAT32,
    ]);
    /// 文字列補間の `${e}` の e（01-06「Operator typing」）
    pub const INTERP: TySet = TySet(&[
        BuiltinTypeId::STRING,
        BuiltinTypeId::INTEGER,
        BuiltinTypeId::FLOAT,
        BuiltinTypeId::CHARACTER,
        BuiltinTypeId::BOOLEAN,
        BuiltinTypeId::BYTE,
        BuiltinTypeId::DECIMAL,
        BuiltinTypeId::INTEGER8,
        BuiltinTypeId::INTEGER16,
        BuiltinTypeId::INTEGER32,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        BuiltinTypeId::FLOAT32,
    ]);

    /// 整数の書式 d/b/o/x/X。算術と異なり Byte も受理する。
    pub const FORMAT_INT: TySet = TySet(&[
        BuiltinTypeId::INTEGER,
        BuiltinTypeId::INTEGER8,
        BuiltinTypeId::INTEGER16,
        BuiltinTypeId::INTEGER32,
        BuiltinTypeId::BYTE,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        BuiltinTypeId::UNSIGNED_INTEGER64,
    ]);
    /// f の三型。精度の省略でも集合は変わらない。
    pub const FORMAT_FIXED: TySet = Self::DIV;
    /// 種類省略で符号かゼロ埋めを指定した場合の数の集合。
    pub const FORMAT_NUMBER: TySet = TySet(&[
        BuiltinTypeId::INTEGER,
        BuiltinTypeId::INTEGER8,
        BuiltinTypeId::INTEGER16,
        BuiltinTypeId::INTEGER32,
        BuiltinTypeId::BYTE,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        BuiltinTypeId::FLOAT,
        BuiltinTypeId::FLOAT32,
        BuiltinTypeId::DECIMAL,
    ]);

    pub fn contains(self, t: BuiltinTypeId) -> bool {
        self.0.contains(&t)
    }
}

impl Ty {
    /// 篩型を作る唯一の入口。基が篩型なら芯へ平坦化し、述語は内側を先に並べた
    /// 右入れ子の連言にする（Lean の `Ty.refineNorm`）。
    ///
    /// 連言の葉を集める処理と組み直す処理は、長い連なりでも再帰しないよう
    /// `types::refine` の補助の関数が明示の積み重ねで行う。
    pub fn refined(base: Ty, binder: refine::BinderName, pred: refine::Pred) -> Ty {
        // 基が篩型でなく、述語が既に正規形なら、組み直しても同じ木になる。
        if !matches!(base, Ty::Refined(_)) && refine::is_conjunct_normal(&pred) {
            return Ty::Refined(Box::new(RefinedTy {
                base,
                binder,
                pred: refine::SharedPred::new(pred),
            }));
        }
        // 外側から内側へ篩を辿り、述語を内側から並べ直すために逆順で集める。
        let mut refinements = Vec::new();
        let mut cursor = &base;
        while let Ty::Refined(inner) = cursor {
            refinements.push(inner);
            cursor = inner.base();
        }
        let core = cursor.clone();
        let mut leaves = Vec::new();
        for inner in refinements.iter().rev() {
            refine::extend_conjuncts(&mut leaves, inner.pred());
        }
        refine::extend_conjuncts(&mut leaves, &pred);
        if leaves.is_empty() {
            return core;
        }
        Ty::Refined(Box::new(RefinedTy {
            base: core,
            binder,
            pred: refine::SharedPred::new(refine::and_of_conjuncts(leaves)),
        }))
    }

    /// `Ty::refined` と同じ正規形を、共有の述語から作る。基が篩型でなく述語が既に
    /// 正規形なら、述語を写さずに共有する（推論の型を確定するときなど、篩の述語を
    /// そのまま保って基だけを作り直す箇所で使う）。
    pub fn refined_shared(base: Ty, binder: refine::BinderName, pred: refine::SharedPred) -> Ty {
        if !matches!(base, Ty::Refined(_)) && refine::is_conjunct_normal(&pred) {
            return Ty::Refined(Box::new(RefinedTy { base, binder, pred }));
        }
        Ty::refined(base, binder, refine::SharedPred::unwrap_or_clone(pred))
    }

    /// 型と Fail 内部の添字を検査する。資源・基本型・データ型・外部型の添字は Top に限る。
    /// 範囲変数を許すのは、標準署名と、範囲パラメータを宣言した利用者の関数・型の別名・
    /// 型クラスと実装のメソッド・エフェクトの操作が宣言した個数の内側だけである
    /// （設計書 02-05「Representation of types and effects」）。呼び出しの具体化の後に残ってよいのは、
    /// 呼出し元が宣言した範囲パラメータの変数だけである。ハンドラの節の剛な範囲の変数は、
    /// その変数の現れる節の本体の中では束縛されている。
    pub fn indices_valid(&self, range_count: u32) -> bool {
        let mut pending = vec![self];
        while let Some(ty) = pending.pop() {
            match ty {
                Ty::Con(con, args, ix) => {
                    if !ix.vars_in(range_count)
                        || (ix != &builtin::RangeIndex::TOP
                            && !matches!(con, TyCon::Builtin(id)
                                if id.value_kind().is_some_and(|kind|
                                    ix.range().is_none_or(|range| range.fits_kind(kind)))))
                    {
                        return false;
                    }
                    pending.extend(args);
                }
                Ty::Fn(f) => {
                    if !f
                        .effects
                        .names
                        .iter()
                        .all(|atom| atom.indices_valid(range_count))
                    {
                        return false;
                    }
                    pending.extend(&f.params);
                    pending.push(&f.ret);
                    pending.extend(&f.effects.failures);
                }
                Ty::App(_, args) => pending.extend(args),
                // 範囲変数は基の型の添字にだけ現れる。
                Ty::Refined(r) => pending.push(r.base()),
                Ty::Param(_) | Ty::Rigid { .. } => {}
            }
        }
        true
    }

    /// 開いた列で型の範囲変数を具体化する。列の外の番号は None にし、
    /// 篩の基の型も辿る。型／行の代入とは独立である。
    pub fn instantiate_indices(&self, ranges: &[builtin::RangeIndex]) -> Option<Ty> {
        match self {
            Ty::Con(con, args, index) => Some(Ty::Con(
                *con,
                args.iter()
                    .map(|arg| arg.instantiate_indices(ranges))
                    .collect::<Option<Vec<_>>>()?,
                index.instantiate_indices(ranges)?,
            )),
            Ty::App(head, args) => Some(Ty::App(
                *head,
                args.iter()
                    .map(|arg| arg.instantiate_indices(ranges))
                    .collect::<Option<Vec<_>>>()?,
            )),
            Ty::Fn(function) => Some(Ty::Fn(Box::new(FnTy {
                param_names: function.param_names.clone(),
                params: function
                    .params
                    .iter()
                    .map(|param| param.instantiate_indices(ranges))
                    .collect::<Option<Vec<_>>>()?,
                ret: function.ret.instantiate_indices(ranges)?,
                effects: function.effects.instantiate_indices(ranges)?,
            }))),
            Ty::Refined(refined) => Some(Ty::refined_shared(
                refined.base.instantiate_indices(ranges)?,
                refined.binder.clone(),
                refine::SharedPred::clone(&refined.pred),
            )),
            Ty::Param(_) | Ty::Rigid { .. } => Some(self.clone()),
        }
    }

    /// 標準署名の閉じた範囲で型の範囲変数を具体化する。
    pub fn instantiate_ranges(&self, ranges: &[scope::expr::RangeExpr]) -> Ty {
        match self {
            Ty::Con(con, args, ix) => Ty::Con(
                *con,
                args.iter().map(|t| t.instantiate_ranges(ranges)).collect(),
                ix.instantiate(ranges),
            ),
            Ty::App(i, args) => Ty::App(
                *i,
                args.iter().map(|t| t.instantiate_ranges(ranges)).collect(),
            ),
            Ty::Fn(f) => {
                let effects = f.effects.instantiate_ranges(ranges);
                Ty::Fn(Box::new(FnTy {
                    param_names: f.param_names.clone(),
                    params: f
                        .params
                        .iter()
                        .map(|t| t.instantiate_ranges(ranges))
                        .collect(),
                    ret: f.ret.instantiate_ranges(ranges),
                    effects,
                }))
            }
            // 基を具体化し、束縛名と述語はそのまま保って包み直す。述語の範囲は閉じている。
            Ty::Refined(r) => Ty::refined_shared(
                r.base().instantiate_ranges(ranges),
                r.binder().clone(),
                crate::types::refine::SharedPred::clone(r.pred_shared()),
            ),
            Ty::Param(_) | Ty::Rigid { .. } => self.clone(),
        }
    }

    /// 型パラメータを `tys` で、エフェクト変数を `effs` で置き換える（`Ty::App(i, args)` の i が
    /// `TypeArg::Head(TyHead::Con(c))` に置き換わるときは `Ty::Con(c, args, RangeIndex::TOP)` にする）。
    /// `tys`・`effs` にない番号はそのまま残す。`Ty::Rigid` は置き換えない。
    ///
    /// 置換する型を関数型の引数や篩の内側へ置くときも、値の束縛の番号を移さない。
    /// このため、置換する型が外の値の束縛を参照しないときだけ番号が正しい。
    /// 型引数の捕獲を断る規則がこの前提を保つ。
    pub fn subst(&self, tys: &[TypeArg], effs: &[EffectSet]) -> Ty {
        let arg = |i: u32| usize::try_from(i).ok().and_then(|i| tys.get(i));
        match self {
            Ty::Con(con, args, ix) => Ty::Con(
                *con,
                args.iter().map(|t| t.subst(tys, effs)).collect(),
                ix.clone(),
            ),
            Ty::Fn(f) => Ty::Fn(Box::new(FnTy {
                param_names: f.param_names.clone(),
                params: f.params.iter().map(|t| t.subst(tys, effs)).collect(),
                ret: f.ret.subst(tys, effs),
                effects: f.effects.subst_types(tys, effs),
            })),
            // 同時置換なので、置換先に含まれるパラメータを再び置き換えない（設計書 01-12「Typing rules」）。
            Ty::Param(i) => match arg(*i) {
                Some(TypeArg::Ty(t)) => t.clone(),
                Some(TypeArg::Head(_)) | None => self.clone(),
            },
            Ty::App(i, args) => {
                let args = args.iter().map(|t| t.subst(tys, effs)).collect();
                match arg(*i) {
                    Some(TypeArg::Head(TyHead::Con(con))) => {
                        Ty::Con(*con, args, crate::types::builtin::RangeIndex::TOP)
                    }
                    Some(TypeArg::Head(TyHead::Param(j))) => Ty::App(*j, args),
                    Some(TypeArg::Ty(_)) | None => Ty::App(*i, args),
                }
            }
            // 基を置換し、束縛名と述語はそのまま保って包み直す。述語に型パラメータは現れない。
            Ty::Refined(r) => Ty::refined_shared(
                r.base().subst(tys, effs),
                r.binder().clone(),
                crate::types::refine::SharedPred::clone(r.pred_shared()),
            ),
            Ty::Rigid { .. } => self.clone(),
        }
    }

    /// 子を正規化して作り直す（Lean の `Ty.norm`）。
    ///
    /// 篩型は `Ty::refined` を通して作り直す。`Ty::refined` が返す型は既に正規形
    /// （篩の平坦化と `True` の除去が済んでいる）なので、この関数は冪等である。
    ///
    /// Lean の `Ty.norm` は `.dependentFn` を `Ty.foldFn` で畳むが、処理系は依存の
    /// 有無を表す構成子を分けない（どちらも `FnTy` で、依存は引数を指す番号で表す）。
    /// 畳む対象の表現が無いので、ここでは子を正規化するだけでよい。
    /// 効果の Fail の型は正規化した後に整列し、重複を除く（Lean の `Eff.norm`）。
    pub fn norm(&self) -> Ty {
        match self {
            Ty::Con(con, args, ix) => Ty::Con(
                *con,
                args.iter().map(|arg| arg.norm()).collect(),
                ix.clone(),
            ),
            Ty::App(index, args) => Ty::App(*index, args.iter().map(|arg| arg.norm()).collect()),
            Ty::Fn(f) => Ty::Fn(Box::new(FnTy {
                param_names: f.param_names.clone(),
                params: f.params.iter().map(|param| param.norm()).collect(),
                ret: f.ret.norm(),
                effects: norm_effects(&f.effects),
            })),
            // 基を正規化し、束縛名と述語はそのまま保って包み直す。述語の正規形は
            // `Ty::refined` だけが決めるので、ここでは述語をほどかない。
            Ty::Refined(r) => Ty::refined_shared(
                r.base().norm(),
                r.binder().clone(),
                refine::SharedPred::clone(r.pred_shared()),
            ),
            Ty::Param(_) | Ty::Rigid { .. } => self.clone(),
        }
    }

    /// 一番外側の篩をすべて除いた基の型（Lean の `fieldBase`）。篩型でなければ自分自身。
    ///
    /// `Ty::refined` は篩を一つに平坦化するので、正規形では一度外せば芯になる。
    /// Lean の `fieldBase` と同じく、念のため篩が続く限り外す。
    pub fn base(&self) -> &Ty {
        let mut cursor = self;
        while let Ty::Refined(r) = cursor {
            cursor = r.base();
        }
        cursor
    }

    /// 値の変数の番号を、`cutoff` 以上のものだけ `k` 増やす
    /// （Lean の `Ty.shiftV`・`Tel.shiftV`）。
    ///
    /// `FnTy` の中の番号は `Tel` の数え方である。引数 i の型は切れ目 `cutoff + i`、
    /// 結果型と効果は `cutoff + n`（n は引数の数）で移す。引数 i の型の番号
    /// `0..i` はこの関数型自身の引数を指すので、切れ目より小さく、移されない。
    /// 篩型の述語は切れ目 `cutoff + 1` で移す（Lean の `Ty.shiftV` の `.refined`）。
    /// Lean の `.fn` はすべての引数を同じ切れ目で移すが、処理系の依存の無い `FnTy` は
    /// `Ty.toTel` で `Tel` に写した形に当たるので、その数え方は写さない。
    ///
    /// 番号が `u32` に収まらないときは `None` を返す。呼び出し側は処理系の不具合として
    /// 扱う（AGENTS.md「実装の規約」の「失敗を panic で表さない」）。
    pub fn shift_values(&self, k: u32, cutoff: u32) -> Option<Ty> {
        match self {
            Ty::Con(con, args, ix) => {
                Some(Ty::Con(*con, shift_value_tys(args, k, cutoff)?, ix.clone()))
            }
            Ty::App(index, args) => Some(Ty::App(*index, shift_value_tys(args, k, cutoff)?)),
            Ty::Fn(f) => {
                let mut params = Vec::with_capacity(f.params.len());
                for (index, param) in f.params.iter().enumerate() {
                    let offset = u32::try_from(index).ok()?;
                    let param_cutoff = cutoff.checked_add(offset)?;
                    params.push(param.shift_values(k, param_cutoff)?);
                }
                let count = u32::try_from(f.params.len()).ok()?;
                let done_cutoff = cutoff.checked_add(count)?;
                Some(Ty::Fn(Box::new(FnTy {
                    param_names: f.param_names.clone(),
                    params,
                    ret: f.ret.shift_values(k, done_cutoff)?,
                    effects: shift_value_effects(&f.effects, k, done_cutoff)?,
                })))
            }
            Ty::Refined(r) => {
                let base = r.base().shift_values(k, cutoff)?;
                let pred_cutoff = cutoff.checked_add(1)?;
                let pred = r.pred().shift(k, pred_cutoff)?;
                // 基と述語を別々の切れ目で移した後も、一つの篩として作り直す。
                Some(Ty::refined(base, r.binder().clone(), pred))
            }
            Ty::Param(_) | Ty::Rigid { .. } => Some(self.clone()),
        }
    }

    /// 値の変数を `env` の像へ置き換え、正規化する
    /// （Lean の `Ty.bind`。`SubstEnv.valuesOnly` で使う）。
    ///
    /// `FnTy` の中の番号は `Tel` の数え方である。引数 i の型は i 個の束縛の下にあるので、
    /// 環境を i 回持ち上げてから置き換える。結果型と効果は n 個（n は引数の数）の下なので
    /// n 回持ち上げる（Lean の `Tel.rawBind` の `.param` が `θ.up` を使う形）。
    /// 篩の述語は束縛を一つ越えるので、環境を一つ持ち上げる（Lean の
    /// `Ty.rawBind` の `.refined` が `upValues` を使う形）。
    pub fn bind_values(&self, env: &refine::ValueEnv) -> Ty {
        // Lean の `Ty.bind` は `rawBind` の後に `norm` を掛ける。
        self.bind_values_raw(env).norm()
    }

    /// 正規化を掛けずに像へ置き換える。公開の `bind_values` が最後に一度だけ正規化する。
    fn bind_values_raw(&self, env: &refine::ValueEnv) -> Ty {
        match self {
            Ty::Con(con, args, ix) => Ty::Con(
                *con,
                args.iter().map(|arg| arg.bind_values_raw(env)).collect(),
                ix.clone(),
            ),
            Ty::App(index, args) => Ty::App(
                *index,
                args.iter().map(|arg| arg.bind_values_raw(env)).collect(),
            ),
            Ty::Fn(f) => {
                // 引数を一つ越えるごとに環境を持ち上げ、その引数の型を置き換える。
                let mut current = env.clone();
                let mut params = Vec::with_capacity(f.params.len());
                for param in &f.params {
                    params.push(param.bind_values_raw(&current));
                    current = current.lifted();
                }
                Ty::Fn(Box::new(FnTy {
                    param_names: f.param_names.clone(),
                    params,
                    ret: f.ret.bind_values_raw(&current),
                    effects: bind_value_effects(&f.effects, &current),
                }))
            }
            Ty::Refined(r) => Ty::refined(
                r.base().bind_values_raw(env),
                r.binder().clone(),
                r.pred().bind(&env.lifted()),
            ),
            Ty::Param(_) | Ty::Rigid { .. } => self.clone(),
        }
    }

    /// 型のどこかに篩型か依存する `FnTy` が一つでもあるか。
    ///
    /// 篩型そのものと、引数を参照する関数型を先に見る。依存しない関数型でも、
    /// その引数・結果・効果の型の中に篩型や依存する関数型が入り得るので、子も辿る。
    pub fn has_refinement(&self) -> bool {
        match self {
            Ty::Refined(_) => true,
            Ty::Fn(f) => {
                f.is_dependent()
                    || f.params.iter().any(|param| param.has_refinement())
                    || f.ret.has_refinement()
                    || f.effects
                        .failures
                        .iter()
                        .any(|failure| failure.has_refinement())
            }
            Ty::Con(_, args, _) | Ty::App(_, args) => args.iter().any(|arg| arg.has_refinement()),
            Ty::Param(_) | Ty::Rigid { .. } => false,
        }
    }

    /// 表層の具体化後にだけ課す単一 Fail の検査。内部の上限には用いない。
    pub fn single_failure(&self) -> bool {
        let mut pending = vec![self];
        while let Some(t) = pending.pop() {
            match t {
                Ty::Fn(f) => {
                    if f.effects.failures.len() > 1 {
                        return false;
                    }
                    pending.extend(&f.params);
                    pending.push(&f.ret);
                    pending.extend(&f.effects.failures);
                }
                Ty::Con(_, ts, _) | Ty::App(_, ts) => pending.extend(ts),
                // 篩は Fail を持たない。
                Ty::Refined(r) => pending.push(r.base()),
                Ty::Param(_) | Ty::Rigid { .. } => {}
            }
        }
        true
    }
    /// Fail と同じ位置に残る行は宣言由来の NoFail を持たなければならない。
    pub fn failure_rows_valid(&self, no_fail: &[EffVar]) -> bool {
        let mut pending = vec![self];
        while let Some(t) = pending.pop() {
            match t {
                Ty::Fn(f) => {
                    if !f.effects.failures.is_empty()
                        && f.effects.vars.iter().any(|v| !no_fail.contains(v))
                    {
                        return false;
                    }
                    pending.extend(&f.params);
                    pending.push(&f.ret);
                    pending.extend(&f.effects.failures);
                }
                Ty::Con(_, ts, _) | Ty::App(_, ts) => pending.extend(ts),
                // 篩は行を持たない。
                Ty::Refined(r) => pending.push(r.base()),
                Ty::Param(_) | Ty::Rigid { .. } => {}
            }
        }
        true
    }
    /// 型を診断に示す形にする（`List[Integer]`、`function(value: Integer) -> Integer uses Console.Write`）。
    pub fn show(&self, names: &TyNames<'_>) -> String {
        let mut out = String::new();
        show_ty(
            self,
            names,
            &std::collections::BTreeMap::new(),
            &[],
            &mut out,
        );
        out
    }
    /// 一つの診断で決めた型構成子の表示名を、入れ子と Fail の型にも適用する。
    pub(crate) fn show_qualified(
        &self,
        names: &TyNames<'_>,
        qualified: &std::collections::BTreeMap<TyCon, String>,
    ) -> String {
        self.show_qualified_with_bounds(names, qualified, &[])
    }

    /// 外側の値の束縛の名前を渡して型を描く（`show_ty` の `bounds` と同じ並びで、
    /// 先頭が `Bound(1)` の名前）。関数の失敗の型が固定の引数を読むことを示すのに使う。
    pub(crate) fn show_qualified_with_bounds(
        &self,
        names: &TyNames<'_>,
        qualified: &std::collections::BTreeMap<TyCon, String>,
        bounds: &[&str],
    ) -> String {
        let mut out = String::new();
        show_ty(self, names, qualified, bounds, &mut out);
        out
    }
}

/// 篩の述語を、型の表示と同じ書式で描く（篩の判定の拒否の注記が使う）。自己を
/// `binder` の名前で示す。外側の値の番号・引数のスロット・名前を引けない局所を含む
/// 述語は描けないので `None` を返す（型の表示が基の型だけを示すのと同じ判定）。
pub(crate) fn show_refinement_pred(
    pred: &refine::Pred,
    binder: &str,
    names: &TyNames<'_>,
) -> Option<String> {
    show_refinement_pred_in(pred, binder, names, &[])
}

/// `show_refinement_pred` と同じく描き、外側の値の番号 `Bound(k)`（`k ≧ 1`）を
/// `bounds[k - 1]` の名前で示す（`show_ty` の `bounds` と同じ並び）。関数型の中の葉の
/// 述語が前の引数を読むとき、その引数の名前で示すために使う。
pub(crate) fn show_refinement_pred_in(
    pred: &refine::Pred,
    binder: &str,
    names: &TyNames<'_>,
    bounds: &[&str],
) -> Option<String> {
    if !refinement_is_displayable(pred, names, bounds) {
        return None;
    }
    let mut out = String::new();
    show_pred(pred, binder, names, bounds, &mut out);
    Some(out)
}

/// 閉じた項（反例の値）を、型の表示と同じ書式で描く。
pub(crate) fn show_refinement_term(term: &refine::Term, names: &TyNames<'_>) -> String {
    let mut out = String::new();
    show_term(term, "_", names, &[], &mut out);
    out
}

/// 本体の局所の表示名。名前解決の表に無ければ `None`。
pub(crate) fn show_local_name<'a>(id: BindingId, names: &'a TyNames<'_>) -> Option<&'a str> {
    local_display_name(id, names)
}

/// 型の並びの値の番号を移す。`None` は番号が `u32` に収まらないことだけを表す。
fn shift_value_tys(tys: &[Ty], k: u32, cutoff: u32) -> Option<Vec<Ty>> {
    let mut shifted = Vec::with_capacity(tys.len());
    for ty in tys {
        shifted.push(ty.shift_values(k, cutoff)?);
    }
    Some(shifted)
}

/// 効果の Fail の型の値の番号を移す。原子と行の変数は値の変数ではないので変えない。
fn shift_value_effects(effects: &EffectSet, k: u32, cutoff: u32) -> Option<EffectSet> {
    let mut out = EffectSet {
        failures: Vec::with_capacity(effects.failures.len()),
        names: effects.names.clone(),
        vars: effects.vars.clone(),
    };
    for failure in &effects.failures {
        out.insert_failure(failure.shift_values(k, cutoff)?);
    }
    Some(out)
}

/// 効果の Fail の型を正規化し、型の固定順序で整列して重複を除く（Lean の `Eff.norm`）。
fn norm_effects(effects: &EffectSet) -> EffectSet {
    let mut out = EffectSet {
        failures: Vec::with_capacity(effects.failures.len()),
        names: effects.names.clone(),
        vars: effects.vars.clone(),
    };
    for failure in &effects.failures {
        out.insert_failure(failure.norm());
    }
    out
}

/// 効果の Fail の型の値の変数を像へ置き換える。原子と行の変数はそのまま保つ。
fn bind_value_effects(effects: &EffectSet, env: &refine::ValueEnv) -> EffectSet {
    let mut out = EffectSet {
        failures: Vec::with_capacity(effects.failures.len()),
        names: effects.names.clone(),
        vars: effects.vars.clone(),
    };
    for failure in &effects.failures {
        out.insert_failure(failure.bind_values_raw(env));
    }
    out
}

/// 型が `own` 個の値の束縛のどれかを参照するか。
///
/// `opened` は、数える対象の束縛の位置から現在の位置までに越えた値の束縛の数である。
/// 篩の束縛は一つ、入れ子の関数型の引数 j の型では j 個だけ増える。番号は
/// `opened` 以上 `opened + own` 未満なら対象の束縛を指す。
fn ty_references_own_values(ty: &Ty, own: u64, opened: u64) -> bool {
    match ty {
        Ty::Con(_, args, _) | Ty::App(_, args) => args
            .iter()
            .any(|arg| ty_references_own_values(arg, own, opened)),
        Ty::Fn(f) => {
            let count = match u32::try_from(f.params.len()) {
                Ok(count) => u64::from(count),
                Err(_) => return true,
            };
            for (index, param) in f.params.iter().enumerate() {
                let Ok(index) = u32::try_from(index) else {
                    return true;
                };
                let opened = match opened.checked_add(u64::from(index)) {
                    Some(opened) => opened,
                    None => return true,
                };
                if ty_references_own_values(param, own, opened) {
                    return true;
                }
            }
            let done = match opened.checked_add(count) {
                Some(done) => done,
                None => return true,
            };
            ty_references_own_values(&f.ret, own, done)
                || f.effects
                    .failures
                    .iter()
                    .any(|failure| ty_references_own_values(failure, own, done))
        }
        Ty::Refined(r) => {
            if ty_references_own_values(r.base(), own, opened) {
                return true;
            }
            let opened = match opened.checked_add(1) {
                Some(opened) => opened,
                None => return true,
            };
            pred_references_own_values(r.pred(), own, opened)
        }
        Ty::Param(_) | Ty::Rigid { .. } => false,
    }
}

/// 述語が対象の値の束縛を参照するか。`And`・`Or` の連なりは明示の積み重ねで下りる。
fn pred_references_own_values(pred: &refine::Pred, own: u64, opened: u64) -> bool {
    let mut pending = vec![pred];
    while let Some(pred) = pending.pop() {
        match pred {
            refine::Pred::True | refine::Pred::False => {}
            refine::Pred::Eq(left, right)
            | refine::Pred::ObsEq(_, left, right)
            | refine::Pred::Le(left, right)
            | refine::Pred::Lt(left, right) => {
                if term_references_own_values(left, own, opened)
                    || term_references_own_values(right, own, opened)
                {
                    return true;
                }
            }
            refine::Pred::Compare { left, right, .. } => {
                if term_references_own_values(left, own, opened)
                    || term_references_own_values(right, own, opened)
                {
                    return true;
                }
            }
            refine::Pred::FloatClass { value, .. }
            | refine::Pred::DecimalRepresented(value)
            | refine::Pred::CharactersIn { text: value, .. }
            | refine::Pred::Member { value, .. }
            | refine::Pred::ConstructorIs { value, .. } => {
                if term_references_own_values(value, own, opened) {
                    return true;
                }
            }
            refine::Pred::And(left, right) | refine::Pred::Or(left, right) => {
                pending.push(left);
                pending.push(right);
            }
            refine::Pred::Not(argument) => pending.push(argument),
        }
    }
    false
}

/// 項が対象の値の束縛を参照するか。
fn term_references_own_values(term: &refine::Term, own: u64, opened: u64) -> bool {
    match term {
        refine::Term::Var(refine::TermVar::Bound(index)) => {
            match u64::from(*index).checked_sub(opened) {
                Some(offset) => offset < own,
                None => false,
            }
        }
        refine::Term::Var(_) => false,
        refine::Term::Integer(_)
        | refine::Term::Character(_)
        | refine::Term::Float64(_)
        | refine::Term::Float32(_)
        | refine::Term::Decimal { .. }
        | refine::Term::Boolean(_)
        | refine::Term::Unit
        | refine::Term::String(_)
        | refine::Term::BytesValue(_)
        | refine::Term::TargetValue(_) => false,
        refine::Term::ListValue(elements) => elements.iter().any(|slot| {
            slot.as_ref()
                .is_some_and(|term| term_references_own_values(term, own, opened))
        }),
        refine::Term::MapValue { keys, values } => {
            keys.iter().any(|slot| {
                slot.as_ref()
                    .is_some_and(|term| term_references_own_values(term, own, opened))
            }) || values.iter().any(|slot| {
                slot.as_ref()
                    .is_some_and(|term| term_references_own_values(term, own, opened))
            })
        }
        refine::Term::SetValue(elements)
        | refine::Term::App {
            arguments: elements,
            ..
        } => elements.iter().any(|slot| {
            slot.as_ref()
                .is_some_and(|term| term_references_own_values(term, own, opened))
        }),
        refine::Term::DataValue { fields, .. } => fields.iter().any(|slot| {
            slot.as_ref()
                .is_some_and(|term| term_references_own_values(term, own, opened))
        }),
        refine::Term::Field(_, receiver)
        | refine::Term::Measure(_, receiver)
        | refine::Term::Neg(receiver)
        | refine::Term::Scale(_, receiver) => term_references_own_values(receiver, own, opened),
        refine::Term::Add(left, right) => {
            term_references_own_values(left, own, opened)
                || term_references_own_values(right, own, opened)
        }
    }
}

impl EffectSet {
    /// 原子と Fail の型の範囲変数を検査する。行の変数は別の名前空間である。
    pub fn indices_valid(&self, count: u32) -> bool {
        self.names.iter().all(|atom| atom.indices_valid(count))
            && self.failures.iter().all(|ty| ty.indices_valid(count))
    }

    /// 標準署名の閉じた範囲で型と原子の範囲変数を具体化する。
    pub fn instantiate_ranges(&self, ranges: &[scope::expr::RangeExpr]) -> Self {
        let mut out = Self {
            failures: vec![],
            names: vec![],
            vars: self.vars.clone(),
        };
        for atom in &self.names {
            out.insert_name(atom.instantiate_ranges(ranges));
        }
        for ty in &self.failures {
            out.insert_failure(ty.instantiate_ranges(ranges));
        }
        out
    }

    /// エフェクト変数を集合で置き換える（01-12「Syntax」の `ε[E/ρ]`）。`effs` にない変数はそのまま残す。
    pub fn subst(&self, effs: &[EffectSet]) -> EffectSet {
        self.subst_types(&[], effs)
    }
    /// Fail 内の型と行を同時に置換する。
    pub fn subst_types(&self, tys: &[TypeArg], effs: &[EffectSet]) -> EffectSet {
        let mut out = EffectSet {
            failures: vec![],
            names: self.names.clone(),
            vars: Vec::new(),
        };
        for ty in &self.failures {
            out.insert_failure(ty.subst(tys, effs));
        }
        for v in &self.vars {
            match usize::try_from(v.0).ok().and_then(|i| effs.get(i)) {
                Some(set) => out = out.union(set),
                None => out.insert_var(*v),
            }
        }
        out
    }
}

/// 型を表示するための名前の表。
#[derive(Clone, Copy, Debug)]
pub struct TyNames<'a> {
    /// 外部の型の名前を引く束縛の表
    pub bindings: &'a BindingMap<crate::resolve::Binding>,
    pub adts: &'a AdtTable,
    /// エフェクトの名前の表示に使う（利用者のエフェクトの名前）
    pub effects: &'a BindingMap<EffectDef>,
    /// 表示している文脈の型パラメータの名前（番号の順）
    pub type_params: &'a [String],
    /// 表示している文脈のエフェクト変数の名前（番号の順）
    pub effect_params: &'a [String],
    /// 表示している文脈の範囲パラメータの名前（番号の順）。範囲変数を
    /// 宣言の名前で表示するために使う（設計書 02-05「Diagnostic codes for refinement checking」）。
    pub range_params: &'a [String],
    /// 表示している本体のハンドラの節が束縛した範囲パラメータの名前。節の剛な範囲の
    /// 変数を、節の操作が宣言した名前で表示するために使う。
    pub clause_ranges: &'a [ClauseRangeNames],
}

/// ハンドラの節が束縛した範囲パラメータの表示名（設計書 01-06「Typing effect
/// declarations and handlers (first release)」）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClauseRangeNames {
    /// 節のノード
    pub clause: NodeId,
    /// 節の操作の名前（`Log.read` など）
    pub operation: String,
    /// 操作が宣言した範囲パラメータの名前（宣言の順）
    pub params: Vec<String>,
}

/// 範囲変数の宣言名と、同名の変数を区別するための操作名。機械向けの診断では別々に使い、
/// 人向けの文だけで一つの表示にする（設計書 02-10「Displaying types」「JSON format」）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeVariableName {
    /// 宣言の名前。引けなければ内部の番号を出さずに `_` で示す。
    pub name: String,
    /// 節が束縛した変数に同名の変数がある場合、その節の操作名。
    pub operation: Option<String>,
}

impl std::fmt::Display for RangeVariableName {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.operation {
            Some(operation) => {
                formatter.write_str(&text::clause_range_variable(&self.name, operation))
            }
            None => formatter.write_str(&self.name),
        }
    }
}

impl AdtTable {
    pub fn get(&self, adt: BindingId) -> Option<&AdtDef> {
        self.adts.get(adt)
    }
    /// 構成子の引数の型を、型引数 `args` で置き換えて返す。
    pub fn field_types(&self, adt: BindingId, tag: u32, args: &[Ty]) -> Option<Vec<Ty>> {
        let def = self.get(adt)?;
        if def.type_params.len() != args.len() {
            return None;
        }
        let ctor = def.ctors.iter().find(|c| c.tag == tag)?;
        let tys: Vec<_> = args.iter().cloned().map(TypeArg::Ty).collect();
        Some(ctor.fields.iter().map(|t| t.subst(&tys, &[])).collect())
    }
}

// 型の各段で文字列を作らず、深い型でも一つの出力に書き足す（設計書 02-05「Output」）。
//
// `bounds` は、この型が現れる位置の外側の値の束縛の名前である。先頭が `Bound(0)`
// の名前で、順に外側へ続く。関数型の引数の型を描くときは前の引数の名前を、
// 結果型を描くときは全ての引数の名前を渡す。これで関数型の中の値の番号を引数の
// 名前に写して表示できる（設計書 02-05「Diagnostic codes for refinement checking」）。
fn show_ty(
    ty: &Ty,
    names: &TyNames<'_>,
    qualified: &std::collections::BTreeMap<TyCon, String>,
    bounds: &[&str],
    out: &mut String,
) {
    match ty {
        Ty::Con(con, args, ix) => {
            if let Some(name) = qualified.get(con) {
                out.push_str(name);
            } else {
                match con {
                    TyCon::Builtin(id) => {
                        if let Some(d) = id.def()
                            && let Some(name) = id.display_name()
                        {
                            if let Some(module) = d.module.last()
                                && *module != d.name
                            {
                                out.push_str(module);
                                out.push('.');
                            }
                            out.push_str(name);
                        } else {
                            out.push('_');
                        }
                    }
                    TyCon::External(id) => {
                        out.push_str(names.bindings.get(*id).map_or("_", |b| b.name.as_str()))
                    }
                    TyCon::Adt(id) => {
                        out.push_str(names.adts.get(*id).map_or("_", |d| d.name.as_str()))
                    }
                }
            }
            show_args(args, names, qualified, bounds, out);
            out.push_str(&ix.suffix_in(names.range_params, names.clause_ranges));
        }
        Ty::Param(i) => out.push_str(param_name(*i, names.type_params)),
        Ty::App(i, args) => {
            out.push_str(param_name(*i, names.type_params));
            show_args(args, names, qualified, bounds, out);
        }
        Ty::Rigid { index, .. } => out.push_str(param_name(*index, names.type_params)),
        Ty::Refined(r) => {
            // 診断に内部の番号（宣言の値の番号・局所・引数のスロット）を出さない。
            // 利用者が読める形にできない篩の層は、基の型だけを示す
            // （例は関数の結果型の全体に付く篩）。
            if refinement_is_displayable(r.pred(), names, bounds) {
                out.push_str(text::REFINEMENT_OPEN);
                out.push_str(r.binder().0.as_str());
                out.push_str(text::REFINEMENT_BINDER_SEPARATOR);
                show_ty(r.base(), names, qualified, bounds, out);
                out.push_str(text::REFINEMENT_WHERE);
                show_pred(r.pred(), r.binder().0.as_str(), names, bounds, out);
            } else {
                show_ty(r.base(), names, qualified, bounds, out);
            }
        }
        Ty::Fn(f) => {
            out.push_str("function(");
            for (i, ty) in f.params.iter().enumerate() {
                if i != 0 {
                    out.push_str(", ");
                }
                let name = f.param_names.get(i).map_or("_", String::as_str);
                out.push_str(name);
                out.push_str(": ");
                // 引数 `i` の型は `i` 個の値の束縛の下にある（`Bound(0)` が直前の
                // 引数）。前の引数の名前を近い順に渡す。
                let mut param_bounds = Vec::with_capacity(i.saturating_add(bounds.len()));
                for earlier in (0..i).rev() {
                    param_bounds.push(f.param_names.get(earlier).map_or("_", String::as_str));
                }
                param_bounds.extend_from_slice(bounds);
                show_ty(ty, names, qualified, &param_bounds, out);
            }
            out.push_str(") -> ");
            let mut ret_bounds = Vec::with_capacity(f.params.len().saturating_add(bounds.len()));
            for earlier in (0..f.params.len()).rev() {
                ret_bounds.push(f.param_names.get(earlier).map_or("_", String::as_str));
            }
            ret_bounds.extend_from_slice(bounds);
            show_ty(&f.ret, names, qualified, &ret_bounds, out);
            if !f.effects.is_empty() {
                out.push_str(" uses ");
                let mut effects = Vec::new();
                let io_all = builtin::BUILTIN_EFFECTS
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| d.in_io_all)
                    .all(|(i, _)| {
                        u16::try_from(i).ok().is_some_and(|i| {
                            f.effects.names.contains(&EffectName::Builtin(
                                BuiltinEffectId(i),
                                builtin::RangeIndex::TOP,
                            ))
                        })
                    });
                if io_all {
                    effects.push("IO.All".into());
                }
                for name in &f.effects.names {
                    if io_all
                        && matches!(name, EffectName::Builtin(id, ix) if ix == &builtin::RangeIndex::TOP && id.def().is_some_and(|d| d.in_io_all))
                    {
                        continue;
                    }
                    let text = match name {
                        EffectName::Builtin(id, _) => {
                            builtin::effect_name(*id).unwrap_or_else(|| "_".into())
                        }
                        EffectName::User(id, _) => names
                            .effects
                            .get(*id)
                            .map_or_else(|| "_".into(), |d| d.display_name.clone()),
                    };
                    effects.push(format!(
                        "{text}{}",
                        name.index()
                            .suffix_in(names.range_params, names.clause_ranges)
                    ));
                }
                for ty in &f.effects.failures {
                    effects.push(format!(
                        "Failure.Fail[{}]",
                        ty.show_qualified(names, qualified)
                    ));
                }
                for v in &f.effects.vars {
                    let row = param_name(v.0, names.effect_params);
                    effects.push(if f.effects.failures.is_empty() {
                        row.into()
                    } else {
                        format!("{row} ({row} {})", text::EXCLUDES_FAILURE)
                    });
                }
                out.push_str(&effects.join(", "));
            }
        }
    }
}

fn param_name(index: u32, names: &[String]) -> &str {
    usize::try_from(index)
        .ok()
        .and_then(|i| names.get(i))
        .map_or("_", String::as_str)
}

fn show_args(
    args: &[Ty],
    names: &TyNames<'_>,
    qualified: &std::collections::BTreeMap<TyCon, String>,
    bounds: &[&str],
    out: &mut String,
) {
    if !args.is_empty() {
        out.push('[');
        for (i, arg) in args.iter().enumerate() {
            if i != 0 {
                out.push_str(", ");
            }
            show_ty(arg, names, qualified, bounds, out);
        }
        out.push(']');
    }
}

/// 篩型の述語を、利用者が書く形で短く描く。束縛名は `Bound(0)` にだけ当てる。
/// 描けない番号（関数型の引数より外の値の番号・引数のスロット・名前を引けない局所）
/// を含む層は、呼び出し側が表示しない（`refinement_is_displayable`）。
///
/// `and`・`or` は中置、`not` は前置で、利用者が書く優先順位で読めるように括弧を置く
/// （設計書 01-02「Operator precedence and associativity」）。`and` と `or` を混ぜる位置には括弧を付け、
/// 同じ演算子の入れ子は括弧なしで並べ、`not` の被演算子は常に括弧で囲む。連なりは長さで積み重なる
/// ので、再帰で描かずに積み重ねを使う。
fn show_pred(
    pred: &refine::Pred,
    binder: &str,
    names: &TyNames<'_>,
    bounds: &[&str],
    out: &mut String,
) {
    use refine::Pred;
    enum Step<'a> {
        /// 述語と、括弧で囲むか
        Pred(&'a Pred, bool),
        Text(&'static str),
    }
    let mut steps = vec![Step::Pred(pred, false)];
    while let Some(step) = steps.pop() {
        match step {
            Step::Text(fragment) => out.push_str(fragment),
            Step::Pred(pred, wrap) => {
                if wrap {
                    out.push('(');
                    steps.push(Step::Text(")"));
                }
                if let Pred::And(left, right) | Pred::Or(left, right) = pred {
                    let and = matches!(pred, Pred::And(..));
                    steps.push(Step::Pred(right, logic_operand_needs_parens(right, and)));
                    steps.push(Step::Text(if and { text::AND } else { text::OR }));
                    steps.push(Step::Pred(left, logic_operand_needs_parens(left, and)));
                } else if let Pred::Not(inner) = pred
                    && let Pred::Eq(left, right) = inner.as_ref()
                {
                    // 篩の下ろしは `a <> b` を否定した等号にする（`typeck::refine_lower`）。
                    // 意味は同じなので、利用者が書いた `<>` の形へ戻して示す。
                    show_term(left, binder, names, bounds, out);
                    out.push_str(text::NOT_EQUAL);
                    show_term(right, binder, names, bounds, out);
                } else if let Pred::Not(inner) = pred {
                    out.push_str(text::NOT);
                    steps.push(Step::Pred(inner, true));
                } else {
                    show_pred_leaf(pred, binder, names, bounds, out);
                }
            }
        }
    }
}

/// `and`・`or` の被演算子を括弧で囲むか。`and` は `or` より強く結ぶが、混ぜた形は読み違え
/// やすいので常に囲む。同じ演算子の入れ子は意味が変わらず、連言は右入れ子の正規形に
/// そろえてある（`Ty::refined`）ので、囲まずに並べる。
fn logic_operand_needs_parens(operand: &refine::Pred, parent_is_and: bool) -> bool {
    if parent_is_and {
        matches!(operand, refine::Pred::Or(..))
    } else {
        matches!(operand, refine::Pred::And(..))
    }
}

/// 連なりを持たない述語を描く。`And`・`Or`・`Not` は呼び出し側の積み重ねが扱う。
fn show_pred_leaf(
    pred: &refine::Pred,
    binder: &str,
    names: &TyNames<'_>,
    bounds: &[&str],
    out: &mut String,
) {
    use refine::Pred;
    match pred {
        Pred::True => out.push_str(text::TRUE),
        Pred::False => out.push_str(text::FALSE),
        Pred::Eq(left, right) => {
            show_term(left, binder, names, bounds, out);
            out.push_str(text::EQUAL);
            show_term(right, binder, names, bounds, out);
        }
        Pred::ObsEq(_, left, right) => {
            show_term(left, binder, names, bounds, out);
            out.push_str(text::AND);
            show_term(right, binder, names, bounds, out);
            out.push_str(text::DATA_EQ_SUFFIX);
        }
        Pred::Le(left, right) => {
            show_term(left, binder, names, bounds, out);
            out.push_str(text::LESS_EQUAL);
            show_term(right, binder, names, bounds, out);
        }
        Pred::Lt(left, right) => {
            show_term(left, binder, names, bounds, out);
            out.push_str(text::LESS);
            show_term(right, binder, names, bounds, out);
        }
        Pred::Compare {
            op, left, right, ..
        } => {
            let operator = text::comparison(op);
            show_term(left, binder, names, bounds, out);
            out.push_str(operator);
            show_term(right, binder, names, bounds, out);
        }
        Pred::FloatClass {
            width,
            class,
            value,
        } => {
            // 分類一つは判定の関数一つに当たる。`Float.isInfinite` は二つの分類の `or` に
            // 下ろしてあるので、`or` で並んだ二つの判定として示す。
            out.push_str(text::float_tester(width, class));
            out.push('(');
            show_term(value, binder, names, bounds, out);
            out.push(')');
        }
        Pred::DecimalRepresented(value) => {
            out.push_str(text::DECIMAL_REPRESENTED);
            out.push('(');
            show_term(value, binder, names, bounds, out);
            out.push(')');
        }
        Pred::CharactersIn {
            text: value,
            lo,
            hi,
        } => {
            // 二つ以上の引数は名前付きで書く（設計書 01-02「Named arguments and function types」）。
            out.push_str(text::CHARACTERS_IN);
            out.push('(');
            out.push_str(text::CHARACTERS_TEXT);
            show_term(value, binder, names, bounds, out);
            out.push_str(text::COMMA);
            // 文字は Show と同じ逃がしの文字リテラルで示す（設計書 01-01「Character literals」）。
            out.push_str(text::CHARACTERS_MINIMUM);
            out.push_str(&crate::base::literal::quoted(std::iter::once(*lo), '\''));
            out.push_str(text::COMMA);
            out.push_str(text::CHARACTERS_MAXIMUM);
            out.push_str(&crate::base::literal::quoted(std::iter::once(*hi), '\''));
            out.push(')');
        }
        Pred::Member { kind, value, range } => {
            let suffix = range.suffix();
            let pattern = suffix
                .strip_prefix('[')
                .and_then(|inner| inner.strip_suffix(']'));
            let call = match kind {
                scope::Kind::Path => Some((text::PATH_MATCHES, text::MATCH_PATH)),
                scope::Kind::Host => Some((text::HOST_MATCHES, text::MATCH_HOST)),
                // 端点の所属を書く判定の関数は無い。
                scope::Kind::Endpoint => None,
            };
            match (call, pattern) {
                (Some((function, target)), Some(pattern)) => {
                    out.push_str(function);
                    out.push('(');
                    out.push_str(text::MATCH_PATTERN);
                    out.push_str(pattern);
                    out.push_str(text::COMMA);
                    out.push_str(target);
                    show_term(value, binder, names, bounds, out);
                    out.push(')');
                }
                _ => {
                    out.push_str(text::MEMBER);
                    out.push('(');
                    out.push_str(text::target_kind(*kind));
                    out.push_str(text::COMMA);
                    show_term(value, binder, names, bounds, out);
                    out.push_str(text::COMMA);
                    out.push_str(&suffix);
                    out.push(')');
                }
            }
        }
        Pred::ConstructorIs { value, constructor } => {
            // 利用者が書く構成子の判定の関数（`Shape.isCircle(v)`）で示す。名前を引けない
            // 層は表示しないので、ここでは名前が引ける（`refinement_is_displayable`）。
            out.push_str(&tester_display_name(constructor, names).unwrap_or_default());
            out.push('(');
            show_term(value, binder, names, bounds, out);
            out.push(')');
        }
        Pred::And(..) | Pred::Or(..) | Pred::Not(..) => {
            debug_assert!(false, "chain must be shown by the stack");
        }
    }
}

fn show_term(
    term: &refine::Term,
    binder: &str,
    names: &TyNames<'_>,
    bounds: &[&str],
    out: &mut String,
) {
    use refine::{Term, TermVar};
    match term {
        Term::Var(TermVar::Bound(0)) => out.push_str(binder),
        // 関数型の引数を指す番号は、引数の名前で示す。名前を引けない番号は
        // この層を表示しないので（`refinement_is_displayable`）、ここへ来ない。
        Term::Var(TermVar::Bound(index)) => {
            let name = usize::try_from(*index)
                .ok()
                .and_then(|index| index.checked_sub(1))
                .and_then(|index| bounds.get(index));
            out.push_str(name.copied().unwrap_or("_"));
        }
        // 本体の局所は利用者の束縛の名前で示す。同じ名前を束縛し直した二つの局所は
        // 区別しない。
        Term::Var(TermVar::Local(id)) => {
            out.push_str(local_display_name(*id, names).unwrap_or("_"));
        }
        // 引数のスロットを含む層は表示しない（`refinement_is_displayable`）。
        Term::Var(TermVar::ArgSlot { .. }) => out.push('_'),
        Term::Integer(value) => out.push_str(&value.to_string()),
        // 文字と文字列は Show と同じ逃がしのリテラルで示す。Rust の `{:?}` は `$` を
        // 逃がさないので、写して書くと補間になる（設計書 01-01「String literals」）。
        Term::Character(value) => {
            out.push_str(&crate::base::literal::quoted(std::iter::once(*value), '\''))
        }
        Term::Float64(bits) => out.push_str(&text::float64(*bits)),
        Term::Float32(bits) => out.push_str(&text::float32(*bits)),
        Term::Decimal { coefficient, scale } => {
            out.push_str(&text::decimal(*coefficient, *scale));
        }
        Term::Boolean(value) => out.push_str(if *value { text::TRUE } else { text::FALSE }),
        Term::Unit => out.push_str(text::UNIT),
        Term::String(value) => out.push_str(&crate::base::literal::quoted(value.chars(), '"')),
        Term::ListValue(items) => show_slots(items, binder, names, bounds, out),
        Term::BytesValue(bytes) => out.push_str(&text::bytes_length(bytes.len())),
        Term::MapValue { keys, values } => {
            out.push('#');
            show_slots(keys, binder, names, bounds, out);
            out.push_str(text::MAP_ARROW);
            show_slots(values, binder, names, bounds, out);
        }
        Term::SetValue(items) => show_slots(items, binder, names, bounds, out),
        // 記号の適用は表示しない層にだけ現れる（`refinement_is_displayable`）。
        Term::App { head, arguments } => {
            match &head.symbol {
                refine::SymbolRef::Defined(name) => out.push_str(name),
                refine::SymbolRef::Param(index) => {
                    out.push('$');
                    out.push_str(&index.to_string());
                }
                refine::SymbolRef::Builtin(builtin) => out.push_str(builtin.name()),
            }
            out.push('(');
            show_slots(arguments, binder, names, bounds, out);
            out.push(')');
        }
        Term::DataValue {
            constructor,
            fields,
        } => {
            match constructor_display_name(constructor, names) {
                Some(name) => out.push_str(&name),
                None => out.push_str(&constructor.text()),
            }
            show_slots(fields, binder, names, bounds, out);
        }
        Term::TargetValue(target) => {
            out.push_str(text::TARGET);
            out.push('(');
            out.push_str(text::target_kind(target.kind()));
            out.push(')');
        }
        Term::Field(field, value) => {
            // 欄の観測は利用者が読める `W.n(value)` の形で示す（設計書 02-05「Diagnostic codes for refinement checking」）。
            match field_display_name(field, names) {
                Some(name) => {
                    out.push_str(&name);
                    out.push('(');
                    show_term(value, binder, names, bounds, out);
                    out.push(')');
                }
                None => {
                    show_term(value, binder, names, bounds, out);
                    out.push('.');
                    out.push_str(&field.position.to_string());
                }
            }
        }
        Term::Measure(measure, value) => {
            out.push_str(text::measure(measure));
            out.push('(');
            show_term(value, binder, names, bounds, out);
            out.push(')');
        }
        Term::Add(left, right) => {
            // 減算は負の項との和に下ろしてある（`typeck::refine_lower`）。利用者が書いた
            // `x - 1` と `x - y` の形へ戻して示す。
            show_term(left, binder, names, bounds, out);
            let right = right.as_ref();
            if let Term::Integer(value) = right
                && *value < 0
                && value.checked_neg().is_some()
            {
                out.push_str(text::SUBTRACT);
                out.push_str(&value.unsigned_abs().to_string());
            } else if let Term::Neg(inner) = right {
                out.push_str(text::SUBTRACT);
                show_arithmetic_operand(inner, binder, names, bounds, out);
            } else {
                out.push_str(text::ADD);
                show_arithmetic_operand(right, binder, names, bounds, out);
            }
        }
        Term::Neg(inner) => {
            out.push_str(text::NEGATE);
            if matches!(
                inner.as_ref(),
                Term::Add(..) | Term::Scale(..) | Term::Neg(_)
            ) {
                out.push('(');
                show_term(inner, binder, names, bounds, out);
                out.push(')');
            } else {
                show_term(inner, binder, names, bounds, out);
            }
        }
        Term::Scale(factor, inner) => {
            out.push_str(&factor.to_string());
            out.push_str(text::MULTIPLY);
            show_arithmetic_operand(inner, binder, names, bounds, out);
        }
    }
}

/// 和の右の項と積の項。和は左結合なので、和が来たときだけ括弧で囲む。
fn show_arithmetic_operand(
    term: &refine::Term,
    binder: &str,
    names: &TyNames<'_>,
    bounds: &[&str],
    out: &mut String,
) {
    if matches!(term, refine::Term::Add(..)) {
        out.push('(');
        show_term(term, binder, names, bounds, out);
        out.push(')');
    } else {
        show_term(term, binder, names, bounds, out);
    }
}

/// 局所の束縛の名前。名前解決の表に無ければ `None`。
fn local_display_name<'a>(id: BindingId, names: &'a TyNames<'_>) -> Option<&'a str> {
    // 値でない引数を出した隠れた束縛は、利用者が書いた名前を持たないので、呼び出しの
    // 引数と同じく名前の無い値として扱う（設計書 02-05「Hoisting non-value arguments」）。
    names
        .bindings
        .get(id)
        .map(|binding| binding.name.as_str())
        .filter(|name| !name.starts_with(crate::pipeline::hoist::HIDDEN_PREFIX))
}

/// 欄の観測の表示名（型の名前と欄の名前）。宣言の欄に引けなければ `None`。
fn field_display_name(field: &refine::FieldRef, names: &TyNames<'_>) -> Option<String> {
    let adt = names.adts.get(field.owner)?;
    let fields = adt.record.as_ref()?;
    let position = usize::try_from(field.position).ok()?;
    let name = fields.get(position)?.name.as_str();
    Some(format!("{}.{}", adt.name, name))
}

/// 構成子の表示名。宣言された構成子は束縛の名前、字面の構成子はその字面。
fn constructor_display_name(constructor: &refine::ConName, names: &TyNames<'_>) -> Option<String> {
    match constructor.binding() {
        Some(binding) => names.bindings.get(binding).map(|b| b.name.clone()),
        None => Some(constructor.text().into_owned()),
    }
}

/// 構成子の判定の関数の表示名（`Shape.isCircle`）。宣言された構成子は data の名前と
/// 構成子の名前から、名前解決が判定の関数に付ける名前を組み立てる（設計書 01-05）。
/// 構成子か data の束縛を引けなければ `None`。
fn tester_display_name(constructor: &refine::ConName, names: &TyNames<'_>) -> Option<String> {
    match constructor.binding() {
        Some(binding) => {
            let constructor = names.bindings.get(binding)?;
            let crate::resolve::BindingKind::Ctor { data, .. } = constructor.kind else {
                return None;
            };
            let data = names.bindings.get(data)?;
            Some(text::tester(&data.name, &constructor.name))
        }
        None => Some(text::text_tester(&constructor.text())),
    }
}

/// 述語を利用者が読める形に描けるか。描けない番号（関数型の引数より外の値の番号・
/// 引数のスロット・名前を引けない局所）を含む層は、基の型だけを示す（設計書 02-10
/// 「Displaying types」）。
///
/// `bounds` は外側の値の束縛の名前である（`show_ty` と同じ並び）。篩の自己は
/// `Bound(0)`、それより外の `Bound(k)` は `bounds[k - 1]` の名前で描ける。
fn refinement_is_displayable(pred: &refine::Pred, names: &TyNames<'_>, bounds: &[&str]) -> bool {
    use refine::Pred;
    let mut preds = vec![pred];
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
            | Pred::Member { value, .. } => terms.push(value),
            Pred::ConstructorIs { value, constructor } => {
                if tester_display_name(constructor, names).is_none() {
                    return false;
                }
                terms.push(value);
            }
            Pred::And(left, right) | Pred::Or(left, right) => {
                preds.push(left);
                preds.push(right);
            }
            Pred::Not(argument) => preds.push(argument),
        }
    }
    while let Some(term) = terms.pop() {
        match term {
            refine::Term::Var(refine::TermVar::Bound(0)) => {}
            refine::Term::Var(refine::TermVar::Bound(index)) => {
                let named = usize::try_from(*index)
                    .ok()
                    .and_then(|index| index.checked_sub(1))
                    .is_some_and(|index| bounds.get(index).is_some());
                if !named {
                    return false;
                }
            }
            refine::Term::Var(refine::TermVar::Local(id)) => {
                if local_display_name(*id, names).is_none() {
                    return false;
                }
            }
            refine::Term::Var(refine::TermVar::ArgSlot { .. }) => return false,
            refine::Term::ListValue(items) => terms.extend(items.iter().flatten()),
            refine::Term::MapValue { keys, values } => {
                terms.extend(keys.iter().flatten());
                terms.extend(values.iter().flatten());
            }
            refine::Term::SetValue(items) => terms.extend(items.iter().flatten()),
            // 記号の適用は利用者の篩の書き方を持たないので、この層を表示しない。
            refine::Term::App { .. } => return false,
            refine::Term::DataValue {
                constructor,
                fields,
            } => {
                if constructor_display_name(constructor, names).is_none() {
                    return false;
                }
                terms.extend(fields.iter().flatten());
            }
            refine::Term::Field(field, inner) => {
                if field_display_name(field, names).is_none() {
                    return false;
                }
                terms.push(inner);
            }
            refine::Term::Measure(_, inner)
            | refine::Term::Neg(inner)
            | refine::Term::Scale(_, inner) => terms.push(inner),
            refine::Term::Add(left, right) => {
                terms.push(left);
                terms.push(right);
            }
            refine::Term::Integer(_)
            | refine::Term::Character(_)
            | refine::Term::Float64(_)
            | refine::Term::Float32(_)
            | refine::Term::Decimal { .. }
            | refine::Term::Boolean(_)
            | refine::Term::Unit
            | refine::Term::String(_)
            | refine::Term::BytesValue(_)
            | refine::Term::TargetValue(_) => {}
        }
    }
    true
}

fn show_slots(
    slots: &[Option<refine::Term>],
    binder: &str,
    names: &TyNames<'_>,
    bounds: &[&str],
    out: &mut String,
) {
    out.push('[');
    for (i, slot) in slots.iter().enumerate() {
        if i != 0 {
            out.push_str(text::COMMA);
        }
        match slot {
            Some(term) => show_term(term, binder, names, bounds, out),
            None => out.push('_'),
        }
    }
    out.push(']');
}

#[cfg(test)]
mod tests {
    // 公開の置換 API の契約を確かめる。型構成子・関数内のエフェクトの置換漏れと、
    // 同時置換を逐次置換に変える退行は判定の木のテストだけでは捕まらない。
    // 本番の差し込み口を増やさずに確かめる（設計書 07-03「Test design principles」）。
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn integer() -> Ty {
        Ty::Con(
            TyCon::Builtin(BuiltinTypeId::INTEGER),
            vec![],
            crate::types::builtin::RangeIndex::TOP,
        )
    }

    #[test]
    fn width_type_display_preserves_legacy_names() {
        // 同じ型でも名前の表の正の名前で診断を改名してしまう退行を、公開の表示で捕まえる。
        let bindings = BindingMap::default();
        let effects = BindingMap::default();
        let adts = AdtTable::default();
        let names = TyNames {
            bindings: &bindings,
            adts: &adts,
            effects: &effects,
            type_params: &[],
            effect_params: &[],
            range_params: &[],
            clause_ranges: &[],
        };
        for (ty, expected) in [
            (BuiltinTypeId::INTEGER64, "Integer"),
            (BuiltinTypeId::FLOAT64, "Float"),
            (BuiltinTypeId::UNSIGNED_INTEGER8, "Byte"),
            (BuiltinTypeId::UNSIGNED_INTEGER, "UnsignedInteger64"),
            (BuiltinTypeId::INTEGER8, "Integer8"),
            (BuiltinTypeId::INTEGER16, "Integer16"),
            (BuiltinTypeId::INTEGER32, "Integer32"),
            (BuiltinTypeId::UNSIGNED_INTEGER16, "UnsignedInteger16"),
            (BuiltinTypeId::UNSIGNED_INTEGER32, "UnsignedInteger32"),
            (BuiltinTypeId::FLOAT32, "Float32"),
        ] {
            let ty = Ty::Con(
                TyCon::Builtin(ty),
                vec![],
                crate::types::builtin::RangeIndex::TOP,
            );
            assert_eq!(ty.show(&names), expected);
            assert_eq!(
                Ty::Con(
                    TyCon::Builtin(BuiltinTypeId::LIST),
                    vec![ty],
                    crate::types::builtin::RangeIndex::TOP
                )
                .show(&names),
                format!("List[{expected}]")
            );
        }
    }

    #[test]
    fn function_type_display_groups_all_io_effects_and_keeps_other_effects() {
        let mut effects = io_all_for_display();
        effects.insert_name(EffectName::Builtin(
            BuiltinEffectId::HTTP_CONNECT,
            builtin::RangeIndex::TOP,
        ));
        effects.insert_var(EffVar(0));
        assert_eq!(
            show_effects(effects),
            "function() -> Integer uses IO.All, Http.Connect, E"
        );
    }

    #[test]
    fn function_type_display_keeps_nine_io_effects_separate() {
        let mut effects = io_all_for_display();
        effects.names.pop();
        assert_eq!(
            show_effects(effects),
            "function() -> Integer uses State, Console.Write, Console.Read, File.Read, File.Write, Process.Run, Process.Exit, Process.Environment, Clock.Time"
        );
    }

    fn io_all_for_display() -> EffectSet {
        EffectSet {
            failures: vec![],
            names: builtin::BUILTIN_EFFECTS
                .iter()
                .enumerate()
                .filter(|(_, d)| d.in_io_all)
                .map(|(i, _)| {
                    EffectName::Builtin(
                        BuiltinEffectId(u16::try_from(i).unwrap()),
                        builtin::RangeIndex::TOP,
                    )
                })
                .collect(),
            vars: vec![],
        }
    }

    fn show_effects(effects: EffectSet) -> String {
        Ty::Fn(Box::new(FnTy {
            param_names: Vec::new(),
            params: vec![],
            ret: integer(),
            effects,
        }))
        .show(&TyNames {
            bindings: &BindingMap::default(),
            adts: &AdtTable::default(),
            effects: &BindingMap::default(),
            type_params: &[],
            effect_params: &["E".into()],
            range_params: &[],
            clause_ranges: &[],
        })
    }

    // 関門: 公開の集合で名前と範囲の組を区別し、被覆による削除を捕まえる。
    // 旧テストはTopしか持たず、この退行を検出できない。差し込み口は加えない。
    #[test]
    fn scoped_effect_sets_preserve_structural_identity() {
        use scope::{PathPattern, Range};
        use std::collections::{BTreeSet, HashSet};
        let read = builtin::find_builtin_effect(&["IO", "File"], "Read").unwrap();
        for user in [false, true] {
            let atom = |range| {
                if user {
                    EffectName::User(BindingId(42), builtin::RangeIndex::fixed(range))
                } else {
                    EffectName::Builtin(read, builtin::RangeIndex::fixed(range))
                }
            };
            let atoms = [
                atom(Range::Top),
                atom(Range::Path(PathPattern::parse("/data/**").unwrap())),
                atom(Range::Path(PathPattern::parse("/data/input").unwrap())),
            ];
            assert_eq!(atoms.iter().cloned().collect::<HashSet<_>>().len(), 3);
            assert_eq!(atoms.iter().cloned().collect::<BTreeSet<_>>().len(), 3);
            let mut combined = EffectSet::empty();
            for (i, a) in atoms.iter().enumerate() {
                let mut single = EffectSet::empty();
                single.insert_name(a.clone());
                combined = combined.union(&single);
                single.insert_name(a.clone());
                assert_eq!(single.names.len(), 1);
                for (j, b) in atoms.iter().enumerate() {
                    let mut other = EffectSet::empty();
                    other.insert_name(b.clone());
                    assert_eq!(single.is_subset(&other), a == b);
                    let expected = [
                        [true, true, true],
                        [false, true, true],
                        [false, false, true],
                    ];
                    assert_eq!(
                        Some(single.covers(&other)),
                        expected.get(i).and_then(|row| row.get(j)).copied()
                    );
                }
            }
            assert_eq!(combined.names.len(), 3);
            assert!(atoms.iter().all(|a| combined.names.contains(a)));
            assert!(
                combined
                    .names
                    .windows(2)
                    .all(|pair| { matches!(pair, [a, b] if a < b) })
            );
        }
    }

    // 関門: Failの中の関数型と行の像に範囲を残す。Topだけの同時置換の
    // テストでは、名前だけを複写する退行を検出できない。公開の置換を使う。
    #[test]
    fn scoped_effects_survive_rows_and_types_inside_failures() {
        use scope::{PathPattern, Range};
        let value = Ty::Con(
            TyCon::Builtin(BuiltinTypeId::PATH_IN),
            vec![],
            builtin::RangeIndex::fixed(Range::Path(PathPattern::parse("/data/input").unwrap())),
        );
        let read = builtin::find_builtin_effect(&["IO", "File"], "Read").unwrap();
        let atom = EffectName::Builtin(
            read,
            builtin::RangeIndex::fixed(Range::Path(PathPattern::parse("/data/**").unwrap())),
        );
        let mut image = EffectSet::empty();
        image.insert_name(atom.clone());
        let mut row = EffectSet::empty();
        row.insert_var(EffVar(0));
        let nested = Ty::Fn(Box::new(FnTy {
            param_names: vec!["value".into()],
            params: vec![Ty::Param(0)],
            ret: Ty::Param(0),
            effects: row.clone(),
        }));
        row.insert_failure(nested);
        row.insert_failure(value.clone());
        let result = row.subst_types(&[TypeArg::Ty(value.clone())], &[image.clone()]);
        let expected = Ty::Fn(Box::new(FnTy {
            param_names: vec!["value".into()],
            params: vec![value.clone()],
            ret: value.clone(),
            effects: image,
        }));
        assert_eq!(result.names, [atom]);
        assert!(result.vars.is_empty());
        assert_eq!(result.failures.len(), 2);
        assert!(result.failures.contains(&expected));
        assert!(result.failures.contains(&value));
    }

    // 関門: 公開の型表示が非Topを省略せず、IO.Allで隠さないことを守る。
    // 既存のIO.AllのテストはTopだけなので、範囲付き原子の消失は分からない。
    #[test]
    fn scoped_effect_display_keeps_ranges_beside_io_all() {
        use scope::{EndpointPattern, HostPattern, PathPattern, Port, PortRange, Range};
        let read = builtin::find_builtin_effect(&["IO", "File"], "Read").unwrap();
        let connect = builtin::find_builtin_effect(&["Network", "Http"], "Connect").unwrap();
        let mut effects = io_all_for_display();
        effects.insert_name(EffectName::Builtin(
            read,
            builtin::RangeIndex::fixed(Range::Path(PathPattern::parse("/data/**").unwrap())),
        ));
        for (lo, hi, expected) in [(443, 443, "443"), (443, 445, "443..445")] {
            let mut effects = effects.clone();
            effects.insert_name(EffectName::Builtin(
                connect,
                builtin::RangeIndex::fixed(Range::Endpoint(EndpointPattern {
                    host: HostPattern::parse("**.example.com").unwrap(),
                    ports: PortRange::new(Port::new(lo), Port::new(hi)).unwrap(),
                })),
            ));
            assert_eq!(
                show_effects(effects),
                format!(
                    "function() -> Integer uses IO.All, File.Read[\"/data/**\"], Http.Connect[\"**.example.com\", {expected}]"
                )
            );
        }
    }

    // 関門: Topだけの既存テストでは、添字を消す等号・hash・表示・具体化を検出できない。
    // 公開の型APIを使い、広い範囲と狭い範囲も別の型として残す。差し込み口は加えない。
    #[test]
    fn indexed_type_identity_display_and_signature_instantiation() {
        use builtin::RangeIndex;
        use scope::{PathPattern, Range};
        use std::collections::{BTreeSet, HashSet};
        let wide = Range::Path(PathPattern::parse("/data/**").unwrap());
        let narrow = Range::Path(PathPattern::parse("/data/input").unwrap());
        let ty = |ix| Ty::Con(TyCon::Builtin(BuiltinTypeId::PATH_IN), vec![], ix);
        let bindings = BindingMap::default();
        let effects = BindingMap::default();
        let adts = AdtTable::default();
        let range_params = ["R".to_owned(), "S".to_owned()];
        let names = TyNames {
            bindings: &bindings,
            effects: &effects,
            adts: &adts,
            type_params: &[],
            effect_params: &[],
            range_params: &range_params,
            clause_ranges: &[],
        };
        let cases = [
            (RangeIndex::TOP, "Scope.PathIn"),
            (
                RangeIndex::fixed(wide.clone()),
                "Scope.PathIn[\"/data/**\"]",
            ),
            (
                RangeIndex::fixed(narrow.clone()),
                "Scope.PathIn[\"/data/input\"]",
            ),
            (RangeIndex::var(0), "Scope.PathIn[R]"),
            (RangeIndex::var(1), "Scope.PathIn[S]"),
        ];
        let mut types = Vec::new();
        for (ix, expected) in cases {
            let t = ty(ix);
            assert_eq!(t.show(&names), expected);
            assert_eq!(t.subst(&[], &[]), t);
            types.push(t);
        }
        assert_eq!(types.iter().collect::<HashSet<_>>().len(), 5);
        assert_eq!(types.iter().collect::<BTreeSet<_>>().len(), 5);
        let signature = ty(RangeIndex::var(0));
        assert!(!signature.indices_valid(0));
        assert!(signature.indices_valid(1));
        assert_eq!(signature.instantiate_ranges(&[]), signature);
        let closed =
            signature.instantiate_ranges(&[scope::expr::RangeExpr::Absolute(narrow.clone())]);
        assert_eq!(closed, ty(RangeIndex::fixed(narrow)));
        assert!(closed.indices_valid(0));
        assert_eq!(
            closed.instantiate_ranges(&[scope::expr::RangeExpr::Absolute(wide.clone())]),
            closed
        );
        let reader = builtin::find_builtin_type(&["IO", "File"], "Reader").unwrap();
        for ix in [RangeIndex::fixed(wide), RangeIndex::var(0)] {
            assert!(!Ty::Con(TyCon::Builtin(reader), vec![], ix).indices_valid(1));
        }
        let mut failures = EffectSet::empty();
        failures.insert_failure(signature.clone());
        let nested = Ty::Fn(Box::new(FnTy {
            param_names: vec!["value".into()],
            params: vec![signature.clone()],
            ret: signature,
            effects: failures,
        }));
        assert!(!nested.indices_valid(0));
        let instantiated = nested.instantiate_ranges(&[scope::expr::RangeExpr::TOP]);
        assert!(instantiated.indices_valid(0));
        let mut expected_effects = EffectSet::empty();
        expected_effects.insert_failure(ty(RangeIndex::TOP));
        assert_eq!(
            instantiated,
            Ty::Fn(Box::new(FnTy {
                param_names: vec!["value".into()],
                params: vec![ty(RangeIndex::TOP)],
                ret: ty(RangeIndex::TOP),
                effects: expected_effects,
            }))
        );
    }

    // 範囲変数を宣言の名前で示し、内部の番号を出さない契約を守る（設計書 02-10「Displaying types」）。
    // 外の関数と節の変数が同じ名前のときだけ節の操作の名前を添える。区別を落とすと、
    // 外の `R` と節の `R` が同じ `[R]` になって失敗する。
    #[test]
    fn range_variables_show_declared_names_and_distinguish_clauses() {
        use builtin::RangeIndex;
        use scope::Kind;
        let bindings = BindingMap::default();
        let effects = BindingMap::default();
        let adts = AdtTable::default();
        let outer = ["R".to_owned()];
        let clauses = [
            ClauseRangeNames {
                clause: NodeId(7),
                operation: "Log.read".into(),
                params: vec!["R".into(), "Q".into()],
            },
            ClauseRangeNames {
                clause: NodeId(9),
                operation: "Log.write".into(),
                params: vec!["Q".into()],
            },
            ClauseRangeNames {
                clause: NodeId(11),
                operation: "Log.drop".into(),
                params: vec!["P".into()],
            },
        ];
        let names = TyNames {
            bindings: &bindings,
            effects: &effects,
            adts: &adts,
            type_params: &[],
            effect_params: &[],
            range_params: &outer,
            clause_ranges: &clauses,
        };
        let ty = |ix| Ty::Con(TyCon::Builtin(BuiltinTypeId::PATH_IN), vec![], ix);
        for (ix, expected) in [
            (RangeIndex::var(0), "Scope.PathIn[R]"),
            // 名前を引けない範囲変数は番号を出さずに伏せる。
            (RangeIndex::var(1), "Scope.PathIn[_]"),
            (
                RangeIndex::clause_var(NodeId(7), 0, Kind::Path),
                "Scope.PathIn[R of Log.read]",
            ),
            // ほかの節と同じ名前の節の変数も、それぞれの操作で区別する。
            (
                RangeIndex::clause_var(NodeId(7), 1, Kind::Path),
                "Scope.PathIn[Q of Log.read]",
            ),
            (
                RangeIndex::clause_var(NodeId(9), 0, Kind::Path),
                "Scope.PathIn[Q of Log.write]",
            ),
            (
                RangeIndex::clause_var(NodeId(11), 0, Kind::Path),
                "Scope.PathIn[P]",
            ),
            (
                RangeIndex::clause_var(NodeId(13), 0, Kind::Path),
                "Scope.PathIn[_]",
            ),
        ] {
            assert_eq!(ty(ix).show(&names), expected);
        }
    }

    // 篩の述語を利用者が書く形（判定の関数・局所の束縛名・中置の論理と比較の演算子）で
    // 示す契約を守る（設計書 02-10「Displaying types」、01-02「Operator precedence and associativity」）。
    // 内部の形（`constructor_is`・`#番号`・`and(…)`・`!=`・measure の内部名）へ戻す退行と、
    // `and` と `or` を混ぜた位置の括弧を落とす退行で失敗する。
    #[test]
    fn refinement_predicates_show_written_forms() {
        use crate::resolve::{Binding, BindingKind, DeclSite, LocalKind};
        use refine::{
            BinderName, Comparison, ConName, FloatClass, FloatWidth, Measure, Pred, Sort, Term,
            TermVar,
        };
        fn binding(kind: BindingKind, name: &str) -> Binding {
            Binding {
                kind,
                name: name.into(),
                module: ModuleId(0),
                decl: DeclSite::Table,
                span: None,
                public: false,
                package: false,
                opaque: false,
                deprecated: None,
            }
        }
        let mut bindings = BindingMap::default();
        bindings.insert(BindingId(1), binding(BindingKind::Data, "Shape"));
        bindings.insert(
            BindingId(2),
            binding(
                BindingKind::Ctor {
                    data: BindingId(1),
                    tag: 0,
                },
                "Circle",
            ),
        );
        bindings.insert(
            BindingId(3),
            binding(BindingKind::Local(LocalKind::BindVar), "limit"),
        );
        let effects = BindingMap::default();
        let adts = AdtTable::default();
        let names = TyNames {
            bindings: &bindings,
            effects: &effects,
            adts: &adts,
            type_params: &[],
            effect_params: &[],
            range_params: &[],
            clause_ranges: &[],
        };
        let own = || Term::Var(TermVar::Bound(0));
        let lt = |left, right| Pred::Lt(left, right);
        let and = |left, right| Pred::And(Box::new(left), Box::new(right));
        let or = |left, right| Pred::Or(Box::new(left), Box::new(right));
        let shown =
            |base: Ty, pred: Pred| Ty::refined(base, BinderName("v".into()), pred).show(&names);
        let path = scope::Range::Path(scope::PathPattern::parse("/data/**").unwrap());
        let cases = [
            (
                shown(
                    integer(),
                    Pred::ConstructorIs {
                        value: own(),
                        constructor: ConName::declared(BindingId(2)),
                    },
                ),
                "refinement(v: Integer) where Shape.isCircle(v)",
            ),
            (
                shown(
                    integer(),
                    lt(own(), Term::Var(TermVar::Local(BindingId(3)))),
                ),
                "refinement(v: Integer) where v < limit",
            ),
            (
                shown(
                    integer(),
                    and(
                        or(lt(Term::Integer(0), own()), lt(own(), Term::Integer(-5))),
                        and(
                            Pred::Not(Box::new(lt(own(), Term::Integer(9)))),
                            Pred::Compare {
                                sort: Sort::Integer,
                                op: Comparison::Ne,
                                left: own(),
                                right: Term::Add(
                                    Box::new(Term::Measure(
                                        Measure::StringCharacters,
                                        Box::new(own()),
                                    )),
                                    Box::new(Term::Integer(-1)),
                                ),
                            },
                        ),
                    ),
                ),
                "refinement(v: Integer) where (0 < v or v < -5) and not (v < 9) and v <> String.characterCount(v) - 1",
            ),
            (
                shown(
                    integer(),
                    or(
                        Pred::FloatClass {
                            width: FloatWidth::Binary32,
                            class: FloatClass::Finite,
                            value: own(),
                        },
                        Pred::CharactersIn {
                            text: own(),
                            lo: 'a',
                            hi: 'z',
                        },
                    ),
                ),
                "refinement(v: Integer) where Float32.isFinite(v) or String.charactersIn(text: v, minimum: 'a', maximum: 'z')",
            ),
            (
                shown(
                    integer(),
                    Pred::Member {
                        kind: scope::Kind::Path,
                        value: own(),
                        range: path,
                    },
                ),
                "refinement(v: Integer) where Scope.pathMatches(pattern: \"/data/**\", path: v)",
            ),
            // 名前を引けない構成子と局所を含む層は、内部の番号を出さずに基の型だけを示す。
            (
                shown(
                    integer(),
                    and(
                        lt(own(), Term::Integer(9)),
                        lt(own(), Term::Var(TermVar::Local(BindingId(40)))),
                    ),
                ),
                "Integer",
            ),
            (
                shown(
                    integer(),
                    Pred::ConstructorIs {
                        value: own(),
                        constructor: ConName::declared(BindingId(41)),
                    },
                ),
                "Integer",
            ),
        ];
        for (actual, expected) in cases {
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn substitution_is_simultaneous_and_preserves_unbound_parameters() {
        let console = EffectName::Builtin(BuiltinEffectId(2), builtin::RangeIndex::TOP);
        let state = EffectName::Builtin(BuiltinEffectId::STATE, builtin::RangeIndex::TOP);
        let effects = EffectSet {
            failures: vec![],
            names: vec![state.clone()],
            vars: vec![EffVar(0), EffVar(1), EffVar(3)],
        };
        let effs = vec![
            EffectSet {
                failures: vec![],
                names: vec![console.clone()],
                vars: vec![EffVar(1)],
            },
            EffectSet {
                failures: vec![],
                names: vec![state.clone()],
                vars: vec![EffVar(2)],
            },
        ];
        let mut expected = EffectSet::empty();
        for name in [state, console] {
            expected.insert_name(name);
        }
        for v in [1, 2, 3] {
            expected.insert_var(EffVar(v));
        }
        assert_eq!(effects.subst(&effs), expected);
        let ty = Ty::Fn(Box::new(FnTy {
            param_names: vec!["value".into(), "items".into(), "extra".into()],
            params: vec![
                Ty::Param(0),
                Ty::App(1, vec![Ty::Param(2)]),
                Ty::App(4, vec![Ty::Param(0)]),
            ],
            ret: Ty::Rigid {
                clause: NodeId(8),
                index: 0,
            },
            effects,
        }));
        for (head, applied) in [
            (
                TyHead::Con(TyCon::Builtin(BuiltinTypeId::LIST)),
                Ty::Con(
                    TyCon::Builtin(BuiltinTypeId::LIST),
                    vec![integer()],
                    crate::types::builtin::RangeIndex::TOP,
                ),
            ),
            (TyHead::Param(7), Ty::App(7, vec![integer()])),
        ] {
            let result = ty.subst(
                &[
                    TypeArg::Ty(Ty::Param(2)),
                    TypeArg::Head(head),
                    TypeArg::Ty(integer()),
                ],
                &effs,
            );
            assert_eq!(
                result,
                Ty::Fn(Box::new(FnTy {
                    param_names: vec!["value".into(), "items".into(), "extra".into()],
                    params: vec![Ty::Param(2), applied, Ty::App(4, vec![Ty::Param(2)])],
                    ret: Ty::Rigid {
                        clause: NodeId(8),
                        index: 0
                    },
                    effects: expected.clone(),
                }))
            );
        }
        assert_eq!(Ty::Param(9).subst(&[], &[]), Ty::Param(9));
    }

    #[test]
    fn function_contracts_affect_structure_hash_and_display() {
        use std::collections::HashSet;
        let f = FnTy {
            param_names: vec!["left".into(), "right".into()],
            params: vec![integer(), integer()],
            ret: integer(),
            effects: EffectSet::empty(),
        };
        let mut reversed = f.clone();
        reversed.param_names.reverse();
        let mut third = f.clone();
        third.param_names = vec!["left".into(), "other".into()];
        let mut renamed = third.clone();
        renamed.param_names = vec!["a".into(), "b".into()];
        let types: HashSet<_> = [f.clone(), reversed, third, renamed]
            .into_iter()
            .map(|f| Ty::Fn(Box::new(f)))
            .collect();
        assert_eq!(types.len(), 4);
        let bindings = BindingMap::default();
        let effects = BindingMap::default();
        let adts = AdtTable::default();
        let names = TyNames {
            bindings: &bindings,
            effects: &effects,
            adts: &adts,
            type_params: &[],
            effect_params: &[],
            range_params: &[],
            clause_ranges: &[],
        };
        assert_eq!(
            Ty::Fn(Box::new(f)).show(&names),
            "function(left: Integer, right: Integer) -> Integer"
        );
    }

    #[test]
    fn constructor_fields_are_instantiated_and_missing_entries_return_none() {
        let binding = BindingId(7);
        let mut table = AdtTable::default();
        table.adts.insert(
            binding,
            AdtDef {
                extensible: false,
                binding,
                name: "Box".into(),
                module: ModuleId(0),
                type_params: vec!["T".into()],
                ctors: vec![CtorDef {
                    name: "Box".into(),
                    binding: BindingId(8),
                    tag: 0,
                    fields: vec![Ty::Con(
                        TyCon::Builtin(BuiltinTypeId::LIST),
                        vec![Ty::Param(0)],
                        crate::types::builtin::RangeIndex::TOP,
                    )],
                }],
                record: None,
                eq_summary: TypeSummary::default(),
                key_summary: TypeSummary::default(),
            },
        );
        assert_eq!(table.get(binding).unwrap().name, "Box");
        assert_eq!(
            table.field_types(binding, 0, &[integer()]),
            Some(vec![Ty::Con(
                TyCon::Builtin(BuiltinTypeId::LIST),
                vec![integer()],
                crate::types::builtin::RangeIndex::TOP
            )])
        );
        assert!(table.get(BindingId(99)).is_none());
        assert!(table.field_types(BindingId(99), 0, &[]).is_none());
        assert!(table.field_types(binding, 1, &[integer()]).is_none());
        assert!(table.field_types(binding, 0, &[]).is_none());
    }
}

impl Ty {
    /// 篩を全て基の型へ落とし、依存する関数型も普通の関数型にする。
    /// コア IR の検査器は篩を扱わないので、IR の型を作る特別な用途だけが使う。
    pub fn erase_refinements(&self) -> Ty {
        match self {
            Ty::Refined(refined) => refined.base().erase_refinements(),
            Ty::Con(con, args, index) => Ty::Con(
                *con,
                args.iter().map(Ty::erase_refinements).collect(),
                index.clone(),
            ),
            Ty::App(head, args) => Ty::App(*head, args.iter().map(Ty::erase_refinements).collect()),
            Ty::Fn(function) => Ty::Fn(Box::new(FnTy {
                param_names: function.param_names.clone(),
                params: function.params.iter().map(Ty::erase_refinements).collect(),
                ret: function.ret.erase_refinements(),
                effects: erase_refinement_effects(&function.effects),
            })),
            Ty::Param(_) | Ty::Rigid { .. } => self.clone(),
        }
    }
}

impl TypeArg {
    /// 値の型の引数の篩を全て基の型へ落とす。型構成子の引数は篩を持たない。
    pub fn erase_refinements(&self) -> TypeArg {
        match self {
            TypeArg::Ty(ty) => TypeArg::Ty(ty.erase_refinements()),
            TypeArg::Head(_) => self.clone(),
        }
    }
}

impl TypeArgs {
    /// 型の引数の篩を全て基の型へ落とす。エフェクトの引数は写すだけにする。
    /// コア IR は呼び出しの型の引数に篩を残し、型の代入・照合・鍵はこの芯で行う
    /// （設計書 02-06「Core IR」）。
    pub fn erase_refinements(&self) -> TypeArgs {
        TypeArgs {
            tys: self.tys.iter().map(TypeArg::erase_refinements).collect(),
            effects: self.effects.clone(),
        }
    }
}

fn erase_refinement_effects(effects: &EffectSet) -> EffectSet {
    EffectSet {
        failures: effects.failures.iter().map(Ty::erase_refinements).collect(),
        names: effects.names.clone(),
        vars: effects.vars.clone(),
    }
}

#[cfg(test)]
mod erase_refinement_tests {
    use super::*;

    #[test]
    fn erase_refinements_removes_nested_refinements() {
        let inner = Ty::refined(
            integer(),
            refine::BinderName("x".into()),
            refine::Pred::Lt(
                refine::Term::Var(refine::TermVar::Bound(0)),
                refine::Term::Integer(1),
            ),
        );
        let function = Ty::Fn(Box::new(FnTy {
            param_names: vec!["value".into()],
            params: vec![inner.clone()],
            ret: Ty::refined(
                Ty::Con(
                    TyCon::Builtin(BuiltinTypeId::BOOLEAN),
                    Vec::new(),
                    builtin::RangeIndex::TOP,
                ),
                refine::BinderName("r".into()),
                refine::Pred::True,
            ),
            effects: EffectSet {
                failures: vec![inner.clone()],
                names: vec![],
                vars: vec![],
            },
        }));
        let ty = Ty::Con(
            TyCon::Builtin(BuiltinTypeId::LIST),
            vec![Ty::Con(
                TyCon::Builtin(BuiltinTypeId::LIST),
                vec![inner, function.clone()],
                builtin::RangeIndex::TOP,
            )],
            builtin::RangeIndex::TOP,
        );
        let erased = ty.erase_refinements();
        assert!(!erased.has_refinement(), "{erased:?}");
        assert!(!function.erase_refinements().has_refinement());
        assert_eq!(
            function.erase_refinements(),
            Ty::Fn(Box::new(FnTy {
                param_names: vec!["value".into()],
                params: vec![integer()],
                ret: Ty::Con(
                    TyCon::Builtin(BuiltinTypeId::BOOLEAN),
                    Vec::new(),
                    builtin::RangeIndex::TOP
                ),
                effects: EffectSet {
                    failures: vec![integer()],
                    names: vec![],
                    vars: vec![],
                },
            }))
        );
    }

    fn integer() -> Ty {
        Ty::Con(
            TyCon::Builtin(BuiltinTypeId::INTEGER),
            Vec::new(),
            builtin::RangeIndex::TOP,
        )
    }
}
