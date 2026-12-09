//! 組み込みの関数（設計書 02-08「Calling built-in functions」、02-09「Built-in operations and handler tables」、03-01）。
//! 呼び出しの形は VM が定め、このモジュールは標準の実行本体と登録順を定める。

pub mod funcs;
pub mod table;
