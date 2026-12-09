//! バイトコードとコード生成（設計書 02-07）。
//! instr.rs: 命令の符号化、program.rs: コンパイル済みプログラム、liveness.rs: 生存の情報、
//! codegen.rs: コード生成、disasm.rs: 逆アセンブラ、verify.rs: コード生成の出力を確かめるテスト用の検証器（設計書 02-08「Execution procedure」）、
//! asm.rs: テスト用のバイトコードの組み立て。

#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub mod asm;
pub mod codegen;
pub mod disasm;
pub mod instr;
pub mod liveness;
pub mod program;
pub mod verify;

pub(crate) mod builders;
