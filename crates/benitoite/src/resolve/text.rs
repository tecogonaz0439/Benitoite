//! 名前の種類と公開の段階の呼び名を診断の型板へ渡す（設計書 02-10「Message language」）。
//! 診断の型板そのものは `diag::codes` の表にある。

pub(super) const PUBLIC: &str = "public";
pub(super) const PACKAGE: &str = "public(package)";
pub(super) const PACKAGE_LEVEL: &str = "`public(package)`";
pub(super) const NON_PUBLIC: &str = "non-public";

pub(super) const TYPE: &str = "a type";
pub(super) const MODULE: &str = "a module";
pub(super) const EFFECT: &str = "an effect";
pub(super) const CONSTRUCTOR: &str = "a constructor";
pub(super) const VALUE: &str = "a value";
pub(super) const TYPE_PARAMETER: &str = "a type parameter";
pub(super) const EFFECT_VARIABLE: &str = "an effect variable";
pub(super) const RANGE_PARAMETER: &str = "a range parameter";
pub(super) const TRAIT: &str = "a trait";
pub(super) const RECORD: &str = "a record";
pub(super) const FUNCTION: &str = "function";
pub(super) const CONSTANT: &str = "constant";
pub(super) const DATA: &str = "type";
pub(super) const ALIAS: &str = "type alias";
pub(super) const RECORD_DECL: &str = "record";
pub(super) const TRAIT_DECL: &str = "trait";
pub(super) const EFFECT_DECL: &str = "effect";
pub(super) const LAMBDA_PARAM: &str = "lambda parameter";
pub(super) const PATTERN_VAR: &str = "pattern variable";
pub(super) const CLAUSE_PARAM: &str = "handler clause parameter";
pub(super) const WITH_VAR: &str = "with binding";
pub(super) const NAMESPACE: &str = "a namespace";

// 注記では冠詞を型板が持つため、種類の名だけを渡す（設計書 02-04「Name lookup」）。
pub(super) const MODULE_NAME: &str = "module";
pub(super) const NAMESPACE_NAME: &str = "namespace";
pub(super) const CONSTRUCTOR_NAME: &str = "constructor";
pub(super) const TYPE_PARAMETER_NAME: &str = "type parameter";
pub(super) const EFFECT_VARIABLE_NAME: &str = "effect variable";
pub(super) const RANGE_PARAMETER_NAME: &str = "range parameter";
pub(super) const VALUE_NAME: &str = "value";

// 構築器の捕捉境界（設計書 02-10「Message language」）。
pub(super) const BUILDER_LAMBDA: &str = "lambda";
pub(super) const BUILDER_LAZY: &str = "lazy";
pub(super) const BUILDER_PARTIAL: &str = "partial application";
pub(super) const BUILDER_CLAUSE: &str = "handler clause";

// 範囲引数の診断で使う種類。
pub(super) const PATH_SCOPE: &str = "path string literal";
pub(super) const ENDPOINT_SCOPE: &str = "host string and port literal pairs";
pub(super) const HOST_SCOPE: &str = "host string literal";
pub(super) const SINGLE_PATH_SCOPE: &str = "exactly one path string literal";
pub(super) const SINGLE_ENDPOINT_SCOPE: &str = "exactly one host string and port literal pair";
pub(super) const SINGLE_HOST_SCOPE: &str = "exactly one host string literal";
pub(super) const SCOPE_PER_RANGE_PARAMETER: &str = "one scope argument per range parameter";
pub(super) const NO_SCOPE_ARGUMENTS: &str = "no scope arguments";
pub(super) const TYPE_ARGUMENTS: &str = "type arguments";
pub(super) const SCOPE_ARGUMENTS: &str = "scope arguments";
// 範囲パラメータの宣言に書く種類の語（`[range R: path]`）。
pub(super) const PATH_KIND: &str = "path";
pub(super) const HOST_KIND: &str = "host";
pub(super) const ENDPOINT_KIND: &str = "endpoint";
