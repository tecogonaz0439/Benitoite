//! テスト用スクリプトを変形して検査し、検査段が不具合を起こさないことを確かめる（設計書 07-03「Fuzzing」）。
#![no_main]

mod common;

use benitoite_core::pipeline;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let result = pipeline::check_text_with_externals(
        "fuzz-mutated.bnt",
        data,
        pipeline::CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
        &benitoite_wasmhost::external::WasmChecker,
    );
    common::assert_properties(&result, false);
});
