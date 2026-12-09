//! 外部の関数の上限の解釈と集計の報告（設計書 06-01「Options」）。

use std::{num::NonZeroU64, rc::Rc};

use super::text;
use benitoite_core::external_decl::Limits;
use benitoite_core::modules::settings::{
    ExecutionLimitSource, ExecutionLimits, LimitOverrides, SizeLimitInput, parse_fuel,
    parse_wasm_size,
};
use benitoite_vm::runtime::run::OutputTarget;
use benitoite_wasmhost::external::{
    ExternalSession,
    stats::{Collector, ExecutionOptions},
};

/// `run` と `test` が受け取る外部の関数の設定。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WasmOptions {
    pub(crate) limits: Limits,
    pub(crate) memory_overridden: bool,
    pub(crate) fuel_overridden: bool,
    pub(crate) transfer_overridden: bool,
    pub(crate) stats: bool,
    pub(crate) memory_text: Option<String>,
    pub(crate) transfer_text: Option<String>,
}
impl WasmOptions {
    pub(super) fn accepts(name: &str) -> bool {
        matches!(
            name,
            "--wasm-memory" | "--wasm-fuel" | "--wasm-transfer" | "--wasm-stats"
        )
    }
    pub(super) fn parse(&mut self, name: &str, value: Option<&str>) -> Result<(), String> {
        if name == "--wasm-stats" {
            if value.is_some() {
                return Err(text::OPTION_TAKES_NO_VALUE.replace("{name}", name));
            }
            self.stats = true;
            return Ok(());
        }
        let invalid = || {
            let template = if value.is_none_or(str::is_empty) {
                text::MISSING_OPTION_VALUE
            } else {
                text::BAD_VALUE
            };
            let error = template
                .replace("{name}", name)
                .replace("{value}", value.unwrap_or(""));
            let range = match name {
                "--wasm-memory" | "--wasm-transfer" => Some(text::WASM_SIZE_RANGE),
                "--wasm-fuel" => Some(text::WASM_FUEL_RANGE),
                _ => None,
            };
            match range {
                Some(range) => format!("{error}; {range}"),
                None => error,
            }
        };
        let value = value.ok_or_else(invalid)?;
        let parsed = if name == "--wasm-fuel" {
            parse_fuel(value)
        } else {
            parse_wasm_size(value)
        };
        let number = parsed.map_err(|_| invalid())?.get();
        match name {
            "--wasm-memory" => {
                self.limits.memory = number;
                self.memory_overridden = true;
                self.memory_text = Some(value.to_owned());
            }
            "--wasm-fuel" => {
                self.limits.fuel = number;
                self.fuel_overridden = true;
            }
            "--wasm-transfer" => {
                self.limits.transfer = number;
                self.transfer_overridden = true;
                self.transfer_text = Some(value.to_owned());
            }
            _ => return Err(invalid()),
        }
        Ok(())
    }
    pub(super) fn overrides(
        &self,
        proof_steps: Option<NonZeroU64>,
        stack_bytes: Option<u64>,
        stack_text: Option<&str>,
    ) -> Result<LimitOverrides, &'static str> {
        Ok(LimitOverrides {
            proof_steps,
            max_call_stack: size_override(stack_bytes, stack_text)?,
            wasm_memory: size_override(
                self.memory_overridden.then_some(self.limits.memory),
                self.memory_text.as_deref(),
            )?,
            wasm_fuel: if self.fuel_overridden {
                Some(NonZeroU64::new(self.limits.fuel).ok_or("validated WASM fuel limit is zero")?)
            } else {
                None
            },
            wasm_transfer: size_override(
                self.transfer_overridden.then_some(self.limits.transfer),
                self.transfer_text.as_deref(),
            )?,
        })
    }

    pub(super) fn statistics(&self) -> WasmStatistics {
        WasmStatistics {
            collector: self.stats.then(Collector::new),
            targets: Vec::new(),
        }
    }
}

// 既定と同じ値でも明示の字面を残し、後から解析し直さない（設計書 06-01「Options」）。
fn size_override(
    bytes: Option<u64>,
    text: Option<&str>,
) -> Result<Option<SizeLimitInput>, &'static str> {
    match (bytes, text) {
        (None, None) => Ok(None),
        (Some(bytes), Some(text)) => Ok(Some(SizeLimitInput {
            text: text.to_owned(),
            bytes: NonZeroU64::new(bytes).ok_or("validated size limit is zero")?,
        })),
        _ => Err("validated size limit and its text do not match"),
    }
}

#[derive(Default)]
pub(super) struct WasmStatistics {
    collector: Option<Collector>,
    targets: Vec<TargetLimits>,
}

struct TargetLimits {
    request_index: usize,
    entry: String,
    limits: Limits,
    overrides: (bool, bool, bool),
}

impl TargetLimits {
    // 旧形式の欄に入れる値と CLI 指定の有無が、全対象で同じでなければならない
    // （設計書 06-01「Options」）。
    fn same_configuration(&self, limits: Limits, overrides: (bool, bool, bool)) -> bool {
        self.limits == limits && self.overrides == overrides
    }
}

fn limits_value(limits: Limits) -> serde_json::Value {
    let Limits {
        memory,
        fuel,
        transfer,
    } = limits;
    serde_json::json!({ "memory": memory, "fuel": fuel, "transfer": transfer })
}

fn overrides_value((memory, fuel, transfer): (bool, bool, bool)) -> serde_json::Value {
    serde_json::json!({ "memory": memory, "fuel": fuel, "transfer": transfer })
}

impl WasmStatistics {
    pub(super) fn declarations_compiled(&self, count: u64) {
        if let Some(collector) = &self.collector {
            collector.declarations_compiled(count);
        }
    }

    pub(super) fn execution(
        &mut self,
        selected: &ExecutionLimits,
        session: Option<Rc<ExternalSession>>,
        request_index: usize,
        entry: &str,
    ) -> ExecutionOptions {
        let limits = Limits {
            memory: selected.wasm_memory.bytes,
            fuel: selected.wasm_fuel.value,
            transfer: selected.wasm_transfer.bytes,
        };
        if self.collector.is_some() {
            let cli = ExecutionLimitSource::CommandLine;
            let overrides = (
                selected.wasm_memory.source == cli,
                selected.wasm_fuel.source == cli,
                selected.wasm_transfer.source == cli,
            );
            // 同じ入口のテストと文書例は連続して実行する。その入口へ渡した値を一度だけ記録する
            // （設計書 06-04「Test execution」「Doc examples」）。
            if !self.targets.last().is_some_and(|last| {
                last.request_index == request_index
                    && last.entry == entry
                    && last.same_configuration(limits, overrides)
            }) {
                self.targets.push(TargetLimits {
                    request_index,
                    entry: entry.to_owned(),
                    limits,
                    overrides,
                });
            }
        }
        ExecutionOptions {
            session,
            limits,
            stats: self.collector.clone(),
        }
    }

    pub(super) fn report(&self, options: &WasmOptions, target: &OutputTarget) {
        if let Some(stats) = &self.collector {
            let result = (|| {
                let mut value = stats.json()?;
                let object = value.as_object_mut().ok_or_else(|| {
                    benitoite_vm::runtime::Stop::Internal(
                        "external statistics object missing".into(),
                    )
                })?;
                object.insert("wasm_stats".into(), serde_json::Value::Bool(true));
                self.write_limits(object, options);
                Ok::<_, benitoite_vm::runtime::Stop>(format!("{value}\n"))
            })();
            if let Ok(line) = result {
                let _result = target.write_bytes(line.as_bytes());
            }
        }
    }

    fn write_limits(
        &self,
        object: &mut serde_json::Map<String, serde_json::Value>,
        options: &WasmOptions,
    ) {
        let (limits, overrides) = match self.targets.split_first() {
            Some((first, rest))
                if rest
                    .iter()
                    .all(|target| target.same_configuration(first.limits, first.overrides)) =>
            {
                (limits_value(first.limits), overrides_value(first.overrides))
            }
            Some(_) => {
                let targets = self
                    .targets
                    .iter()
                    .map(|target| {
                        serde_json::json!({
                            "requestIndex": target.request_index,
                            "entry": target.entry,
                            "limits": limits_value(target.limits),
                            "overrides": overrides_value(target.overrides),
                        })
                    })
                    .collect();
                object.insert("targetLimits".into(), serde_json::Value::Array(targets));
                (serde_json::Value::Null, serde_json::Value::Null)
            }
            // 実行に渡した対象がなければ、CLI に設定した値だけを従来の形式で示す。
            // 読み取っただけの package の値を適用したとは報告しない
            // （設計書 03-10「Execution」）。
            None => (
                limits_value(options.limits),
                overrides_value((
                    options.memory_overridden,
                    options.fuel_overridden,
                    options.transfer_overridden,
                )),
            ),
        };
        object.insert("limits".into(), limits);
        object.insert("overrides".into(), overrides);
    }
}
