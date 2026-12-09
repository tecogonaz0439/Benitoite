//! Benitoite 処理系の外部関数（WebAssembly コンポーネント）の照合と実行
//! （設計書 02-09「Executing external functions」、03-10）。

#![forbid(unsafe_code)]

pub mod external;

#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub fn fallback_reason_for(
    spec: &benitoite_core::external_decl::ExternalSpec,
) -> Result<Option<Option<&'static str>>, benitoite_vm::runtime::Stop> {
    Ok(external::adapter::runtime::binding(spec)?
        .map(external::adapter::runtime::Binding::fallback_reason))
}
