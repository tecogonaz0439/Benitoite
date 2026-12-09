//! Wasmtime による外部コンポーネントの照合と実行（設計書 03-10）。
//! コンパイル済みプログラムの宣言と照合の契約は `external_decl` が定める。

#[doc(hidden)]
pub mod adapter;
pub mod check;
mod convert;
#[doc(hidden)]
pub mod runtime;
pub mod stats;
mod text;
mod typed;
mod types;

use benitoite_core::external_decl::{
    ComponentSource, ExternalDecl, ExternalRoute, ExternalSpec, ExternalTypeSpec, Limits,
    TypedKind, TypedShape, WitPlan,
};

use benitoite_vm::vm::external_host::ExternalFailure;
pub use check::check_component;
pub use check::{WasmChecker, check_externals};
pub use runtime::ExternalSession;
pub use runtime::{ExternalRuntime, WasmHost, call};

/// 検査と実行で同じコードをコンパイルするための設定（設計書 03-10「Matching」）。
pub fn engine_config() -> wasmtime::Config {
    let mut config = wasmtime::Config::new();
    config
        .consume_fuel(true)
        .epoch_interruption(true)
        .wasm_component_model_map(true)
        .max_wasm_stack(512 * 1024)
        .wasm_backtrace_max_frames(None);
    config
}

#[cfg(test)]
mod tests;
