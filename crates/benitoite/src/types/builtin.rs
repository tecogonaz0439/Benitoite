//! 組み込みの型とエフェクトの表（設計書 02-04「Storing standard library source」、01-07「Built-in effects」）。
//! 初期化の後に変更しないので `const` の表にする（02-01「Compiled program and per-run state」）。項目は末尾にだけ加える。

/// 組み込みの型の表の番号。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct BuiltinTypeId(pub u16);

/// 組み込みの型の種類。等値の型と鍵の型の判定（01-06）と、`with` のリソースの判定（01-10）に使う。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuiltinTypeClass {
    /// 基本型（01-04）。`Float` は鍵の型でない
    Basic,
    /// `List`・`Map`・`Set`・`Bytes`。等値かどうかは要素の型で決まる（`Bytes` は常に等値）
    Collection,
    /// 等値を持たない組み込みの不透明型
    Opaque,
    /// リソースの型。不透明型であり、`with` で束縛できる
    Resource,
}

/// 組み込みの型の表の項目。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuiltinTypeDef {
    /// 属する標準ライブラリのモジュールの、`Benitoite` を除いた名前の段。空は `Benitoite` の直下
    pub module: &'static [&'static str],
    pub name: &'static str,
    /// 型引数の個数
    pub arity: u8,
    pub class: BuiltinTypeClass,
}

impl BuiltinTypeId {
    pub const INTEGER: BuiltinTypeId = BuiltinTypeId(0);
    pub const FLOAT: BuiltinTypeId = BuiltinTypeId(1);
    pub const STRING: BuiltinTypeId = BuiltinTypeId(2);
    pub const CHARACTER: BuiltinTypeId = BuiltinTypeId(3);
    pub const BOOLEAN: BuiltinTypeId = BuiltinTypeId(4);
    pub const UNIT: BuiltinTypeId = BuiltinTypeId(5);
    pub const BYTE: BuiltinTypeId = BuiltinTypeId(6);
    pub const DECIMAL: BuiltinTypeId = BuiltinTypeId(7);
    pub const LIST: BuiltinTypeId = BuiltinTypeId(8);
    pub const MAP: BuiltinTypeId = BuiltinTypeId(9);
    pub const SET: BuiltinTypeId = BuiltinTypeId(10);
    pub const BYTES: BuiltinTypeId = BuiltinTypeId(11);
    pub const REFERENCE: BuiltinTypeId = BuiltinTypeId(12);
    pub const LAZY: BuiltinTypeId = BuiltinTypeId(13);
    pub const TASK: BuiltinTypeId = BuiltinTypeId(14);
    pub const TASK_GROUP: BuiltinTypeId = BuiltinTypeId(15);
    pub const IO_ERROR: BuiltinTypeId = BuiltinTypeId(16);
    pub const NETWORK_ERROR: BuiltinTypeId = BuiltinTypeId(17);
    pub const FILE_READER: BuiltinTypeId = BuiltinTypeId(18);
    pub const FILE_WRITER: BuiltinTypeId = BuiltinTypeId(19);
    pub const RANDOM_GENERATOR: BuiltinTypeId = BuiltinTypeId(20);
    pub const REGEX_PATTERN: BuiltinTypeId = BuiltinTypeId(21);
    pub const REGEX_MATCH: BuiltinTypeId = BuiltinTypeId(22);
    pub const HTTP_LISTENER: BuiltinTypeId = BuiltinTypeId(23);
    pub const HTTP_EXCHANGE: BuiltinTypeId = BuiltinTypeId(24);
    pub const INTEGER8: BuiltinTypeId = BuiltinTypeId(25);
    pub const INTEGER16: BuiltinTypeId = BuiltinTypeId(26);
    pub const INTEGER32: BuiltinTypeId = BuiltinTypeId(27);
    pub const UNSIGNED_INTEGER16: BuiltinTypeId = BuiltinTypeId(28);
    pub const UNSIGNED_INTEGER32: BuiltinTypeId = BuiltinTypeId(29);
    pub const UNSIGNED_INTEGER64: BuiltinTypeId = BuiltinTypeId(30);
    pub const FLOAT32: BuiltinTypeId = BuiltinTypeId(31);
    pub const PATH_IN: BuiltinTypeId = BuiltinTypeId(32);
    pub const REQUEST_IN: BuiltinTypeId = BuiltinTypeId(33);
    /// 構成子・等号・鍵・Show・sort を持たない実行ごとの基準。
    pub const PATH_BASES: BuiltinTypeId = BuiltinTypeId(34);

    pub const INTEGER64: BuiltinTypeId = Self::INTEGER;
    pub const FLOAT64: BuiltinTypeId = Self::FLOAT;
    pub const UNSIGNED_INTEGER8: BuiltinTypeId = Self::BYTE;
    pub const UNSIGNED_INTEGER: BuiltinTypeId = Self::UNSIGNED_INTEGER64;

    /// 表の項目。
    pub fn def(self) -> Option<&'static BuiltinTypeDef> {
        BUILTIN_TYPES.get(usize::from(self.0))
    }

    /// 範囲付きの値型として認定する名前の対象の種類。一般の不透明型は含めない。
    pub fn value_kind(self) -> Option<super::scope::Kind> {
        match self {
            Self::PATH_IN => Some(super::scope::Kind::Path),
            Self::REQUEST_IN => Some(super::scope::Kind::Endpoint),
            _ => None,
        }
    }

    /// 数の正の名前とは別に、既存の診断と型の書き出しの表示を保つ。
    pub(crate) fn display_name(self) -> Option<&'static str> {
        NUMBER_TYPE_NAMES
            .iter()
            .find(|names| names.id == self)
            .map(|names| names.display)
            .or_else(|| self.def().map(|def| def.name))
    }
}

/// 組み込みの型の表。位置が番号である。
pub const BUILTIN_TYPES: &[BuiltinTypeDef] = &[
    BuiltinTypeDef {
        module: &["Integer"],
        name: "Integer",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["Float"],
        name: "Float",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["String"],
        name: "String",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["Character"],
        name: "Character",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["Boolean"],
        name: "Boolean",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &[],
        name: "Unit",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["Byte"],
        name: "Byte",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["Decimal"],
        name: "Decimal",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["List"],
        name: "List",
        arity: 1,
        class: BuiltinTypeClass::Collection,
    },
    BuiltinTypeDef {
        module: &["Map"],
        name: "Map",
        arity: 2,
        class: BuiltinTypeClass::Collection,
    },
    BuiltinTypeDef {
        module: &["Set"],
        name: "Set",
        arity: 1,
        class: BuiltinTypeClass::Collection,
    },
    BuiltinTypeDef {
        module: &["Bytes"],
        name: "Bytes",
        arity: 0,
        class: BuiltinTypeClass::Collection,
    },
    BuiltinTypeDef {
        module: &["Reference"],
        name: "Reference",
        arity: 1,
        class: BuiltinTypeClass::Opaque,
    },
    BuiltinTypeDef {
        module: &["Lazy"],
        name: "Lazy",
        arity: 1,
        class: BuiltinTypeClass::Opaque,
    },
    BuiltinTypeDef {
        module: &["Task"],
        name: "Task",
        arity: 1,
        class: BuiltinTypeClass::Opaque,
    },
    BuiltinTypeDef {
        module: &["TaskGroup"],
        name: "TaskGroup",
        arity: 0,
        class: BuiltinTypeClass::Resource,
    },
    BuiltinTypeDef {
        module: &["IOError"],
        name: "IOError",
        arity: 0,
        class: BuiltinTypeClass::Opaque,
    },
    BuiltinTypeDef {
        module: &["NetworkError"],
        name: "NetworkError",
        arity: 0,
        class: BuiltinTypeClass::Opaque,
    },
    BuiltinTypeDef {
        module: &["IO", "File"],
        name: "Reader",
        arity: 0,
        class: BuiltinTypeClass::Resource,
    },
    BuiltinTypeDef {
        module: &["IO", "File"],
        name: "Writer",
        arity: 0,
        class: BuiltinTypeClass::Resource,
    },
    BuiltinTypeDef {
        module: &["IO", "Random"],
        name: "Generator",
        arity: 0,
        class: BuiltinTypeClass::Opaque,
    },
    BuiltinTypeDef {
        module: &["Regex"],
        name: "Pattern",
        arity: 0,
        class: BuiltinTypeClass::Opaque,
    },
    BuiltinTypeDef {
        module: &["Regex"],
        name: "Match",
        arity: 0,
        class: BuiltinTypeClass::Opaque,
    },
    BuiltinTypeDef {
        module: &["Network", "Http"],
        name: "Listener",
        arity: 0,
        class: BuiltinTypeClass::Resource,
    },
    BuiltinTypeDef {
        module: &["Network", "Http"],
        name: "Exchange",
        arity: 0,
        class: BuiltinTypeClass::Resource,
    },
    BuiltinTypeDef {
        module: &["Integer8"],
        name: "Integer8",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["Integer16"],
        name: "Integer16",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["Integer32"],
        name: "Integer32",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["UnsignedInteger16"],
        name: "UnsignedInteger16",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["UnsignedInteger32"],
        name: "UnsignedInteger32",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["UnsignedInteger64"],
        name: "UnsignedInteger64",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["Float32"],
        name: "Float32",
        arity: 0,
        class: BuiltinTypeClass::Basic,
    },
    BuiltinTypeDef {
        module: &["Scope"],
        name: "PathIn",
        arity: 0,
        class: BuiltinTypeClass::Opaque,
    },
    BuiltinTypeDef {
        module: &["Network", "Http"],
        name: "RequestIn",
        arity: 0,
        class: BuiltinTypeClass::Opaque,
    },
    BuiltinTypeDef {
        module: &["Scope"],
        name: "PathBases",
        arity: 0,
        class: BuiltinTypeClass::Opaque,
    },
];

/// 数の正の名前・別名・表示名。型の定義のモジュールは既存の型クラスの実装の所属を保つ。
pub(crate) struct BuiltinTypeNames {
    pub(crate) id: BuiltinTypeId,
    pub(crate) canonical: &'static str,
    pub(crate) aliases: &'static [&'static str],
    pub(crate) display: &'static str,
}

/// 別名にも同じ型の番号を使い、型クラスの実装や値の種類を増やさない。
pub(crate) const NUMBER_TYPE_NAMES: &[BuiltinTypeNames] = &[
    BuiltinTypeNames {
        id: BuiltinTypeId::INTEGER8,
        canonical: "Integer8",
        aliases: &[],
        display: "Integer8",
    },
    BuiltinTypeNames {
        id: BuiltinTypeId::INTEGER16,
        canonical: "Integer16",
        aliases: &[],
        display: "Integer16",
    },
    BuiltinTypeNames {
        id: BuiltinTypeId::INTEGER32,
        canonical: "Integer32",
        aliases: &[],
        display: "Integer32",
    },
    BuiltinTypeNames {
        id: BuiltinTypeId::INTEGER,
        canonical: "Integer64",
        aliases: &["Integer"],
        display: "Integer",
    },
    BuiltinTypeNames {
        id: BuiltinTypeId::BYTE,
        canonical: "UnsignedInteger8",
        aliases: &["Byte"],
        display: "Byte",
    },
    BuiltinTypeNames {
        id: BuiltinTypeId::UNSIGNED_INTEGER16,
        canonical: "UnsignedInteger16",
        aliases: &[],
        display: "UnsignedInteger16",
    },
    BuiltinTypeNames {
        id: BuiltinTypeId::UNSIGNED_INTEGER32,
        canonical: "UnsignedInteger32",
        aliases: &[],
        display: "UnsignedInteger32",
    },
    BuiltinTypeNames {
        id: BuiltinTypeId::UNSIGNED_INTEGER64,
        canonical: "UnsignedInteger64",
        aliases: &["UnsignedInteger"],
        display: "UnsignedInteger64",
    },
    BuiltinTypeNames {
        id: BuiltinTypeId::FLOAT32,
        canonical: "Float32",
        aliases: &[],
        display: "Float32",
    },
    BuiltinTypeNames {
        id: BuiltinTypeId::FLOAT,
        canonical: "Float64",
        aliases: &["Float"],
        display: "Float",
    },
];

/// 標準モジュールに登録する型名。既存の定義にない正の名前と別名を同じ番号へ追加する。
pub(crate) fn builtin_types_in<'a>(
    module: &'a [&'a str],
) -> impl Iterator<Item = (BuiltinTypeId, &'static str)> + 'a {
    let definitions = BUILTIN_TYPES
        .iter()
        .enumerate()
        .filter(move |(_, def)| def.module == module)
        .filter_map(|(index, def)| Some((BuiltinTypeId(u16::try_from(index).ok()?), def.name)));
    let names = NUMBER_TYPE_NAMES.iter().flat_map(move |names| {
        std::iter::once(names.canonical)
            .chain(names.aliases.iter().copied())
            .filter(move |name| {
                module == [*name] && !names.id.def().is_some_and(|def| def.name == *name)
            })
            .map(move |name| (names.id, name))
    });
    definitions.chain(names)
}

/// 組み込みのエフェクトの表の番号。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct BuiltinEffectId(pub u16);

/// 組み込みのエフェクトの表の項目。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuiltinEffectDef {
    /// 宣言したモジュールの、`Benitoite` を除いた名前の段。空は `Benitoite` の直下（`State`）
    pub module: &'static [&'static str],
    pub name: &'static str,
    /// `IO.All` に含むか（01-07「Built-in effects」）
    pub in_io_all: bool,
    /// ソースに宣言があるか。`false` の項目（`State`・`IO.All`）は名前解決が表から束縛を作る
    pub declared_in_source: bool,
}

impl BuiltinEffectId {
    pub const STATE: BuiltinEffectId = BuiltinEffectId(0);
    /// `IO.All`。型検査が宣言の型と型注釈を内部の型に移すときに、`in_io_all` の項目の集合に置き換える。
    /// `EffectSet` には現れない
    pub const IO_ALL: BuiltinEffectId = BuiltinEffectId(1);
    pub const FILE_READ: BuiltinEffectId = BuiltinEffectId(4);
    pub const FILE_WRITE: BuiltinEffectId = BuiltinEffectId(5);
    pub const HTTP_CONNECT: BuiltinEffectId = BuiltinEffectId(12);

    /// 対象の範囲を持つ標準エフェクトの種類。名前解決の後の識別番号だけを認定する。
    pub fn scope_kind(self) -> Option<super::scope::Kind> {
        match self {
            Self::FILE_READ | Self::FILE_WRITE => Some(super::scope::Kind::Path),
            Self::HTTP_CONNECT => Some(super::scope::Kind::Endpoint),
            _ => None,
        }
    }

    /// 表の項目。
    pub fn def(self) -> Option<&'static BuiltinEffectDef> {
        BUILTIN_EFFECTS.get(usize::from(self.0))
    }
}

/// 組み込みのエフェクトを報告・上限の解析・型表示に共通の正規名へ写す。
/// `IO.All` は型表示のために保ち、原子的な契約への混入は呼び出し側が拒否する
/// （設計書 06-01「Non-executing inspection report for main」、02-05「Output」）。
pub fn effect_name(id: BuiltinEffectId) -> Option<String> {
    let definition = id.def()?;
    if definition.module == ["Log"] && definition.name == "Log" {
        return Some("Log".into());
    }
    let module = match definition.module {
        ["IO" | "Network", rest @ ..] if !rest.is_empty() => rest,
        module => module,
    };
    Some(
        module
            .iter()
            .copied()
            .chain(std::iter::once(definition.name))
            .collect::<Vec<_>>()
            .join("."),
    )
}

/// 組み込みのエフェクトの表。位置が番号である。
pub const BUILTIN_EFFECTS: &[BuiltinEffectDef] = &[
    BuiltinEffectDef {
        module: &[],
        name: "State",
        in_io_all: true,
        declared_in_source: false,
    },
    BuiltinEffectDef {
        module: &["IO"],
        name: "All",
        in_io_all: false,
        declared_in_source: false,
    },
    BuiltinEffectDef {
        module: &["IO", "Console"],
        name: "Write",
        in_io_all: true,
        declared_in_source: true,
    },
    BuiltinEffectDef {
        module: &["IO", "Console"],
        name: "Read",
        in_io_all: true,
        declared_in_source: true,
    },
    BuiltinEffectDef {
        module: &["IO", "File"],
        name: "Read",
        in_io_all: true,
        declared_in_source: true,
    },
    BuiltinEffectDef {
        module: &["IO", "File"],
        name: "Write",
        in_io_all: true,
        declared_in_source: true,
    },
    BuiltinEffectDef {
        module: &["IO", "Process"],
        name: "Run",
        in_io_all: true,
        declared_in_source: true,
    },
    BuiltinEffectDef {
        module: &["IO", "Process"],
        name: "Exit",
        in_io_all: true,
        declared_in_source: true,
    },
    BuiltinEffectDef {
        module: &["IO", "Process"],
        name: "Environment",
        in_io_all: true,
        declared_in_source: true,
    },
    BuiltinEffectDef {
        module: &["IO", "Clock"],
        name: "Time",
        in_io_all: true,
        declared_in_source: true,
    },
    BuiltinEffectDef {
        module: &["IO", "Random"],
        name: "Generate",
        in_io_all: true,
        declared_in_source: true,
    },
    BuiltinEffectDef {
        module: &["Network", "Http"],
        name: "Listen",
        in_io_all: false,
        declared_in_source: true,
    },
    BuiltinEffectDef {
        module: &["Network", "Http"],
        name: "Connect",
        in_io_all: false,
        declared_in_source: true,
    },
    BuiltinEffectDef {
        module: &["Assert"],
        name: "Check",
        in_io_all: false,
        declared_in_source: true,
    },
    BuiltinEffectDef {
        module: &["Log"],
        name: "Log",
        in_io_all: false,
        declared_in_source: true,
    },
];

/// モジュールの名前の段（`Benitoite` を除く）と名前から、組み込みの型を引く。
pub fn find_builtin_type(module: &[&str], name: &str) -> Option<BuiltinTypeId> {
    builtin_types_in(module).find_map(|(id, candidate)| (candidate == name).then_some(id))
}

/// モジュールの名前の段（`Benitoite` を除く）と名前から、組み込みのエフェクトを引く。
/// 標準ライブラリのソースで宣言したエフェクトを `EffectName::Builtin` にするときに使う。
pub fn find_builtin_effect(module: &[&str], name: &str) -> Option<BuiltinEffectId> {
    let index = BUILTIN_EFFECTS
        .iter()
        .position(|d| d.module == module && d.name == name)?;
    u16::try_from(index).ok().map(BuiltinEffectId)
}

/// ソースに一般のパラメータ付き effect 宣言を追加せずに提供する標準の失敗宣言。
/// 名前解決・型検査・Skill の生成が同じ表を読む。
#[derive(Clone, Copy)]
pub struct FailureDeclaration {
    pub module: &'static str,
    pub effect: &'static str,
    pub operation: &'static str,
}

/// 型付きの非再開の失敗。prelude へは公開しない。
pub const FAILURE: FailureDeclaration = FailureDeclaration {
    module: "Failure",
    effect: "Fail",
    operation: "raise",
};

impl FailureDeclaration {
    /// 型引数は戻り値 T、固定するエラー型 E の順である。
    pub fn scheme(self) -> super::Scheme {
        let mut effects = super::EffectSet::empty();
        effects.insert_failure(super::Ty::Param(1));
        super::Scheme {
            param_names: vec!["error".into()],
            type_params: ["T", "E"]
                .into_iter()
                .map(|name| super::TypeParamInfo {
                    name: name.into(),
                    kind: super::ParamKind::Value,
                    builtin: None,
                })
                .collect(),
            effect_params: vec![],
            no_fail: vec![],
            class_constraints: vec![],
            params: vec![super::Ty::Param(1)],
            ret: super::Ty::Param(0),
            effects,
            wrote_io_all: false,
        }
    }
}

/// 型の添字。範囲変数を置いてよいのは、標準署名と、範囲パラメータを宣言した利用者の関数・
/// 型の別名・型クラスと `implement` のメソッド・エフェクトの操作の内側だけである
/// （設計書 02-05「Representation of types and effects」）。呼び出しの具体化の後に残ってよいのは呼出し元が
/// 宣言した範囲パラメータの変数だけで、実行の段へは呼出し元の具体化で閉じた範囲だけを渡す。
/// ハンドラの節が束縛する範囲パラメータは、節に固有の剛な範囲の変数として `Clause` に持つ。
/// これは宣言の中の番号を持つ変数ではなく、節の本体を全ての閉じた範囲の具体化について
/// 一度に検査するための印である（設計書 01-06「Typing effect declarations and handlers (first release)」）。
/// Top以外を不変の共有データとして保持し、型を複写しても添字の内容は変わらない。
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct RangeIndex(Option<std::sync::Arc<Index>>);

#[derive(PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
enum Index {
    Fixed(super::scope::expr::RangeExpr),
    Var(u32),
    /// ハンドラの節が束縛した範囲パラメータ。節のノードと宣言順の番号と種類で同一性を決める。
    Clause {
        clause: crate::base::NodeId,
        index: u32,
        kind: super::scope::Kind,
    },
}

impl RangeIndex {
    /// 範囲を省略した既存の型を構築する際にも明示する Top。割り当てを要しない。
    pub const TOP: Self = Self(None);

    /// 閉じた範囲を持つ不変の添字を作る。Top は同じ一つの表現にそろえる。
    pub fn fixed(range: super::scope::Range) -> Self {
        Self::fixed_expr(super::scope::expr::RangeExpr::Absolute(range))
    }

    /// 範囲の式を保持する。Top は割り当てのない一つの表現にそろえる。
    pub fn fixed_expr(range: super::scope::expr::RangeExpr) -> Self {
        if range == super::scope::expr::RangeExpr::TOP {
            Self::TOP
        } else {
            Self(Some(std::sync::Arc::new(Index::Fixed(range))))
        }
    }

    /// 標準署名の中の範囲変数を、その宣言の中の番号で指す。
    pub fn var(index: u32) -> Self {
        Self(Some(std::sync::Arc::new(Index::Var(index))))
    }

    /// ハンドラの節が束縛した範囲パラメータを、節に固有の剛な範囲の変数として指す。
    /// 節の本体を全ての閉じた範囲の具体化について検査するので、この添字は閉じた範囲へは
    /// 具体化されない。Top の原子がこれを覆うのは、今閉じる節として渡した
    /// `covers_at_clause_boundary` の境界の比較だけである（`covers` を参照）。
    pub fn clause_var(clause: crate::base::NodeId, index: u32, kind: super::scope::Kind) -> Self {
        Self(Some(std::sync::Arc::new(Index::Clause {
            clause,
            index,
            kind,
        })))
    }

    /// 閉じた添字の範囲。範囲変数の場合は値を返さない。
    pub fn range(&self) -> Option<&super::scope::expr::RangeExpr> {
        match self.0.as_deref() {
            None => Some(&super::scope::expr::RangeExpr::TOP),
            Some(Index::Fixed(r)) => Some(r),
            Some(Index::Var(_) | Index::Clause { .. }) => None,
        }
    }

    /// 絶対形だけを取り出す。起点付き・secrets・開いた添字は値を返さない。
    pub fn absolute_range(&self) -> Option<&super::scope::Range> {
        match self.range()? {
            super::scope::expr::RangeExpr::Absolute(range) => Some(range),
            super::scope::expr::RangeExpr::Based(..) | super::scope::expr::RangeExpr::Secrets => {
                None
            }
        }
    }

    /// 範囲変数の番号が、その宣言が置いた範囲の個数より小さいかを調べる。
    /// 範囲変数を置いてよいのは、標準署名と、範囲パラメータを宣言した利用者の関数・型の別名の
    /// 内側だけである（設計書 02-05「Representation of types and effects」）。呼び出しの具体化の後に残ってよいのは
    /// 呼出し元が宣言した範囲パラメータの変数だけなので、実行の段へ渡す型では個数 0 を用いて
    /// 範囲が閉じていることを検査する。節に固有の剛な範囲の変数は、その変数の現れる節の本体の
    /// 中では常に束縛されている。節の外への漏れは、型の単一化が値の型の範囲の添字・関数型の
    /// 潜在効果の原子・効果の変数へ流れる失敗の型を節の文脈と比べて断る
    /// （`typeck::solve::Solver::restrict_clauses`・`propagate_effects`）。ハンドラの結果の
    /// 型に残る漏れは、`typeck::effects::handle::recheck` が重ねて断る。
    pub fn vars_in(&self, count: u32) -> bool {
        match self.0.as_deref() {
            None | Some(Index::Fixed(_)) | Some(Index::Clause { .. }) => true,
            Some(Index::Var(i)) => *i < count,
        }
    }

    /// 署名の範囲変数を同時に具体化する。不足する番号は変数のまま保持する。
    /// 呼び出し側は具体化後の `vars_in(0)` を検査する。
    pub fn instantiate(&self, ranges: &[super::scope::expr::RangeExpr]) -> Self {
        match self.0.as_deref() {
            None | Some(Index::Fixed(_) | Index::Clause { .. }) => self.clone(),
            Some(Index::Var(i)) => usize::try_from(*i)
                .ok()
                .and_then(|i| ranges.get(i))
                .map_or_else(|| self.clone(), |r| Self::fixed_expr(r.clone())),
        }
    }

    /// 署名の範囲変数を、開いた列の対応する要素へ置き換える。列の外の番号は None。
    pub fn instantiate_indices(&self, ranges: &[Self]) -> Option<Self> {
        match self.0.as_deref() {
            None | Some(Index::Fixed(_) | Index::Clause { .. }) => Some(self.clone()),
            Some(Index::Var(i)) => usize::try_from(*i)
                .ok()
                .and_then(|i| ranges.get(i))
                .cloned(),
        }
    }

    /// 範囲の変数なら宣言内の番号を返す。節に固有の剛な範囲の変数は、宣言の中の番号を
    /// 持たないので返さない。
    pub fn variable(&self) -> Option<u32> {
        match self.0.as_deref() {
            Some(Index::Var(i)) => Some(*i),
            None | Some(Index::Fixed(_) | Index::Clause { .. }) => None,
        }
    }

    /// 節に固有の剛な範囲の変数なら、節のノード・宣言順の番号・種類を返す。
    pub fn clause_variable(&self) -> Option<(crate::base::NodeId, u32, super::scope::Kind)> {
        match self.0.as_deref() {
            Some(Index::Clause {
                clause,
                index,
                kind,
            }) => Some((*clause, *index, *kind)),
            None | Some(Index::Fixed(_) | Index::Var(_)) => None,
        }
    }

    /// 通常の被覆を比べる。Top は、同名の閉じた範囲を覆う。宣言した範囲の変数も、節が
    /// 束縛した剛な範囲の変数も Top は覆わない（構造上の所属だけで比べる）。同じ番号の
    /// 範囲変数どうし、同じ節の同じ番号の剛な範囲の変数どうしは互いに覆う。節の変数を
    /// 覆えるのは、今閉じる節だけを渡す `covers_at_clause_boundary` である
    /// （設計書 01-06「Effect subsumption」。Lean の `Atom.Covers`）。
    pub fn covers(&self, inner: &Self) -> bool {
        match (self.0.as_deref(), inner.0.as_deref()) {
            (None, None) => true,
            (None, Some(Index::Fixed(_))) => true,
            (None, Some(Index::Var(_) | Index::Clause { .. })) => false,
            (Some(Index::Fixed(outer)), Some(Index::Fixed(inner))) => outer.covers(inner),
            (Some(Index::Var(outer)), Some(Index::Var(inner))) => outer == inner,
            (
                Some(Index::Clause {
                    clause: outer_clause,
                    index: outer_index,
                    ..
                }),
                Some(Index::Clause {
                    clause: inner_clause,
                    index: inner_index,
                    ..
                }),
            ) => outer_clause == inner_clause && outer_index == inner_index,
            (
                Some(Index::Fixed(_) | Index::Var(_) | Index::Clause { .. }),
                Some(Index::Fixed(_) | Index::Var(_) | Index::Clause { .. }),
            ) => false,
            (Some(Index::Fixed(_) | Index::Var(_) | Index::Clause { .. }), None) => false,
        }
    }

    /// 節の境界の被覆を比べる（Lean の `ClauseCoverage.AtomCovers`）。通常の被覆に加え、
    /// Top が `closing` に含まれる節の剛な範囲の変数を覆う。`closing` は今閉じる節の
    /// ノードだけを持つ。閉じていない外側の節の範囲変数と、宣言した範囲の変数は覆わない
    /// （設計書 01-06「Typing effect declarations and handlers (first release)」）。
    pub fn covers_at_clause_boundary(&self, inner: &Self, closing: &[crate::base::NodeId]) -> bool {
        if self.covers(inner) {
            return true;
        }
        match (self.0.as_deref(), inner.0.as_deref()) {
            (None, Some(Index::Clause { clause, .. })) => closing.contains(clause),
            _ => false,
        }
    }

    /// 名前に続ける添字の表示。名前の表を持たない読者の形であり、範囲変数は
    /// 名前を引けないので `[_]` と示す。
    pub fn suffix(&self) -> String {
        self.suffix_in(&[], &[])
    }

    /// 範囲変数を宣言の名前で表示する。`names` は表示している宣言の範囲パラメータ、
    /// `clauses` は同じ本体のハンドラの節が束縛した範囲パラメータである。節の変数が
    /// 外の宣言かほかの節の範囲パラメータと同じ名前なら、節の操作の名前を添えて区別する。
    /// 名前を引けない範囲変数は `[_]` と示し、内部の番号を出さない（設計書 02-10「Displaying types」）。
    pub fn suffix_in(&self, names: &[String], clauses: &[super::ClauseRangeNames]) -> String {
        match self.range() {
            Some(range) if range == &super::scope::expr::RangeExpr::TOP => String::new(),
            Some(range) => range.suffix(),
            None => format!("[{}]", self.range_variable_name(names, clauses)),
        }
    }

    /// 型の表示と機械向けの診断が同じ宣言名を使えるよう、注記の文にする前の名前を返す
    /// （設計書 02-10「Displaying types」「JSON format」）。
    pub(crate) fn range_variable_name(
        &self,
        names: &[String],
        clauses: &[super::ClauseRangeNames],
    ) -> super::RangeVariableName {
        let (name, operation) = match self.0.as_deref() {
            Some(Index::Var(i)) => usize::try_from(*i)
                .ok()
                .and_then(|index| names.get(index))
                .map_or((super::text::UNKNOWN_RANGE_VARIABLE, None), |name| {
                    (name.as_str(), None)
                }),
            Some(Index::Clause {
                clause, index: i, ..
            }) => {
                let found = clauses
                    .iter()
                    .find(|entry| entry.clause == *clause)
                    .and_then(|entry| {
                        usize::try_from(*i)
                            .ok()
                            .and_then(|position| entry.params.get(position))
                            .map(|name| (entry, name))
                    });
                match found {
                    None => (super::text::UNKNOWN_RANGE_VARIABLE, None),
                    Some((entry, name)) => {
                        let shared = names.contains(name)
                            || clauses.iter().any(|other| {
                                other.clause != *clause && other.params.contains(name)
                            });
                        (name.as_str(), shared.then_some(entry.operation.as_str()))
                    }
                }
            }
            None | Some(Index::Fixed(_)) => (super::text::UNKNOWN_RANGE_VARIABLE, None),
        };
        super::RangeVariableName {
            name: name.to_owned(),
            operation: operation.map(str::to_owned),
        }
    }

    // 共有データも一出現ぶんずつ数える保守的な上限。絶対形の文字列は利用側で加える。
    pub(crate) fn allocation_bytes(&self) -> usize {
        if self.0.is_some() {
            std::mem::size_of::<Index>()
                .saturating_add(std::mem::size_of::<[usize; 2]>())
                .saturating_add(match self.0.as_deref() {
                    Some(Index::Fixed(super::scope::expr::RangeExpr::Based(_, pattern))) => {
                        pattern.stem().parts().iter().fold(0usize, |bytes, part| {
                            bytes
                                .saturating_add(std::mem::size_of::<String>())
                                .saturating_add(part.len())
                        })
                    }
                    _ => 0,
                })
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    // 固定した試験の入力の解析に失敗したら、試験を失敗させる（AGENTS.md「#[allow] を書いてよい箇所」）。
    #![allow(clippy::unwrap_used)]

    use super::RangeIndex;
    use crate::base::NodeId;
    use crate::types::scope::expr::{PathBase, RangeExpr};
    use crate::types::scope::{HostPattern, Kind, PathPattern, Range};

    #[test]
    fn fixed_absolute_round_trips() {
        for range in [
            Range::Top,
            Range::Path(PathPattern::parse("/data/**").unwrap()),
            Range::Host(HostPattern::parse("example.com").unwrap()),
        ] {
            let index = RangeIndex::fixed(range.clone());
            assert_eq!(index.absolute_range(), Some(&range));
            assert_eq!(index.range(), Some(&RangeExpr::Absolute(range)));
        }
        assert_eq!(RangeIndex::fixed(Range::Top), RangeIndex::TOP);
        assert_eq!(RangeIndex::fixed_expr(RangeExpr::TOP), RangeIndex::TOP);
        for expr in [
            RangeExpr::Based(PathBase::Cwd, PathPattern::parse("/data/**").unwrap()),
            RangeExpr::Secrets,
        ] {
            let index = RangeIndex::fixed_expr(expr.clone());
            assert_eq!(index.absolute_range(), None);
            assert_eq!(index.range(), Some(&expr));
            assert_eq!(RangeIndex::var(0).instantiate(&[expr]), index);
        }
        assert_eq!(RangeIndex::var(0).absolute_range(), None);
        assert_eq!(RangeIndex::var(0).instantiate(&[]), RangeIndex::var(0));
        assert_eq!(
            RangeIndex::clause_var(NodeId(1), 0, Kind::Path).absolute_range(),
            None
        );
    }

    #[test]
    fn fixed_expr_covers_follows_range_expr() {
        let tree = PathPattern::parse("/data/**").unwrap();
        let leaf = PathPattern::parse("/data/input").unwrap();
        let cwd_tree = RangeExpr::Based(PathBase::Cwd, tree.clone());
        let cwd_leaf = RangeExpr::Based(PathBase::Cwd, leaf.clone());
        let home_leaf = RangeExpr::Based(PathBase::Home, leaf.clone());
        for (name, outer, inner, expected) in [
            // Lean: RangeIx.Covers / RangeExpr.Covers（同じ起点の被覆）。
            (
                "same_base_tree_leaf",
                cwd_tree.clone(),
                cwd_leaf.clone(),
                true,
            ),
            // Lean: RangeIx.Covers / RangeExpr.Covers（被覆の逆向きは拒否）。
            (
                "same_base_leaf_tree",
                cwd_leaf.clone(),
                cwd_tree.clone(),
                false,
            ),
            // Lean: RangeIx.Covers / RangeExpr.Covers（起点の違いは拒否）。
            ("different_base", cwd_tree.clone(), home_leaf, false),
            // Lean: RangeIx.Covers / RangeExpr.Covers（絶対形との混在は拒否）。
            (
                "based_absolute",
                cwd_tree.clone(),
                RangeExpr::Absolute(Range::Path(leaf)),
                false,
            ),
            // Lean: RangeIx.Covers / RangeExpr.top_covers。
            ("top_based", RangeExpr::TOP, cwd_leaf.clone(), true),
            // Lean: RangeIx.Covers / RangeExpr.Covers（狭い式は Top を覆わない）。
            ("based_top", cwd_tree.clone(), RangeExpr::TOP, false),
            // Lean: RangeIx.Covers / RangeExpr.Covers（secrets の同一性）。
            ("secrets_same", RangeExpr::Secrets, RangeExpr::Secrets, true),
            // Lean: RangeIx.Covers / RangeExpr.Covers（secrets と起点付きは別）。
            ("secrets_based", RangeExpr::Secrets, cwd_leaf, false),
        ] {
            assert_eq!(outer.covers(&inner), expected, "{name}");
            assert_eq!(
                RangeIndex::fixed_expr(outer).covers(&RangeIndex::fixed_expr(inner)),
                expected,
                "{name}"
            );
        }
        let clause = RangeIndex::clause_var(NodeId(1), 0, Kind::Path);
        for (name, outer, inner, expected) in [
            // Lean: RangeIx.Covers（rvar の同じ番号）。
            ("var_same", RangeIndex::var(0), RangeIndex::var(0), true),
            // Lean: RangeIx.Covers（rvar の異なる番号）。
            (
                "var_different",
                RangeIndex::var(0),
                RangeIndex::var(1),
                false,
            ),
            // Lean: RangeIx.Covers（fixed は rvar を覆わない）。
            ("top_var", RangeIndex::TOP, RangeIndex::var(0), false),
            // Lean: RangeIx.Covers（rvar は fixed を覆わない）。
            (
                "var_fixed",
                RangeIndex::var(0),
                RangeIndex::fixed_expr(cwd_tree),
                false,
            ),
            // Lean: Surface.ClauseCoverage.AtomCovers（剛な変数の同一性）。
            ("clause_same", clause.clone(), clause.clone(), true),
            // Lean: Surface.ClauseCoverage.AtomCovers（節の違い）。
            (
                "clause_different",
                clause.clone(),
                RangeIndex::clause_var(NodeId(2), 0, Kind::Path),
                false,
            ),
            // Lean: Surface.ClauseCoverage.AtomCovers（番号の違い）。
            (
                "clause_index_different",
                clause.clone(),
                RangeIndex::clause_var(NodeId(1), 1, Kind::Path),
                false,
            ),
            // Lean: Atom.Covers（通常の境界の Top は剛な変数を覆わない）。
            ("top_clause", RangeIndex::TOP, clause.clone(), false),
        ] {
            assert_eq!(outer.covers(&inner), expected, "{name}");
        }
        assert!(RangeIndex::TOP.covers_at_clause_boundary(&clause, &[NodeId(1)]));
        assert!(!RangeIndex::TOP.covers_at_clause_boundary(&clause, &[NodeId(2)]));
    }
}
