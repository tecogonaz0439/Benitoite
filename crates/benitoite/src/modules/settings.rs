//! 上限の値の検証と出どころ（設計書 06-01「Options」「Non-executing inspection report for main」）。

use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroU64,
    path::PathBuf,
    sync::Arc,
};

use crate::base::{ModuleId, Span};
use crate::diag::{DiagBuilder, DiagCode, Diagnostic, code_list, extra_text};
use crate::syntax::ast::{HeaderField, HeaderItem, Module};
use crate::syntax::header::{
    LIMIT_FIELDS, LIMITS, MAX_CALL_STACK, PROOF_STEPS, WASM_FUEL, WASM_MEMORY, WASM_TRANSFER,
};

use super::{ModuleKind, text as module_text};

/// 文書例の準備で再利用する、読み込み時に観測した設定のバイト列と不在。
/// 鍵には、診断の表示名ではなく読み込みに使ったパスを保持する。
#[derive(Debug, Default)]
pub(crate) struct ConfigSnapshot {
    pub(crate) files: BTreeMap<PathBuf, Arc<[u8]>>,
    pub(crate) missing: BTreeSet<PathBuf>,
}

/// 設定で指定できる上限の鍵。
pub(crate) enum LimitKey {
    ProofSteps,
    MaxCallStack,
    WasmMemory,
    WasmFuel,
    WasmTransfer,
}

/// 設定の置き場所。依存が指定できるのは証明の上限だけである。
#[derive(Clone, Copy)]
pub(crate) enum ConfigRole {
    Entry,
    Dependency,
}

impl ConfigRole {
    pub(super) fn of_kind(kind: ModuleKind) -> Option<Self> {
        match kind {
            ModuleKind::Config => Some(Self::Entry),
            ModuleKind::PackageConfig => Some(Self::Dependency),
            ModuleKind::Entry
            | ModuleKind::User
            | ModuleKind::Package
            | ModuleKind::Prelude
            | ModuleKind::Stdlib => None,
        }
    }

    pub(super) fn allowed_fields(self) -> &'static [&'static str] {
        match self {
            Self::Entry => LIMIT_FIELDS,
            Self::Dependency => &[PROOF_STEPS],
        }
    }
}

impl LimitKey {
    fn of_name(name: &str) -> Option<Self> {
        match name {
            PROOF_STEPS => Some(Self::ProofSteps),
            MAX_CALL_STACK => Some(Self::MaxCallStack),
            WASM_MEMORY => Some(Self::WasmMemory),
            WASM_FUEL => Some(Self::WasmFuel),
            WASM_TRANSFER => Some(Self::WasmTransfer),
            _ => None,
        }
    }

    fn store(&self, limits: &mut LimitOverrides, value: &str) -> Result<(), LimitValueError> {
        let size = |bytes| SizeLimitInput {
            text: value.to_owned(),
            bytes,
        };
        match self {
            Self::ProofSteps => limits.proof_steps = Some(parse_steps(value)?),
            Self::MaxCallStack => limits.max_call_stack = Some(size(parse_stack_size(value)?)),
            Self::WasmMemory => limits.wasm_memory = Some(size(parse_wasm_size(value)?)),
            Self::WasmFuel => limits.wasm_fuel = Some(parse_fuel(value)?),
            Self::WasmTransfer => limits.wasm_transfer = Some(size(parse_wasm_size(value)?)),
        }
        Ok(())
    }

    fn invalid_value(&self, key: &str, span: Option<Span>) -> Diagnostic {
        let code = DiagCode::E0930;
        let reason_key = match self {
            Self::ProofSteps | Self::WasmFuel => "decimal",
            Self::MaxCallStack => "stack_units",
            Self::WasmMemory | Self::WasmTransfer => "wasm_size",
        };
        let Some((_, reason)) = code
            .info()
            .extras
            .iter()
            .find(|(key, _)| *key == reason_key)
        else {
            return super::internal_error(format!("missing E0930 reason template: {reason_key}"));
        };
        let diag = DiagBuilder::new(code)
            .arg("key", key)
            .arg("reason", *reason);
        match span {
            Some(span) => diag.primary(span).build(),
            None => diag.build(),
        }
    }
}

pub(super) fn unknown_limit_field(field: &HeaderField, role: ConfigRole) -> Option<Diagnostic> {
    LimitKey::of_name(&field.name.text)
        .is_none()
        .then(|| unknown_limit(field, role))
}

fn unknown_limit(field: &HeaderField, role: ConfigRole) -> Diagnostic {
    DiagBuilder::new(DiagCode::E0901)
        .arg("field", &field.name.text)
        .arg("block", LIMITS)
        .arg("fields", code_list(role.allowed_fields().iter().copied()))
        .primary(field.name.span)
        .note("fields")
        .build()
}

/// 構文と重複を検査済みの設定から、役割に合う上限を取り出す。
pub(crate) fn parse_config_limits(
    module: &Module,
    role: ConfigRole,
) -> Result<LimitOverrides, Vec<Diagnostic>> {
    let mut limits = LimitOverrides::default();
    let mut diagnostics = Vec::new();
    for item in &module.header {
        if let HeaderItem::Limits(block) = item {
            for field in &block.fields {
                diagnostics.extend(check_limit_field(field, role, &mut limits));
            }
        }
    }
    if diagnostics.is_empty() {
        Ok(limits)
    } else {
        Err(diagnostics)
    }
}

fn check_limit_field(
    field: &HeaderField,
    role: ConfigRole,
    limits: &mut LimitOverrides,
) -> Option<Diagnostic> {
    let Some(key) = LimitKey::of_name(&field.name.text) else {
        return Some(unknown_limit(field, role));
    };
    // 依存では値によらず指定できないため、値でなく鍵を指す（設計書 02-10「Suggestions」）。
    if matches!(role, ConfigRole::Dependency) && !matches!(key, LimitKey::ProofSteps) {
        return Some(
            DiagBuilder::new(DiagCode::E0931)
                .arg("item", &field.name.text)
                .arg("place", module_text::DEPENDENCY_PACKAGE)
                .primary(field.name.span)
                .build(),
        );
    }
    key.store(limits, &field.value.value)
        .err()
        .map(|_| key.invalid_value(&field.name.text, Some(field.value.span)))
}

/// 上限の値の誤り。書き方の誤りと、書き方は正しいが範囲を外れる場合を区別する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LimitValueError {
    Syntax,
    Range,
}

/// 証明のステップ数の上限を正の ASCII 十進整数として読む。
pub(crate) fn parse_steps(value: &str) -> Result<NonZeroU64, LimitValueError> {
    positive_decimal(value)
}

/// 燃料の上限を正の ASCII 十進整数として読む。
pub(crate) fn parse_fuel(value: &str) -> Result<NonZeroU64, LimitValueError> {
    positive_decimal(value)
}

/// 呼び出しのスタックの上限をバイト数にする。単位は省略できない。
pub(crate) fn parse_stack_size(value: &str) -> Result<NonZeroU64, LimitValueError> {
    let (digits, factor) = split_size_unit(value).ok_or(LimitValueError::Syntax)?;
    scaled_size(digits, factor)
}

/// WASM のメモリと受け渡しの上限をバイト数にする。単位を省略した値はバイト数とする。
pub(crate) fn parse_wasm_size(value: &str) -> Result<NonZeroU64, LimitValueError> {
    let bytes = match split_size_unit(value) {
        Some((digits, factor)) => scaled_size(digits, factor)?,
        None => positive_decimal(value)?,
    };
    if (1_048_576..=4_294_967_296).contains(&bytes.get()) {
        Ok(bytes)
    } else {
        Err(LimitValueError::Range)
    }
}

fn positive_decimal(value: &str) -> Result<NonZeroU64, LimitValueError> {
    // 符号や空白を整数の変換に任せるとオプションで許す字面が変わる（設計書 06-01「Options」）。
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(LimitValueError::Syntax);
    }
    value.parse().map_err(|_| LimitValueError::Range)
}

fn split_size_unit(value: &str) -> Option<(&str, u64)> {
    const UNITS: [(&str, u64); 3] = [("KiB", 1024), ("MiB", 1_048_576), ("GiB", 1_073_741_824)];
    UNITS
        .into_iter()
        .find_map(|(unit, factor)| value.strip_suffix(unit).map(|digits| (digits, factor)))
}

fn scaled_size(digits: &str, factor: u64) -> Result<NonZeroU64, LimitValueError> {
    positive_decimal(digits)?
        .get()
        .checked_mul(factor)
        .and_then(NonZeroU64::new)
        .ok_or(LimitValueError::Range)
}

/// 検証済みのサイズの指定。報告にはバイト数だけでなく指定の字面を残す。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SizeLimitInput {
    pub text: String,
    pub bytes: NonZeroU64,
}

/// 一つの指定元の検証済み上限。未指定の欄は、別の指定元の値と区別するため `None` とする。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LimitOverrides {
    pub proof_steps: Option<NonZeroU64>,
    pub max_call_stack: Option<SizeLimitInput>,
    pub wasm_memory: Option<SizeLimitInput>,
    pub wasm_fuel: Option<NonZeroU64>,
    pub wasm_transfer: Option<SizeLimitInput>,
}

/// 埋め込みの呼び出し側が公開欄から組み立てたサイズも、設定と同じ規則で検証する。
pub(crate) fn size_override_diagnostics(overrides: &LimitOverrides) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (key, name, input) in [
        (
            LimitKey::MaxCallStack,
            MAX_CALL_STACK,
            &overrides.max_call_stack,
        ),
        (LimitKey::WasmMemory, WASM_MEMORY, &overrides.wasm_memory),
        (
            LimitKey::WasmTransfer,
            WASM_TRANSFER,
            &overrides.wasm_transfer,
        ),
    ] {
        let Some(input) = input else {
            continue;
        };
        let parsed = if matches!(key, LimitKey::MaxCallStack) {
            parse_stack_size(&input.text)
        } else {
            parse_wasm_size(&input.text)
        };
        match parsed {
            Ok(bytes) if bytes == input.bytes => {}
            Ok(bytes) => diagnostics.push(
                DiagBuilder::new(DiagCode::E0930)
                    .arg("key", name)
                    .arg(
                        "reason",
                        extra_text(
                            DiagCode::E0930,
                            "size_mismatch",
                            &[
                                ("parsed", bytes.to_string()),
                                ("supplied", input.bytes.to_string()),
                            ],
                        ),
                    )
                    .build(),
            ),
            Err(_) => diagnostics.push(key.invalid_value(name, None)),
        }
    }
    diagnostics
}

/// 設定の検証結果と、依存から読み込んだ本体の所有者。
#[derive(Debug, Default)]
pub(crate) struct LoadedLimits {
    pub(crate) entry: LimitOverrides,
    pub(crate) dependencies: BTreeMap<ModuleId, LimitOverrides>,
    pub(crate) dependency_owners: BTreeMap<ModuleId, ModuleId>,
}

/// 選んだ実行上限の出どころ。関数と依存のパッケージは実行上限を指定しない。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionLimitSource {
    CommandLine,
    EntryPackage,
    Default,
}

/// 選んだサイズの上限。表示用の字面と適用するバイト数を区別する。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedSizeLimit {
    pub text: String,
    pub bytes: u64,
    pub source: ExecutionLimitSource,
}

/// 選んだ燃料の上限。燃料にはサイズの単位がないため、整数の値を持つ。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedFuelLimit {
    pub value: u64,
    pub source: ExecutionLimitSource,
}

/// 選んだ実行上限。検査報告と実行前の確認で同じ四つの値を示すための型である。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionLimits {
    pub max_call_stack: ResolvedSizeLimit,
    pub wasm_memory: ResolvedSizeLimit,
    pub wasm_fuel: ResolvedFuelLimit,
    pub wasm_transfer: ResolvedSizeLimit,
}

#[cfg(test)]
mod tests {
    use super::{LimitValueError::*, parse_fuel, parse_stack_size, parse_wasm_size};

    // 関門: CLI では同じ文言になるが、共通の検証では字面と範囲の失敗を区別する。
    #[test]
    fn limit_values_distinguish_syntax_from_range() {
        for (name, actual, expected) in [
            ("fuel: +1", parse_fuel("+1"), Syntax),
            ("fuel: 0", parse_fuel("0"), Range),
            (
                "fuel: 18446744073709551616",
                parse_fuel("18446744073709551616"),
                Range,
            ),
            ("stack: 1", parse_stack_size("1"), Syntax),
            (
                "stack: 18014398509481984KiB",
                parse_stack_size("18014398509481984KiB"),
                Range,
            ),
            ("wasm: 1mib", parse_wasm_size("1mib"), Syntax),
            ("wasm: 1048575", parse_wasm_size("1048575"), Range),
        ] {
            assert_eq!(actual, Err(expected), "{name}");
        }
    }
}
