//! 検査と実行で共有する上限（設計書 02-09「Single-operation value size limits」、
//! 02-01「Function calls and the language implementation stack」）。

/// 一つの操作で作る文字列と `Bytes` の大きさの上限（2^30 バイト。02-09「Single-operation value size limits」）。
pub const MAX_STRING_BYTES: u64 = 1_073_741_824;
/// 一つの操作で作るリストの長さの上限（2^24 要素）。
pub const MAX_LIST_LEN: u64 = 16_777_216;

/// 呼び出しの入れ子の上限の既定（1 GiB）。
pub const DEFAULT_MAX_CALL_STACK: u64 = 1_073_741_824;
