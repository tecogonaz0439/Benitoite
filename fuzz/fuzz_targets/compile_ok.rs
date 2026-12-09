//! 検査を通ったスクリプトの脱糖とコード生成を確かめる（設計書 07-03「Fuzzing」）。
#![no_main]

mod common;

use benitoite_core::pipeline;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let result = pipeline::check_text_with_externals(
        "fuzz-compile.bnt",
        data,
        pipeline::CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
        &benitoite_wasmhost::external::WasmChecker,
    );
    common::assert_properties(&result, true);
});
