//! 組み込みの関数の型と構成子のタグ（設計書 02-08「Value representation」）。

use super::{BuiltinId, Capability, builtin_decl, lookup_builtin};
use crate::base::parameter_names;

/// 標準ライブラリのソースで宣言した型の構成子のタグ（設計書 02-08「Value representation」）。
/// 標準ライブラリのソースの構成子の宣言の順であり、テストがソースと一致することを確かめる。
pub mod tags {
    /// `Option.Some`
    pub const OPTION_SOME: u32 = 0;
    /// `Option.None`
    pub const OPTION_NONE: u32 = 1;
    /// `Result.Ok`
    pub const RESULT_OK: u32 = 0;
    /// `Result.Error`
    pub const RESULT_ERROR: u32 = 1;
    /// `Scope.ScopeError.InvalidPattern`
    pub const SCOPE_ERROR_INVALID_PATTERN: u32 = 0;
    /// `Scope.ScopeError.InvalidTarget`
    pub const SCOPE_ERROR_INVALID_TARGET: u32 = 1;
    /// `Scope.ScopeError.InvalidPortRange`
    pub const SCOPE_ERROR_INVALID_PORT_RANGE: u32 = 2;
    /// `Scope.ScopeError.InvalidPort`
    pub const SCOPE_ERROR_INVALID_PORT: u32 = 3;
    /// `Scope.ScopeError.OutsideScope`
    pub const SCOPE_ERROR_OUTSIDE_SCOPE: u32 = 4;
    /// `Scope.ScopeError.PortOutsideScope`
    pub const SCOPE_ERROR_PORT_OUTSIDE_SCOPE: u32 = 5;
    /// `Scope.AtDetail`
    pub const SCOPE_AT_DETAIL: u32 = 0;
    /// `Scope.AtInput.Text`
    pub const SCOPE_AT_INPUT_TEXT: u32 = 0;
    /// `Scope.AtInput.Pattern`
    pub const SCOPE_AT_INPUT_PATTERN: u32 = 1;
    /// `Scope.PathBase.Root`
    pub const SCOPE_PATH_BASE_ROOT: u32 = 0;
    /// `Scope.PathBase.Cwd`
    pub const SCOPE_PATH_BASE_CWD: u32 = 1;
    /// `Scope.PathBase.Home`
    pub const SCOPE_PATH_BASE_HOME: u32 = 2;
    /// `Scope.PathBase.Work`
    pub const SCOPE_PATH_BASE_WORK: u32 = 3;
    /// `Scope.PathBase.Tmp`
    pub const SCOPE_PATH_BASE_TMP: u32 = 4;
    /// `Scope.AtFailure.Unbound`
    pub const SCOPE_AT_FAILURE_UNBOUND: u32 = 0;
    /// `Scope.AtFailure.SecretsUnbound`
    pub const SCOPE_AT_FAILURE_SECRETS_UNBOUND: u32 = 1;
    /// `Scope.AtFailure.InvalidPattern`
    pub const SCOPE_AT_FAILURE_INVALID_PATTERN: u32 = 2;
    /// `Scope.AtFailure.InvalidTarget`
    pub const SCOPE_AT_FAILURE_INVALID_TARGET: u32 = 3;
    /// `Scope.AtFailure.DynamicCondition`
    pub const SCOPE_AT_FAILURE_DYNAMIC_CONDITION: u32 = 4;
    /// `Scope.AtFailure.StaticIndex`
    pub const SCOPE_AT_FAILURE_STATIC_INDEX: u32 = 5;
    /// `Scope.RangeExpression.Absolute`
    pub const SCOPE_RANGE_EXPRESSION_ABSOLUTE: u32 = 0;
    /// `Scope.RangeExpression.Based`
    pub const SCOPE_RANGE_EXPRESSION_BASED: u32 = 1;
    /// `Scope.RangeExpression.Secrets`
    pub const SCOPE_RANGE_EXPRESSION_SECRETS: u32 = 2;
    /// `Scope.TargetInput.Absolute`
    pub const SCOPE_TARGET_INPUT_ABSOLUTE: u32 = 0;
    /// `Scope.TargetInput.RelativePath`
    pub const SCOPE_TARGET_INPUT_RELATIVE_PATH: u32 = 1;
    /// `Scope.TargetInput.HomePath`
    pub const SCOPE_TARGET_INPUT_HOME_PATH: u32 = 2;
    /// `Scope.RangeAtom.Top`
    pub const SCOPE_RANGE_ATOM_TOP: u32 = 0;
    /// `Scope.RangeAtom.Path`
    pub const SCOPE_RANGE_ATOM_PATH: u32 = 1;
    /// `Scope.RangeAtom.Host`
    pub const SCOPE_RANGE_ATOM_HOST: u32 = 2;
    /// `Scope.RangeAtom.Endpoint`
    pub const SCOPE_RANGE_ATOM_ENDPOINT: u32 = 3;
    /// `Scope.Target.Path`
    pub const SCOPE_TARGET_PATH: u32 = 0;
    /// `Scope.Target.Host`
    pub const SCOPE_TARGET_HOST: u32 = 1;
    /// `Scope.Target.Endpoint`
    pub const SCOPE_TARGET_ENDPOINT: u32 = 2;
    /// `Scope.PathPattern.Exact`
    pub const SCOPE_PATH_PATTERN_EXACT: u32 = 0;
    /// `Scope.PathPattern.Tree`
    pub const SCOPE_PATH_PATTERN_TREE: u32 = 1;
    /// `Scope.NamePattern.Exact`
    pub const SCOPE_NAME_PATTERN_EXACT: u32 = 0;
    /// `Scope.NamePattern.One`
    pub const SCOPE_NAME_PATTERN_ONE: u32 = 1;
    /// `Scope.NamePattern.Many`
    pub const SCOPE_NAME_PATTERN_MANY: u32 = 2;
    /// `Scope.IPFamily.V4`
    pub const SCOPE_IPFAMILY_V4: u32 = 0;
    /// `Scope.IPFamily.V6`
    pub const SCOPE_IPFAMILY_V6: u32 = 1;
    /// `Scope.IPAddress`
    pub const SCOPE_IPADDRESS: u32 = 0;
    /// `Scope.CIDR`
    pub const SCOPE_CIDR: u32 = 0;
    /// `Scope.IPPattern.Exact`
    pub const SCOPE_IPPATTERN_EXACT: u32 = 0;
    /// `Scope.IPPattern.CIDR`
    pub const SCOPE_IPPATTERN_CIDR: u32 = 1;
    /// `Scope.HostTarget.Name`
    pub const SCOPE_HOST_TARGET_NAME: u32 = 0;
    /// `Scope.HostTarget.IP`
    pub const SCOPE_HOST_TARGET_IP: u32 = 1;
    /// `Scope.HostPattern.Name`
    pub const SCOPE_HOST_PATTERN_NAME: u32 = 0;
    /// `Scope.HostPattern.IP`
    pub const SCOPE_HOST_PATTERN_IP: u32 = 1;
    /// `Scope.PortRange`
    pub const SCOPE_PORT_RANGE: u32 = 0;
    /// `Scope.Endpoint`
    pub const SCOPE_ENDPOINT: u32 = 0;
    /// `Scope.EndpointPattern`
    pub const SCOPE_ENDPOINT_PATTERN: u32 = 0;
    /// `Scope.ScopeError.At`
    pub const SCOPE_ERROR_AT: u32 = 6;

    /// `Http.RequestCheckError.InvalidUrl`
    pub const REQUEST_CHECK_ERROR_INVALID_URL: u32 = 0;
    /// `Http.RequestCheckError.Scope`
    pub const REQUEST_CHECK_ERROR_SCOPE: u32 = 1;
    /// `Pair`
    pub const PAIR: u32 = 0;
    /// `Triple`
    pub const TRIPLE: u32 = 0;
    /// `IOErrorKind` の構成子（01-09「Kinds of IO failures」の順）
    pub const IO_ERROR_KIND_NOT_FOUND: u32 = 0;
    pub const IO_ERROR_KIND_PERMISSION_DENIED: u32 = 1;
    pub const IO_ERROR_KIND_ALREADY_EXISTS: u32 = 2;
    pub const IO_ERROR_KIND_IS_DIRECTORY: u32 = 3;
    pub const IO_ERROR_KIND_NOT_DIRECTORY: u32 = 4;
    pub const IO_ERROR_KIND_DIRECTORY_NOT_EMPTY: u32 = 5;
    pub const IO_ERROR_KIND_INVALID_UTF8: u32 = 6;
    pub const IO_ERROR_KIND_INVALID_INPUT: u32 = 7;
    pub const IO_ERROR_KIND_OTHER: u32 = 8;
    /// `RoundingMode` の構成子（01-05「Types defined by the prelude」の順）
    pub const ROUNDING_MODE_HALF_TO_EVEN: u32 = 0;
    pub const ROUNDING_MODE_HALF_AWAY_FROM_ZERO: u32 = 1;
    pub const ROUNDING_MODE_TOWARD_ZERO: u32 = 2;
    pub const ROUNDING_MODE_TOWARD_NEGATIVE_INFINITY: u32 = 3;
    pub const ROUNDING_MODE_TOWARD_POSITIVE_INFINITY: u32 = 4;
    /// レコードの構成子（レコードは構成子が一つの型であり、タグは 0。設計書 02-06「Desugaring」のレコードの構築）
    pub const RECORD: u32 = 0;
    /// `ByteOrder` の構成子（03-06「Bytes and ByteOrder (first release)」の順）
    pub const BYTE_ORDER_BIG_ENDIAN: u32 = 0;
    pub const BYTE_ORDER_LITTLE_ENDIAN: u32 = 1;
    /// `NetworkErrorKind` の構成子（01-09「Kinds of network failures (first release)」の順）
    pub const NETWORK_ERROR_KIND_HOST_NOT_FOUND: u32 = 0;
    pub const NETWORK_ERROR_KIND_CONNECTION_REFUSED: u32 = 1;
    pub const NETWORK_ERROR_KIND_CONNECTION_RESET: u32 = 2;
    pub const NETWORK_ERROR_KIND_TIMED_OUT: u32 = 3;
    pub const NETWORK_ERROR_KIND_ADDRESS_IN_USE: u32 = 4;
    pub const NETWORK_ERROR_KIND_INVALID_HTTP_DATA: u32 = 5;
    pub const NETWORK_ERROR_KIND_INVALID_INPUT: u32 = 6;
    pub const NETWORK_ERROR_KIND_PERMISSION_DENIED: u32 = 7;
    pub const NETWORK_ERROR_KIND_OTHER: u32 = 8;
    /// `File.EntryKind` の構成子（03-07「File」の順）
    pub const FILE_ENTRY_KIND_REGULAR_FILE: u32 = 0;
    pub const FILE_ENTRY_KIND_DIRECTORY: u32 = 1;
    pub const FILE_ENTRY_KIND_SYMBOLIC_LINK: u32 = 2;
    pub const FILE_ENTRY_KIND_OTHER: u32 = 3;
    /// `File.WriteMode` の構成子（03-07「File」の順）
    pub const FILE_WRITE_MODE_REPLACE: u32 = 0;
    pub const FILE_WRITE_MODE_APPEND: u32 = 1;
    /// `Json.Value` の構成子（03-08「Json」の順）
    pub const JSON_VALUE_NULL: u32 = 0;
    pub const JSON_VALUE_BOOLEAN: u32 = 1;
    pub const JSON_VALUE_INTEGER: u32 = 2;
    pub const JSON_VALUE_FLOAT: u32 = 3;
    pub const JSON_VALUE_STRING: u32 = 4;
    pub const JSON_VALUE_ARRAY: u32 = 5;
    pub const JSON_VALUE_OBJECT: u32 = 6;
}

use crate::ir::core_ir::{Intrinsic, OperatorKind};
use crate::ir::lower_ir::ListEnd;
use crate::types::Scheme;
use crate::types::builtin::BuiltinTypeId;

/// 組み込みの表の項目の種類（設計書 02-06「Core IR」）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EntryKind {
    /// 標準ライブラリのソースで `@builtin` を付けて宣言した関数。型はソースの宣言が与える
    Declared,
    /// 組み込みのエフェクトの操作（権限は `Io`）。型はソースの操作の宣言が与える
    EffectOp,
    /// 演算子 `⊕_T`・`neg_T`（01-12）。`=` と `<>` は `Equality`
    Operator {
        op: OperatorKind,
        operand: BuiltinTypeId,
    },
    /// `eq[T]`（`negated` が偽）と `ne[T]`（真）
    Equality { negated: bool },
    /// リストのパターンの内部の項目（02-06「Lowering to decision trees」）
    ListPattern(ListPatternOp),
    /// ソースに名前を持たない文字列補間の `str_T`
    Interpolation { operand: BuiltinTypeId },
    /// 書式付き補間の固定引数の書式化の内部頭。
    Format { operand: BuiltinTypeId },
}

/// リストのパターンの内部の項目（設計書 02-06「Passing lower IR to code generation」）。
/// どれも実行時エラーを起こさない。範囲の外の位置を受け取ったら `Stop::Internal` を返す（判定の木が長さを
/// 確かめてから呼ぶので、型検査を通ったプログラムでは起きない）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ListPatternOp {
    /// `%List.length`: `function[T](List[T]) -> Integer`
    Length,
    /// `%List.getFront`・`%List.getBack`: `function[T](List[T], Integer) -> T`。端から 0 で数えた位置の要素
    Get(ListEnd),
    /// `%List.slice`: `function[T](List[T], Integer, Integer) -> List[T]`。前の n 個と後の m 個を除いた部分
    Slice,
}

/// 演算子の項目（設計書 01-06「Operator typing」、02-07「Translating operators」）。
pub const OPERATORS: &[(OperatorKind, BuiltinTypeId, &str)] = &[
    (OperatorKind::Add, BuiltinTypeId::INTEGER, "%Integer.add"),
    (
        OperatorKind::Sub,
        BuiltinTypeId::INTEGER,
        "%Integer.subtract",
    ),
    (
        OperatorKind::Mul,
        BuiltinTypeId::INTEGER,
        "%Integer.multiply",
    ),
    (OperatorKind::IntDiv, BuiltinTypeId::INTEGER, "%Integer.div"),
    (OperatorKind::Mod, BuiltinTypeId::INTEGER, "%Integer.mod"),
    (OperatorKind::Neg, BuiltinTypeId::INTEGER, "%Integer.negate"),
    (OperatorKind::Lt, BuiltinTypeId::INTEGER, "%Integer.less"),
    (
        OperatorKind::Le,
        BuiltinTypeId::INTEGER,
        "%Integer.lessOrEqual",
    ),
    (OperatorKind::Gt, BuiltinTypeId::INTEGER, "%Integer.greater"),
    (
        OperatorKind::Ge,
        BuiltinTypeId::INTEGER,
        "%Integer.greaterOrEqual",
    ),
    (OperatorKind::Add, BuiltinTypeId::FLOAT, "%Float.add"),
    (OperatorKind::Sub, BuiltinTypeId::FLOAT, "%Float.subtract"),
    (OperatorKind::Mul, BuiltinTypeId::FLOAT, "%Float.multiply"),
    (OperatorKind::Div, BuiltinTypeId::FLOAT, "%Float.divide"),
    (OperatorKind::Neg, BuiltinTypeId::FLOAT, "%Float.negate"),
    (OperatorKind::Lt, BuiltinTypeId::FLOAT, "%Float.less"),
    (OperatorKind::Le, BuiltinTypeId::FLOAT, "%Float.lessOrEqual"),
    (OperatorKind::Gt, BuiltinTypeId::FLOAT, "%Float.greater"),
    (
        OperatorKind::Ge,
        BuiltinTypeId::FLOAT,
        "%Float.greaterOrEqual",
    ),
    (OperatorKind::Add, BuiltinTypeId::DECIMAL, "%Decimal.add"),
    (
        OperatorKind::Sub,
        BuiltinTypeId::DECIMAL,
        "%Decimal.subtract",
    ),
    (
        OperatorKind::Mul,
        BuiltinTypeId::DECIMAL,
        "%Decimal.multiply",
    ),
    (OperatorKind::Div, BuiltinTypeId::DECIMAL, "%Decimal.divide"),
    (OperatorKind::Neg, BuiltinTypeId::DECIMAL, "%Decimal.negate"),
    (OperatorKind::Lt, BuiltinTypeId::DECIMAL, "%Decimal.less"),
    (
        OperatorKind::Le,
        BuiltinTypeId::DECIMAL,
        "%Decimal.lessOrEqual",
    ),
    (OperatorKind::Gt, BuiltinTypeId::DECIMAL, "%Decimal.greater"),
    (
        OperatorKind::Ge,
        BuiltinTypeId::DECIMAL,
        "%Decimal.greaterOrEqual",
    ),
    (OperatorKind::Add, BuiltinTypeId::STRING, "%String.add"),
    (OperatorKind::Lt, BuiltinTypeId::STRING, "%String.less"),
    (
        OperatorKind::Le,
        BuiltinTypeId::STRING,
        "%String.lessOrEqual",
    ),
    (OperatorKind::Gt, BuiltinTypeId::STRING, "%String.greater"),
    (
        OperatorKind::Ge,
        BuiltinTypeId::STRING,
        "%String.greaterOrEqual",
    ),
    (
        OperatorKind::Lt,
        BuiltinTypeId::CHARACTER,
        "%Character.less",
    ),
    (
        OperatorKind::Le,
        BuiltinTypeId::CHARACTER,
        "%Character.lessOrEqual",
    ),
    (
        OperatorKind::Gt,
        BuiltinTypeId::CHARACTER,
        "%Character.greater",
    ),
    (
        OperatorKind::Ge,
        BuiltinTypeId::CHARACTER,
        "%Character.greaterOrEqual",
    ),
    (OperatorKind::Lt, BuiltinTypeId::BYTE, "%Byte.less"),
    (OperatorKind::Le, BuiltinTypeId::BYTE, "%Byte.lessOrEqual"),
    (OperatorKind::Gt, BuiltinTypeId::BYTE, "%Byte.greater"),
    (
        OperatorKind::Ge,
        BuiltinTypeId::BYTE,
        "%Byte.greaterOrEqual",
    ),
    (OperatorKind::Add, BuiltinTypeId::INTEGER8, "%Integer8.add"),
    (
        OperatorKind::Sub,
        BuiltinTypeId::INTEGER8,
        "%Integer8.subtract",
    ),
    (
        OperatorKind::Mul,
        BuiltinTypeId::INTEGER8,
        "%Integer8.multiply",
    ),
    (
        OperatorKind::IntDiv,
        BuiltinTypeId::INTEGER8,
        "%Integer8.div",
    ),
    (OperatorKind::Mod, BuiltinTypeId::INTEGER8, "%Integer8.mod"),
    (
        OperatorKind::Neg,
        BuiltinTypeId::INTEGER8,
        "%Integer8.negate",
    ),
    (
        OperatorKind::Add,
        BuiltinTypeId::INTEGER16,
        "%Integer16.add",
    ),
    (
        OperatorKind::Sub,
        BuiltinTypeId::INTEGER16,
        "%Integer16.subtract",
    ),
    (
        OperatorKind::Mul,
        BuiltinTypeId::INTEGER16,
        "%Integer16.multiply",
    ),
    (
        OperatorKind::IntDiv,
        BuiltinTypeId::INTEGER16,
        "%Integer16.div",
    ),
    (
        OperatorKind::Mod,
        BuiltinTypeId::INTEGER16,
        "%Integer16.mod",
    ),
    (
        OperatorKind::Neg,
        BuiltinTypeId::INTEGER16,
        "%Integer16.negate",
    ),
    (
        OperatorKind::Add,
        BuiltinTypeId::INTEGER32,
        "%Integer32.add",
    ),
    (
        OperatorKind::Sub,
        BuiltinTypeId::INTEGER32,
        "%Integer32.subtract",
    ),
    (
        OperatorKind::Mul,
        BuiltinTypeId::INTEGER32,
        "%Integer32.multiply",
    ),
    (
        OperatorKind::IntDiv,
        BuiltinTypeId::INTEGER32,
        "%Integer32.div",
    ),
    (
        OperatorKind::Mod,
        BuiltinTypeId::INTEGER32,
        "%Integer32.mod",
    ),
    (
        OperatorKind::Neg,
        BuiltinTypeId::INTEGER32,
        "%Integer32.negate",
    ),
    (
        OperatorKind::Add,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        "%UnsignedInteger16.add",
    ),
    (
        OperatorKind::Sub,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        "%UnsignedInteger16.subtract",
    ),
    (
        OperatorKind::Mul,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        "%UnsignedInteger16.multiply",
    ),
    (
        OperatorKind::IntDiv,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        "%UnsignedInteger16.div",
    ),
    (
        OperatorKind::Mod,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        "%UnsignedInteger16.mod",
    ),
    (
        OperatorKind::Add,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        "%UnsignedInteger32.add",
    ),
    (
        OperatorKind::Sub,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        "%UnsignedInteger32.subtract",
    ),
    (
        OperatorKind::Mul,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        "%UnsignedInteger32.multiply",
    ),
    (
        OperatorKind::IntDiv,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        "%UnsignedInteger32.div",
    ),
    (
        OperatorKind::Mod,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        "%UnsignedInteger32.mod",
    ),
    (
        OperatorKind::Add,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        "%UnsignedInteger64.add",
    ),
    (
        OperatorKind::Sub,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        "%UnsignedInteger64.subtract",
    ),
    (
        OperatorKind::Mul,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        "%UnsignedInteger64.multiply",
    ),
    (
        OperatorKind::IntDiv,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        "%UnsignedInteger64.div",
    ),
    (
        OperatorKind::Mod,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        "%UnsignedInteger64.mod",
    ),
    (OperatorKind::Add, BuiltinTypeId::FLOAT32, "%Float32.add"),
    (
        OperatorKind::Sub,
        BuiltinTypeId::FLOAT32,
        "%Float32.subtract",
    ),
    (
        OperatorKind::Mul,
        BuiltinTypeId::FLOAT32,
        "%Float32.multiply",
    ),
    (OperatorKind::Div, BuiltinTypeId::FLOAT32, "%Float32.divide"),
    (OperatorKind::Neg, BuiltinTypeId::FLOAT32, "%Float32.negate"),
    (OperatorKind::Lt, BuiltinTypeId::INTEGER8, "%Integer8.less"),
    (
        OperatorKind::Le,
        BuiltinTypeId::INTEGER8,
        "%Integer8.lessOrEqual",
    ),
    (
        OperatorKind::Gt,
        BuiltinTypeId::INTEGER8,
        "%Integer8.greater",
    ),
    (
        OperatorKind::Ge,
        BuiltinTypeId::INTEGER8,
        "%Integer8.greaterOrEqual",
    ),
    (
        OperatorKind::Lt,
        BuiltinTypeId::INTEGER16,
        "%Integer16.less",
    ),
    (
        OperatorKind::Le,
        BuiltinTypeId::INTEGER16,
        "%Integer16.lessOrEqual",
    ),
    (
        OperatorKind::Gt,
        BuiltinTypeId::INTEGER16,
        "%Integer16.greater",
    ),
    (
        OperatorKind::Ge,
        BuiltinTypeId::INTEGER16,
        "%Integer16.greaterOrEqual",
    ),
    (
        OperatorKind::Lt,
        BuiltinTypeId::INTEGER32,
        "%Integer32.less",
    ),
    (
        OperatorKind::Le,
        BuiltinTypeId::INTEGER32,
        "%Integer32.lessOrEqual",
    ),
    (
        OperatorKind::Gt,
        BuiltinTypeId::INTEGER32,
        "%Integer32.greater",
    ),
    (
        OperatorKind::Ge,
        BuiltinTypeId::INTEGER32,
        "%Integer32.greaterOrEqual",
    ),
    (
        OperatorKind::Lt,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        "%UnsignedInteger16.less",
    ),
    (
        OperatorKind::Le,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        "%UnsignedInteger16.lessOrEqual",
    ),
    (
        OperatorKind::Gt,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        "%UnsignedInteger16.greater",
    ),
    (
        OperatorKind::Ge,
        BuiltinTypeId::UNSIGNED_INTEGER16,
        "%UnsignedInteger16.greaterOrEqual",
    ),
    (
        OperatorKind::Lt,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        "%UnsignedInteger32.less",
    ),
    (
        OperatorKind::Le,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        "%UnsignedInteger32.lessOrEqual",
    ),
    (
        OperatorKind::Gt,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        "%UnsignedInteger32.greater",
    ),
    (
        OperatorKind::Ge,
        BuiltinTypeId::UNSIGNED_INTEGER32,
        "%UnsignedInteger32.greaterOrEqual",
    ),
    (
        OperatorKind::Lt,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        "%UnsignedInteger64.less",
    ),
    (
        OperatorKind::Le,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        "%UnsignedInteger64.lessOrEqual",
    ),
    (
        OperatorKind::Gt,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        "%UnsignedInteger64.greater",
    ),
    (
        OperatorKind::Ge,
        BuiltinTypeId::UNSIGNED_INTEGER64,
        "%UnsignedInteger64.greaterOrEqual",
    ),
    (OperatorKind::Lt, BuiltinTypeId::FLOAT32, "%Float32.less"),
    (
        OperatorKind::Le,
        BuiltinTypeId::FLOAT32,
        "%Float32.lessOrEqual",
    ),
    (OperatorKind::Gt, BuiltinTypeId::FLOAT32, "%Float32.greater"),
    (
        OperatorKind::Ge,
        BuiltinTypeId::FLOAT32,
        "%Float32.greaterOrEqual",
    ),
];

/// `eq[T]` の項目の名前。
pub const EQUALITY: &str = "%eq";
/// `ne[T]` の項目の名前。
pub const INEQUALITY: &str = "%ne";

/// 文字列補間の `str_T` の項目（01-06「Operator typing」の補間の型のうち `String` を除くもの）。
/// ソースに同じ意味の関数があるものはその項目を使い、`Boolean` には内部の項目を置く。
pub const INTERPOLATION: &[(BuiltinTypeId, &str)] = &[
    (BuiltinTypeId::INTEGER, "Integer.toString"),
    (BuiltinTypeId::FLOAT, "Float.toString"),
    (BuiltinTypeId::CHARACTER, "Character.toString"),
    (BuiltinTypeId::BOOLEAN, "%Boolean.toString"),
    (BuiltinTypeId::BYTE, "Byte.toString"),
    (BuiltinTypeId::DECIMAL, "Decimal.toString"),
    (BuiltinTypeId::INTEGER8, "Integer8.toString"),
    (BuiltinTypeId::INTEGER16, "Integer16.toString"),
    (BuiltinTypeId::INTEGER32, "Integer32.toString"),
    (
        BuiltinTypeId::UNSIGNED_INTEGER16,
        "UnsignedInteger16.toString",
    ),
    (
        BuiltinTypeId::UNSIGNED_INTEGER32,
        "UnsignedInteger32.toString",
    ),
    (
        BuiltinTypeId::UNSIGNED_INTEGER64,
        "UnsignedInteger64.toString",
    ),
    (BuiltinTypeId::FLOAT32, "Float32.toString"),
];

/// リストのパターンの内部の項目。
pub const LIST_PATTERN: &[(ListPatternOp, &str)] = &[
    (ListPatternOp::Length, "%List.length"),
    (ListPatternOp::Get(ListEnd::Front), "%List.getFront"),
    (ListPatternOp::Get(ListEnd::Back), "%List.getBack"),
    (ListPatternOp::Slice, "%List.slice"),
];

/// 専用の命令に移す `@builtin` の関数（02-07「Code generation」の `FORCE`・`UPDATE`）。
pub const INTRINSIC_FUNCTIONS: &[(&str, Intrinsic)] = &[
    ("Lazy.force", Intrinsic::Force),
    ("Reference.update", Intrinsic::Update),
];

/// 書式付き補間の14基本型と書式化の内部頭（設計書 02-06「Internal formatting heads」）。
pub const FORMAT: &[(BuiltinTypeId, &str)] = &[
    (BuiltinTypeId::INTEGER, "%Format.Integer"),
    (BuiltinTypeId::INTEGER8, "%Format.Integer8"),
    (BuiltinTypeId::INTEGER16, "%Format.Integer16"),
    (BuiltinTypeId::INTEGER32, "%Format.Integer32"),
    (BuiltinTypeId::BYTE, "%Format.Byte"),
    (
        BuiltinTypeId::UNSIGNED_INTEGER16,
        "%Format.UnsignedInteger16",
    ),
    (
        BuiltinTypeId::UNSIGNED_INTEGER32,
        "%Format.UnsignedInteger32",
    ),
    (
        BuiltinTypeId::UNSIGNED_INTEGER64,
        "%Format.UnsignedInteger64",
    ),
    (BuiltinTypeId::FLOAT, "%Format.Float"),
    (BuiltinTypeId::FLOAT32, "%Format.Float32"),
    (BuiltinTypeId::DECIMAL, "%Format.Decimal"),
    (BuiltinTypeId::STRING, "%Format.String"),
    (BuiltinTypeId::CHARACTER, "%Format.Character"),
    (BuiltinTypeId::BOOLEAN, "%Format.Boolean"),
];

/// 操作の束縛を持たず、実行環境から直接発行する IO（設計書 02-09「Fixing path bases and preparing execution」）。
#[doc(hidden)]
pub const IO_BUILTINS_WITHOUT_OPERATION: &[&str] = &["Benitoite.IO.Process.pathBases"];

/// 項目の種類。発行の表にある IO は `Declared`。名前が `%` から始まる項目は上の定数の表から、`Benitoite.` から始まる項目は `EffectOp`、
/// ほかは `Declared` とする。
pub fn builtin_kind(id: BuiltinId) -> Option<EntryKind> {
    let decl = builtin_decl(id)?;
    if IO_BUILTINS_WITHOUT_OPERATION.contains(&decl.name) {
        return (decl.capability == Capability::Io).then_some(EntryKind::Declared);
    }
    if decl.name.starts_with("Benitoite.") {
        return (decl.capability == Capability::Io).then_some(EntryKind::EffectOp);
    }
    if !decl.name.starts_with('%') {
        return (decl.capability != Capability::Io).then_some(EntryKind::Declared);
    }
    if decl.capability != Capability::Pure {
        return None;
    }
    if let Some(&(op, operand, _)) = OPERATORS.iter().find(|(_, _, name)| *name == decl.name) {
        return Some(EntryKind::Operator { op, operand });
    }
    if decl.name == EQUALITY || decl.name == INEQUALITY {
        return Some(EntryKind::Equality {
            negated: decl.name == INEQUALITY,
        });
    }
    if let Some(&(op, _)) = LIST_PATTERN.iter().find(|(_, name)| *name == decl.name) {
        return Some(EntryKind::ListPattern(op));
    }
    if let Some(&(operand, _)) = FORMAT.iter().find(|(_, name)| *name == decl.name) {
        return Some(EntryKind::Format { operand });
    }
    INTERPOLATION.iter().find_map(|&(operand, name)| {
        (name == decl.name).then_some(EntryKind::Interpolation { operand })
    })
}

/// 専用の命令に移す項目の `Intrinsic`（`Operator`・`Equality` の項目と `INTRINSIC_FUNCTIONS`）。
pub fn builtin_intrinsic(id: BuiltinId) -> Option<Intrinsic> {
    match builtin_kind(id)? {
        EntryKind::Operator { op, operand } => {
            // 新しい幅は通常の呼び出しへ移し、既存の専用命令へ送らない
            // （設計書 02-07「Translating operators」）。
            matches!(
                operand,
                BuiltinTypeId::INTEGER
                    | BuiltinTypeId::FLOAT
                    | BuiltinTypeId::DECIMAL
                    | BuiltinTypeId::STRING
                    | BuiltinTypeId::CHARACTER
                    | BuiltinTypeId::BYTE
            )
            .then_some(Intrinsic::Operator { op, operand })
        }
        EntryKind::Equality { negated: false } => Some(Intrinsic::Eq),
        EntryKind::Equality { negated: true } => Some(Intrinsic::Ne),
        EntryKind::Declared
        | EntryKind::EffectOp
        | EntryKind::ListPattern(_)
        | EntryKind::Interpolation { .. }
        | EntryKind::Format { .. } => {
            let name = builtin_decl(id)?.name;
            INTRINSIC_FUNCTIONS
                .iter()
                .find_map(|&(n, intrinsic)| (n == name).then_some(intrinsic))
        }
    }
}

/// 演算子とオペランドの型から項目を引く（`OPERATORS`）。
pub fn operator_builtin(op: OperatorKind, operand: BuiltinTypeId) -> Option<BuiltinId> {
    let (_, _, name) = OPERATORS
        .iter()
        .find(|(o, t, _)| *o == op && *t == operand)?;
    lookup_builtin(name)
}

/// `eq`（`negated` が偽）か `ne`（真）の項目。
pub fn equality_builtin(negated: bool) -> Option<BuiltinId> {
    lookup_builtin(if negated { INEQUALITY } else { EQUALITY })
}

/// 文字列補間の `str_T` の項目（`INTERPOLATION`）。`String` には `None` を返す（`str_T` を通さない）。
pub fn interpolation_builtin(operand: BuiltinTypeId) -> Option<BuiltinId> {
    let (_, name) = INTERPOLATION.iter().find(|(t, _)| *t == operand)?;
    lookup_builtin(name)
}

/// リストのパターンの内部の項目（`LIST_PATTERN`）。
pub fn list_pattern_builtin(op: ListPatternOp) -> Option<BuiltinId> {
    let (_, name) = LIST_PATTERN.iter().find(|(o, _)| *o == op)?;
    lookup_builtin(name)
}

// 標準ソースには書けない範囲変数を、認定した組み込みの対象位置だけへ入れる。
// 戻り値の型引数の位置と引数の位置を区別し、他の不透明型は書き換えない
// （設計書 02-05「Representation of types and effects」）。
#[derive(Clone, Copy)]
#[doc(hidden)]
pub enum RangePosition {
    Parameter(usize),
    Return,
    ReturnArgument(usize),
}

const FILE_IN_OPERATIONS: &[&str] = &[
    "Benitoite.IO.File.readTextIn",
    "Benitoite.IO.File.readBytesIn",
    "Benitoite.IO.File.writeTextIn",
    "Benitoite.IO.File.appendTextIn",
    "Benitoite.IO.File.writeBytesIn",
    "Benitoite.IO.File.appendBytesIn",
];

#[doc(hidden)]
pub fn builtin_range_positions(id: BuiltinId) -> Option<&'static [(RangePosition, BuiltinTypeId)]> {
    match builtin_decl(id)?.name {
        name if FILE_IN_OPERATIONS.contains(&name) => {
            Some(&[(RangePosition::Parameter(0), BuiltinTypeId::PATH_IN)])
        }
        "Benitoite.Network.Http.sendIn" => {
            Some(&[(RangePosition::Parameter(0), BuiltinTypeId::REQUEST_IN)])
        }
        "Scope.checkPathIn" => Some(&[(RangePosition::ReturnArgument(0), BuiltinTypeId::PATH_IN)]),
        "Scope.checkPathInAt" => {
            Some(&[(RangePosition::ReturnArgument(0), BuiltinTypeId::PATH_IN)])
        }
        "Scope.pathInValue" => Some(&[(RangePosition::Parameter(0), BuiltinTypeId::PATH_IN)]),
        "Scope.widenPathIn" => Some(&[
            (RangePosition::Parameter(0), BuiltinTypeId::PATH_IN),
            (RangePosition::Return, BuiltinTypeId::PATH_IN),
        ]),
        "Http.checkRequestIn" => {
            Some(&[(RangePosition::ReturnArgument(0), BuiltinTypeId::REQUEST_IN)])
        }
        "Http.requestInValue" => Some(&[(RangePosition::Parameter(0), BuiltinTypeId::REQUEST_IN)]),
        "Http.widenRequestIn" => Some(&[
            (RangePosition::Parameter(0), BuiltinTypeId::REQUEST_IN),
            (RangePosition::Return, BuiltinTypeId::REQUEST_IN),
        ]),
        _ => Some(&[]),
    }
}

/// 標準ソースの Top の対象位置に、登録表の範囲変数を入れる。
/// 利用者の宣言や旧 Checked 型をこの経路で変換しない。
pub(crate) fn parameterize_builtin_signature(id: BuiltinId, scheme: &Scheme) -> Option<Scheme> {
    use crate::types::builtin::RangeIndex;
    use crate::types::{Ty, TyCon};
    let positions = builtin_range_positions(id)?;
    let ranges = builtin_range_signature(id)?;
    if positions.len() != ranges.range_count() {
        return None;
    }
    let mut scheme = scheme.clone();
    for (index, (position, expected)) in positions.iter().enumerate() {
        let target = match position {
            RangePosition::Parameter(position) => scheme.params.get_mut(*position)?,
            RangePosition::Return => &mut scheme.ret,
            RangePosition::ReturnArgument(position) => match &mut scheme.ret {
                Ty::Con(TyCon::Adt(_), args, ix) if ix == &RangeIndex::TOP => {
                    args.get_mut(*position)?
                }
                // 標準署名に篩は来ない。来たら表の不整合なので、既存の None で内部診断へ回す。
                Ty::Refined(_) => return None,
                Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => {
                    return None;
                }
            },
        };
        let Ty::Con(TyCon::Builtin(actual), args, ix) = target else {
            return None;
        };
        if actual != expected
            || !args.is_empty()
            || ix != &RangeIndex::TOP
            || actual.value_kind() != ranges.kinds.get(index).copied()
        {
            return None;
        }
        *ix = RangeIndex::var(u32::try_from(index).ok()?);
    }
    if matches!(
        ranges.shape,
        crate::types::signature::IoShape::Single { .. }
    ) {
        let [crate::types::EffectName::Builtin(effect, ix)] = scheme.effects.names.as_mut_slice()
        else {
            return None;
        };
        if ix != &RangeIndex::TOP || effect.scope_kind() != ranges.kinds.first().copied() {
            return None;
        }
        *ix = RangeIndex::var(0);
    }
    Some(scheme)
}

/// 認定した組み込みの項目の範囲の情報。利用者の同じ綴りの名前はこの番号を持たない。
/// 新しい API の登録は宣言と実行本体を追加する枝で行う。
pub fn builtin_range_signature(id: BuiltinId) -> Option<crate::types::signature::RangeSignature> {
    use crate::types::scope::Kind;
    use crate::types::signature::{IoShape, RangeAdmission, RangeSignature};
    let decl = builtin_decl(id)?;
    builtin_kind(id)?;
    let shape = if FILE_IN_OPERATIONS.contains(&decl.name) {
        IoShape::Single {
            kind: Kind::Path,
            position: 0,
        }
    } else if decl.name == "Benitoite.Network.Http.sendIn" {
        IoShape::Single {
            kind: Kind::Endpoint,
            position: 0,
        }
    } else if decl.capability == Capability::Io && decl.name.starts_with("Benitoite.IO.File.") {
        IoShape::TopTargeted(Kind::Path)
    } else if decl.capability == Capability::Io && decl.name == "Benitoite.Network.Http.send" {
        IoShape::TopTargeted(Kind::Endpoint)
    } else {
        IoShape::Untargeted
    };
    let kinds = builtin_range_positions(id)?
        .iter()
        .map(|(_, ty)| ty.value_kind())
        .collect::<Option<Vec<_>>>()?;
    Some(RangeSignature {
        kinds,
        shape,
        admission: match decl.name {
            "Scope.widenPathIn" | "Http.widenRequestIn" => {
                RangeAdmission::Covers { outer: 1, inner: 0 }
            }
            _ => RangeAdmission::Any,
        },
    })
}

/// 標準署名と登録の範囲の情報を照合する。演算子等は範囲の変数を持てない。
pub fn builtin_signature_valid(id: BuiltinId, scheme: &Scheme) -> bool {
    let Some(ranges) = builtin_range_signature(id) else {
        return false;
    };
    let Some(kind) = builtin_kind(id) else {
        return false;
    };
    let Some(decl) = builtin_decl(id) else {
        return false;
    };
    let range_free = match kind {
        EntryKind::Declared | EntryKind::EffectOp => false,
        EntryKind::Operator { .. }
        | EntryKind::Equality { .. }
        | EntryKind::ListPattern(_)
        | EntryKind::Interpolation { .. }
        | EntryKind::Format { .. } => true,
    };
    (!(range_free || decl.name == "Benitoite.IO.Process.exit") || ranges.range_count() == 0)
        && (decl.capability == Capability::Io
            || ranges.shape == crate::types::signature::IoShape::Untargeted)
        && ranges.signature_valid(scheme, kind == EntryKind::EffectOp)
}

/// ソースに宣言のない項目（`Operator`・`Equality`・`ListPattern`・`Interpolation`・`Format`）の宣言の型。
/// `Declared` と `EffectOp` の項目には `None` を返す（型はソースの宣言が与える）。
/// 型パラメータは `T` 一つ（`Equality` は組み込みの制約 `equality` を持つ）か、ない。エフェクトは空集合である。
pub fn builtin_scheme(id: BuiltinId) -> Option<Scheme> {
    use crate::types::{BuiltinConstraint, EffectSet, ParamKind, Ty, TyCon, TypeParamInfo};
    let basic = |id| {
        Ty::Con(
            TyCon::Builtin(id),
            Vec::new(),
            crate::types::builtin::RangeIndex::TOP,
        )
    };
    let integer = basic(BuiltinTypeId::INTEGER);
    let boolean = basic(BuiltinTypeId::BOOLEAN);
    let string = basic(BuiltinTypeId::STRING);
    let list = Ty::Con(
        TyCon::Builtin(BuiltinTypeId::LIST),
        vec![Ty::Param(0)],
        crate::types::builtin::RangeIndex::TOP,
    );
    let mut type_params = Vec::new();
    let (params, ret) = match builtin_kind(id)? {
        EntryKind::Declared | EntryKind::EffectOp => return None,
        EntryKind::Operator { op, operand } => {
            let ty = basic(operand);
            let params = if op == OperatorKind::Neg {
                vec![ty.clone()]
            } else {
                vec![ty.clone(), ty.clone()]
            };
            let ret = if matches!(
                op,
                OperatorKind::Lt | OperatorKind::Le | OperatorKind::Gt | OperatorKind::Ge
            ) {
                boolean
            } else {
                ty
            };
            (params, ret)
        }
        kind @ (EntryKind::Equality { .. } | EntryKind::ListPattern(_)) => {
            type_params.push(TypeParamInfo {
                name: "T".into(),
                kind: ParamKind::Value,
                builtin: if matches!(kind, EntryKind::Equality { .. }) {
                    Some(BuiltinConstraint::Equality)
                } else {
                    None
                },
            });
            match kind {
                EntryKind::Equality { .. } => (vec![Ty::Param(0), Ty::Param(0)], boolean),
                EntryKind::ListPattern(ListPatternOp::Length) => (vec![list], integer),
                EntryKind::ListPattern(ListPatternOp::Get(_)) => {
                    (vec![list, integer], Ty::Param(0))
                }
                EntryKind::ListPattern(ListPatternOp::Slice) => {
                    (vec![list.clone(), integer.clone(), integer], list)
                }
                EntryKind::Declared
                | EntryKind::EffectOp
                | EntryKind::Operator { .. }
                | EntryKind::Interpolation { .. }
                | EntryKind::Format { .. } => return None,
            }
        }
        EntryKind::Interpolation { operand } => (vec![basic(operand)], string),
        EntryKind::Format { operand } => (
            vec![
                basic(operand),
                integer.clone(),
                integer.clone(),
                integer.clone(),
                boolean.clone(),
                boolean,
                integer.clone(),
                integer,
            ],
            string,
        ),
    };
    let param_names = match builtin_kind(id)? {
        EntryKind::Operator {
            op: OperatorKind::Neg,
            ..
        }
        | EntryKind::Interpolation { .. } => vec![parameter_names::VALUE],
        EntryKind::Operator { .. } | EntryKind::Equality { .. } => {
            vec![parameter_names::LEFT, parameter_names::RIGHT]
        }
        EntryKind::ListPattern(ListPatternOp::Length) => vec![parameter_names::XS],
        EntryKind::ListPattern(ListPatternOp::Get(_)) => {
            vec![parameter_names::XS, parameter_names::INDEX]
        }
        EntryKind::ListPattern(ListPatternOp::Slice) => vec![
            parameter_names::XS,
            parameter_names::FRONT,
            parameter_names::BACK,
        ],
        EntryKind::Format { .. } => vec![
            "value",
            "kind",
            "align",
            "sign",
            "alternate",
            "zero",
            "width",
            "precision",
        ],
        EntryKind::Declared | EntryKind::EffectOp => return None,
    };
    let scheme = Scheme {
        no_fail: vec![],
        param_names: param_names.into_iter().map(String::from).collect(),
        type_params,
        effect_params: Vec::new(),
        class_constraints: Vec::new(),
        params,
        ret,
        effects: EffectSet::empty(),
        wrote_io_all: false,
    };
    builtin_signature_valid(id, &scheme).then_some(scheme)
}

/// 精密な型が参照する標準の data と構成子の解決済みの束縛。
pub struct StandardNames {
    pub option: crate::base::BindingId,
    pub some: crate::base::BindingId,
    pub none: crate::base::BindingId,
}

impl StandardNames {
    /// 標準の Option の束縛を引く。未読なら `None`（型検査が不具合として報告する）。
    pub fn from_resolved(resolved: &crate::resolve::ResolveOutput) -> Option<StandardNames> {
        Some(Self {
            option: resolved.stdlib("Benitoite.Option.Option")?,
            some: resolved.stdlib("Benitoite.Option.Some")?,
            none: resolved.stdlib("Benitoite.Option.None")?,
        })
    }
}

/// 表層で書けない構成子の判定と data の欄を含む組込みの署名。
/// 採用する側は、篩を外した基がソースの宣言と一致することを確かめる。
pub fn builtin_precise_scheme(id: BuiltinId, names: &StandardNames) -> Option<Scheme> {
    use crate::types::builtin::RangeIndex;
    use crate::types::refine::{BinderName, ConName, FieldRef, Measure, Pred, Sort, Term, TermVar};
    use crate::types::{EffectSet, ParamKind, Ty, TyCon, TypeParamInfo};

    let tail = match builtin_decl(id)?.name {
        "List.head" => false,
        "List.tail" => true,
        _ => return None,
    };
    let list = Ty::Con(
        TyCon::Builtin(BuiltinTypeId::LIST),
        vec![Ty::Param(0)],
        RangeIndex::TOP,
    );
    let result = Term::Var(TermVar::Bound(0));
    let length = Term::Measure(Measure::ListLength, Box::new(Term::Var(TermVar::Bound(1))));
    let head = Pred::Or(
        Box::new(Pred::Not(Box::new(Pred::ConstructorIs {
            value: result.clone(),
            constructor: ConName::declared(names.none),
        }))),
        Box::new(Pred::Eq(length.clone(), Term::Integer(0))),
    );
    let pred = if tail {
        Pred::and(
            head,
            Pred::Or(
                Box::new(Pred::Not(Box::new(Pred::ConstructorIs {
                    value: result.clone(),
                    constructor: ConName::declared(names.some),
                }))),
                Box::new(Pred::Eq(
                    Term::Measure(
                        Measure::ListLength,
                        Box::new(Term::Field(
                            FieldRef {
                                owner: names.option,
                                constructor: names.some,
                                position: 0,
                                result: Sort::List,
                            },
                            Box::new(result),
                        )),
                    ),
                    Term::Add(Box::new(length), Box::new(Term::Integer(-1))),
                )),
            ),
        )
    } else {
        head
    };
    Some(Scheme {
        param_names: vec![parameter_names::XS.into()],
        type_params: vec![TypeParamInfo {
            name: "T".into(),
            kind: ParamKind::Value,
            builtin: None,
        }],
        effect_params: vec![],
        no_fail: vec![],
        class_constraints: vec![],
        params: vec![list.clone()],
        ret: Ty::refined(
            Ty::Con(
                TyCon::Adt(names.option),
                vec![if tail { list } else { Ty::Param(0) }],
                RangeIndex::TOP,
            ),
            BinderName("result".into()),
            pred,
        ),
        effects: EffectSet::empty(),
        wrote_io_all: false,
    })
}

/// 幅を広げる全域の整数の変換の名前と、引数の型・名前（Lean の
/// `StandardOperatorPrecision.WidenKind`）。`UnsignedInteger64.toInteger` は Option を返すので含めない。
pub const WIDEN_CONVERSIONS: [(&str, BuiltinTypeId, &str); 6] = [
    ("Byte.toInteger", BuiltinTypeId::BYTE, "b"),
    ("Integer8.toInteger", BuiltinTypeId::INTEGER8, "n"),
    ("Integer16.toInteger", BuiltinTypeId::INTEGER16, "n"),
    ("Integer32.toInteger", BuiltinTypeId::INTEGER32, "n"),
    (
        "UnsignedInteger16.toInteger",
        BuiltinTypeId::UNSIGNED_INTEGER16,
        "n",
    ),
    (
        "UnsignedInteger32.toInteger",
        BuiltinTypeId::UNSIGNED_INTEGER32,
        "n",
    ),
];

/// 幅を広げる整数の変換の精密な署名。結果は引数と等しい（`refinement(v: Integer) where v = 引数`。Lean の
/// `StandardOperatorPrecision.Entry.widen` の述語 `.eq (.var 0) (.var 1)`）。
/// 採用する側は、篩を外した基がソースの宣言と一致することを確かめる。
pub fn builtin_widen_scheme(id: BuiltinId) -> Option<Scheme> {
    use crate::types::builtin::RangeIndex;
    use crate::types::refine::{BinderName, Pred, Term, TermVar};
    use crate::types::{EffectSet, Ty, TyCon};

    let name = builtin_decl(id)?.name;
    let &(_, input, param) = WIDEN_CONVERSIONS
        .iter()
        .find(|(candidate, _, _)| *candidate == name)?;
    let basic = |ty| Ty::Con(TyCon::Builtin(ty), vec![], RangeIndex::TOP);
    Some(Scheme {
        param_names: vec![param.into()],
        type_params: vec![],
        effect_params: vec![],
        no_fail: vec![],
        class_constraints: vec![],
        params: vec![basic(input)],
        ret: Ty::refined(
            basic(BuiltinTypeId::INTEGER),
            BinderName("result".into()),
            Pred::Eq(Term::Var(TermVar::Bound(0)), Term::Var(TermVar::Bound(1))),
        ),
        effects: EffectSet::empty(),
        wrote_io_all: false,
    })
}

#[cfg(test)]
mod tests {
    // 登録した項目の番号・権限・宣言の型を、名前解決と脱糖・コード生成が引く契約を確かめる
    // （設計書 02-04「Storing standard library source」）。
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::types::{BuiltinConstraint, EffectSet, ParamKind, Ty, TyCon, TypeParamInfo};

    fn basic(id: BuiltinTypeId) -> Ty {
        Ty::Con(
            TyCon::Builtin(id),
            vec![],
            crate::types::builtin::RangeIndex::TOP,
        )
    }

    // 標準ソースを解決した構成子と本体のタグを照合し、欄を読む側の取り違えを防ぐ。
    #[test]
    fn scope_error_tags_match_declaration_order() {
        use crate::pipeline::{self, CheckOptions};
        use crate::resolve::BindingKind;
        let checked = pipeline::check_text(
            "scope-tags.bnt",
            b"import Benitoite.Unofficial.Scope\n",
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        );
        assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
        let resolved = checked.program.unwrap().resolved;
        for (name, tag) in [
            (
                "Scope.ScopeError.InvalidPattern",
                tags::SCOPE_ERROR_INVALID_PATTERN,
            ),
            (
                "Scope.ScopeError.InvalidTarget",
                tags::SCOPE_ERROR_INVALID_TARGET,
            ),
            (
                "Scope.ScopeError.InvalidPortRange",
                tags::SCOPE_ERROR_INVALID_PORT_RANGE,
            ),
            (
                "Scope.ScopeError.InvalidPort",
                tags::SCOPE_ERROR_INVALID_PORT,
            ),
            (
                "Scope.ScopeError.OutsideScope",
                tags::SCOPE_ERROR_OUTSIDE_SCOPE,
            ),
            (
                "Scope.ScopeError.PortOutsideScope",
                tags::SCOPE_ERROR_PORT_OUTSIDE_SCOPE,
            ),
            ("Scope.AtDetail", tags::SCOPE_AT_DETAIL),
            ("Scope.AtInput.Text", tags::SCOPE_AT_INPUT_TEXT),
            ("Scope.AtInput.Pattern", tags::SCOPE_AT_INPUT_PATTERN),
            ("Scope.PathBase.Root", tags::SCOPE_PATH_BASE_ROOT),
            ("Scope.PathBase.Cwd", tags::SCOPE_PATH_BASE_CWD),
            ("Scope.PathBase.Home", tags::SCOPE_PATH_BASE_HOME),
            ("Scope.PathBase.Work", tags::SCOPE_PATH_BASE_WORK),
            ("Scope.PathBase.Tmp", tags::SCOPE_PATH_BASE_TMP),
            ("Scope.AtFailure.Unbound", tags::SCOPE_AT_FAILURE_UNBOUND),
            (
                "Scope.AtFailure.SecretsUnbound",
                tags::SCOPE_AT_FAILURE_SECRETS_UNBOUND,
            ),
            (
                "Scope.AtFailure.InvalidPattern",
                tags::SCOPE_AT_FAILURE_INVALID_PATTERN,
            ),
            (
                "Scope.AtFailure.InvalidTarget",
                tags::SCOPE_AT_FAILURE_INVALID_TARGET,
            ),
            (
                "Scope.AtFailure.DynamicCondition",
                tags::SCOPE_AT_FAILURE_DYNAMIC_CONDITION,
            ),
            (
                "Scope.AtFailure.StaticIndex",
                tags::SCOPE_AT_FAILURE_STATIC_INDEX,
            ),
            (
                "Scope.RangeExpression.Absolute",
                tags::SCOPE_RANGE_EXPRESSION_ABSOLUTE,
            ),
            (
                "Scope.RangeExpression.Based",
                tags::SCOPE_RANGE_EXPRESSION_BASED,
            ),
            (
                "Scope.RangeExpression.Secrets",
                tags::SCOPE_RANGE_EXPRESSION_SECRETS,
            ),
            (
                "Scope.TargetInput.Absolute",
                tags::SCOPE_TARGET_INPUT_ABSOLUTE,
            ),
            (
                "Scope.TargetInput.RelativePath",
                tags::SCOPE_TARGET_INPUT_RELATIVE_PATH,
            ),
            (
                "Scope.TargetInput.HomePath",
                tags::SCOPE_TARGET_INPUT_HOME_PATH,
            ),
            ("Scope.RangeAtom.Top", tags::SCOPE_RANGE_ATOM_TOP),
            ("Scope.RangeAtom.Path", tags::SCOPE_RANGE_ATOM_PATH),
            ("Scope.RangeAtom.Host", tags::SCOPE_RANGE_ATOM_HOST),
            ("Scope.RangeAtom.Endpoint", tags::SCOPE_RANGE_ATOM_ENDPOINT),
            ("Scope.Target.Path", tags::SCOPE_TARGET_PATH),
            ("Scope.Target.Host", tags::SCOPE_TARGET_HOST),
            ("Scope.Target.Endpoint", tags::SCOPE_TARGET_ENDPOINT),
            ("Scope.PathPattern.Exact", tags::SCOPE_PATH_PATTERN_EXACT),
            ("Scope.PathPattern.Tree", tags::SCOPE_PATH_PATTERN_TREE),
            ("Scope.NamePattern.Exact", tags::SCOPE_NAME_PATTERN_EXACT),
            ("Scope.NamePattern.One", tags::SCOPE_NAME_PATTERN_ONE),
            ("Scope.NamePattern.Many", tags::SCOPE_NAME_PATTERN_MANY),
            ("Scope.IPFamily.V4", tags::SCOPE_IPFAMILY_V4),
            ("Scope.IPFamily.V6", tags::SCOPE_IPFAMILY_V6),
            ("Scope.IPAddress", tags::SCOPE_IPADDRESS),
            ("Scope.CIDR", tags::SCOPE_CIDR),
            ("Scope.IPPattern.Exact", tags::SCOPE_IPPATTERN_EXACT),
            ("Scope.IPPattern.CIDR", tags::SCOPE_IPPATTERN_CIDR),
            ("Scope.HostTarget.Name", tags::SCOPE_HOST_TARGET_NAME),
            ("Scope.HostTarget.IP", tags::SCOPE_HOST_TARGET_IP),
            ("Scope.HostPattern.Name", tags::SCOPE_HOST_PATTERN_NAME),
            ("Scope.HostPattern.IP", tags::SCOPE_HOST_PATTERN_IP),
            ("Scope.PortRange", tags::SCOPE_PORT_RANGE),
            ("Scope.Endpoint", tags::SCOPE_ENDPOINT),
            ("Scope.EndpointPattern", tags::SCOPE_ENDPOINT_PATTERN),
            ("Scope.ScopeError.At", tags::SCOPE_ERROR_AT),
        ] {
            let id = resolved.stdlib(&format!("Benitoite.{name}")).expect(name);
            let kind = resolved.bindings.get(id).unwrap().kind;
            let actual = if let BindingKind::Ctor { tag, .. } = kind {
                Some(tag)
            } else if matches!(kind, BindingKind::Record) {
                Some(tags::RECORD)
            } else {
                None
            };
            assert_eq!(actual, Some(tag), "{name}");
        }
    }

    #[test]
    fn internal_lookup_functions_supply_the_language_types_and_intrinsics() {
        for &(op, operand, name) in OPERATORS {
            let id = operator_builtin(op, operand).unwrap();
            assert_eq!(builtin_decl(id).unwrap().name, name);
            assert_eq!(builtin_kind(id), Some(EntryKind::Operator { op, operand }));
            assert_eq!(
                builtin_intrinsic(id),
                if matches!(
                    operand,
                    BuiltinTypeId::INTEGER8
                        | BuiltinTypeId::INTEGER16
                        | BuiltinTypeId::INTEGER32
                        | BuiltinTypeId::UNSIGNED_INTEGER16
                        | BuiltinTypeId::UNSIGNED_INTEGER32
                        | BuiltinTypeId::UNSIGNED_INTEGER64
                        | BuiltinTypeId::FLOAT32
                ) {
                    None
                } else {
                    Some(Intrinsic::Operator { op, operand })
                }
            );
            let scheme = builtin_scheme(id).unwrap();
            let ty = basic(operand);
            assert_eq!(
                scheme.params,
                if op == OperatorKind::Neg {
                    vec![ty.clone()]
                } else {
                    vec![ty.clone(), ty.clone()]
                }
            );
            assert_eq!(
                scheme.ret,
                if matches!(
                    op,
                    OperatorKind::Lt | OperatorKind::Le | OperatorKind::Gt | OperatorKind::Ge
                ) {
                    basic(BuiltinTypeId::BOOLEAN)
                } else {
                    ty
                }
            );
            assert!(scheme.type_params.is_empty());
        }
        assert!(operator_builtin(OperatorKind::Div, BuiltinTypeId::INTEGER).is_none());
        for (negated, name, intrinsic) in [
            (false, EQUALITY, Intrinsic::Eq),
            (true, INEQUALITY, Intrinsic::Ne),
        ] {
            let id = equality_builtin(negated).unwrap();
            assert_eq!(builtin_decl(id).unwrap().name, name);
            assert_eq!(builtin_intrinsic(id), Some(intrinsic));
            let scheme = builtin_scheme(id).unwrap();
            assert_eq!(
                scheme.type_params,
                vec![TypeParamInfo {
                    name: "T".into(),
                    kind: ParamKind::Value,
                    builtin: Some(BuiltinConstraint::Equality)
                }]
            );
            assert_eq!(scheme.params, vec![Ty::Param(0), Ty::Param(0)]);
            assert_eq!(scheme.ret, basic(BuiltinTypeId::BOOLEAN));
        }
        for &(operand, name) in INTERPOLATION {
            let id = interpolation_builtin(operand).unwrap();
            assert_eq!(builtin_decl(id).unwrap().name, name);
            assert!(builtin_intrinsic(id).is_none());
            if matches!(builtin_kind(id), Some(EntryKind::Interpolation { .. })) {
                let scheme = builtin_scheme(id).unwrap();
                assert_eq!(scheme.params, vec![basic(operand)]);
                assert_eq!(scheme.ret, basic(BuiltinTypeId::STRING));
                assert!(scheme.type_params.is_empty());
            } else {
                assert!(builtin_scheme(id).is_none());
            }
        }
        assert!(interpolation_builtin(BuiltinTypeId::STRING).is_none());
        let list = Ty::Con(
            TyCon::Builtin(BuiltinTypeId::LIST),
            vec![Ty::Param(0)],
            crate::types::builtin::RangeIndex::TOP,
        );
        let integer = basic(BuiltinTypeId::INTEGER);
        for &(op, name) in LIST_PATTERN {
            let id = list_pattern_builtin(op).unwrap();
            assert_eq!(builtin_decl(id).unwrap().name, name);
            assert_eq!(builtin_kind(id), Some(EntryKind::ListPattern(op)));
            assert!(builtin_intrinsic(id).is_none());
            let scheme = builtin_scheme(id).unwrap();
            assert_eq!(
                scheme.type_params,
                vec![TypeParamInfo {
                    name: "T".into(),
                    kind: ParamKind::Value,
                    builtin: None
                }]
            );
            let (params, ret) = match op {
                ListPatternOp::Length => (vec![list.clone()], integer.clone()),
                ListPatternOp::Get(_) => (vec![list.clone(), integer.clone()], Ty::Param(0)),
                ListPatternOp::Slice => (
                    vec![list.clone(), integer.clone(), integer.clone()],
                    list.clone(),
                ),
            };
            assert_eq!(
                (scheme.params, scheme.ret, scheme.effects),
                (params, ret, EffectSet::empty())
            );
        }
        for &(name, intrinsic) in INTRINSIC_FUNCTIONS {
            let id = lookup_builtin(name).unwrap();
            assert_eq!(builtin_intrinsic(id), Some(intrinsic));
            assert!(builtin_scheme(id).is_none());
        }
    }
}
