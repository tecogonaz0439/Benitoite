//! 篩型の証明の手続き（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//!
//! 証明の問い合わせを、実際に行う基本操作を計上しながら進める段を置く。
//! 計上器は Lean の `StepAccounting` と同じ状態遷移を持ち、探索・算術・証明書の
//! 検査は計上器を受け取り、可変長の操作の直前に予算と予約を確かめる。

pub mod arith;
pub mod builtin;
pub mod certificate;
pub mod closed;
pub mod coefficient;
pub mod decide;
pub mod kernel;
pub mod keys;
pub mod linear_step;
pub mod nnf;
pub mod outcome;
mod projection;
pub mod propositional;
pub mod query;
pub mod realize;
pub mod regex;
pub mod search;
pub mod steps;
pub mod term;
mod text;
pub mod wide;
