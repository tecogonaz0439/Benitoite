//! Benitoite 処理系のフロントエンド・型検査・証明・脱糖・バイトコード生成
//! （設計書 02-01「Pipeline」）。

#![forbid(unsafe_code)]

pub mod base;
pub mod builtin_catalog;
pub mod bytecode;
pub mod diag;
pub mod external_decl;
pub mod ide;
pub mod ir;
pub mod modules;
pub mod pipeline;
pub mod prelude;
pub mod proof;
pub mod resolve;
pub mod string_pattern;
pub mod syntax;
pub mod typeck;
pub mod types;

// 統合検査と同じ交換器を、未公開構文のクレート内部の入口からも検査する。
#[cfg(test)]
extern crate self as benitoite_core;
#[cfg(test)]
#[path = "../../benitoite-cli/tests/desugar_export/lib.rs"]
mod exchange_tests;
